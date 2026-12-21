#!/usr/bin/env python3
"""Analyze frozen chat campaign logs offline. Signals guide manual review."""

import argparse
from collections import Counter
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import sys


def _sibling(name):
    """Loads a helper module that sits beside this script (`python -I` puts no script folder on the path)."""
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().with_name(name + ".py"))
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
    return sys.modules[name]


_sibling("analyze_dialogue_campaign_review")
from analyze_dialogue_campaign_review import (  # noqa: E402
    BLIND_RUBRIC, STAGES, blind_review, dump_clusters, dump_json, dump_jsonl, dump_tsv, earliest_differences,
    event_views, fallback_counts, review_priority, sealed_case_ids, turn_families,
)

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


VIEW_RECORD = re.compile(r'View\(\s*name:\s*"[^"]*",\s*family:\s*"([^"]*)",\s*event:\s*"([^"]*)"')


def event_views_of(reference_root):
    """The event views of the English package, as `event_views` gives them: event -> set of families.

    Read from the families text when that file exists; otherwise from the `View` records of
    `semantics/families.ron`, whose `//` comments are dropped first.
    """
    text_file = reference_root / "languages/en/families.txt"
    if text_file.is_file():
        return event_views(text_file)
    ron = reference_root / "languages/en/semantics/families.ron"
    body = "\n".join(line.partition("//")[0] for line in ron.read_text(encoding="utf-8-sig").splitlines())
    families = {}
    for family, event in VIEW_RECORD.findall(body):
        families.setdefault(event, set()).add(family)
    if not families:
        raise ValueError(f"no view records in {ron}")
    return families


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
    if manifest.get("sealed") or sealed_case_ids(cases):
        parser.error("sealed cases are excluded from campaign review")
    views = event_views_of(args.reference_root)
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
