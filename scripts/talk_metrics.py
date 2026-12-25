#!/usr/bin/env python3
"""Count what a run of scripts/check-talk.py says about the talk itself: indicators M2 to M9.

    python scripts/talk_metrics.py RUN [--compare OTHER]

RUN and OTHER are a run directory of check-talk.py or its turns.tsv; the case logs (CASE.txt) are read from
beside the table. A talk is the rows of one `case`, in the order of `turn`. `reply` is the column `response`,
`meaning_read` the column `chosen`, `meaning_said` the column `decision`.

An indicator that needs something check-talk.py does not write is printed as "not measured", never as 0.
The exit code is 1 when M5 of RUN is above 0, else 0. M1 (does the reply fit) is graded by a person: see
scripts/talk_sample.py.
"""

import argparse
import csv
import itertools
from pathlib import Path
import re
import sys

NOT_MEASURED = "not measured"
NEEDED = ("case", "turn", "player", "response", "issue", "chosen", "decision")

# Stock lines with no content (M2), compared without regard to case.
STOCK = {s.casefold() for s in (
    "What do you mean?", "I do not know.", "I don't know.", "I see.", "Oh, i see.", "Which word?", "Which part?",
    "Which one?", "I lost you there.", "What do you mean by that?", "Say it another way?", "Sorry, what do you mean?",
    "Another time, perhaps.", "Pardon?", "A what?", "Who?", "Sorry?", "How do you mean?", "I don't follow.", "")}
STOCK_PATTERNS = (re.compile(r"^What do you mean, [^?]+\?$", re.I), re.compile(r"^What is an? [^?]+\?$", re.I))
LOST = {s.casefold() for s in ("Another time, perhaps.", "Go away, I'm sleeping.", "")}
ASKED_WORD = re.compile(r"^What do you mean, ([^?]+)\?$", re.I)
OWN_WHICH = re.compile(r"^(?:Anyway, )?(?:Which|What) .*\bmean\??$", re.I)
EVENT = re.compile(r"\bEv (\S+)")


def stock(reply):
    return reply.casefold() in STOCK or any(p.match(reply) for p in STOCK_PATTERNS)


def load(where):
    """The rows of a run, without the talks that could not be played, and the folder of its logs."""
    path = Path(where)
    if path.is_dir():
        path /= "turns.tsv"
    csv.field_size_limit(1 << 24)
    with path.open(encoding="utf-8-sig", newline="") as table:
        reader = csv.DictReader(table, delimiter="\t")
        missing = [name for name in NEEDED if name not in (reader.fieldnames or ())]
        if missing:
            raise SystemExit(f"{path}: not a turns.tsv of check-talk.py, no column {', '.join(missing)}")
        rows = list(reader)
    played = [r for r in rows if not (r["issue"] or "").startswith("not played")]
    for row in played:
        row["turn"] = int(row["turn"])
        row["response"] = (row["response"] or "").strip()
    return played, len(rows) - len(played), path.parent


def talks(rows):
    ordered = sorted(rows, key=lambda r: (r["case"], r["turn"]))
    return [list(group) for _, group in itertools.groupby(ordered, key=lambda r: r["case"])]


def word_classes(log):
    """Per turn of a case log, the words the parser gave a class: the nth /parse block is turn n."""
    turns = []
    for chunk in re.split(r"^> ", log.replace("\r\n", "\n"), flags=re.M):
        if not chunk.startswith("/parse "):
            continue
        classed = set()
        for word, classes in re.findall(r"^  \(info\) ([^\s:]+):[ \t]*(.*)$", chunk, flags=re.M):
            # the report's own lines ("construction:", "verdict:") are no words of the line
            if classes and word not in ("construction", "verdict", "message", "turn", "open"):
                classed.add(word.casefold())
        turns.append(classed)
    return turns


def asked_about_classed(rows, folder):
    """M5: the count, or None when a log that is needed is not there."""
    count, logs = 0, {}
    for row in rows:
        found = ASKED_WORD.match(row["response"])
        if not found:
            continue
        case = row["case"]
        if case not in logs:
            path = folder / f"{case}.txt"
            if not path.is_file():
                return None
            logs[case] = word_classes(path.read_text(encoding="utf-8", errors="replace"))
        if row["turn"] > len(logs[case]):
            return None
        count += found[1].casefold() in logs[case][row["turn"] - 1]
    return count


def share(part, whole):
    return f"{part} of {whole} ({100 * part / whole:.0f}%)" if whole else f"{part} of 0"


def measure(where):
    rows, unplayed, folder = load(where)
    grouped = talks(rows)
    pairs = [(a["response"], b["response"]) for talk in grouped for a, b in zip(talk, talk[1:])]
    asked = [r for r in rows if (r["chosen"] or "").startswith("mcl1 Ask")]
    stated = [r for r in asked
              if (r["decision"] or "").startswith("mcl1 Assert") and "c:DontKnow" not in r["decision"]]
    off = sum(not set(EVENT.findall(r["chosen"])) & set(EVENT.findall(r["decision"])) for r in stated)
    own = 0
    for row in rows:
        sentences = [s for s in re.split(r"(?<=[.!?])\s+| / ", row["response"]) if s]
        last = sentences[-1] if sentences else ""
        own += last.endswith("?") and not stock(last) and not OWN_WHICH.match(last)
    m5 = asked_about_classed(rows, folder)
    table = {
        "talks": str(len(grouped)),
        "turns": str(len(rows)) + (f" (+{unplayed} not played)" if unplayed else ""),
        "M2 stock lines": share(sum(stock(r["response"]) for r in rows), len(rows)),
        "M3 lost lines": share(sum(r["response"].casefold() in LOST for r in rows), len(rows)),
        "M4 identical in a row": share(sum(bool(a) and a == b for a, b in pairs), len(pairs)),
        "M5 asked about a classed word": NOT_MEASURED if m5 is None else str(m5),
        "M6 off event": share(off, len(stated)),
        # the definition leaves out two reply kinds, and turns.tsv has no column of kinds
        "M7 own questions per talk": f"{NOT_MEASURED} (no reply kind; {own} in {len(grouped)} talks by the text alone)",
        # liking before and after a talk is in no log of check-talk.py
        "M8 liking fell": NOT_MEASURED,
        "M9 don't know to a question": share(sum("c:DontKnow" in (r["decision"] or "") for r in asked), len(asked)),
    }
    return table, m5


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", help="a run directory of check-talk.py, or its turns.tsv")
    parser.add_argument("--compare", metavar="OTHER", help="a second run, printed beside the first")
    args = parser.parse_args()
    table, m5 = measure(args.run)
    columns = [("indicator", list(table)), ("run", list(table.values()))]
    if args.compare:
        other, _ = measure(args.compare)
        columns.append(("other", [other[name] for name in table]))
        print(f"run:   {args.run}\nother: {args.compare}")
    widths = [max(len(head), *(len(v) for v in values)) for head, values in columns]
    for line in [[head for head, _ in columns], *zip(*(values for _, values in columns))]:
        print("  ".join(cell.ljust(width) for cell, width in zip(line, widths)).rstrip())
    return int(bool(m5))


if __name__ == "__main__":
    sys.exit(main())
