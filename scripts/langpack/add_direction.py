#!/usr/bin/env python3
"""Add `direction: Both,` to the recipe of every construction whose examples are all `same` in speak-check.tsv.

usage: add_direction.py SPEAK_CHECK_TSV [CONSTRUCTIONS_DIR]

The TSV is written by `lingua-bench --speak-check`. A construction is marked when it has at least one example and every
one of its examples has the verdict `same`. Only the recipe (`meaning: (`) of that block is edited: the line
`direction: Both,` goes after its `head:` line. A block whose recipe already holds a `direction` is not touched and the
script stops before writing anything (it refuses to run twice on the same block). Prints how many blocks it changed.
"""
import re
import sys
from pathlib import Path

DEFAULT_DIR = Path(__file__).resolve().parents[2] / "languages" / "en" / "constructions"
START = re.compile(r"^\s*(Construction|Rule|Template)\(")


def marked(tsv_path):
    """The names of the constructions whose examples are all `same`, in file order."""
    verdicts = {}
    order = []
    for n, line in enumerate(Path(tsv_path).read_text(encoding="utf-8").splitlines()):
        if n == 0 or not line.strip():
            continue
        cols = line.split("\t")
        if len(cols) < 3:
            raise SystemExit(f"{tsv_path}:{n + 1}: expected at least three columns")
        name, verdict = cols[0], cols[2]
        if name not in verdicts:
            order.append(name)
            verdicts[name] = True
        verdicts[name] = verdicts[name] and verdict == "same"
    return [c for c in order if verdicts[c]]


def edit(lines, name):
    """The lines with `direction: Both,` in the recipe of the construction `name`; an error text when it cannot."""
    target = f'name: "{name}",'
    at = [i for i, l in enumerate(lines) if l.strip() == target]
    if len(at) != 1:
        return None, f"{name}: {len(at)} blocks of that name"
    i = at[0]
    j = i + 1
    while j < len(lines) and not START.match(lines[j]):
        if lines[j].strip().startswith("meaning: ("):
            break
        j += 1
    else:
        return None, f"{name}: no recipe before the end of the file"
    if j >= len(lines) or START.match(lines[j]):
        return None, f"{name}: the block has no recipe"
    k = j + 1
    head = None
    while k < len(lines) and lines[k].strip() != "),":
        s = lines[k].strip()
        if s.startswith("direction:"):
            return None, f"{name}: the recipe already says a direction"
        if s.startswith("head:"):
            head = k
        k += 1
    if head is None or not lines[head].rstrip().endswith('",'):
        return None, f"{name}: the recipe has no one-line head"
    indent = lines[head][: len(lines[head]) - len(lines[head].lstrip())]
    return lines[: head + 1] + [f"{indent}direction: Both,"] + lines[head + 1 :], None


def main(argv):
    if len(argv) not in (2, 3):
        raise SystemExit(__doc__)
    folder = Path(argv[2]) if len(argv) == 3 else DEFAULT_DIR
    files = {p: p.read_text(encoding="utf-8").split("\n") for p in sorted(folder.glob("*.ron"))}
    changed = 0
    problems = []
    for name in marked(argv[1]):
        owners = [p for p, ls in files.items() if any(l.strip() == f'name: "{name}",' for l in ls)]
        if len(owners) != 1:
            problems.append(f"{name}: found in {len(owners)} files")
            continue
        new, why = edit(files[owners[0]], name)
        if why:
            problems.append(why)
            continue
        files[owners[0]] = new
        changed += 1
    if problems:
        for p in problems:
            print(p, file=sys.stderr)
        raise SystemExit("nothing written")
    for p, ls in files.items():
        text = "\n".join(ls)
        if text != p.read_text(encoding="utf-8"):
            p.write_text(text, encoding="utf-8", newline="")
    print(f"{changed} recipes changed")


if __name__ == "__main__":
    main(sys.argv)
