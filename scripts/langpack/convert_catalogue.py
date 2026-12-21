"""Turns the catalogue of constructions into RON and proposes which constructions cover each row.

The catalogue is docs/lingua-constructions.tsv: what English a learner meets, by level. This script:

1. writes one RON file per level (split in parts if a level grows past the line limit), rows in TSV order;
2. reads the RON back with a small reader for the subset it writes, and checks that the rows are the TSV rows
   (all seven columns, in order) and that the ids are unique;
3. writes a proposal: for each row, the constructions of languages/en/constructions/*.ron whose examples
   contain the row's example (compared after lower case, surrounding spaces and a final . ? ! are dropped).

Usage, from the checkout root:
    python -I -B scripts/langpack/convert_catalogue.py --root . --out languages/en/catalogue --proposal <file>

Python 3.11+, standard library only. Exit 1 when a check fails. Nothing here reads the RON for the engine yet.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

TSV_PATH = "docs/lingua-constructions.tsv"
CONSTRUCTIONS_DIR = "languages/en/constructions"
COLUMNS = ["level", "area", "construction", "example", "read", "written", "composed"]
MARKS = ["read", "written", "composed"]
# Lines of a RON file other than its rows are five; a limit of 500 rows keeps each file well under 600 lines.
MAX_ROWS_PER_FILE = 500
HEADER_LINE = "#![enable(implicit_some, unwrap_variant_newtypes)]"

_TOKEN_IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


@dataclass
class Row:
    level: str
    area: str
    name: str
    example: str
    marks: dict = field(default_factory=dict)
    id: str = ""

    def columns(self) -> list[str]:
        return [
            self.level,
            self.area,
            self.name,
            self.example,
            self.marks.get("read", ""),
            self.marks.get("written", ""),
            self.marks.get("composed", ""),
        ]


def slug(text: str) -> str:
    """Lower case, and every run of characters outside a-z0-9 becomes one hyphen."""
    return re.sub(r"[^a-z0-9]+", "-", text.lower())


def make_id(level: str, area: str, name: str) -> str:
    return f"{slug(level)}.{slug(area)}.{slug(name)}"


def ron_string(text: str) -> str:
    escaped = text.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def read_tsv(root: Path) -> list[Row]:
    path = root / TSV_PATH
    lines = path.read_text(encoding="utf-8").replace("\r\n", "\n").split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if not lines or lines[0].split("\t") != COLUMNS:
        raise SystemExit(f"{path}: the header is not {'  '.join(COLUMNS)}")
    rows: list[Row] = []
    for number, line in enumerate(lines[1:], start=2):
        cells = line.split("\t")
        if len(cells) != len(COLUMNS):
            raise SystemExit(f"{path}:{number}: {len(cells)} cells, expected {len(COLUMNS)}")
        level, area, name, example, read, written, composed = cells
        marks = {k: v for k, v in zip(MARKS, [read, written, composed]) if v != ""}
        row = Row(level=level, area=area, name=name, example=example, marks=marks)
        row.id = make_id(level, area, name)
        rows.append(row)
    return rows


def assign_unique_ids(rows: list[Row]) -> None:
    """A second row with the same id gets -2, a third -3, and so on."""
    seen: dict[str, int] = {}
    for row in rows:
        base = row.id
        count = seen.get(base, 0) + 1
        seen[base] = count
        row.id = base if count == 1 else f"{base}-{count}"


def render_row(row: Row) -> str:
    fields = [f"id: {ron_string(row.id)}"]
    fields.append(f"level: {ron_string(row.level)}")
    fields.append(f"area: {ron_string(row.area)}")
    fields.append(f"name: {ron_string(row.name)}")
    fields.append(f"example: {ron_string(row.example)}")
    for mark in MARKS:
        if mark in row.marks:
            fields.append(f"{mark}: {ron_string(row.marks[mark])}")
    return "    (" + ", ".join(fields) + "),"


def render_file(level: str, part: tuple[int, int] | None, rows: list[Row]) -> str:
    where = f"level {level}" if part is None else f"level {level}, part {part[0]} of {part[1]}"
    lines = [
        f"// The catalogue of constructions, {where} (docs/lingua-constructions.tsv): "
        "what a learner meets, and what the engine does with it.",
        HEADER_LINE,
        "",
        "Catalogue(rows: [",
    ]
    lines.extend(render_row(row) for row in rows)
    lines.append("])")
    return "\n".join(lines) + "\n"


def write_catalogue(rows: list[Row], out: Path) -> list[Path]:
    out.mkdir(parents=True, exist_ok=True)
    for stale in out.glob("*.ron"):
        if re.fullmatch(r"[a-z0-9-]+\.ron", stale.name):
            stale.unlink()
    # Levels in the order they first appear; the TSV keeps each level in one block.
    by_level: dict[str, list[Row]] = {}
    for row in rows:
        by_level.setdefault(row.level, []).append(row)
    written: list[Path] = []
    for level, level_rows in by_level.items():
        stem = slug(level)
        chunks = [level_rows[i : i + MAX_ROWS_PER_FILE] for i in range(0, len(level_rows), MAX_ROWS_PER_FILE)]
        for index, chunk in enumerate(chunks, start=1):
            if len(chunks) == 1:
                name, part = f"{stem}.ron", None
            else:
                name, part = f"{stem}-{index}.ron", (index, len(chunks))
            path = out / name
            path.write_text(render_file(level, part, chunk), encoding="utf-8", newline="\n")
            written.append(path)
    return written


# --- reading the RON back: a reader for the subset this script writes -------------------------


def _tokenize(text: str) -> list[tuple[str, str]]:
    tokens: list[tuple[str, str]] = []
    i = 0
    while i < len(text):
        ch = text[i]
        if ch.isspace():
            i += 1
        elif text.startswith("//", i) or text.startswith("#!", i):
            end = text.find("\n", i)
            i = len(text) if end < 0 else end
        elif ch == '"':
            chars: list[str] = []
            j = i + 1
            while True:
                if j >= len(text):
                    raise ValueError("unterminated string")
                if text[j] == "\\":
                    chars.append(text[j + 1])
                    j += 2
                elif text[j] == '"':
                    break
                else:
                    chars.append(text[j])
                    j += 1
            tokens.append(("str", "".join(chars)))
            i = j + 1
        else:
            match = _TOKEN_IDENT.match(text, i)
            if match:
                tokens.append(("ident", match.group(0)))
                i = match.end()
            else:
                # Any other character is a punctuation token; the readers check the ones they need.
                tokens.append(("punct", ch))
                i += 1
    return tokens


class _Reader:
    def __init__(self, tokens: list[tuple[str, str]]) -> None:
        self.tokens = tokens
        self.pos = 0

    def peek(self) -> tuple[str, str] | None:
        return self.tokens[self.pos] if self.pos < len(self.tokens) else None

    def take(self, kind: str, value: str | None = None) -> str:
        token = self.peek()
        if token is None or token[0] != kind or (value is not None and token[1] != value):
            raise ValueError(f"expected {value or kind} at token {self.pos}, found {token}")
        self.pos += 1
        return token[1]


def read_catalogue(text: str) -> list[dict[str, str]]:
    body = "\n".join(line for line in text.split("\n") if not line.startswith("#!"))
    reader = _Reader(_tokenize(body))
    reader.take("ident", "Catalogue")
    reader.take("punct", "(")
    reader.take("ident", "rows")
    reader.take("punct", ":")
    reader.take("punct", "[")
    rows: list[dict[str, str]] = []
    while reader.peek() != ("punct", "]"):
        reader.take("punct", "(")
        fields: dict[str, str] = {}
        while reader.peek() != ("punct", ")"):
            key = reader.take("ident")
            reader.take("punct", ":")
            if key in fields:
                raise ValueError(f"field {key} given twice")
            fields[key] = reader.take("str")
            if reader.peek() == ("punct", ","):
                reader.take("punct", ",")
        reader.take("punct", ")")
        if reader.peek() == ("punct", ","):
            reader.take("punct", ",")
        rows.append(fields)
    reader.take("punct", "]")
    reader.take("punct", ")")
    if reader.peek() is not None:
        raise ValueError("text after the end of Catalogue")
    return rows


def check(out: Path, rows: list[Row]) -> list[str]:
    """Reads every written file back and returns the problems found (none when all is well)."""
    problems: list[str] = []
    read_rows: list[dict[str, str]] = []
    # Files are read in the order of levels, the order the TSV has them.
    level_order: list[str] = []
    for row in rows:
        if row.level not in level_order:
            level_order.append(row.level)
    for level in level_order:
        stem = slug(level)
        parts = sorted(out.glob(f"{stem}.ron")) + sorted(out.glob(f"{stem}-*.ron"))
        for path in parts:
            try:
                read_rows.extend(read_catalogue(path.read_text(encoding="utf-8")))
            except ValueError as error:
                problems.append(f"{path.name}: {error}")
    if len(read_rows) != len(rows):
        problems.append(f"{len(read_rows)} rows read back, {len(rows)} in the TSV")
    for index, (got, want) in enumerate(zip(read_rows, rows), start=1):
        columns = [
            got.get("level", ""),
            got.get("area", ""),
            got.get("name", ""),
            got.get("example", ""),
            got.get("read", ""),
            got.get("written", ""),
            got.get("composed", ""),
        ]
        if columns != want.columns():
            problems.append(f"row {index} ({want.id}): read back {columns}, TSV has {want.columns()}")
        if got.get("id") != want.id:
            problems.append(f"row {index}: id {got.get('id')!r}, expected {want.id!r}")
    ids = [row.id for row in rows]
    duplicates = sorted({i for i in ids if ids.count(i) > 1})
    if duplicates:
        problems.append(f"duplicate ids: {duplicates}")
    return problems


# --- the proposal: which constructions have the row's example ---------------------------------


def normal_example(text: str) -> str:
    text = text.strip().lower()
    if text and text[-1] in ".?!":
        text = text[:-1]
    return text.strip()


def read_constructions(path: Path) -> list[tuple[str, list[str]]]:
    """Returns (construction name, examples) for each Construction(...) of a file."""
    tokens = _tokenize(path.read_text(encoding="utf-8"))
    found: list[tuple[str, list[str]]] = []
    i = 0
    while i < len(tokens):
        if tokens[i] == ("ident", "Construction") and i + 1 < len(tokens) and tokens[i + 1] == ("punct", "("):
            name = ""
            examples: list[str] = []
            depth = 0
            j = i + 1
            while j < len(tokens):
                token = tokens[j]
                if token == ("punct", "(") or token == ("punct", "["):
                    depth += 1
                elif token == ("punct", ")") or token == ("punct", "]"):
                    depth -= 1
                    if depth == 0:
                        break
                elif depth == 1 and token == ("ident", "name") and tokens[j + 1] == ("punct", ":"):
                    name = tokens[j + 2][1]
                elif depth == 1 and token == ("ident", "examples") and tokens[j + 1] == ("punct", ":"):
                    k = j + 3  # after the "["
                    while k < len(tokens) and tokens[k] != ("punct", "]"):
                        if tokens[k][0] == "str":
                            examples.append(tokens[k][1])
                        k += 1
                j += 1
            found.append((name, examples))
            i = j
        i += 1
    return found


def propose(root: Path, rows: list[Row]) -> list[str]:
    index: dict[str, list[str]] = {}
    for path in sorted((root / CONSTRUCTIONS_DIR).glob("*.ron")):
        for name, examples in read_constructions(path):
            for example in examples:
                matches = index.setdefault(normal_example(example), [])
                reference = f"{path.name}:{name}"
                if reference not in matches:
                    matches.append(reference)
    lines: list[str] = []
    counts: list[int] = []
    levels: dict[str, list[int]] = {}
    for row in rows:
        matches = index.get(normal_example(row.example), [])
        counts.append(len(matches))
        levels.setdefault(row.level, []).append(len(matches))
        lines.append("\t".join([row.id, row.level, row.example, str(len(matches)), ",".join(matches)]))
    lines.append(f"# rows {len(rows)}")
    lines.append(f"# one match {sum(1 for c in counts if c == 1)}")
    lines.append(f"# several matches {sum(1 for c in counts if c > 1)}")
    lines.append(f"# none {sum(1 for c in counts if c == 0)}")
    for level, level_counts in levels.items():
        lines.append(
            f"# level {level} rows {len(level_counts)} one {sum(1 for c in level_counts if c == 1)} "
            f"several {sum(1 for c in level_counts if c > 1)} none {sum(1 for c in level_counts if c == 0)}"
        )
    return lines


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--root", type=Path, required=True, help="the checkout root")
    parser.add_argument("--out", type=Path, required=True, help="the folder for the RON files (relative to root)")
    parser.add_argument("--proposal", type=Path, required=True, help="the file for the proposal of covers")
    args = parser.parse_args(argv)
    root = args.root.resolve()
    out = args.out if args.out.is_absolute() else root / args.out

    rows = read_tsv(root)
    assign_unique_ids(rows)
    written = write_catalogue(rows, out)
    problems = check(out, rows)
    if problems:
        for problem in problems:
            print(f"check failed: {problem}", file=sys.stderr)
        return 1

    proposal_lines = propose(root, rows)
    args.proposal.parent.mkdir(parents=True, exist_ok=True)
    args.proposal.write_text("\n".join(proposal_lines) + "\n", encoding="utf-8", newline="\n")
    for path in written:
        print(f"wrote {path} ({len(path.read_text(encoding='utf-8').splitlines())} lines)")
    print(f"checked {len(rows)} rows, ids unique")
    print(f"proposal {args.proposal} ({len(rows)} rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
