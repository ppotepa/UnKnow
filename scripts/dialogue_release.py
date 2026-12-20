"""Release-level checks for the EN-R5 scorer (decision D-R51-2). Loaded by `dialogue_score.py release`.

Exploratory scoring (`score`) stays as it is. A release claim also needs a run identity, the scenarios, the frozen
unit lists and an evidence root, and every one of them must be complete. This module only adds problems; it never
changes a verdict. Rubric acceptance (the summary) is kept apart from evidence completeness (release.json), and
neither says anything about a study or performance verdict.
"""

import json
import sys
from collections import defaultdict
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import dialogue_score as ds  # noqa: E402

EXIT_NOT_RELEASABLE = 3
NO_TWIN = "-"


def metadata_problems(identity, scenarios, frozen, controls):
    """Identity, scenarios and frozen units must be present and non-empty, not merely loadable."""
    problems = []
    if not identity:
        problems.append("identity is empty: a release needs the run identity")
    else:
        for field in ds.IDENTITY_FIELDS:
            value = identity.get(field)
            if not isinstance(value, str) or not value.strip():
                problems.append(f"identity has no {field}")
        if not identity.get("seeds"):
            problems.append("identity lists no seeds")
    if not scenarios:
        problems.append("no scenarios: a release needs the scenario list")
    if not frozen:
        problems.append("no frozen units: a release needs the unit list of every control")
    else:
        problems += [f"control {control} has no frozen units" for control in sorted(controls) if not frozen.get(control)]
    return problems


def scenario_problems(rows, scenarios, controls):
    """Each verdict row must agree with its scenario; a pair control's scenarios must be twins of each other."""
    problems = []
    for row in rows:
        item = scenarios.get(row["scenario_id"])
        if item is None:
            continue  # unknown scenario: already refused by check_rows
        where = f"line {row['line']}"
        if row["control_id"] not in item["control_ids"]:
            problems.append(f"{where}: scenario {row['scenario_id']!r} does not list control {row['control_id']}")
        if item["independent_unit"] != row["independent_unit"]:
            problems.append(f"{where}: scenario {row['scenario_id']!r} is unit {item['independent_unit']!r}, "
                            f"the row says {row['independent_unit']!r}")
        if item["arm"] != row["arm"]:
            problems.append(f"{where}: scenario {row['scenario_id']!r} is arm {item['arm']!r}, the row says {row['arm']!r}")
        if controls[row["control_id"]]["kind"] == "P":
            twin = scenarios.get(item["twin_id"])
            if item["twin_id"] == NO_TWIN or twin is None:
                problems.append(f"{where}: pair scenario {row['scenario_id']!r} has no twin {item['twin_id']!r}")
            elif twin["twin_id"] != item["scenario_id"] or twin["arm"] == item["arm"]:
                problems.append(f"{where}: scenario {row['scenario_id']!r} and {item['twin_id']!r} are not twins "
                                f"with different arms")
    arms = defaultdict(set)
    for row in rows:
        if controls[row["control_id"]]["kind"] == "P":
            arms[(row["control_id"], row["independent_unit"])].add(row["arm"])
    problems += [f"pair {control} unit {unit!r} has {len(found)} arm(s), a pair needs two"
                 for (control, unit), found in sorted(arms.items()) if len(found) != 2]
    return problems


def evidence_problems(rows, root):
    """A verdict is only as good as the file behind it: present, inside the root, not empty, and a reason for a FAIL."""
    problems = []
    base = root.resolve()
    for row in rows:
        where = f"line {row['line']}"
        target = (base / row["evidence_path"]).resolve()
        if not target.is_relative_to(base):
            problems.append(f"{where}: evidence {row['evidence_path']!r} is outside the evidence root")
        elif not target.is_file() or target.stat().st_size == 0:
            problems.append(f"{where}: evidence {row['evidence_path']!r} is absent or empty")
        if row["status"] in ("FAIL", "BLOCKED") and not row["first_failure"].strip():
            problems.append(f"{where}: {row['status']} row gives no first_failure")
    return problems


def retry_problems(rows):
    """A retry exists to explain a failed first attempt; a retry after a pass would hide a later failure."""
    by_unit = defaultdict(dict)
    for row in rows:
        by_unit[(row["control_id"], row["independent_unit"], row["arm"])][int(row["attempt"])] = row["status"]
    return [f"control {control}, unit {unit!r}, arm {arm!r}: attempt {max(found)} retries a first attempt that passed"
            for (control, unit, arm), found in sorted(by_unit.items()) if len(found) > 1 and found.get(1) == "PASS"]


def critical_problems(results):
    """Mandatory controls are the critical constraints: each must pass."""
    return [f"critical control {row['control_id']} is {row['status']}" for row in results
            if row["mandatory"] == "YES" and row["status"] != "PASS"]


def summary_problems(summary):
    """The summary of a release must be accepted and say that every release input was checked."""
    problems = []
    for flag in ("identity_checked", "scenarios_checked", "units_frozen"):
        if summary.get(flag) is not True:
            problems.append(f"summary says {flag} is false")
    for field in ds.IDENTITY_FIELDS:
        if not summary.get(field):
            problems.append(f"summary has no single {field}")
    if not summary.get("units_scored"):
        problems.append("summary scored no units")
    if summary.get("accepted") is not True:
        problems.append("summary is not accepted: "
                        f"{summary.get('axes_accepted')} of {summary.get('axes_total')} axes accepted")
    return problems


def release_problems(run):
    """Every reason the scored run is not a release; empty when it is one."""
    rows, controls = run["rows"], run["controls"]
    problems = metadata_problems(run["identity"], run["scenarios"], run["frozen"], controls)
    if run["scenarios"]:
        problems += scenario_problems(rows, run["scenarios"], controls)
    problems += evidence_problems(rows, run["evidence_root"])
    problems += retry_problems(rows)
    problems += critical_problems(run["results"])
    return problems + summary_problems(run["summary"])


def cmd_release(args):
    run = ds.score_run(args)
    problems = release_problems(run)
    ds.write_outputs(args.out, run)
    report = dict(release=not problems, rubric_accepted=run["summary"]["accepted"], problems=problems)
    (args.out / "release.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    return EXIT_NOT_RELEASABLE if problems else 0
