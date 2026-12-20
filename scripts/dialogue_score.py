#!/usr/bin/env python3
"""Score the EN-R5 English dialogue acceptance rubric (B08A, scorer part).

rubric --handoff PATH [--out PATH]
    Read section 7 of the R5 handoff: 120 controls, ten per axis O01..O12.
    Prints (or writes) the rubric as JSON.

score --rubric PATH --verdicts PATH --out DIR
      [--identity PATH] [--scenarios PATH] [--units PATH] [--evidence-root DIR]
    Score verdict rows (18 tab-separated columns). Each (control, independent
    unit) counts once, by its first attempt; later attempts are kept but not
    counted. --units gives the frozen unit list per control: a unit outside it
    is refused, a frozen unit without a row counts as UNMEASURED.
    Writes controls.tsv, axes.tsv and summary.json into DIR.

release --rubric PATH --verdicts PATH --out DIR --identity PATH --scenarios PATH
        --units PATH --evidence-root DIR
    The same scoring, for a release claim: all inputs are required. Besides the
    scoring it rejects an empty identity, a scenario that is absent, lacks its twin or
    does not match its verdict, evidence that is missing, empty or outside the root, a
    retry after a pass, a failed critical (mandatory) control and a summary that is
    not accepted. It also writes release.json. Exit 0 only when the release holds.

Exit codes: 0 when the outputs were written (the verdict is `accepted` in
summary.json); 2 when the input is invalid, in which case nothing is written;
3 for `release` when the outputs were written but the release does not hold.
Standard library only. Rates are compared as integers: passes * 10 >= n * 9.
"""

import argparse
import csv
import hashlib
import json
import math
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

RUBRIC_VERSION = "EN-R5"
AXES = tuple(f"O{number:02d}" for number in range(1, 13))
CONTROLS_PER_AXIS = 10
ACCEPT_MIN_PASSES = 9
KINDS = ("S", "I", "B", "P")
REQUIRED_VALUES = ("YES", "no")
STATUSES = ("PASS", "FAIL", "BLOCKED", "UNMEASURED")
MIN_UNITS = 100
RATE_NUMERATOR, RATE_DENOMINATOR = 9, 10
SEALED_SEEDS = frozenset(range(21, 26))  # masterplan 9.1; refused everywhere, no flag bypasses it
WILSON_Z = 1.96
VERDICT_COLUMNS = (
    "rubric", "revision", "engine_sha", "control_id", "batch", "mandatory", "kind",
    "scenario_id", "independent_unit", "arm", "attempt", "expected", "actual",
    "status", "first_failure", "evidence_path", "owner", "retry_due",
)
CELLS_REQUIRED = (
    "rubric", "revision", "engine_sha", "control_id", "batch", "mandatory", "kind",
    "scenario_id", "independent_unit", "arm", "attempt", "status", "evidence_path",
)
CONTROL_COLUMNS = (
    "control_id", "axis", "batch", "kind", "mandatory", "units", "pass", "fail",
    "blocked", "unmeasured", "rate", "wilson_low", "wilson_high", "status",
)
AXIS_COLUMNS = ("axis", "pass", "mandatory_not_pass", "blocked", "unmeasured", "accepted")
IDENTITY_FIELDS = ("revision", "engine_sha")
SCENARIO_FIELDS = (
    "scenario_id", "family", "independent_unit", "partition", "seed", "profile", "world_id", "start_tick",
    "role_bindings", "exposures", "expected_slots", "prohibited_effects", "eligible_before", "stop_tick",
    "control_ids", "arm", "twin_id",
)
CONTROL_ID = re.compile(r"O(\d{2})\.(\d{2})")
BATCH_ID = re.compile(r"B\d{2}[A-Z]")
TABLE_ROW = re.compile(r"\|\s*O\d{2}\.\d{2}\s*\|")


class ScoreError(Exception):
    """Invalid input. `problems` lists every offending row or value."""

    def __init__(self, problems):
        super().__init__("; ".join(problems))
        self.problems = list(problems)


# ---------------------------------------------------------------- rubric

def split_row(line):
    body = line.strip()
    if body.startswith("|"):
        body = body[1:]
    if body.endswith("|"):
        body = body[:-1]
    return [cell.strip() for cell in body.split("|")]


def extract_controls(text):
    """Return (controls, problems) from the table rows of section 7 only."""
    controls, problems = [], []
    in_section = False
    found = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.startswith("## "):
            in_section = line.startswith("## 7.")
            found = found or in_section
            continue
        if not in_section or not TABLE_ROW.match(line):
            continue
        cells = split_row(line)
        if len(cells) < 5:
            problems.append(f"line {number}: table row has {len(cells)} cells, expected 5: {line.strip()}")
            continue
        controls.append(dict(
            id=cells[0], axis=cells[0][:3], required=cells[1], batch=cells[2], kind=cells[3],
            text=" | ".join(cells[4:]), line=number, raw=line.strip(),
        ))
    if not found:
        problems.insert(0, "no section 7 (## 7.) in the handoff")
    return controls, problems


def locate(control):
    return f"line {control.get('line', '?')}: {control.get('raw', control.get('id'))}"


def check_controls(controls):
    problems = []
    lines = defaultdict(list)
    for control in controls:
        where = locate(control)
        identifier = CONTROL_ID.fullmatch(str(control.get("id", "")))
        if not identifier or not 1 <= int(identifier[1]) <= len(AXES) or not 1 <= int(identifier[2]) <= CONTROLS_PER_AXIS:
            problems.append(f"{where}: not a control ID in O01.01..O12.10")
        if control.get("required") not in REQUIRED_VALUES:
            problems.append(f"{where}: Required must be YES or no")
        if not BATCH_ID.fullmatch(str(control.get("batch", ""))):
            problems.append(f"{where}: batch {control.get('batch')!r} is not a batch ID")
        if control.get("kind") not in KINDS:
            problems.append(f"{where}: kind {control.get('kind')!r} is not one of S, I, B, P")
        if not str(control.get("text", "")).strip():
            problems.append(f"{where}: empty control text")
        lines[control.get("id")].append(control.get("line", "?"))
    for identifier, found in lines.items():
        if len(found) > 1:
            problems.append(f"control {identifier!r} has {len(found)} rows (lines {found})")
    counts = Counter(str(control.get("id", ""))[:3] for control in controls)
    for axis in AXES:
        if counts[axis] != CONTROLS_PER_AXIS:
            problems.append(f"axis {axis} has {counts[axis]} controls, expected {CONTROLS_PER_AXIS}")
    if len(controls) != len(AXES) * CONTROLS_PER_AXIS:
        problems.append(f"{len(controls)} controls, expected {len(AXES) * CONTROLS_PER_AXIS}")
    return problems


def build_rubric(path):
    raw = Path(path).read_bytes()
    controls, problems = extract_controls(raw.decode("utf-8-sig"))
    problems += check_controls(controls)
    if problems:
        raise ScoreError(problems)
    public = [
        {key: control[key] for key in ("id", "axis", "required", "batch", "kind", "text", "line")}
        for control in controls
    ]
    return dict(rubric=RUBRIC_VERSION, handoff_sha256=hashlib.sha256(raw).hexdigest(), controls=public)


def load_rubric(path):
    document = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(document, dict):
        raise ScoreError([f"{path}: rubric is not a JSON object"])
    problems = []
    if document.get("rubric") != RUBRIC_VERSION:
        problems.append(f"{path}: rubric version {document.get('rubric')!r}, expected {RUBRIC_VERSION}")
    controls = document.get("controls", [])
    problems += check_controls(controls)
    if problems:
        raise ScoreError(problems)
    return {control["id"]: control for control in controls}


# ---------------------------------------------------------------- inputs

def read_verdicts(path):
    rows, problems = [], []
    with Path(path).open(encoding="utf-8", newline="") as stream:
        reader = csv.reader(stream, delimiter="\t")
        header = next(reader, [])
        if tuple(header) != VERDICT_COLUMNS:
            raise ScoreError([f"{path}: header must be the verdict columns in order: {', '.join(VERDICT_COLUMNS)}"])
        for number, fields in enumerate(reader, 2):
            if not fields:
                continue
            if len(fields) != len(VERDICT_COLUMNS):
                problems.append(f"line {number}: {len(fields)} columns, expected {len(VERDICT_COLUMNS)}")
                continue
            rows.append(dict(zip(VERDICT_COLUMNS, fields), line=number))
    return rows, problems


def load_identity(path):
    identity = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(identity, dict) or identity.get("rubric", RUBRIC_VERSION) != RUBRIC_VERSION:
        raise ScoreError([f"{path}: identity rubric must be {RUBRIC_VERSION}"])
    seeds = identity.get("seeds")
    if seeds is not None and not (isinstance(seeds, list) and all(type(s) is int for s in seeds)):
        raise ScoreError([f"{path}: identity seeds must be a list of integers"])
    sealed = sorted(SEALED_SEEDS.intersection(seeds or []))
    if sealed:
        raise ScoreError([f"{path}: identity seeds {sealed} are in the sealed set 21-25 and are excluded"])
    return identity


def load_units(path):
    """The frozen unit names of each control, written before any outcome was read: {control: [unit, ...]}."""
    document = json.loads(Path(path).read_text(encoding="utf-8"))
    shape_ok = isinstance(document, dict) and all(
        isinstance(units, list) and all(isinstance(unit, str) and unit for unit in units) for units in document.values())
    if not shape_ok:
        raise ScoreError([f"{path}: units must be a JSON object from control ID to a list of unit names"])
    problems = [f"{path}: control {control} lists a unit twice"
                for control, units in document.items() if len(set(units)) != len(units)]
    if problems:
        raise ScoreError(problems)
    return document


def load_scenarios(path):
    scenarios, problems = {}, []
    with Path(path).open(encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            if not line.strip():
                continue
            item = json.loads(line)
            if not isinstance(item, dict):
                problems.append(f"line {number}: scenario is not a JSON object")
                continue
            scenario_id, seed = item.get("scenario_id"), item.get("seed")
            missing = [field for field in SCENARIO_FIELDS if item.get(field) is None]
            if missing:
                problems.append(f"line {number}: scenario lacks {', '.join(missing)}")
            elif not scenario_id:
                problems.append(f"line {number}: scenario_id is empty")
            elif scenario_id in scenarios:
                problems.append(f"line {number}: duplicate scenario {scenario_id!r}")
            elif type(seed) is not int:
                problems.append(f"line {number}: seed must be an integer")
            else:
                scenarios[scenario_id] = item
    if problems:
        raise ScoreError(problems)
    return scenarios


# ---------------------------------------------------------------- checks

def drift_problems(rows, identity):
    problems = []
    for field in IDENTITY_FIELDS:
        values = sorted({row[field] for row in rows})
        if len(values) > 1:
            problems.append(f"{field} drift within one run: {values}")
        if identity is not None and field in identity and values and values != [identity[field]]:
            problems.append(f"{field} drift: run identity has {identity[field]!r}, rows have {values}")
    return problems


def check_rows(rows, controls, identity, scenarios, evidence_root):
    problems = []
    keys = Counter()
    evidence = defaultdict(set)
    attempts = defaultdict(set)
    seeds = None if identity is None else identity.get("seeds")
    for row in rows:
        where = f"line {row['line']}"
        for column in CELLS_REQUIRED:
            if not row[column].strip():
                problems.append(f"{where}: {column} is empty")
        if row["rubric"] != RUBRIC_VERSION:
            problems.append(f"{where}: rubric {row['rubric']!r}, expected {RUBRIC_VERSION}")
        control = controls.get(row["control_id"])
        if control is None:
            problems.append(f"{where}: unknown control {row['control_id']!r}")
        else:
            for column, expected in (("batch", control["batch"]), ("mandatory", control["required"]),
                                     ("kind", control["kind"])):
                if row[column] != expected:
                    problems.append(f"{where}: {column} {row[column]!r} differs from the rubric value {expected!r}")
        if not (row["attempt"].isdigit() and int(row["attempt"]) >= 1):
            problems.append(f"{where}: attempt {row['attempt']!r} is not a count from 1")
        if row["status"] not in STATUSES:
            problems.append(f"{where}: status {row['status']!r} is not one of {', '.join(STATUSES)}")
        if row["evidence_path"] and evidence_root is not None and not (evidence_root / row["evidence_path"]).is_file():
            problems.append(f"{where}: evidence {row['evidence_path']!r} is absent")
        if scenarios is not None:
            if row["scenario_id"] not in scenarios:
                problems.append(f"{where}: unknown scenario {row['scenario_id']!r}")
            else:
                seed = scenarios[row["scenario_id"]]["seed"]
                if seed in SEALED_SEEDS:
                    problems.append(f"{where}: seed {seed} is in the sealed set 21-25 and is excluded")
                elif seeds is not None and seed not in seeds:
                    problems.append(f"{where}: seed {seed} is not in the run identity {seeds}")
        keys[(row["control_id"], row["independent_unit"], row["arm"], row["attempt"])] += 1
        evidence[(row["control_id"], row["evidence_path"])].add((row["independent_unit"], row["arm"], row["attempt"]))
        if row["attempt"].isdigit():
            attempts[(row["control_id"], row["independent_unit"], row["arm"])].add(int(row["attempt"]))
    for (control, unit, arm, attempt), count in sorted(keys.items()):
        if count > 1:
            problems.append(f"duplicate verdict: control {control}, unit {unit!r}, arm {arm!r}, "
                            f"attempt {attempt} appears {count} times")
    for (control, path), claims in sorted(evidence.items()):
        if path and len(claims) > 1:
            problems.append(f"duplicate evidence {path!r}: {len(claims)} units of {control} cite it")
    for (control, unit, arm), found in sorted(attempts.items()):
        if sorted(found) != list(range(1, len(found) + 1)):
            problems.append(f"attempts of control {control}, unit {unit!r}, arm {arm!r} are {sorted(found)}: "
                            f"a count must run 1..N with no gap")
    return problems + drift_problems(rows, identity)


def unit_problems(rows, frozen, controls):
    """Every verdict must name a unit frozen for its control; a unit added after the freeze is refused."""
    problems = [f"frozen units name unknown control {control!r}" for control in sorted(set(frozen) - set(controls))]
    problems += [f"line {row['line']}: unit {row['independent_unit']!r} of {row['control_id']} is not in the frozen "
                 f"unit list (retrospective inclusion)" for row in rows
                 if row["independent_unit"] not in frozen.get(row["control_id"], [])]
    return problems


def add_unscored_units(statuses, rows, frozen):
    """A frozen unit with no verdict row is UNMEASURED: it stays in the denominator, it is never dropped."""
    scored = defaultdict(set)
    for row in rows:
        scored[row["control_id"]].add(row["independent_unit"])
    for control, units in frozen.items():
        statuses[control].extend("UNMEASURED" for unit in units if unit not in scored[control])
    return statuses


# ---------------------------------------------------------------- scoring

def pair_status(statuses):
    if all(status == "PASS" for status in statuses):
        return "PASS"
    if "FAIL" in statuses:
        return "FAIL"
    if "BLOCKED" in statuses:
        return "BLOCKED"
    return "UNMEASURED"


def unit_outcomes(rows, controls):
    """Return (status per control in unit order, attempts superseded, problems).

    One unit is one (control, independent_unit). Its arms take their first attempt.
    A P control scores pairs: a pair with a missing arm is BLOCKED.
    """
    first = {}
    for row in rows:
        key = (row["control_id"], row["independent_unit"], row["arm"])
        current = first.get(key)
        if current is None or int(row["attempt"]) < int(current["attempt"]):
            first[key] = row
    superseded = len(rows) - len(first)
    arms = defaultdict(dict)
    for (control, unit, arm), row in first.items():
        arms[(control, unit)][arm] = row
    statuses = defaultdict(list)
    problems = []
    for (control, unit), by_arm in sorted(arms.items()):
        where = f"control {control}, unit {unit!r}"
        if controls[control]["kind"] != "P":
            if len(by_arm) != 1:
                problems.append(f"{where}: {len(by_arm)} arms for a single-arm control")
            else:
                statuses[control].append(next(iter(by_arm.values()))["status"])
        elif len(by_arm) > 2:
            problems.append(f"{where}: {len(by_arm)} arms, a pair has two")
        elif len(by_arm) < 2:
            statuses[control].append("BLOCKED")
        else:
            statuses[control].append(pair_status([row["status"] for row in by_arm.values()]))
    return statuses, superseded, problems


def control_status(kind, values):
    counts = Counter(values)
    units = len(values)
    if units == 0:
        return "UNMEASURED"
    if kind in ("S", "I"):
        for status in ("FAIL", "BLOCKED", "UNMEASURED"):
            if counts[status]:
                return status
        return "PASS"
    passes = counts["PASS"]
    if counts["FAIL"] and passes * RATE_DENOMINATOR < units * RATE_NUMERATOR:
        return "FAIL"
    if counts["BLOCKED"]:
        return "BLOCKED"
    if counts["UNMEASURED"] or units < MIN_UNITS:
        return "UNMEASURED"
    return "PASS" if passes * RATE_DENOMINATOR >= units * RATE_NUMERATOR else "FAIL"


def wilson(passes, units):
    if units == 0:
        return None, None
    z2 = WILSON_Z * WILSON_Z
    rate = passes / units
    denominator = 1 + z2 / units
    centre = (rate + z2 / (2 * units)) / denominator
    spread = WILSON_Z * math.sqrt(rate * (1 - rate) / units + z2 / (4 * units * units)) / denominator
    return max(0.0, centre - spread), min(1.0, centre + spread)


def score_controls(controls, statuses):
    results = []
    for control in controls.values():
        values = statuses.get(control["id"], [])
        counts = Counter(values)
        units = len(values)
        low, high = wilson(counts["PASS"], units)
        results.append({
            "control_id": control["id"], "axis": control["id"][:3], "batch": control["batch"],
            "kind": control["kind"], "mandatory": control["required"], "units": units,
            "pass": counts["PASS"], "fail": counts["FAIL"], "blocked": counts["BLOCKED"],
            "unmeasured": counts["UNMEASURED"],
            "rate": "" if not units else f"{counts['PASS'] / units:.4f}",
            "wilson_low": "" if low is None else f"{low:.4f}",
            "wilson_high": "" if high is None else f"{high:.4f}",
            "status": control_status(control["kind"], values),
        })
    return results


def score_axes(results):
    axes = []
    for axis in AXES:
        members = [row for row in results if row["axis"] == axis]
        passes = sum(row["status"] == "PASS" for row in members)
        mandatory_open = sum(row["mandatory"] == "YES" and row["status"] != "PASS" for row in members)
        blocked = sum(row["status"] == "BLOCKED" for row in members)
        unmeasured = sum(row["status"] == "UNMEASURED" for row in members)
        accepted = (len(members) == CONTROLS_PER_AXIS and passes >= ACCEPT_MIN_PASSES
                    and not mandatory_open and not blocked and not unmeasured)
        axes.append(dict(axis=axis, **{"pass": passes}, mandatory_not_pass=mandatory_open,
                         blocked=blocked, unmeasured=unmeasured, accepted=accepted))
    return axes


def single_value(rows, column):
    values = {row[column] for row in rows}
    return values.pop() if len(values) == 1 else None


def write_tsv(path, columns, rows):
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(columns)
        for row in rows:
            writer.writerow(["" if row[column] is None else row[column] for column in columns])


# ---------------------------------------------------------------- commands

def cmd_rubric(args):
    document = build_rubric(args.handoff)
    text = json.dumps(document, indent=2) + "\n"
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    return 0


def score_run(args):
    """Read and check every input, then score. Returns a dict of the parts; raises ScoreError on invalid input."""
    controls = load_rubric(args.rubric)
    rows, problems = read_verdicts(args.verdicts)
    identity = load_identity(args.identity) if args.identity else None
    scenarios = load_scenarios(args.scenarios) if args.scenarios else None
    frozen = load_units(args.units) if args.units else None
    evidence_root = args.evidence_root or Path(args.verdicts).parent
    problems += check_rows(rows, controls, identity, scenarios, evidence_root)
    if frozen is not None:
        problems += unit_problems(rows, frozen, controls)
    if problems:
        raise ScoreError(problems)
    statuses, superseded, problems = unit_outcomes(rows, controls)
    if problems:
        raise ScoreError(problems)
    if frozen is not None:
        statuses = add_unscored_units(statuses, rows, frozen)
    results = score_controls(controls, statuses)
    axes = score_axes(results)
    accepted = len(axes) == len(AXES) and all(axis["accepted"] for axis in axes)
    summary = dict(
        rubric=RUBRIC_VERSION,
        revision=single_value(rows, "revision"),
        engine_sha=single_value(rows, "engine_sha"),
        accepted=accepted,
        axes_accepted=sum(axis["accepted"] for axis in axes),
        axes_total=len(AXES),
        verdict_rows=len(rows),
        units_scored=sum(len(values) for values in statuses.values()),
        attempts_superseded=superseded,
        identity_checked=identity is not None,
        scenarios_checked=scenarios is not None,
        units_frozen=frozen is not None,
        controls_by_status={status: sum(row["status"] == status for row in results) for status in STATUSES},
        axes={axis["axis"]: axis["accepted"] for axis in axes},
    )
    return dict(controls=controls, rows=rows, identity=identity, scenarios=scenarios, frozen=frozen,
                evidence_root=evidence_root, results=results, axes=axes, summary=summary)


def write_outputs(out, run):
    out.mkdir(parents=True, exist_ok=True)
    write_tsv(out / "controls.tsv", CONTROL_COLUMNS, run["results"])
    write_tsv(out / "axes.tsv", AXIS_COLUMNS,
              [dict(axis, accepted="yes" if axis["accepted"] else "no") for axis in run["axes"]])
    (out / "summary.json").write_text(json.dumps(run["summary"], indent=2, sort_keys=True) + "\n", encoding="utf-8")


def cmd_score(args):
    write_outputs(args.out, score_run(args))
    return 0


def cmd_release(args):
    # beside this script; imported late because it imports this module. Run as a script this module is
    # `__main__`: register it so the release module shares this ScoreError class, not a second copy.
    sys.modules.setdefault("dialogue_score", sys.modules[__name__])
    import dialogue_release
    return dialogue_release.cmd_release(args)


def build_parser():
    parser = argparse.ArgumentParser(description="Score the EN-R5 English dialogue acceptance rubric.")
    commands = parser.add_subparsers(dest="command", required=True)
    rubric = commands.add_parser("rubric", help="parse section 7 of the R5 handoff")
    rubric.add_argument("--handoff", type=Path, required=True)
    rubric.add_argument("--out", type=Path)
    score = commands.add_parser("score", help="score verdict rows against a rubric")
    score.add_argument("--rubric", type=Path, required=True)
    score.add_argument("--verdicts", type=Path, required=True)
    score.add_argument("--out", type=Path, required=True)
    score.add_argument("--identity", type=Path)
    score.add_argument("--scenarios", type=Path)
    score.add_argument("--units", type=Path, help="frozen unit list per control; missing units count as UNMEASURED")
    score.add_argument("--evidence-root", type=Path)
    release = commands.add_parser("release", help="score for release: identity, scenarios and frozen units are required")
    release.add_argument("--rubric", type=Path, required=True)
    release.add_argument("--verdicts", type=Path, required=True)
    release.add_argument("--out", type=Path, required=True)
    release.add_argument("--identity", type=Path, required=True)
    release.add_argument("--scenarios", type=Path, required=True)
    release.add_argument("--units", type=Path, required=True)
    release.add_argument("--evidence-root", type=Path, required=True)
    return parser


def main(argv=None):
    args = build_parser().parse_args(argv)
    try:
        return {"rubric": cmd_rubric, "score": cmd_score, "release": cmd_release}[args.command](args)
    except ScoreError as error:
        for problem in error.problems:
            print(f"error: {problem}", file=sys.stderr)
        return 2
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
