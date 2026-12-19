#!/usr/bin/env python3
"""Check the replies in a dialogue file of the lab against the expectations of the owner's suite.

Usage: check-owner.py DIALOGUE EXPECT

DIALOGUE is a *.dialogue.txt of the lab: a header `== name (category) with Full Name (role)` per scenario, a `You:`
line per said line, and the resident's replies after it. Lines before the first `You:` and other people's lines are
not replies; a reply is a line `Short: text` where Short is the first word of the resident's name. `(says nothing)`
is an empty reply.

EXPECT has rows `scenario | turn number | must|not | regex` (the regex is searched in the resident's reply to that
turn, the replies of the turn joined). A row `* | not | regex` (three fields) holds for every scenario and every turn.
`#` starts a comment line.

Prints the failed checks as a table, the total of checks and of failures, and exits 1 when a check fails.
Standard library only.
"""

import re
import sys

HEADER = re.compile(r"^== (\S+) \(.*\) with (.+?) \(([^)]*)\)\s*$")
REPLY = re.compile(r"^([A-Za-z]+): (.*)$")
NOTHING = "(says nothing)"


def read_dialogue(path):
    """Returns {scenario: [reply of turn 1, reply of turn 2, ...]}."""
    scenarios = {}
    name = None
    first = None
    turns = []

    def close():
        if name is not None:
            scenarios[name] = [" ".join(x for x in lines if x != NOTHING) for lines in turns]

    with open(path, encoding="utf-8") as f:
        for raw in f:
            line = raw.rstrip("\n")
            m = HEADER.match(line)
            if m:
                close()
                name = m.group(1)
                first = m.group(2).split()[0]
                turns = []
                continue
            if name is None:
                continue
            if line.startswith("You: "):
                turns.append([])
                continue
            m = REPLY.match(line)
            if m and turns and m.group(1) == first:
                turns[-1].append(m.group(2))
    close()
    return scenarios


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
            if kind not in ("must", "not"):
                sys.exit(f"{path}:{n}: the kind is must or not, not {kind!r}")
            if turn != "*" and not turn.isdigit():
                sys.exit(f"{path}:{n}: the turn is a number or *, not {turn!r}")
            rows.append((n, scen, turn, kind, rx))
    return rows


def check(scenarios, rows):
    """Returns (checks, failures) where a failure is (scenario, turn, kind, regex, reply)."""
    checks = 0
    failures = []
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
    scenarios = read_dialogue(argv[1])
    rows = read_expect(argv[2])
    checks, failures = check(scenarios, rows)
    if failures:
        print_table(failures)
        print()
    print(f"expectations: {len(rows)} rows, checks: {checks}, failed: {len(failures)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
