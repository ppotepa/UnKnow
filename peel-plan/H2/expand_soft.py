#!/usr/bin/env python3
"""H2 table 1: expand the softener sections of intents.txt into plain wordings for a [soft] section of peel.txt.

Reads crates/lingua/data/intents.txt and languages/en/peel.txt (read only). Writes soft.md next to this script.
Usage: python expand_soft.py            (writes soft.md, prints the counts)
"""
import re
import sys
from pathlib import Path

REPO = Path("E:/Git/uknown-lingua")
HERE = Path(__file__).resolve().parent
INTENTS = REPO / "crates/lingua/data/intents.txt"
PEEL = REPO / "languages/en/peel.txt"
OUT = HERE / "soft.md"
SOFT = {"softener-start": "start", "softener-any": "any", "softener-end": "end"}
PEEL_PLACE = {"start": {"open", "greet", "address"}, "end": {"tail", "address", "again", "tag"}, "any": {"middle", "often"}}


CANNOT = [
    "A section `[soft]`: peel.rs `parse()` panics on any section name it does not know (open, greet, address, tail, again, tag, middle, often; peel.rs:144). The file cannot be read until the code gets a new kind.",
    "Place `any`: no kind takes a word at every place. Open, Greet and Address are at the start only; Tail, Again and Tag at the end only (Address also at the end); Middle only inside the line (`at > 0 && at + n < len`); Often anywhere, but it needs a grade `= N`. The two `any` wordings (please, kindly) have no kind. The place is fixed by the section, so one row cannot carry its own place.",
    "`~wh` as intents.txt means it: the rest starts with a question word from the list what, who, whom, whose, where, when, how, which, why, if, whether (intents.rs:92). peel `~q` is the nearest: it accepts a question word or an auxiliary with a subject after it (peel.rs `asks`), a wider test; its WH list (peel.rs:85) lacks `if` and `whether` and has `wat`. So \"i wonder if ...\" is not read the same. peel `~wh` means something else: the word right after the first word of the line (Middle only).",
    "Alternatives `(a|b)` and optional `[x]` inside a wording: a peel row is one plain wording. Each alternative must be written out (done by expand_soft.py: 49 wordings).",
    "Length: intents.txt drops a softener when one word or more stays (intents.rs `soften`: `e > 0 && e < toks.len()`); peel.rs keeps at least two words (`keep.len() < n + 2` in `start`, `len < n + 2` in `end`). So \"um what?\" loses \"um\" in intents (one word stays) but not in peel (peel.rs `start` and `end` need two words to stay).",
]

def sections(path):
    """Section name -> list of (line number, text) for the rows, comments and blanks left out."""
    out, cur = {}, None
    for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        s = raw.split("#")[0].strip()
        if not s:
            continue
        m = re.fullmatch(r"\[(.+)\]", s)
        if m:
            cur = m.group(1)
            out.setdefault(cur, [])
            continue
        out[cur].append((n, s))
    return out


def expand(s):
    """Every wording of a pattern: (a|b) is one of, [a|b] is one of or nothing, [x y] is x y or nothing."""
    m = re.search(r"[(\[]", s)
    if not m:
        return [" ".join(s.split())]
    i = m.start()
    close = ")" if s[i] == "(" else "]"
    j = s.index(close, i)
    pre, inner, post = s[:i], s[i + 1:j], s[j + 1:]
    alts = inner.split("|")
    if s[i] == "[":
        alts.append("")
    out = []
    for a in alts:
        for p in expand(post):
            out.append(" ".join((pre + " " + a + " " + p).split()))
    return out


def plain(w):
    """peel.txt form: lower case, no apostrophes."""
    return w.lower().replace("'", "").replace("\u2019", "")


def peel_rows(path):
    rows, kind = [], None
    for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        line = raw.split("#")[0].strip()
        if not line:
            continue
        m = re.fullmatch(r"\[(.+)\]", line)
        if m:
            kind = m.group(1)
            continue
        words, flags, into, lists = [], [], " ", {"!": [], "<": [], "=": []}
        for w in line.split():
            if w in ("!", "<", "="):
                into = w
            elif w.startswith("~"):
                flags.append(w)
            elif into == " ":
                words.append(w)
            else:
                lists[into].append(w)
        rows.append({"line": n, "section": kind, "words": words, "flags": flags, "lists": lists, "text": line})
    return rows


def main():
    secs = sections(INTENTS)
    peel = peel_rows(PEEL)
    peel_sections = set(sections(PEEL).keys())
    rows_out, counts = [], {}
    seen = {}
    for name, place in SOFT.items():
        lines = secs[name]
        counts[name] = {"lines": len(lines), "wordings": 0, "wh_lines": 0}
        for n, pat in lines:
            wh = pat.endswith("~wh")
            body = pat[:-3].strip() if wh else pat
            assert not re.search(r"[<>{}@=]", body), (n, pat)
            counts[name]["wh_lines"] += int(wh)
            ws = expand(body)
            for w in ws:
                w = plain(w)
                assert re.fullmatch(r"[a-z ]+", w), (n, w)
                counts[name]["wordings"] += 1
                key = (place, w)
                seen[key] = seen.get(key, 0) + 1
                matches = [r for r in peel if r["words"] == w.split()]
                notes = []
                for r in matches:
                    where = r["section"]
                    fits = where in PEEL_PLACE[place]
                    flags = " ".join(r["flags"]) or "no condition"
                    notes.append(f"line {r['line']} [{where}] ({flags})" + ("" if fits else " not at this place"))
                if place == "any":
                    tail = "no any-place section in peel.txt"
                else:
                    tail = ""
                if notes:
                    have = "; ".join(notes) + (f"; {tail}" if tail else "")
                else:
                    have = "new" + (f"; {tail}" if tail else "")
                cond = "rest starts with a question word (intents WH list)" if wh else "none"
                rows_out.append((n, pat, place, w, cond, have))
    # duplicates across lines/places are a fact of the table, not an error: counted here
    dup = {k: v for k, v in seen.items() if v > 1}
    total = sum(c["wordings"] for c in counts.values())
    lines_total = sum(c["lines"] for c in counts.values())
    new_count = sum(1 for r in rows_out if r[5].startswith("new"))
    with OUT.open("w", encoding="utf-8", newline="\n") as f:
        f.write("# Table 1: softeners as plain wordings for a [soft] section of peel.txt (H2)\n\n")
        f.write(f"Generated by `expand_soft.py` from intents.txt lines {min(n for n, _ in secs['softener-start'])}-{max(n for n, _ in secs['softener-end'])}. "
                f"Source sections: {lines_total} pattern lines, {total} wordings, {new_count} wordings not in peel.txt.\n\n")
        f.write("| source line | pattern | place | plain wording | condition needed | already in peel.txt |\n")
        f.write("|---|---|---|---|---|---|\n")
        for n, pat, place, w, cond, have in rows_out:
            f.write(f"| {n} | {pat.replace(chr(124), chr(92) + chr(124))} | {place} | {w} | {cond} | {have} |\n")
        f.write("\nDuplicate (place, wording) pairs: " + (", ".join(f"{p}:{w} x{v}" for (p, w), v in dup.items()) or "none") + "\n")
        f.write("\n## What peel.txt cannot express today\n\n")
        for i, t in enumerate(CANNOT, 1):
            f.write(f"{i}. {t}\n")
    print("pattern lines per section:", {k: v["lines"] for k, v in counts.items()})
    print("wordings per section:", {k: v["wordings"] for k, v in counts.items()})
    print("pattern lines with ~wh:", {k: v["wh_lines"] for k, v in counts.items()})
    print("total wordings:", total, "| wordings not in peel.txt:", new_count, "| wordings already there:", total - new_count)
    print("duplicate pairs:", dup)
    print("sections in peel.txt:", sorted(peel_sections))
    print("written:", OUT)


if __name__ == "__main__":
    sys.exit(main())
