#!/usr/bin/env python3
"""The matrix of lines: act x event family x tense x person, one line per cell, and its score.

    gen-matrix.py --out FILE                       write the scenario file (the format of docs/dialogs/gaps.txt)
    gen-matrix.py --score TRANSCRIPT [--exe EXE]   score the transcript `uknown-headless dialogs` wrote for it
    gen-matrix.py --compare OLD NEW                the cells that got worse between two scores

Cells: 2 acts (tell, ask) x 12 families (the eight of languages/en/semantics/families.ron: exchange, transfer, conflict,
movement, perception, handling, production, care; and identity, state, time, request) x 4 tenses (past, now,
future, habit) x 4 persons (me, you, a named third, someone) = 384 cells. One scenario for each family and act
(16 lines), a 16 minute wait between the lines so that each is read alone.

Each cell gets one class from the text of the reply (a leading "As I said, " cut off): blind (empty, "What?", "Sorry, what
do you mean?", or a bare deflection "Ask the host." / "Ask <name>."), unknown (a bare "I don't know.", "I do not know.",
"I don't remember that.") or answer (all else). The pass is answer + unknown: no line ends blind. With --exe (the headless
executable, used as `chat --serve` for `/parse`) a column says whether the reply reads back; it is information, never part
of the pass. `--compare OLD NEW` takes two score outputs and lists the cells that got worse. Standard library only.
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


def classify(reply):
    """blind, unknown or answer, from the text of the reply (a leading "As I said, " is cut off)."""
    t = reply.strip()
    for lead in ("As I said, ", "Like I said, "):
        if t.startswith(lead):
            t = t[len(lead):].strip()
            t = t[:1].upper() + t[1:]
    if not t or t in BLIND or re.fullmatch(r"Ask (the )?[\w' -]+\.", t):
        return "blind"
    if t in UNKNOWN:
        return "unknown"
    return "answer"


BLIND = {"What?", "Sorry, what do you mean?", "Sorry?", "What do you mean?"}
UNKNOWN = {"I don't know.", "I do not know.", "I don't remember that.", "I don't remember."}
CLASSES = ["answer", "unknown", "blind"]


def score(path, exe):
    """Rows: id, family, act, tense, person, line, reply, class, parse (True/False, None unchecked)."""
    turns = read_transcript(path)
    rows = []
    for name, family, act, tense, person, text in cells():
        got = turns.get((name, text))
        reply = " ".join(got.pop(0)) if got else ""
        rows.append([name + "/" + tense + "-" + person, family, act, tense, person, text, reply, classify(reply)])
    back = readback(exe, {r[6] for r in rows if r[6]}) if exe else None
    for r in rows:
        r.append(None if back is None else bool(r[6]) and back.get(r[6], False))
    return rows, back is not None


def report(rows, checked):
    total = len(rows)
    count = collections.Counter(r[7] for r in rows)
    ok = count["answer"] + count["unknown"]
    print(f"cells {total}, pass (answer + unknown) {ok} ({100 * ok // max(total, 1)}%): answer {count['answer']}, unknown {count['unknown']}, blind {count['blind']}")
    if checked:
        print(f"information only, not in the pass: {sum(r[8] is True for r in rows)} of {total} replies read back by /parse (verdict correct)")
    for title, idx in (("family", 1), ("act", 2), ("tense", 3), ("person", 4)):
        print(f"\nby {title}\n| {title} | answer | unknown | blind | pass | cells |\n|---|---|---|---|---|---|")
        for k in dict.fromkeys(r[idx] for r in rows):
            part = collections.Counter(r[7] for r in rows if r[idx] == k)
            n = sum(part.values())
            print(f"| {k} | {part['answer']} | {part['unknown']} | {part['blind']} | {part['answer'] + part['unknown']} | {n} |")
    print("\ncells: id | class | parse | line | reply")
    for r in rows:
        parse = "-" if r[8] is None else ("read" if r[8] else "unread")
        print(f"{r[0]} | {r[7]} | {parse} | {r[5]} | {r[6] or '(none)'}")


def read_cells(path):
    out = {}
    on = False
    for ln in open(path, encoding="utf-8"):
        ln = ln.rstrip("\n")
        if ln.startswith("cells: id"):
            on = True
        elif on and " | " in ln:
            f = ln.split(" | ", 4)
            if len(f) == 5:
                out[f[0]] = f
    return out


def compare(old, new):
    rank = {"answer": 2, "unknown": 1, "blind": 0}
    a, b = read_cells(old), read_cells(new)
    worse = [(k, a[k], b[k]) for k in a if k in b and rank[b[k][1]] < rank[a[k][1]]]
    better = sum(1 for k in a if k in b and rank[b[k][1]] > rank[a[k][1]])
    print(f"{len(worse)} cells got worse, {better} got better, of {len(a)}")
    for k, o, n in worse:
        print(f"{k} | {o[1]} -> {n[1]} | {n[3]} | was: {o[4]} | now: {n[4]}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out")
    ap.add_argument("--score")
    ap.add_argument("--exe")
    ap.add_argument("--compare", nargs=2, metavar=("OLD", "NEW"), help="two score files: the cells that got worse")
    a = ap.parse_args()
    if a.out:
        with open(a.out, "w", encoding="utf-8", newline="\n") as f:
            f.write(scenario_file())
        print(f"{len(cells())} cells written to {a.out}")
    elif a.compare:
        compare(*a.compare)
    elif a.score:
        table, checked = score(a.score, a.exe)
        report(table, checked)
    else:
        ap.print_help()
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
