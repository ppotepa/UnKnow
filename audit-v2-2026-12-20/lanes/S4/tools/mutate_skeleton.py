"""SKELETON, NOT RUN (BUILD OK not given). Phase 2 fills in the marked gaps. Plan for the mutation run (criteria.json "mutations").

Method (as kit/probe8.py:47-59, written independently):
  1. Load the checker under test as a module by path (HEAD scripts/check-talk.py, or tools/check-talk.prefix.py = b27b5ba^).
     Never import it from the repo directory: copy nothing, use importlib.util.spec_from_file_location.
  2. Feed it a FAKE engine: patch subprocess.run with a function returning a CompletedProcess whose stdout is a transcript
     built from recorded real transcripts (Phase 2: from the engine run, after BUILD OK) or from the synthetic transcript
     below for the checker-only checks (MT1-MT14, MX1-MX2), which need no engine.
  3. For every mutation id: apply it to ONE field of ONE turn of the baseline transcript, run the checker, and compare the
     row of that turn with the baseline row of the same turn. DETECTED = the issue text of the row differs from the
     baseline's AND mentions the mutated element (key name, 'wrong <field>', 'Unobserved <key>'). A plain 'silence' does
     not count.
  4. Positive controls (MP1-MP6) must NOT change the row. Report both counts with denominators.
  5. Run the whole table against BOTH checkers (prefix and HEAD); the prefix result is expected to miss the silent-turn and
     repeated-report mutations (MT8, MT9) if the wave-1 repair is real; a miss on HEAD is a finding.
  6. Write logs/mutations-<checker>.json (id, mutated field, baseline issue, mutated issue, detected, reason) and a table.
"""
import json, re, sys
from pathlib import Path

TRACE_KEYS = ["choice_schema", "chosen", "reader", "turn_graph", "deeds", "change", "counterpart", "obligations", "reply"]


def load_checker(path):
    import importlib.util
    spec = importlib.util.spec_from_file_location("check_talk_under_test", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)   # GAP: the module may parse argv on import? checked in Phase 2 before the first call
    return mod


def mutate_key(transcript: str, turn: int, key: str, how: str) -> str:
    """how in {remove, duplicate-same, duplicate-diff, literal-unobserved, empty}. GAP: Phase 2 matches the `/why` line format
    from a recorded transcript (session.rs:961-1005: `  <key>: <value>` lines under the turn)."""
    raise NotImplementedError


def mutate_graph(mcl_text: str, mutation_id: str) -> str:
    """MG1-MG15 on one node of an mcl1 string, via mclread.parse / re-serialise (GAP: a serialiser, ~40 lines, from text.rs:9-27)."""
    raise NotImplementedError


def judged(baseline_issue: str, mutated_issue: str, element: str) -> bool:
    return mutated_issue != baseline_issue and (element.lower() in mutated_issue.lower() or "unobserved" in mutated_issue.lower())


def main():
    print(json.dumps({"status": "skeleton", "mutations": "see manifest/criteria.json"}))


if __name__ == "__main__":
    sys.exit(main())
