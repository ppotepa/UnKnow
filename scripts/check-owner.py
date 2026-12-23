#!/usr/bin/env python3
"""Check the replies in a dialogue file of the lab against the expectations of the owner's suite.

Usage: check-owner.py DIALOGUE EXPECT

DIALOGUE is a *.dialogue.txt of the lab: a header `== name (category) with Full Name (role)` per scenario, a `You:`
line per said line, and the resident's replies after it. Lines before the first `You:` and other people's lines are
not replies; a reply is a line `Short: text` where Short is the first word of the resident's name. `(says nothing)`
is an empty reply.

EXPECT has rows `scenario | turn number | must|not | regex` (the regex is searched in the resident's reply to that
turn, the replies of the turn joined), and rows `scenario | turn number | basis | value` (the value is a regex matched in
full against what the reply rests on: formula, self, world, held, mem, canon, told, inferred or lie; the lab writes it
as a line `[basis NAME]` after the reply; a dialogue without these lines skips the row with a warning, as before Z5). A row
`scenario | turn number | kind | value` is matched the same way against the kind of the reply (the line `[kind NAME]`). A row `* | not | regex` (three fields) holds for every scenario and every turn.
`#` starts a comment line.

Prints the failed checks as a table, the total of checks and of failures, and exits 1 when a check fails.
Standard library only.
"""

import re
import sys

HEADER = re.compile(r"^== (\S+) \(.*\) with (.+?) \(([^)]*)\)\s*$")
REPLY = re.compile(r"^([A-Za-z]+): (.*)$")
BASIS = re.compile(r"^\s+\[basis (\w+)\]\s*$")
KIND = re.compile(r"^\s+\[kind ([\w-]+)\]\s*$")
NOTHING = "(says nothing)"


def read_dialogue(path):
    """Returns the replies, the bases and the kinds, each {scenario: [turn 1, turn 2, ...]}."""
    scenarios = {}
    bases = {}
    kinds = {}
    name = None
    first = None
    turns = []
    marks = []
    kmarks = []

    def close():
        if name is not None:
            scenarios[name] = [" ".join(x for x in lines if x != NOTHING) for lines in turns]
            bases[name] = list(marks)
            kinds[name] = list(kmarks)

    with open(path, encoding="utf-8") as f:
        for raw in f:
            line = raw.rstrip("\n")
            m = HEADER.match(line)
            if m:
                close()
                name = m.group(1)
                first = m.group(2).split()[0]
                turns = []
                marks = []
                kmarks = []
                continue
            if name is None:
                continue
            if line.startswith("You: "):
                turns.append([])
                marks.append(None)
                kmarks.append(None)
                continue
            m = BASIS.match(line)
            if m and marks:
                marks[-1] = m.group(1)
                continue
            m = KIND.match(line)
            if m and kmarks:
                kmarks[-1] = m.group(1)
                continue
            m = REPLY.match(line)
            if m and turns and m.group(1) == first:
                turns[-1].append(m.group(2))
    close()
    return scenarios, bases, kinds


def read_expect(path):
    """Returns [(line number, scenario, turn, must|not, regex)]."""
    rows = []
    with open(path, encoding="utf-8") as f:
        for n, raw in enumerate(f, 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split(" | ", 3)
            if len(parts) == 4:
                scen, turn, kind, rx = parts
            elif len(parts) == 3:
                scen, kind, rx = parts
                turn = "*"
            else:
                sys.exit(f"{path}:{n}: not a row: {line}")
            if kind not in ("must", "not", "basis", "kind"):
                sys.exit(f"{path}:{n}: the kind is must, not, basis or kind, not {kind!r}")
            if turn != "*" and not turn.isdigit():
                sys.exit(f"{path}:{n}: the turn is a number or *, not {turn!r}")
            rows.append((n, scen, turn, kind, rx))
    return rows


def check(scenarios, rows, bases=None, skipped=None, kinds=None):
    """Returns (checks, failures) where a failure is (scenario, turn, kind, regex, reply). A `basis` or `kind` row is
    skipped (and counted in `skipped`) where the dialogue names none for that turn."""
    checks = 0
    failures = []
    bases = bases or {}
    for _, scen, turn, kind, rx in rows:
        names = sorted(scenarios) if scen == "*" else [scen]
        for name in names:
            if name not in scenarios:
                checks += 1
                failures.append((name, turn, kind, rx, "(no such scenario in the dialogue)"))
                continue
            replies = scenarios[name]
            if turn == "*":
                numbers = list(range(1, len(replies) + 1)) or [1]
            else:
                numbers = [int(turn)]
            for t in numbers:
                reply = replies[t - 1] if 1 <= t <= len(replies) else ""
                if kind in ("basis", "kind"):
                    marks = (bases if kind == "basis" else (kinds or {})).get(name, [])
                    mark = marks[t - 1] if 1 <= t <= len(marks) else None
                    if mark is None:
                        if skipped is not None:
                            skipped.append((name, t))
                        continue
                    checks += 1
                    if re.fullmatch(rx, mark) is None:
                        failures.append((name, str(t), kind, rx, f"[{kind} {mark}] {reply}"))
                    continue
                found = re.search(rx, reply) is not None
                ok = found if kind == "must" else not found
                checks += 1
                if not ok:
                    failures.append((name, str(t), kind, rx, reply))
    return checks, failures


def print_table(failures):
    head = ("scenario", "turn", "must/not", "regex", "reply")
    body = [tuple(str(x) for x in f) for f in failures]
    widths = [max(len(r[i]) for r in [head] + body) for i in range(len(head))]
    for row in [head] + body:
        print("  ".join(cell.ljust(widths[i]) for i, cell in enumerate(row)).rstrip())


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    scenarios, bases, kinds = read_dialogue(argv[1])
    rows = read_expect(argv[2])
    skipped = []
    checks, failures = check(scenarios, rows, bases, skipped, kinds)
    if failures:
        print_table(failures)
        print()
    if skipped:
        print(f"warning: {len(skipped)} basis or kind checks skipped: the dialogue names none for them")
    print(f"expectations: {len(rows)} rows, checks: {checks}, failed: {len(failures)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
