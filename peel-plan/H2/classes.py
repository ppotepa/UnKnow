#!/usr/bin/env python3
"""H2 table 3 helper: what the world files say for the wordings of the classes @goods and @placen (intents.txt [words]).

Reads (read only): world/packs/core/en/words.txt, world/packs/core/concepts/*.txt, crates/lingua/data/intents.txt.
Prints: the wordings with their words.txt line and concept, the concept entry with file:line and its `is:` kind,
and the concepts of the same kinds that the class does not list.
Usage: python classes.py kinds      (is: counts of all core concepts)
       python classes.py goods      (the @goods wordings and their entries)
       python classes.py placen     (the @placen wordings and their entries)
"""
import re
import sys
from pathlib import Path

REPO = Path("E:/Git/uknown-lingua")
WORDS = REPO / "world/packs/core/en/words.txt"
CONCEPTS = sorted((REPO / "world/packs/core/concepts").glob("*.txt"))
INTENTS = REPO / "crates/lingua/data/intents.txt"


def classes():
    """class name -> (line, wordings) from the [words] section of intents.txt."""
    out, sec = {}, None
    for n, raw in enumerate(INTENTS.read_text(encoding="utf-8").split("\n"), 1):
        s = raw.strip()
        if not s or s.startswith("#"):
            continue
        m = re.fullmatch(r"\[(.+)\]", s)
        if m:
            sec = m.group(1)
            continue
        if sec == "words":
            name, rhs = s.split("=", 1)
            out[name.strip().lstrip("@")] = (n, [w.strip() for w in rhs.split("|")])
    return out


def concept_entries():
    """concept name -> dict(file, line, is, kind lines). Entries start at the left edge; their lines are indented."""
    ents, cur = {}, None
    for path in CONCEPTS:
        for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
            if not raw.strip() or raw.startswith("#"):
                continue
            if raw[0] in " \t":
                if cur is not None and raw.strip().startswith("is:"):
                    ents[cur]["is"] = raw.strip()[3:].strip()
                continue
            cur = raw.split()[0]
            assert cur not in ents, ("concept written twice", cur)
            ents[cur] = {"file": path.relative_to(REPO).as_posix(), "line": n, "is": None}
    return ents


def word_index():
    """word -> list of (line, pos, concept) from words.txt; a plural in brackets gives the same concept."""
    idx = {}
    for n, raw in enumerate(WORDS.read_text(encoding="utf-8").split("\n"), 1):
        s = raw.strip()
        if not s or s.startswith("#") or "=" not in s:
            continue
        left, concept = s.rsplit("=", 1)
        concept = concept.strip()
        parts = left.split()
        pos, word = parts[0], parts[1]
        idx.setdefault(word, []).append((n, pos, concept, left.strip()))
    return idx


def kinds_count():
    ents = concept_entries()
    cnt = {}
    for name, e in ents.items():
        cnt[e["is"]] = cnt.get(e["is"], 0) + 1
    return ents, cnt


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "kinds"
    ents = concept_entries()
    if mode == "kinds":
        _, cnt = kinds_count()
        print("concepts:", len(ents))
        print(sorted(cnt.items(), key=lambda kv: -kv[1]))
        return
    idx = word_index()
    cl = classes()
    key = {"goods": "goods", "placen": "placen"}[mode]
    line, wordings = cl[key]
    print(f"@{key} at intents.txt line {line}: {len(wordings)} wordings")
    for w in wordings:
        multi = " " in w
        hits = idx.get(w, [])
        ent = []
        for (wl, pos, concept, left) in hits:
            e = ents.get(concept)
            loc = f"{e['file']}:{e['line']} is {e['is']}" if e else "no entry in concepts"
            ent.append(f"words.txt:{wl} [{pos} {left}] -> {concept}; {loc}")
        print(("MULTI " if multi else "") + w + " | " + ("; ".join(ent) if ent else "no word in words.txt"))


if __name__ == "__main__":
    sys.exit(main())
