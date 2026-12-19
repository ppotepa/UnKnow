#!/usr/bin/env python3
"""The matrix of lines: act x event family x tense x person, one line per cell, and its score.

    gen-matrix.py --out FILE                       write the scenario file (the format of docs/dialogs/gaps.txt)
    gen-matrix.py --score TRANSCRIPT [--exe EXE]   score the transcript `uknown-headless dialogs` wrote for it

Cells: 2 acts (tell, ask) x 12 families (the eight of languages/en/families.txt: exchange, transfer, conflict,
movement, perception, handling, production, care; and identity, state, time, request) x 4 tenses (past, now,
future, habit) x 4 persons (me, you, a named third, someone) = 384 cells. One scenario for each family and act
(16 lines), a 16 minute wait between the lines so that each is read alone.

A cell passes when the reply is not empty, is no "What?" or "Sorry, what do you mean?", and, with --exe (the
headless executable, used as `chat --serve` for `/parse`), reads back: `/parse` of the reply gives the verdict "correct"
(an acknowledgement such as "I see." has no message and still reads back). Without --exe the read-back is not checked and the table says so. Standard library only.
"""

import argparse
import collections
import json
import re
import subprocess
import sys

PERSONS = ["me", "you", "third", "someone"]
TENSES = ["past", "now", "future", "habit"]
ACTS = ["tell", "ask"]
THIRD = "Kana"

# A verb of the do-kind: base, third person singular, past, -ing, object (with its preposition), stative
# (a stative verb has no progressive: "now" is the simple present).
DO = {
    "exchange": ("buy", "buys", "bought", "buying", "bread", False),
    "transfer": ("give", "gives", "gave", "giving", "a loaf", False),
    "conflict": ("fight", "fights", "fought", "fighting", "the boar", False),
    "movement": ("go", "goes", "went", "going", "to the mill", False),
    "perception": ("see", "sees", "saw", "seeing", "the river", True),
    "handling": ("carry", "carries", "carried", "carrying", "the wood", False),
    "production": ("make", "makes", "made", "making", "a bowl", False),
    "care": ("feed", "feeds", "fed", "feeding", "the hens", False),
    "time": ("arrive", "arrives", "arrived", "arriving", "at noon", False),
    "request": ("need", "needs", "needed", "needing", "help", True),
}
# A verb of the be-kind: the complement.
BE = {"identity": "a baker", "state": "tired"}
FAMILIES = list(DO) + list(BE)

SUBJECT = {"me": "I", "you": "you", "third": THIRD, "someone": "somebody"}
AM = {"me": "am", "you": "are", "third": "is", "someone": "is"}
WAS = {"me": "was", "you": "were", "third": "was", "someone": "was"}
HABIT = {"past": "", "now": "", "future": "", "habit": " every day"}
BAD_REPLIES = {"What?", "Sorry, what do you mean?"}


def cap(t):
    return t[0].upper() + t[1:]


def line(family, act, tense, person):
    s = SUBJECT[person]
    third = person in ("third", "someone")
    if family in BE:
        comp = BE[family]
        if tense == "past":
            aux, rest = WAS[person], comp
        elif tense == "future":
            aux, rest = "will", "be " + comp
        else:
            aux, rest = AM[person], comp + HABIT[tense]
        if act == "tell":
            return cap(f"{s} {aux} {rest}.")
        return f"{aux.capitalize()} {s if s != 'I' else 'I'} {rest}?"
    base, s3, past, ing, obj, stative = DO[family]
    if tense == "past":
        aux, verb = "did", past
    elif tense == "future":
        aux, verb = "will", base
    elif tense == "now" and not stative:
        aux, verb = AM[person], ing
    else:  # habit, or the simple present of a stative verb
        aux, verb = "does" if third else "do", base
    tail = (" " + obj if obj else "") + HABIT[tense]
    if act == "ask":
        return f"{aux.capitalize()} {s} {base if tense == 'past' else verb}{tail}?"
    if tense == "past":
        return cap(f"{s} {past}{tail}.")
    if aux in ("do", "does"):
        return cap(f"{s} {s3 if third else base}{tail}.")
    return cap(f"{s} {aux} {verb}{tail}.")


def cells():
    out = []
    for family in FAMILIES:
        for act in ACTS:
            for tense in TENSES:
                for person in PERSONS:
                    out.append((f"mx-{family}-{act}", family, act, tense, person, line(family, act, tense, person)))
    return out


def scenario_file():
    o = [
        "# matrix: act x event family x tense x person, made by scripts/gen-matrix.py (do not edit by hand).",
        "# One scenario for each family and act; a 16 minute wait between the lines drops the thread, so each is read alone.",
        "suite matrix", "seed 1", "profile full", "time 10:00", "resident role farmer", "",
    ]
    last = None
    for name, _f, _a, _t, _p, text in cells():
        if name != last:
            if last:
                o.append("")
            o.append(f"scenario {name}")
            last = name
        else:
            o.append("wait 16m")
        o.append(f"say {text}")
    return "\n".join(o) + "\n"


def unquote(s):
    try:
        return json.loads(s)
    except ValueError:
        return s[1:-1].replace("\\'", "'")


def read_transcript(path):
    """{(scenario, line): [reply, ...]} for the first answer of each turn, in order."""
    turns = collections.defaultdict(list)
    scen, say, replies = None, None, []

    def close():
        if scen and say is not None:
            turns[(scen, say)].append(replies[:])

    for raw in open(path, encoding="utf-8"):
        raw = raw.rstrip("\n")
        m = re.match(r"== scenario (\S+)", raw)
        if m:
            close()
            scen, say, replies = m.group(1), None, []
            continue
        if raw.startswith("-- turn"):
            close()
            say, replies = None, []
            continue
        if scen and say is None and raw.startswith("   "):
            m = re.match(r'^   [^:]+?(?: \([^)]*\))?: ("(?:[^"\\]|\\.)*")$', raw)
            if m and not raw.startswith(("   reach", "   answer", "   other", "   unprompted")):
                say = unquote(m.group(1))
                continue
        m = re.match(r'^   answer: .*?: ("(?:[^"\\]|\\.)*")$', raw)
        if m and say is not None:
            replies.append(unquote(m.group(1)))
    close()
    return turns


def readback(exe, texts):
    """{text: True/False}: the reply is read with a verdict correct and a message."""
    texts = sorted(texts)
    if not texts:
        return {}
    script = "".join(f"/parse {t}\n" for t in texts)
    out = subprocess.run([exe, "chat", "--serve"], input=script, capture_output=True, text=True, encoding="utf-8").stdout
    blocks, cur = [], []
    for ln in out.splitlines():
        if ln == "done":
            blocks.append(cur)
            cur = []
        else:
            cur.append(ln)
    blocks = [b for b in blocks if any(x.startswith("info\tverdict") for x in b)]
    ok = {}
    for t, b in zip(texts, blocks):
        verdict = next((x for x in b if x.startswith("info\tverdict")), "")
        ok[t] = verdict.endswith("correct")
    return ok


def score(path, exe):
    turns = read_transcript(path)
    rows = []
    for name, family, act, tense, person, text in cells():
        got = turns.get((name, text))
        reply = ""
        if got:
            first = got.pop(0)
            reply = " ".join(first)
        rows.append([name, family, act, tense, person, text, reply])
    back = readback(exe, {r[6] for r in rows if r[6]}) if exe else None
    table = []
    for r in rows:
        reply = r[6]
        nonempty = bool(reply.strip())
        bad = reply.strip() in BAD_REPLIES
        read = None if back is None else (back.get(reply, False) if nonempty else False)
        passed = nonempty and not bad and (read is not False)
        table.append(r + [nonempty, not bad, read, passed])
    return table, back is not None


def report(table, readback_checked):
    total = len(table)
    ok = sum(r[-1] for r in table)
    print(f"cells {total}, pass {ok} ({100 * ok // max(total, 1)}%), read-back {'checked' if readback_checked else 'NOT checked'}")
    print(f"empty {sum(not r[7] for r in table)}, blind (What? / Sorry, what do you mean?) {sum(not r[8] for r in table)}"
          + (f", does not read back {sum(r[9] is False for r in table)}" if readback_checked else ""))
    for title, idx in (("family", 1), ("act", 2), ("tense", 3), ("person", 4)):
        keys = list(dict.fromkeys(r[idx] for r in table))
        print(f"\nby {title}: pass/cells")
        print("| " + title + " | pass | cells |\n|---|---|---|")
        for k in keys:
            part = [r for r in table if r[idx] == k]
            print(f"| {k} | {sum(r[-1] for r in part)} | {len(part)} |")
    print("\nfailing cells (first 40): scenario | line | reply")
    for r in [r for r in table if not r[-1]][:40]:
        print(f"{r[0]} | {r[5]} | {r[6] or '(none)'}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out")
    ap.add_argument("--score")
    ap.add_argument("--exe")
    a = ap.parse_args()
    if a.out:
        with open(a.out, "w", encoding="utf-8", newline="\n") as f:
            f.write(scenario_file())
        print(f"{len(cells())} cells written to {a.out}")
    elif a.score:
        table, checked = score(a.score, a.exe)
        report(table, checked)
    else:
        ap.print_help()
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
