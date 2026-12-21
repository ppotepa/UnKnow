#!/usr/bin/env python3
"""H2 table 2: pattern rows of intents.txt with an optional group [...] that holds one of the listed words.

Reads crates/lingua/data/intents.txt and languages/en/peel.txt (read only).
Prints one line per (pattern line, option) and writes candidates.tsv next to this script.
Usage: python options.py
"""
import re
import sys
from pathlib import Path

REPO = Path("E:/Git/uknown-lingua")
HERE = Path(__file__).resolve().parent
INTENTS = REPO / "crates/lingua/data/intents.txt"
PEEL = REPO / "languages/en/peel.txt"
WORDS = ["then", "now", "here", "right now", "please", "again", "around here", "today", "lately", "mate", "friend", "for now"]

SECTION_SKIP = ("casual", "lead", "softener-start", "softener-any", "softener-end", "words")


def pattern_rows(path):
    """(line, section, pattern text without the canonical part) for every pattern row of the intent sections."""
    rows, sec = [], None
    for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        s = raw.strip()
        if not s or s.startswith("#"):
            continue
        m = re.fullmatch(r"\[(.+)\]", s)
        if m:
            sec = m.group(1)
            continue
        if sec is None or sec in SECTION_SKIP or sec.startswith("intent ") is False:
            continue
        if re.match(r"(canonical|reads|e):", s):
            continue
        pat = s.split(" > ")[0].strip()
        rows.append((n, sec, pat))
    return rows


def options_of(pat):
    """(group text, alternative) for each optional group [..] of a pattern; a group may hold several alternatives."""
    out = []
    for g in re.finditer(r"\[([^\]]*)\]", pat):
        for alt in g.group(1).split("|"):
            out.append((g.group(1), alt.strip()))
    return out


def peel_words():
    """The words of peel.txt rows, for the reason column: word -> list of (line, section, flags)."""
    res, kind = {}, None
    for n, raw in enumerate(PEEL.read_text(encoding="utf-8").split("\n"), 1):
        line = raw.split("#")[0].strip()
        if not line:
            continue
        m = re.fullmatch(r"\[(.+)\]", line)
        if m:
            kind = m.group(1)
            continue
        words, flags, into = [], [], " "
        for w in line.split():
            if w in ("!", "<", "="):
                into = w
            elif w.startswith("~"):
                flags.append(w)
            elif into == " ":
                words.append(w)
        res.setdefault(" ".join(words), []).append((n, kind, " ".join(flags) or "-"))
    return res


def main():
    rows = pattern_rows(INTENTS)
    out = []
    for n, sec, pat in rows:
        for group, alt in options_of(pat):
            if alt in WORDS:
                out.append((n, sec, pat, alt, "exact"))
            elif any(re.search(r"(^| )" + re.escape(w) + r"( |$)", alt) for w in WORDS):
                out.append((n, sec, pat, alt, "contains"))
    tsv = HERE / "candidates.tsv"
    with tsv.open("w", encoding="utf-8", newline="\n") as f:
        f.write("line\tintent\tpattern\toption\tmatch\n")
        for r in out:
            f.write("\t".join(str(x) for x in r) + "\n")
    pw = peel_words()
    print("pattern rows scanned:", len(rows))
    print("candidate (line, option) pairs:", len(out), "| distinct lines:", len({r[0] for r in out}))
    print("by option:", {w: sum(1 for r in out if r[3] == w) for w in WORDS})
    print("contains-only matches:", [r for r in out if r[4] == "contains"])
    print("peel rows holding the option words:", {w: pw.get(w, []) for w in WORDS})
    print("written:", tsv)
    for r in out:
        print(r[0], r[1], "|", r[2], "|", r[3], "|", r[4])


if __name__ == "__main__":
    sys.exit(main())
