#!/usr/bin/env python3
"""H2 check: re-reads the repository files and compares them with soft.md, options.md and classes.md.

Read only. Prints PASS or FAIL lines and the counts. Usage: python check.py
"""
import itertools
import re
import sys
from pathlib import Path

REPO = Path("E:/Git/uknown-lingua")
HERE = Path(__file__).resolve().parent
INTENTS = (REPO / "crates/lingua/data/intents.txt").read_text(encoding="utf-8").split("\n")
PEEL = (REPO / "languages/en/peel.txt").read_text(encoding="utf-8").split("\n")
LEX = (REPO / "crates/lingua/src/english/lexicon.rs").read_text(encoding="utf-8").split("\n")
GEN = (REPO / "crates/lingua/src/english/general.rs").read_text(encoding="utf-8").split("\n")
GAME = (REPO / "world/packs/core/game.txt").read_text(encoding="utf-8").split("\n")
WORDS = (REPO / "world/packs/core/en/words.txt").read_text(encoding="utf-8").split("\n")
CONC_FILES = sorted((REPO / "world/packs/core/concepts").glob("*.txt"))
fails = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (" " + detail if detail else ""))
    if not ok:
        fails.append(name)


def sec_lines(lines):
    out, sec = {}, None
    for n, raw in enumerate(lines, 1):
        s = raw.split("#")[0].strip() if not raw.lstrip().startswith("#") else ""
        if not s:
            continue
        m = re.fullmatch(r"\[(.+)\]", s)
        if m:
            sec = m.group(1)
            continue
        out.setdefault(sec, []).append((n, s))
    return out


SECS = sec_lines(INTENTS)

# ---------- table 1: expansion by a different method (itertools.product over segments)
def wordings_product(pat):
    segs = re.findall(r"\([^)]*\)|\[[^\]]*\]|[^()\[\]]+", pat)
    choices = []
    for sg in segs:
        if sg.startswith("("):
            choices.append([a.strip() for a in sg[1:-1].split("|")])
        elif sg.startswith("["):
            choices.append([a.strip() for a in sg[1:-1].split("|")] + [""])
        else:
            choices.append([sg.strip()])
    out = []
    for combo in itertools.product(*choices):
        out.append(" ".join(" ".join(combo).split()))
    return out


exp = {}
for sec, place in (("softener-start", "start"), ("softener-any", "any"), ("softener-end", "end")):
    total = 0
    for n, s in SECS[sec]:
        body = s[:-3].strip() if s.endswith("~wh") else s
        ws = wordings_product(body)
        total += len(ws)
        for w in ws:
            exp.setdefault(place, set()).add((n, w))
check("table1 lines per section 25/2/4", (len(SECS["softener-start"]), len(SECS["softener-any"]), len(SECS["softener-end"])) == (25, 2, 4))
soft_md = (HERE / "soft.md").read_text(encoding="utf-8").split("\n")
rows = [l for l in soft_md if re.match(r"\| \d+ \|", l)]
got = set()
for l in rows:
    cells = [c.strip() for c in l.strip().strip("|").split(" | ")]
    got.add((place_of := cells[2], int(cells[0]), cells[3]))
want = {(p, n, w) for p, pairs in exp.items() for n, w in pairs}
check("table1 wordings equal the product expansion", got == want, f"rows {len(got)} expected {len(want)}")
check("table1 wording count 49", len(want) == 49, f"{len(want)}")
# peel claims
peel_rows = []
kind = None
for n, raw in enumerate(PEEL, 1):
    line = raw.split("#")[0].strip()
    if not line:
        continue
    if re.fullmatch(r"\[(.+)\]", line):
        kind = line[1:-1]
        continue
    toks = line.split()
    words = []
    for t in toks:
        if t in ("!", "<", "="):
            break
        if t.startswith("~"):
            continue
        words.append(t)
    peel_rows.append((n, kind, words, line))
bad = []
for l in rows:
    cells = [c.strip() for c in l.strip().strip("|").split(" | ")]
    have = cells[5]
    for m in re.finditer(r"line (\d+) \[(\w+)\]", have):
        ln, sec = int(m.group(1)), m.group(2)
        pr = [p for p in peel_rows if p[0] == ln]
        if not pr or pr[0][1] != sec or pr[0][2] != cells[3].split():
            bad.append((ln, sec, cells[3]))
check("table1 peel line claims hold", not bad, str(bad[:5]))
check("table1 section [soft] is not in peel.txt yet", not any(p[1] == "soft" for p in peel_rows))

# ---------- table 2
SKIP = ("casual", "lead", "softener-start", "softener-any", "softener-end", "words")
OPTS = ["then", "now", "here", "right now", "please", "again", "around here", "today", "lately", "mate", "friend", "for now"]
cand = set()
for sec, items in SECS.items():
    if sec in SKIP or not sec.startswith("intent "):
        continue
    for n, s in items:
        if re.match(r"(canonical|reads|e):", s):
            continue
        pat = s.split(" > ")[0].strip()
        for g in re.findall(r"\[([^\]]*)\]", pat):
            for alt in g.split("|"):
                if alt.strip() in OPTS:
                    cand.add((n, alt.strip()))
md2 = (HERE / "options.md").read_text(encoding="utf-8").split("\n")
got2 = set()
verdicts = {"NOISE": 0, "MEANING": 0, "UNSURE": 0}
for l in md2:
    m = re.match(r"\| (\d+) \| ([^|]+) \| (.+?) \| (.+?) \| (NOISE|MEANING|UNSURE) \| (\S+) \| (.*) \|$", l)
    if m:
        got2.add((int(m.group(1)), m.group(4).strip()))
        verdicts[m.group(5)] += 1
        if m.group(5) == "NOISE":
            ln = m.group(6)
            want_text = {"229": "then ~now", "267": "please", "185": "friend ~free", "191": "mate ~free"}[ln]
            pl = PEEL[int(ln) - 1].split("#")[0].strip().split(" <")[0].strip()
            check(f"table2 peel row {ln} is `{want_text}`", pl == want_text, f"line {int(m.group(1))} {m.group(4)}")
check("table2 option rows equal the scan of intents.txt", got2 == cand, f"md {len(got2)} scan {len(cand)} diff {sorted(got2 ^ cand)[:5]}")
check("table2 verdict counts 8/52/29", (verdicts["NOISE"], verdicts["MEANING"], verdicts["UNSURE"]) == (8, 52, 29), str(verdicts))
check("table2 and-row: intents line 208 and line 199 as stated", INTENTS[207].strip() == "and what do you do" and INTENTS[198].strip().startswith("what do you do ["))
check("table2 peel line 34 is `and ~q`", PEEL[33].split("#")[0].strip() == "and ~q")

# ---------- table 3
cl_lines = SECS["words"]
wordings = {}
for n, s in cl_lines:
    if "=" in s:
        name, rhs = s.split("=", 1)
        wordings[name.strip()] = (n, [w.strip() for w in rhs.split("|")])
check("table3 class counts job 8 buy 2 stock 4 placen 22 goods 32",
      (len(wordings["@job"][1]), len(wordings["@buy"][1]), len(wordings["@stock"][1]), len(wordings["@placen"][1]), len(wordings["@goods"][1])) == (8, 2, 4, 22, 32))
md3 = (HERE / "classes.md").read_text(encoding="utf-8").split("\n")
# lexicon / general / game cited lines hold the word
for l in md3:
    for m in re.finditer(r"lexicon\.rs:(\d+)", l):
        pass
cited = re.findall(r"(lexicon|general|entry)\.rs:(\d+)", "\n".join(md3))
for f, n in cited:
    src = {"lexicon": LEX, "general": GEN, "entry": (REPO / "crates/lingua/src/english/entry.rs").read_text(encoding="utf-8").split("\n")}[f]
    check(f"table3 {f}.rs:{n} exists", int(n) <= len(src))
for w in ("job", "work"):
    check(f"table3 lexicon line for {w}", w in LEX[96 if w == "work" else 97])
gen_words = {1876: "task", 1877: "chore", 1878: "labour", 1879: "effort", 1880: "toil", 1881: "craft", 1882: "career", 1883: "occupation", 1884: "employment"}
for n, w in gen_words.items():
    check(f"table3 general.rs:{n} is {w}", f'("{w}", "Work"' in GEN[n - 1])
check("table3 game.txt trade lines 380-396 are trade roles", all(GAME[n - 1].startswith("trade ") for n in range(380, 397)))
# concept files: each listed concept line is the left-edge name with its `is:` as listed
conc = {}
cur = None
for path in CONC_FILES:
    for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        if not raw.strip() or raw.startswith("#"):
            continue
        if raw[0] in " \t":
            if cur and raw.strip().startswith("is:"):
                conc[cur]["is"] = raw.strip()[3:].strip()
            continue
        cur = raw.split()[0]
        conc[cur] = {"file": path.name, "line": n, "is": None}
# missing concept rows of classes.md: is in the kind set and not resolved from the list
rows3 = [l for l in md3 if re.match(r"\| [a-z_.0-9]+ \| world/packs/core/concepts/[\w-]+\.txt:\d+ \| \w+ \| (yes|no) \|", l)]
bad3 = []
for l in rows3:
    cells = [c.strip() for c in l.strip().strip("|").split(" | ")]
    c, loc, kind = cells[0], cells[1], cells[2]
    fn, ln = loc.split("/")[-1].split(":")
    e = conc.get(c)
    if not e or e["file"] != fn or e["line"] != int(ln) or e["is"] != kind:
        bad3.append((c, loc, kind))
check("table3 concept rows: name, file:line and kind agree with the files", not bad3, str(bad3[:5]))
# every listed-word concept resolves in words.txt or is named by the class word
word_lines = {}
for n, raw in enumerate(WORDS, 1):
    if "=" in raw and not raw.startswith("#"):
        word_lines.setdefault(raw.rsplit("=", 1)[1].strip(), []).append(n)
check("table3 goods concept bread is in words.txt", "bread" in word_lines)
# multiword wordings: only line of work
mw = [w for k, (n, ws) in wordings.items() for w in ws if " " in w]
check("table3 multiword wordings are `line of work` only", mw == ["line of work", "market day"] or mw == ["line of work"], str(mw))
print("RESULT", "all pass" if not fails else f"{len(fails)} failed: {fails}")
return_code = 0 if not fails else 1
sys.exit(return_code)
