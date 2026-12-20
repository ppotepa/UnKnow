#!/usr/bin/env python3
"""Check the external evidence folder of one EN-R5 run (B08A, evidence part).

dialogue_evidence.py --run DIR [--previous-manifest PATH] [--write-manifest PATH]
    DIR is <evidence root>/<revision>/<run-id>. Checks that the run holds
    identity.json, scenarios.jsonl, events.jsonl, verdicts.tsv and review.md, and
    the directories raw/, failures/ and human/. identity.json, scenarios.jsonl and
    verdicts.tsv are checked by dialogue_score.py; every event row must carry the
    join key and the event fields, once per key. Raw attempts are append-only: each
    file named in --previous-manifest must still exist with the same SHA-256.
    --write-manifest records the SHA-256 of every raw attempt, and only when clean.

Exit codes: 0 when clean (one JSON line on stdout); 2 with the problems on stderr.
Standard library only.
"""

import argparse
import hashlib
import json
import sys
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import dialogue_score as ds  # noqa: E402

RUN_FILES = ("identity.json", "scenarios.jsonl", "events.jsonl", "verdicts.tsv", "review.md")
RUN_DIRECTORIES = ("raw", "failures", "human")
EVENT_KEY = ("run", "scenario", "tick", "utterance_ordinal", "speaker", "listener", "move", "attempt")
EVENT_FIELDS = EVENT_KEY + (
    "delivered_text", "missing_reason", "recognized_span", "ambiguity", "graph", "basis", "memory_delta",
    "selected_rule", "rejected_reasons", "plan", "wording", "receipt", "effect_id", "delta", "digest",
)
# null is a real value for these: nothing was delivered, no receipt was issued, no effect was made
EVENT_NULLABLE = ("delivered_text", "missing_reason", "receipt", "effect_id")


def layout_problems(run):
    problems = [f"missing file {name}" for name in RUN_FILES if not (run / name).is_file()]
    problems += [f"missing directory {name}/" for name in RUN_DIRECTORIES if not (run / name).is_dir()]
    return problems


def check_identity(run):
    identity = ds.load_identity(run / "identity.json")
    revision = identity.get("revision")
    if revision is not None and revision != run.parent.name:
        raise ds.ScoreError([f"identity revision {revision!r} is not the folder {run.parent.name!r}"])


def check_events(path):
    """Every event row has the join key and the event fields; a row says what was delivered or why not."""
    problems, seen = [], set()
    with path.open(encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            if not line.strip():
                continue
            try:
                event = json.loads(line)
            except json.JSONDecodeError as error:
                problems.append(f"line {number}: not JSON ({error.msg})")
                continue
            if not isinstance(event, dict):
                problems.append(f"line {number}: event is not a JSON object")
                continue
            absent = [field for field in EVENT_FIELDS if field not in event]
            nulls = [field for field in EVENT_FIELDS
                     if field not in absent and event[field] is None and field not in EVENT_NULLABLE]
            if absent or nulls:
                problems.append(f"line {number}: event has no value for {', '.join(absent + nulls)}")
                continue
            if event["delivered_text"] is None and not event["missing_reason"]:
                problems.append(f"line {number}: neither delivered_text nor missing_reason is given")
            key = json.dumps([event[field] for field in EVENT_KEY], sort_keys=True)  # key fields are never null
            if key in seen:
                problems.append(f"line {number}: duplicate event key {key}")
            seen.add(key)
    if problems:
        raise ds.ScoreError(problems)


def check_verdicts(path):
    _, problems = ds.read_verdicts(path)
    if problems:
        raise ds.ScoreError(problems)


def raw_manifest(run):
    """SHA-256 of every raw attempt, keyed by its path relative to the run folder."""
    return {path.relative_to(run).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted((run / "raw").rglob("*")) if path.is_file()}


def append_only_problems(previous, current):
    problems = []
    for name, digest in sorted(previous.items()):
        if name not in current:
            problems.append(f"raw attempt {name} was removed")
        elif current[name] != digest:
            problems.append(f"raw attempt {name} was changed")
    return problems


def collect(check, label):
    try:
        check()
    except ds.ScoreError as error:
        return [f"{label}: {problem}" for problem in error.problems]
    except (OSError, ValueError) as error:
        return [f"{label}: {error}"]
    return []


def check_run(run, previous=None):
    """Return (problems, manifest of the raw attempts). Every part is checked, even after a failure."""
    problems = layout_problems(run)
    checks = (
        ("identity.json", lambda: check_identity(run)),
        ("scenarios.jsonl", lambda: ds.load_scenarios(run / "scenarios.jsonl")),
        ("events.jsonl", lambda: check_events(run / "events.jsonl")),
        ("verdicts.tsv", lambda: check_verdicts(run / "verdicts.tsv")),
    )
    for label, check in checks:
        if (run / label).is_file():
            problems += collect(check, label)
    manifest = raw_manifest(run) if (run / "raw").is_dir() else {}
    if previous is not None:
        problems += append_only_problems(previous, manifest)
    return problems, manifest


def build_parser():
    parser = argparse.ArgumentParser(description="Check the evidence folder of one EN-R5 run.")
    parser.add_argument("--run", type=Path, required=True)
    parser.add_argument("--previous-manifest", type=Path, help="raw-attempt manifest of an earlier check")
    parser.add_argument("--write-manifest", type=Path, help="write the raw-attempt manifest when the run is clean")
    return parser


def main(argv=None):
    args = build_parser().parse_args(argv)
    try:
        previous = None
        if args.previous_manifest:
            previous = json.loads(args.previous_manifest.read_text(encoding="utf-8"))
            if not isinstance(previous, dict):
                raise ValueError(f"{args.previous_manifest}: manifest is not a JSON object")
        problems, manifest = check_run(args.run, previous)
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    if problems:
        for problem in problems:
            print(f"error: {problem}", file=sys.stderr)
        return 2
    if args.write_manifest:
        args.write_manifest.parent.mkdir(parents=True, exist_ok=True)
        args.write_manifest.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps({"ok": True, "raw_attempts": len(manifest)}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
