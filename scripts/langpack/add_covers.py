"""Adds `covers` to the constructions that read a catalogue row, as the proposal lists them.

The proposal (one line per catalogue row) has the row's id, level, example, the number of constructions that share
the example, then those constructions as `file:name`, joined by commas. For each construction the script adds
`covers: ["<id>", ...]` to its block in languages/en/constructions/<file>, the ids in catalogue order. The field goes
right after `level:` when the block has one, else right after `name:`.

Nothing is written unless every check passes: each listed block must exist once, be a construction (not a template),
and not have `covers` yet, so a second run is refused.

Usage, from the checkout root:
    python -I -B scripts/langpack/add_covers.py --root . --proposal <file>

Prints the blocks changed, the ids written and the catalogue rows with a construction. Exit 1 when a check fails,
2 on a usage error. Standard library only.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

CONSTRUCTIONS_DIR = "languages/en/constructions"
CATALOGUE_MANIFEST = "languages/en/manifest.ron"
MAX_LINES = 600
COLUMNS = 5

BLOCK_OPEN = re.compile(r"^(\s*)(Construction|Template)\($")
NAME_LINE = re.compile(r'^(\s*)name: "([^"]*)",\s*$')
LEVEL_LINE = re.compile(r"^\s*level: ")
COVERS_LINE = re.compile(r"^\s*covers: ")
CATALOGUE_ID = re.compile(r'\bid: "([^"]+)"')
MANIFEST_PART = re.compile(r'"(catalogue/[^"]+)"')


def indent_of(line: str) -> int:
    return len(line) - len(line.lstrip(" "))


def fail(message: str) -> None:
    print(f"add_covers: {message}", file=sys.stderr)
    sys.exit(1)


def catalogue_order(root: Path) -> dict[str, int]:
    """The position of each catalogue id: the parts in manifest order, the rows in file order."""
    manifest = (root / CATALOGUE_MANIFEST).read_text(encoding="utf-8")
    order: dict[str, int] = {}
    for part in MANIFEST_PART.findall(manifest):
        for row_id in CATALOGUE_ID.findall((root / "languages/en" / part).read_text(encoding="utf-8")):
            if row_id in order:
                fail(f"catalogue id {row_id} is given twice")
            order[row_id] = len(order)
    if not order:
        fail("the manifest names no catalogue rows")
    return order


def read_proposal(path: Path, order: dict[str, int]) -> tuple[dict[tuple[str, str], list[str]], int, int]:
    """The ids of each construction, in catalogue order; the rows of the proposal and the rows with a construction."""
    targets: dict[tuple[str, str], list[str]] = {}
    rows = 0
    with_construction = 0
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != COLUMNS:
            fail(f"{path}:{number}: {len(fields)} columns, not {COLUMNS}")
        row_id, _level, _example, count_text, listed = fields
        rows += 1
        if row_id not in order:
            fail(f"{path}:{number}: {row_id} is no catalogue row")
        if not count_text.isdigit():
            fail(f"{path}:{number}: the count {count_text!r} is no number")
        names = [entry for entry in listed.split(",") if entry] if listed else []
        if len(names) != int(count_text):
            fail(f"{path}:{number}: count {count_text} but {len(names)} constructions listed")
        if names:
            with_construction += 1
        for entry in names:
            file_name, sep, name = entry.partition(":")
            if not sep or not file_name.endswith(".ron") or not name:
                fail(f"{path}:{number}: {entry!r} is not file:name")
            targets.setdefault((file_name, name), []).append(row_id)
    for key, ids in targets.items():
        targets[key] = sorted(set(ids), key=order.__getitem__)
    return targets, rows, with_construction


def edit_file(root: Path, file_name: str, wanted: dict[str, list[str]]) -> tuple[list[str], int]:
    """The new text of one construction file, and the number of blocks changed. Nothing is written here."""
    path = root / CONSTRUCTIONS_DIR / file_name
    if not path.is_file():
        fail(f"{path} does not exist")
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    inserts: list[tuple[int, str]] = []
    found: dict[str, int] = {}
    for start, line in enumerate(lines):
        opened = BLOCK_OPEN.match(line.rstrip("\n"))
        if not opened:
            continue
        block_indent = len(opened.group(1))
        close = next(
            (k for k in range(start + 1, len(lines)) if re.fullmatch(rf"\s{{{block_indent}}}\),?\s*", lines[k].rstrip("\n")) and indent_of(lines[k]) == block_indent),
            None,
        )
        if close is None:
            fail(f"{path}:{start + 1}: the block is not closed")
        field_indent = indent_of(lines[start + 1])
        fields = [k for k in range(start + 1, close) if lines[k].strip() and indent_of(lines[k]) == field_indent]
        name_at = None
        for k in fields:
            match = NAME_LINE.match(lines[k].rstrip("\r\n"))
            if match and match.group(2) in wanted:
                name_at = k
                break
        if name_at is None:
            continue
        name = NAME_LINE.match(lines[name_at].rstrip("\r\n")).group(2)
        if opened.group(2) != "Construction":
            fail(f"{path}:{name_at + 1}: {name} is a {opened.group(2)}, not a construction")
        if name in found:
            fail(f"{path}:{name_at + 1}: construction {name} is written twice")
        found[name] = name_at + 1
        for k in fields:
            if COVERS_LINE.match(lines[k]):
                fail(f"{path}:{k + 1}: construction {name} has covers already; the script ran before")
        anchor = name_at
        for k in fields:
            if LEVEL_LINE.match(lines[k]):
                anchor = k
        ids = ", ".join(f'"{row_id}"' for row_id in wanted[name])
        inserts.append((anchor + 1, f"{' ' * field_indent}covers: [{ids}],\n"))
    missing = sorted(set(wanted) - set(found))
    if missing:
        fail(f"{path}: no construction block for {', '.join(missing)}")
    text = lines[:]
    for position, new_line in sorted(inserts, reverse=True):
        if position > 0 and not text[position - 1].endswith("\n"):
            text[position - 1] += "\n"
        text.insert(position, new_line)
    return text, len(inserts)


def main() -> None:
    parser = argparse.ArgumentParser(description="Adds covers to the constructions the proposal names.")
    parser.add_argument("--root", default=".", help="the checkout root")
    parser.add_argument("--proposal", required=True, help="the proposal TSV, one line per catalogue row")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    proposal = Path(args.proposal).resolve()
    if not proposal.is_file():
        print(f"add_covers: {proposal} does not exist", file=sys.stderr)
        sys.exit(2)

    order = catalogue_order(root)
    targets, rows, with_construction = read_proposal(proposal, order)
    by_file: dict[str, dict[str, list[str]]] = {}
    for (file_name, name), ids in targets.items():
        by_file.setdefault(file_name, {})[name] = ids

    # Every file is checked and built before the first write.
    edited: dict[str, list[str]] = {}
    blocks = 0
    ids_written = 0
    for file_name in sorted(by_file):
        text, changed = edit_file(root, file_name, by_file[file_name])
        edited[file_name] = text
        blocks += changed
        ids_written += sum(len(ids) for ids in by_file[file_name].values())

    too_long = []
    for file_name, text in sorted(edited.items()):
        (root / CONSTRUCTIONS_DIR / file_name).write_text("".join(text), encoding="utf-8", newline="\n")
        if len(text) > MAX_LINES:
            too_long.append(f"{file_name} {len(text)}")

    print(f"blocks changed: {blocks}")
    print(f"ids written: {ids_written}")
    print(f"catalogue rows with a construction: {with_construction} of {rows}")
    for item in too_long:
        print(f"over {MAX_LINES} lines: {item}")


if __name__ == "__main__":
    main()
