#!/usr/bin/env python3
"""Move the rows of languages/en/lexicon/core.ron into the lexicon rows as `game: (...)` (one run, then delete core.ron).

A core row finds its lexicon row by spelling (its first form) and category (verb: true is a verb, else a noun). The
row's place in core.ron becomes `order` (10, 20, 30, ...). The core row's forms are written as `forms` only with
--forms-for CONCEPT[,CONCEPT...]; the compiler makes the others from the lexicon row and the rules of the package.

usage: merge_core.py ROOT [--forms-for A,B] [--dry]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROW = re.compile(r"^\s*\(concept:")
LEMMA = re.compile(r'^\s*\(lemma: "([^"]+)", cat: (\w+)')


def strings(text: str) -> list[str]:
    return re.findall(r'"((?:[^"\\]|\\.)*)"', text)


def field(row: str, name: str) -> str | None:
    m = re.search(r"(?<![\w_])" + name + r": (\[[^\]]*\]|\"[^\"]*\"|\w+)", row)
    return m.group(1) if m else None


def core_rows(path: Path) -> list[dict]:
    rows = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not ROW.match(line):
            continue
        concept = strings(field(line, "concept"))[0]
        forms = strings(field(line, "forms") or "[]")
        verb = field(line, "verb") == "true"
        gen = field(line, "gen")
        rows.append(
            {
                "line": number,
                "concept": concept,
                "forms": forms,
                "verb": verb,
                "alt": strings(field(line, "alt") or "[]"),
                "alt_pl": strings(field(line, "alt_pl") or "[]"),
                "gen": strings(gen)[0] if gen else None,
                "mass": field(line, "mass") == "true",
                "person": field(line, "person") == "true",
            }
        )
    return rows


def quote(items: list[str]) -> str:
    return "[" + ", ".join('"' + s + '"' for s in items) + "]"


def game_text(row: dict, order: int, with_forms: bool, mass: bool = False) -> str:
    parts = [f'concept: "{row["concept"]}"', f"order: {order}"]
    if row["alt"]:
        parts.append(f"alt: {quote(row['alt'])}")
    if row["alt_pl"]:
        parts.append(f"alt_pl: {quote(row['alt_pl'])}")
    if row["gen"]:
        parts.append(f'gen: "{row["gen"]}"')
    if row["person"]:
        parts.append("person: true")
    if mass:
        parts.append("mass: true")
    if with_forms:
        parts.append(f"forms: {quote(row['forms'])}")
    return "game: (" + ", ".join(parts) + ")"


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    root = Path(argv[0])
    only_forms: set[str] = set()
    if "--forms-for" in argv:
        only_forms = set(argv[argv.index("--forms-for") + 1].split(","))
    dry = "--dry" in argv
    lex = root / "languages/en/lexicon"
    rows = core_rows(lex / "core.ron")
    files = [lex / "words-1.ron", lex / "words-2.ron"]
    texts = {f: f.read_text(encoding="utf-8").split("\n") for f in files}
    where: dict[tuple[str, str], tuple[Path, int]] = {}
    for f, lines in texts.items():
        for i, line in enumerate(lines):
            m = LEMMA.match(line)
            if m:
                where[(m.group(1), m.group(2))] = (f, i)
    done: set[tuple[str, str]] = set()
    for at, row in enumerate(rows):
        key = (row["forms"][0], "Verb" if row["verb"] else "Noun")
        if key not in where:
            print(f"no lexicon row for {key} (core.ron line {row['line']})")
            return 1
        if key in done:
            print(f"two core rows for {key} (core.ron line {row['line']})")
            return 1
        done.add(key)
        f, i = where[key]
        line = texts[f][i]
        if "game:" in line:
            print(f"{key} already has game")
            return 1
        # A core row that is mass where the lexicon row is not says so itself.
        lexicon_mass = "mass: true" in line
        if lexicon_mass and not row["mass"]:
            print(f"{key} is mass in the lexicon and not in core.ron")
            return 1
        text = game_text(row, (at + 1) * 10, row["concept"] in only_forms, row["mass"] and not lexicon_mass)
        head, sep, tail = line.rpartition(", level:")
        if not sep:
            print(f"no level in the row of {key}")
            return 1
        texts[f][i] = f"{head}, {text}, level:{tail}"
    print(f"{len(rows)} core rows moved")
    if not dry:
        for f, lines in texts.items():
            f.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
