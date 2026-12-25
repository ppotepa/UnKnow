#!/usr/bin/env python3
"""Draw turns of a run of scripts/check-talk.py for a person to grade, without the engine's labels (indicator M1).

    python scripts/talk_sample.py RUN --out DIR [--seed 1] [--count 100]

RUN is a run directory of check-talk.py or its turns.tsv. DIR gets sample.tsv (number, the exchanges before,
the line, the reply, and an empty grade: fits, off or formula) and key.tsv (which talk and turn each number is).
The same seed and the same table give the same sample. Nothing is overwritten.
"""

import argparse
import csv
from pathlib import Path
import random
import sys

NEEDED = ("case", "turn", "player", "response", "issue")
# How many exchanges before the drawn one are shown, so that "it" and "that" can be judged.
BEFORE = 3


def load(where):
    path = Path(where)
    if path.is_dir():
        path /= "turns.tsv"
    csv.field_size_limit(1 << 24)
    with path.open(encoding="utf-8-sig", newline="") as table:
        reader = csv.DictReader(table, delimiter="\t")
        missing = [name for name in NEEDED if name not in (reader.fieldnames or ())]
        if missing:
            raise SystemExit(f"{path}: not a turns.tsv of check-talk.py, no column {', '.join(missing)}")
        rows = [r for r in reader if not (r["issue"] or "").startswith("not played")]
    for row in rows:
        row["turn"] = int(row["turn"])
    return sorted(rows, key=lambda r: (r["case"], r["turn"]))


def said(row):
    return f"YOU: {row['player']} THEM: {(row['response'] or '').strip() or '(silence)'}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", help="a run directory of check-talk.py, or its turns.tsv")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--count", type=int, default=100)
    args = parser.parse_args()
    rows = load(args.run)
    if args.count < 1 or not rows:
        parser.error("nothing to draw")
    drawn = random.Random(args.seed).sample(range(len(rows)), min(args.count, len(rows)))
    args.out.mkdir(parents=True, exist_ok=True)
    with (args.out / "sample.tsv").open("x", encoding="utf-8", newline="") as sample, \
         (args.out / "key.tsv").open("x", encoding="utf-8", newline="") as key:
        sheet = csv.writer(sample, delimiter="\t")
        keys = csv.writer(key, delimiter="\t")
        sheet.writerow(("n", "before", "you", "reply", "grade"))
        keys.writerow(("n", "case", "turn", "seed"))
        for n, i in enumerate(drawn, 1):
            row = rows[i]
            before = [said(r) for r in rows[max(0, i - BEFORE):i] if r["case"] == row["case"]]
            sheet.writerow((n, " | ".join(before), row["player"], (row["response"] or "").strip() or "(silence)", ""))
            keys.writerow((n, row["case"], row["turn"], args.seed))
    print(f"{len(drawn)} of {len(rows)} turns, seed {args.seed}: {args.out / 'sample.tsv'}, {args.out / 'key.tsv'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
