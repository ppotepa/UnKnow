#!/usr/bin/env python3
"""Count the readers of the player's turns in one check-talk exchange run (S2, A2 "Legacy share, recomputed").

Input: a check-talk output directory written by `scripts/check-talk.py --suite exchange --engine EXE --out DIR`.
  - DIR/turns.tsv: one row per player turn (columns case, turn, ...), written by check-talk's run().
  - DIR/<case>.txt: the chat transcript of each scenario. Every player turn is followed by a `/why` command, and
    its output holds the line `  reader: <name>` (chatlab show(): Event::Why prints "  key: value").
  The reader of a turn is therefore read from the transcript. turns.tsv has no reader column: its `reading`
  column is the `read` field (act and confidence), not the reader.
Fixture: docs/dialogs/exchange-controls.txt, the scenario and turn-line grammar of check-talk.py cases(): a
  scenario line `scenario <id>`, turn lines `say TEXT`, `whisper TEXT`, `say-to NAME TEXT`. State lines, `silence`
  and `#` comments are not turns.

Reader names counted (the value after `  reader: ` in /why, interpret.rs:1376 and speech.rs:1799):
  turn, composition, family, legacy, unobserved. Any other value is counted as UNRECOGNISED.
  `legacy` is the exact string counted as the legacy route. It also covers a turn where no reader stage ran
  (speech.rs:1799 unwrap_or("legacy")). `unobserved` = no trace for that listener (session.rs:964).
  The /row column `reader` (read.rs:467, reader_of) is a different label set and is not read here.

Denominator: the number of turn rows in turns.tsv. Stdlib only. Run with `python -I`.
Exit status: 0 counted; 2 on a missing file or a transcript that does not match its rows.
This script was written by S2 and has NOT been run (no run is allowed before the lead's BUILD OK).
"""
import argparse
import csv
import re
import sys
from collections import Counter
from pathlib import Path

DEFAULT_FIXTURE = Path("E:/Git/uknown-lingua/docs/dialogs/exchange-controls.txt")
SCENARIO = re.compile(r"^scenario ([a-z]\d\d[a-z]?)$")
TURN = re.compile(r"^(say|whisper|say-to) ")
READER = re.compile(r"^  reader: (.*)$", re.M)
KNOWN = ("turn", "composition", "family", "legacy", "unobserved")
LEGACY = "legacy"


def fixture_counts(path):
    """Scenario count, turn-line count and turn lines per scenario, as check-talk's cases() reads them."""
    scenarios = 0
    turn_lines = 0
    per_case = {}
    current = None
    for raw in path.read_text(encoding="utf-8-sig").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        found = SCENARIO.match(line)
        if found:
            current = found.group(1)
            scenarios += 1
            per_case[current] = 0
            continue
        if current is not None and TURN.match(line):
            turn_lines += 1
            per_case[current] += 1
    return scenarios, turn_lines, per_case


def turn_rows(out):
    with (out / "turns.tsv").open(encoding="utf-8", newline="") as table:
        return list(csv.DictReader(table, delimiter="\t"))


def readers_of_case(path):
    """The reader of each `/why` in one transcript, in order. One /why follows each player turn."""
    text = path.read_text(encoding="utf-8").replace("\r\n", "\n")
    values = []
    for chunk in re.split(r"^> ", text, flags=re.M)[1:]:
        if chunk.partition("\n")[0] != "/why":
            continue
        found = READER.findall(chunk)
        values.append(found[0].strip() if len(found) == 1 else "UNPARSED")
    return values


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Count the readers of the player's turns in one check-talk exchange run (turns.tsv and the "
                    "/why reader lines of each transcript), and compare with the exchange fixture.",
        epilog="Example (not run by S2): python -I count_legacy.py --out F:/Build/uknown-lingua/audit-v2/S2/exchange-ref")
    parser.add_argument("--out", type=Path, required=True,
                        help="check-talk output directory holding turns.tsv and one <case>.txt transcript per scenario")
    parser.add_argument("--fixture", type=Path, default=DEFAULT_FIXTURE,
                        help="exchange fixture to compare with (default: %(default)s)")
    args = parser.parse_args(argv)

    try:
        rows = turn_rows(args.out)
        scenarios, turn_lines, per_case = fixture_counts(args.fixture)
    except OSError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    if not rows:
        print("error: turns.tsv has no turn rows", file=sys.stderr)
        return 2

    by_case = {}
    for row in rows:
        by_case.setdefault(row["case"], []).append(row)

    tally = Counter()
    for case_id, case_rows in by_case.items():
        transcript = args.out / f"{case_id}.txt"
        try:
            values = readers_of_case(transcript)
        except OSError as error:
            print(f"error: {error}", file=sys.stderr)
            return 2
        case_rows.sort(key=lambda r: int(r["turn"]))
        if len(values) != len(case_rows):
            print(f"error: {transcript.name}: {len(values)} /why blocks for {len(case_rows)} turn rows", file=sys.stderr)
            return 2
        for value in values:
            tally[value if value in KNOWN or value == "UNPARSED" else "UNRECOGNISED:" + value] += 1

    total = len(rows)
    print(f"turns.tsv rows (denominator): {total} in {len(by_case)} scenarios")
    print(f"fixture {args.fixture}: {scenarios} scenarios, {turn_lines} turn lines")
    if scenarios != len(by_case) or turn_lines != total:
        print(f"note: fixture and run differ (scenarios {scenarios} vs {len(by_case)}, turn lines {turn_lines} vs {total}); "
              "a run may stop a scenario or the fixture may have changed since the baseline")
    print("reader\tcount\tshare_of_turns")
    for name in list(KNOWN) + ["UNPARSED"] + sorted(k for k in tally if k.startswith("UNRECOGNISED")):
        print(f"{name}\t{tally.get(name, 0)}\t{tally.get(name, 0) / total:.4f}")
    legacy = tally.get(LEGACY, 0)
    print(f"legacy share: {legacy}/{total} = {legacy / total:.4f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
