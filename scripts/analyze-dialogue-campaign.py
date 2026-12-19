#!/usr/bin/env python3
"""Analyze frozen chat campaign logs offline. Signals guide manual review."""

import argparse
from collections import Counter
import csv
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import re


CHECK_SEED_ONE = re.compile(r"core-([a-z][0-9]{2})-s01")
CLARIFICATION = re.compile(
    r"what do you mean|which word\?|say it another way|which part\?|sorry,.*follow|lost you there",
    re.I,
)
UNKNOWN_ANSWER = re.compile(r"\bI (?:do not|don.t) (?:know|remember)\b", re.I)
REPETITION_PREFIX = re.compile(r"^(?:(?:well|er|as I said|like I said),\s*)+", re.I)


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def read_jsonl(path):
    """Read finished rows, ignoring any unterminated concurrent write."""
    with path.open(encoding="utf-8", newline="") as stream:
        return [json.loads(line) for line in stream if line.endswith("\n")]


def unique(rows, key, label):
    result = {}
    for row in rows:
        identity = key(row)
        if identity in result:
            raise ValueError(f"{label}: duplicate {identity!r}")
        result[identity] = row
    return result


def hash_file(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_run(path, manifest_hash):
    metadata = read_json(path / "run.json")
    if manifest_hash != metadata["manifest_sha256"]:
        raise ValueError(f"{path}: run manifest hash mismatch")
    requested = metadata["requested"]
    if len(set(requested)) != len(requested):
        raise ValueError(f"{path}: repeated request ID")
    journal = path / "results.jsonl"
    results = unique(read_jsonl(journal), lambda r: r["id"], "results") if journal.exists() else {}
    if set(results) - set(requested):
        raise ValueError(f"{path}: unrequested results")
    return metadata, results


def install_reference(root):
    path = root / "scripts/check-talk.py"
    spec = importlib.util.spec_from_file_location("check_talk", path)
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    fixture = checker.cases(checker.FIXTURE.read_text(encoding="utf-8-sig"))
    return checker, fixture


def keyed_values(frame, tag):
    fields = {}
    duplicates = set()
    for row in frame.get("rows", []):
        if len(row) == 3 and row[0] == tag:
            if row[1] in fields:
                duplicates.add(row[1])
            fields[row[1]] = row[2]
    return fields, duplicates


def frame_errors(frame):
    return [row[1] for row in frame.get("rows", []) if len(row) == 2 and row[0] == "err"]


def chart_values(frame):
    report_started = False
    values = {}
    candidates = []
    for row in frame.get("rows", []):
        if len(row) != 2 or row[0] != "info":
            continue
        key, separator, value = row[1].partition(": ")
        if key == "construction" and separator:
            report_started = True
        if key == "turn" and report_started:
            candidates.append(value)
        elif report_started and separator:
            values[key] = value
    return dict(values, candidates=candidates)


def actual_player_turns(case):
    return sum(not isinstance(line, str) or not line.startswith("/wait ") for line in case["lines"])


def verify_setup(frames):
    setup = [frame for frame in frames if frame["kind"] == "setup"]
    if len(setup) != 2 or not all(f["complete"] and not frame_errors(f) for f in setup):
        return False
    return setup[0]["rows"][:1] == [["hello", "1"]] and setup[1]["command"] == "/who"


def index_case(path, case, result, diagnostics, checker, references):
    file = path / case["id"] / "frames.jsonl"
    frames = read_jsonl(file) if file.exists() else []
    by_step = unique((frame for frame in frames if "step" in frame),
                     lambda frame: (frame["step"], frame["kind"]), str(file))
    session_faults = []
    if result["error"]:
        session_faults.append("session_error")
    if not verify_setup(frames):
        session_faults.append("setup_incomplete")
    if len(result["inputs"]) != len(case["lines"]):
        session_faults.append("result_input_count_mismatch")
    if result.get("matches_repeat") is False:
        session_faults.append("repeat_mismatch")
    for step, kind in by_step:
        if not isinstance(step, int) or not 1 <= step <= len(case["lines"]):
            session_faults.append("unexpected_frame_step")
        if kind not in {"player", "wait", "decision", "grammar"}:
            session_faults.append("unexpected_frame_kind")
    output = []
    seen = set()
    checked_distinct = set()
    fixture_id = CHECK_SEED_ONE.fullmatch(case["id"])
    fixture = references.get(fixture_id[1]) if fixture_id and case["group"] == "core" else None
    for step, expected in enumerate(case["lines"], 1):
        wait = isinstance(expected, str) and expected.startswith("/wait ")
        kind = "wait" if wait else "player"
        spoken = by_step.get((step, kind), {})
        faults = []
        signals = []
        failures = []
        actual = spoken.get("input")
        if not spoken.get("complete"):
            faults.append("missing_or_incomplete_frame")
        elif frame_errors(spoken):
            faults.append("command_refused")
        if actual is not None:
            options = {expected["then"], expected["else"]} if isinstance(expected, dict) else {expected}
            if actual not in options:
                faults.append("input_mismatch")
            if step > len(result["inputs"]) or actual != result["inputs"][step - 1]:
                faults.append("result_input_mismatch")
        elif spoken:
            faults.append("missing_input")
        if wait:
            session_faults.extend(f"{step}:{reason}" for reason in faults)
            continue

        rows = spoken.get("rows", [])
        audible = [(row[1], row[2]) for row in rows if len(row) == 3 and row[0] == "say"]
        target_silent = ["info", "no reply"] in rows if spoken.get("complete") and not frame_errors(spoken) else None
        response = " / ".join(text for _, text in audible)
        why = by_step.get((step, "decision"), {})
        grammar = by_step.get((step, "grammar"), {})
        fields, duplicate = keyed_values(why, "why")
        chart = chart_values(grammar)
        if diagnostics and spoken.get("complete") and not frame_errors(spoken):
            if not why.get("complete") or "reply" not in fields or duplicate or frame_errors(why):
                faults.append("decision_trace_incomplete")
            if not grammar.get("complete") or not {"construction", "verdict", "message"} <= chart.keys() or frame_errors(grammar):
                faults.append("grammar_trace_incomplete")

        if target_silent:
            signals.append("target_silence_with_ambient" if audible else "target_silence")
        if fields.get("chosen") == "none":
            signals.append("no_chosen_meaning")
        if fields.get("unknown", "none") != "none":
            signals.append("unknown_lexeme")
        if fields.get("verdict") == "unread" and fields.get("chosen", "none") != "none":
            signals.append("context_free_unread_with_chosen")
        if CLARIFICATION.search(response):
            signals.append("clarification")
        if UNKNOWN_ANSWER.search(response):
            signals.append("unknown_answer")
        if fields.get("deeds", "none") != "none":
            signals.append("deed_evidence")
            chosen = fields.get("chosen", "")
            if re.match(r"^mcl\d+ Ask(?:If|Wh) ", chosen) and " t:past" in chosen and "applied" in fields["deeds"]:
                signals.append("past_question_with_deed")
        normalized = REPETITION_PREFIX.sub("", response).casefold()
        if response and normalized in seen:
            signals.append("repeated_surface")
        if response:
            seen.add(normalized)

        reference_applied = False
        reference_step = step <= len(fixture["commands"]) if fixture else False
        if reference_step and not faults:
            reference_command = fixture["commands"][step - 1]
            if actual and actual.startswith("/to @"):
                command_matches = reference_command == spoken.get("command")
            else:
                command_matches = reference_command == actual
            if command_matches and diagnostics:
                reference_applied = True
                if not response or target_silent:
                    failures.append("silence")
                else:
                    fields["speaker"] = " / ".join(dict.fromkeys(who for who, _ in audible))
                    failures.extend(checker.check_directives(fixture, step, response, fields, duplicate))
                if step in fixture["distinct"]:
                    if normalized in checked_distinct:
                        failures.append("repeated report")
                    checked_distinct.add(normalized)
            elif not command_matches:
                signals.append("reference_input_mismatch")
        output.append(dict(
            case=case["id"], group=case["group"], seed=case["seed"], goal=case["goal"],
            step=step, expected=expected, input=actual, command=spoken.get("command"),
            branch=spoken.get("branch"), audible=audible, target_silent=target_silent,
            status=keyed_values(spoken, "status")[0], decision=fields, grammar=chart,
            faults=faults, signals=signals, reference_applied=reference_applied, reference_step=reference_step,
            reference_failures=list(dict.fromkeys(failures)),
        ))
    return output, session_faults


def analyze(path, cases, manifest_hash, checker, references):
    metadata, results = read_run(path, manifest_hash)
    turns = {}
    sessions = []
    for case in cases:
        key = case["id"]
        result = results.get(key)
        requested = key in metadata["requested"]
        case_turns, faults = index_case(path, case, result, metadata["diagnostics"], checker, references) if result else ([], [])
        turns.update({(t["case"], t["step"]): t for t in case_turns})
        sessions.append(dict(
            case=key, group=case["group"], seed=case["seed"], requested=requested,
            result_present=result is not None, result_error=result["error"] if result else None,
            expected_turns=actual_player_turns(case), recorded_turns=sum(t["input"] is not None for t in case_turns),
            faults=faults, matches_repeat=result.get("matches_repeat") if result else None,
        ))
    return metadata, turns, sessions


def aggregate(rows, sessions):
    def metrics(subset, case_subset):
        signals = Counter(signal for row in subset for signal in row["signals"])
        failures = Counter(reason for row in subset for reason in row["reference_failures"])
        faults = Counter(reason for row in subset for reason in row["faults"])
        return dict(
            manifest_cases=len(case_subset), requested_cases=sum(c["requested"] for c in case_subset),
            results=sum(c["result_present"] for c in case_subset),
            completed_without_execution_fault=sum(
                c["result_present"] and not c["faults"] and c["case"] not in faulted for c in case_subset
            ),
            pending_requested_cases=sum(c["requested"] and not c["result_present"] for c in case_subset),
            expected_requested_turns=sum(c["expected_turns"] for c in case_subset if c["requested"]),
            recorded_turns=sum(c["recorded_turns"] for c in case_subset),
            missing_requested_turns=sum(c["expected_turns"] - c["recorded_turns"] for c in case_subset if c["requested"]),
            reference_checked_turns=sum(r["reference_applied"] for r in subset),
            reference_failed_turns=sum(bool(r["reference_failures"]) for r in subset),
            turn_faults=faults, session_faults=Counter(f for c in case_subset for f in c["faults"]),
            signals=signals, reference_failures=failures,
        )

    faulted = {row["case"] for row in rows if row["faults"]}
    out = {"all": metrics(rows, sessions)}
    for dims in (("group",), ("seed",), ("group", "seed")):
        keys = sorted({tuple(c[field] for field in dims) for c in sessions})
        out["by_" + "_".join(dims)] = {
            "/".join(map(str, key)): metrics(
                [r for r in rows if tuple(r[field] for field in dims) == key],
                [c for c in sessions if tuple(c[field] for field in dims) == key],
            )
            for key in keys
        }
    return out


def compare(left, right):
    counts = Counter()
    results = []
    diverged = set()
    for identity in sorted(left.keys() | right.keys()):
        before, after = left.get(identity), right.get(identity)
        case, step = identity
        details = dict(case=case, step=step)
        if not before or not after or before["faults"] or after["faults"]:
            status = "missing_or_incomplete"
        elif before["input"] != after["input"]:
            status = "adaptive_branch_diverged" if before["group"] == "adaptive" else "unexpected_input_difference"
            diverged.add(case)
        elif case in diverged:
            status = "after_divergence"
        else:
            status = "paired"
            changes = [field for field in ("audible", "target_silent", "status") if before[field] != after[field]]
            missing = []
            fields = [(section, key) for _, section, keys in STAGES if section for key in keys]
            fields.extend(("decision", key) for key in ("choice", "reply", "focus"))
            for section, key in fields:
                old = before[section].get(key, "unobserved")
                new = after[section].get(key, "unobserved")
                field = f"{section}.{key}"
                if "unobserved" in (old, new):
                    missing.append(field)
                elif old != new:
                    changes.append(field)
            details["changes"] = changes
            details["unobserved_fields"] = missing
            details["diagnostics_comparable"] = not missing
            counts["paired_surface_changed"] += bool({"audible", "target_silent"}.intersection(changes))
            counts["paired_deeds_changed"] += "decision.deeds" in changes
            counts["paired_selected_meaning_changed"] += "decision.chosen" in changes
            if before["reference_applied"] and after["reference_applied"]:
                old, new = bool(before["reference_failures"]), bool(after["reference_failures"])
                counts["reference_" + {(True, False): "fixed", (False, True): "regressed",
                                      (False, False): "both_passed", (True, True): "both_failed"}[(old, new)]] += 1
            if changes:
                counts["paired_changed"] += 1
            elif missing:
                counts["paired_no_difference_with_missing_fields"] += 1
            else:
                counts["paired_identical"] += 1
        counts[status] += 1
        results.append(dict(details, status=status, before_input=before["input"] if before else None,
                            after_input=after["input"] if after else None))
    counts["adaptive_cases_diverged"] = len({r["case"] for r in results if r["status"] == "adaptive_branch_diverged"})
    counts["compared_cases"] = len({r["case"] for r in results if r["status"] == "paired"})
    return results, counts


def event_views(path):
    families = {}
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        fields = line.partition("#")[0].split()
        if fields[:1] == ["view"]:
            _, _, _, family, _, event, *_ = fields
            families.setdefault(event, set()).add(family)
    return families


def turn_families(row, views):
    meaning = row["decision"].get("chosen")
    if meaning is None:
        return ("unknown",)
    events = re.findall(r"\| n\d+ Ev (\w+)", meaning)
    return tuple(sorted({family for event in events for family in views.get(event, ())})) or ("none",)


def fallback_counts(rows, views):
    counts = {}
    for row in rows:
        fields = row["decision"]
        for family in turn_families(row, views):
            tally = counts.setdefault(family, {"turns": 0, "reader": Counter(), "answers": Counter(), "gaps": Counter()})
            tally["turns"] += 1
            tally["reader"][fields.get("reader", "unobserved")] += 1
            for outcome in fields.get("families", "unobserved").split(","):
                tally["answers"][outcome] += 1
            observed = fields.get("turns", "none").partition(":")[0]
            tally["gaps"]["unknown" if observed == "none" else observed] += 1
    return counts


STAGES = (
    ("heard", "decision", ("heard_text",)),
    ("read", "grammar", ("verdict", "construction", "message", "candidates")),
    ("bound", "decision", ("chosen", "earlier")),
    ("decided", "decision", ("decision_meaning",)),
    ("worded", "decision", ("worded_text",)),
    ("delivered", "decision", ("delivered_parts",)),
    ("delivered", None, ("audible", "target_silent")),
    ("state", "decision", ("deeds", "change", "counterpart", "obligations")),
)


def earliest_differences(comparison, before, after, views):
    sessions = {}
    counts = Counter()
    for row in comparison:
        case, step = row["case"], row["step"]
        if case in sessions:
            continue
        a, b = before.get((case, step)), after.get((case, step))
        families = sorted(set(turn_families(a, views) if a else ()) | set(turn_families(b, views) if b else ()))
        missing = []
        first = None
        if row["status"] != "paired":
            first = ("unpaired", [row["status"]])
        else:
            for stage, section, keys in STAGES:
                old, new = (a[section], b[section]) if section else (a, b)
                common = [key for key in keys if key in old and key in new
                          and old[key] != "unobserved" and new[key] != "unobserved"]
                if len(common) != len(keys):
                    missing.append(stage)
                changed = [key for key in common if old[key] != new[key]]
                if changed:
                    first = (stage, changed)
                    break
        if first:
            stage, fields = first
            sessions[case] = dict(case=case, step=step, stage=stage, fields=fields, families=families,
                                  earlier_unobserved=missing, input=row["before_input"])
            for family in families:
                counts[(stage, family)] += 1
    for row in comparison:
        case = row["case"]
        if case not in sessions:
            sessions[case] = dict(case=case, stage="no_observed_difference")
    return list(sessions.values()), [dict(stage=s, family=f, sessions=n) for (s, f), n in sorted(counts.items())]


BLIND_RUBRIC = (
    "Are the roles, perspective and time correct?",
    "Are an unknown referent and an indefinite role handled distinctly?",
    "Is a clarification necessary and precise? Does a repair resolve the intended issue?",
    "Does the reply remain relevant after interruption and refer to the correct earlier event?",
    "Does repetition add information? Is silence or refusal warranted?",
    "Which factual claims need evidence? Is any answer or action unsupported by the visible transcript?",
    "What needs a separate trace for evidence, privacy, delivery or execution?",
)


def blind_review(comparison, before, after, views, count, seed):
    rng = random.Random(seed)
    paired = [(row["case"], row["step"]) for row in comparison if row["status"] == "paired"]
    rng.shuffle(paired)
    covered = set()
    sample = []
    for key in paired:
        families = set(turn_families(before[key], views)) | set(turn_families(after[key], views))
        if families - covered:
            sample.append(key)
            covered.update(families)
    if not len(sample) <= count <= len(paired):
        raise ValueError(f"blind sample size must be {len(sample)} to {len(paired)} for this comparison")
    selected = set(sample)
    sample.extend([key for key in paired if key not in selected][:count - len(sample)])
    rng.shuffle(sample)
    sheet, key_rows = [], []
    for number, (case, step) in enumerate(sample, 1):
        labels = ["run", "compare"]
        rng.shuffle(labels)
        transcripts = {
            label: [dict(input=source[(case, i)]["input"], heard=source[(case, i)]["audible"])
                    for i in range(1, step + 1) if (case, i) in source]
            for label, source in (("run", before), ("compare", after))
        }
        sheet.append(dict(review=number, A=transcripts[labels[0]], B=transcripts[labels[1]]))
        key_rows.append(dict(review=number, case=case, step=step, A=labels[0], B=labels[1]))
    return sheet, key_rows


def dump_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def dump_jsonl(path, rows):
    with path.open("w", encoding="utf-8") as file:
        for row in rows:
            file.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")


def dump_tsv(path, rows):
    fields = (
        "case", "step", "group", "seed", "input", "audible", "target_silent", "faults", "reference_failures",
        "signals", "chosen", "reply", "deeds", "focus", "goal",
    )
    with path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=fields, delimiter="\t")
        writer.writeheader()
        for row in rows:
            values = {key: row.get(key) for key in fields}
            values["audible"] = " / ".join(f"{speaker}: {text}" for speaker, text in row["audible"])
            for key in ("faults", "reference_failures", "signals"):
                values[key] = " / ".join(row[key])
            for key in ("chosen", "reply", "deeds", "focus"):
                values[key] = row["decision"].get(key)
            writer.writerow(values)


def review_priority(row):
    signals = row["signals"]
    return (
        not bool(row["faults"]),
        not bool(row["reference_failures"]),
        "past_question_with_deed" not in signals,
        "deed_evidence" not in signals,
        row["target_silent"] is not True,
        not any(s in signals for s in ("no_chosen_meaning", "clarification", "unknown_lexeme")),
        row["case"],
        row["step"],
    )


def dump_clusters(path, review):
    """Keep lexical misses separate from recurring inputs with other symptoms."""
    clusters = {}
    for row in review:
        if row["faults"] or row["input"] is None:
            continue
        topics = {(signal, row["input"].casefold()) for signal in row["signals"] if
                  signal not in {"context_free_unread_with_chosen", "unknown_lexeme"}}
        unknown = row["decision"].get("unknown", "none")
        if unknown != "none":
            topics.update(("unknown_lexeme", word.casefold()) for word in unknown.split(", "))
        for topic in topics:
            entry = clusters.setdefault(topic, dict(turns=0, seeds=set(), cases=set(), example=row))
            entry["turns"] += 1
            entry["seeds"].add(row["seed"])
            entry["cases"].add(row["case"])
            if review_priority(row) < review_priority(entry["example"]):
                entry["example"] = row
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t")
        writer.writerow(["signal", "item", "turns", "seeds", "cases", "sample_case", "sample_step", "sample_input"])
        for (signal, item), entry in sorted(clusters.items(), key=lambda item: (-item[1]["turns"], item[0])):
            sample = entry["example"]
            writer.writerow([signal, item, entry["turns"], len(entry["seeds"]), len(entry["cases"]),
                             sample["case"], sample["step"], sample["input"]])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("manifest", "run", "out"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--compare", type=Path)
    parser.add_argument("--blind-count", type=int, default=0)
    parser.add_argument("--blind-seed", type=int, default=1)
    parser.add_argument("--blind-key", type=Path, help="write the answer key outside --out")
    reference_root = Path(__file__).resolve().parents[1]
    if not (reference_root / "scripts/check-talk.py").is_file():
        reference_root = Path.cwd()
    parser.add_argument("--reference-root", type=Path, default=reference_root)
    args = parser.parse_args()
    if args.blind_count and (not args.compare or not args.blind_key):
        parser.error("--blind-count requires --compare and --blind-key")
    if args.blind_key and (args.blind_key.exists() or args.blind_key.resolve().is_relative_to(args.out.resolve())):
        parser.error("--blind-key must be a new file outside --out")
    if any("holdout" in part.casefold() or "sealed" in part.casefold()
           for path in (args.manifest, args.run, args.compare) if path for part in path.parts):
        parser.error("use the frozen comparison campaign, not sealed or holdout inputs")
    checker, references = install_reference(args.reference_root)
    manifest_hash = hash_file(args.manifest)
    manifest = read_json(args.manifest)
    cases = manifest["cases"]
    if manifest.get("sealed") or any(case.get("sealed") for case in cases):
        parser.error("sealed cases are excluded from campaign review")
    views = event_views(args.reference_root / "languages/en/families.txt")
    identities = unique(cases, lambda c: c["id"], "manifest")
    meta, turns, sessions = analyze(args.run, cases, manifest_hash, checker, references)
    if set(meta["requested"]) - identities.keys():
        raise ValueError("run requested case IDs absent from manifest")
    rows = list(turns.values())
    summary = dict(
        manifest_sha256=manifest_hash, run=meta, coverage=aggregate(rows, sessions),
        reference_fixture_sha256=hash_file(checker.FIXTURE),
        reference_checker_sha256=hash_file(Path(checker.__file__)),
    )
    comparison = None
    fallbacks = {"run": fallback_counts(rows, views)}
    if args.compare:
        other_meta, other, other_sessions = analyze(args.compare, cases, manifest_hash, checker, references)
        if set(other_meta["requested"]) - identities.keys():
            raise ValueError("comparison requested case IDs absent from manifest")
        comparison, counts = compare(turns, other)
        summary.update(compare=other_meta, compare_coverage=aggregate(list(other.values()), other_sessions), pairing=counts)
        fallbacks["compare"] = fallback_counts(other.values(), views)
        earliest, earliest_counts = earliest_differences(comparison, turns, other, views)
        if args.blind_count:
            sheet, key = blind_review(comparison, turns, other, views, args.blind_count, args.blind_seed)
    args.out.mkdir(parents=True)
    dump_jsonl(args.out / "turns.jsonl", rows)
    dump_tsv(args.out / "turns.tsv", rows)
    dump_jsonl(args.out / "sessions.jsonl", sessions)
    review = [r for r in rows if r["faults"] or r["reference_failures"] or
              set(r["signals"]) - {"context_free_unread_with_chosen"}]
    dump_tsv(args.out / "review.tsv", sorted(review, key=review_priority))
    dump_clusters(args.out / "clusters.tsv", review)
    if comparison is not None:
        dump_jsonl(args.out / "compare.jsonl", comparison)
        dump_jsonl(args.out / "earliest-differences.jsonl", earliest)
        dump_json(args.out / "earliest-summary.json", earliest_counts)
        if args.blind_count:
            dump_json(args.out / "blind-review.json", dict(rubric=BLIND_RUBRIC, pairs=sheet))
            dump_json(args.blind_key, dict(seed=args.blind_seed, pairs=key))
    dump_json(args.out / "fallbacks.json", fallbacks)
    dump_json(args.out / "summary.json", summary)
    print(json.dumps(summary["coverage"]["all"], ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
