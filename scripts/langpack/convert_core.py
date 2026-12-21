"""Writes the word tables of crates/lingua/src/english/lexicon.rs as RON data, then proves them equal.

The reader understands exactly the layout of that file: the helper calls of LEX (noun, mass, human,
verb, with .alt, .alt_pl and .root) and the constant lists FUNCTION, ONES, UNITS, TIME_UNITS and
QUALITY_WORDS. Anything else stops the run with the file and the line.

Outputs, under --out:
  lexicon/core.ron     the table LEX, one row a line, in table order
  function/lists.ron   the constant word lists, and the lists of pairs

Proof: both files are read back, the lines the engine's dump has for these tables are rebuilt from
them and compared with the dump (--dump). The read-back must also equal what the Rust source gave.
Exit 1 on any difference or any error.

Usage:
  python -I -B scripts/langpack/convert_core.py --root . --out languages/en --dump <tables.txt> [--proof <file>]
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

RUST_SOURCE = "crates/lingua/src/english/lexicon.rs"
CORE_COMMENT = (
    "// The words of the concepts of the game (crates/lingua/src/english/lexicon.rs, LEX). "
    "The first spelling of a form is the one said."
)
CORE_ENABLE = "#![enable(implicit_some, unwrap_variant_newtypes)]"
LISTS_COMMENT = (
    "// The constant word lists of the English lexicon (crates/lingua/src/english/lexicon.rs), "
    "every item in source order. A list of pairs keeps the second item as the variant name."
)
DUMP_TABLES = ("LEX", "FUNCTION", "ONES", "UNITS", "TIME_UNITS", "QUALITY_WORDS")
WORDS_PER_LINE = 8

TOKEN = re.compile(r'\s*(?:("(?:[^"\\]|\\.)*")|(::)|([A-Za-z_]\w*)|([\[\](),.;&=]))')
RON_TOKEN = re.compile(r'\s+|//[^\n]*|#!\[[^\]]*\]|("(?:[^"\\]|\\.)*")|([A-Za-z_]\w*)|([(),\[\]:])')


class ReadError(Exception):
    """A line of the Rust source that the reader does not understand."""

    def __init__(self, line: int, message: str) -> None:
        super().__init__(f"{RUST_SOURCE}:{line}: {message}")


@dataclass
class Lex:
    """One entry of LEX, as the Rust helpers build it. `w` always has five spellings."""

    concept: str
    verb: bool
    w: list[str]
    alt: list[str] = field(default_factory=list)
    alt_pl: list[str] = field(default_factory=list)
    gen: str | None = None
    mass: bool = False
    person: bool = False


def unescape(text: str) -> str:
    return re.sub(r"\\(.)", r"\1", text)


def quote(text: str) -> str:
    """A string as Rust's Debug and RON write the words here."""
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def debug_list(items: list[str]) -> str:
    return "[" + ", ".join(quote(x) for x in items) + "]"


# ---- reader of the Rust source -------------------------------------------------------------------

def tokenize(text: str, line: int) -> list[tuple[str, str, int]]:
    tokens: list[tuple[str, str, int]] = []
    text = text.rstrip()
    pos = 0
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if m is None or m.end() == pos:
            raise ReadError(line, f"not understood: {text[pos:].strip()!r}")
        pos = m.end()
        if m.group(1) is not None:
            tokens.append(("str", unescape(m.group(1)[1:-1]), line))
        elif m.group(2):
            tokens.append(("::", "::", line))
        elif m.group(3):
            tokens.append(("id", m.group(3), line))
        else:
            tokens.append((m.group(4), m.group(4), line))
    return tokens


class Stream:
    """The tokens of one statement, read in order."""

    def __init__(self, tokens: list[tuple[str, str, int]], line: int) -> None:
        self.tokens = tokens
        self.pos = 0
        self.line = line

    def peek(self) -> str | None:
        return self.tokens[self.pos][0] if self.pos < len(self.tokens) else None

    def take(self, kind: str | None = None) -> tuple[str, str, int]:
        if self.pos >= len(self.tokens):
            raise ReadError(self.line, "the statement ends early")
        tok = self.tokens[self.pos]
        if kind is not None and tok[0] != kind:
            raise ReadError(tok[2], f"expected {kind!r}, found {tok[1]!r}")
        self.pos += 1
        return tok

    def ident(self) -> str:
        return self.take("id")[1]

    def done(self) -> bool:
        return self.pos >= len(self.tokens)

    def string_list(self) -> list[str]:
        """`["a", "b"]`, with an optional `&` before it."""
        if self.peek() == "&":
            self.take("&")
        self.take("[")
        items: list[str] = []
        while self.peek() != "]":
            items.append(self.take("str")[1])
            if self.peek() == ",":
                self.take(",")
            elif self.peek() != "]":
                raise ReadError(self.line, "expected ',' or ']' in a list")
        self.take("]")
        return items


def parse_arg(s: Stream) -> tuple[str, object]:
    """One argument of a helper call: ("s", text), ("l", list), ("i", name) or ("some", name)."""
    kind = s.peek()
    if kind == "str":
        return ("s", s.take()[1])
    if kind in ("&", "["):
        return ("l", s.string_list())
    name = s.ident()
    if name == "Some":
        s.take("(")
        inner = s.ident()
        s.take(")")
        return ("some", inner)
    return ("i", name)


def parse_call_args(s: Stream) -> list[tuple[str, object]]:
    s.take("(")
    args: list[tuple[str, object]] = []
    while s.peek() != ")":
        args.append(parse_arg(s))
        if s.peek() == ",":
            s.take(",")
        elif s.peek() != ")":
            raise ReadError(s.line, "expected ',' or ')' in a call")
    s.take(")")
    return args


def parse_row(text: str, line: int) -> Lex:
    """One row of LEX: a helper call, then any of .alt(..), .alt_pl(..), .root(), then a comma."""
    s = Stream(tokenize(text, line), line)
    helper = s.ident()
    a = parse_call_args(s)
    kinds = [k for k, _ in a]
    if helper == "noun" and kinds == ["i", "s", "s", "i"]:
        row = Lex(str(a[0][1]), False, [str(a[1][1]), str(a[2][1]), "", "", ""], gen=str(a[3][1]))
    elif helper == "mass" and kinds == ["i", "s", "i"]:
        row = Lex(str(a[0][1]), False, [str(a[1][1])] * 2 + ["", "", ""], gen=str(a[2][1]), mass=True)
    elif helper == "human" and kinds == ["i", "s", "s"]:
        row = Lex(str(a[0][1]), False, [str(a[1][1]), str(a[2][1]), "", "", ""], gen="Person", person=True)
    elif helper == "verb" and kinds[:2] == ["i", "l"] and len(kinds) == 3 and kinds[2] in ("i", "some"):
        forms = a[1][1]
        if not isinstance(forms, list) or len(forms) != 5:
            raise ReadError(line, "a verb has five spellings")
        if a[2] == ("i", "None"):
            gen = None
        elif a[2][0] == "some":
            gen = str(a[2][1])
        else:
            raise ReadError(line, "the general concept of a verb is None or Some(..)")
        row = Lex(str(a[0][1]), True, [str(x) for x in forms], gen=gen)
    else:
        raise ReadError(line, f"helper call not understood: {helper}")
    while s.peek() == ".":
        s.take(".")
        name = s.ident()
        s.take("(")
        if name == "root":
            row.gen = None
        elif name == "alt":
            row.alt = s.string_list()
        elif name == "alt_pl":
            row.alt_pl = s.string_list()
        else:
            raise ReadError(line, f"method not understood: {name}")
        s.take(")")
    s.take(",")
    if not s.done():
        raise ReadError(line, "text after the comma of the row")
    return row


def find_line(lines: list[str], pattern: str) -> int:
    rx = re.compile(pattern)
    for index, line in enumerate(lines):
        if rx.match(line):
            return index
    raise ReadError(0, f"missing declaration: {pattern}")


def read_lex(lines: list[str]) -> list[Lex]:
    start = find_line(lines, r"pub const LEX: &\[Lex\] = &\[\s*$")
    rows: list[Lex] = []
    for index in range(start + 1, len(lines)):
        text = lines[index].strip()
        if text == "];":
            return rows
        if text and not text.startswith("//"):
            rows.append(parse_row(text, index + 1))
    raise ReadError(start + 1, "the table LEX has no ];")


def parse_items(s: Stream) -> list:
    """Items of a list: plain strings, or pairs (word, variant name without its path)."""
    if s.peek() == "&":
        s.take("&")
    s.take("[")
    items: list = []
    while s.peek() != "]":
        if s.peek() == "str":
            items.append(s.take()[1])
        else:
            s.take("(")
            word = s.take("str")[1]
            s.take(",")
            names = [s.ident()]
            while s.peek() == "::":
                s.take("::")
                names.append(s.ident())
            s.take(")")
            items.append((word, names[-1]))
        if s.peek() == ",":
            s.take(",")
        elif s.peek() != "]":
            raise ReadError(s.line, "expected ',' or ']' in a list")
    s.take("]")
    s.take(";")
    if not s.done():
        raise ReadError(s.line, "text after the end of a list")
    return items


def read_const(lines: list[str], pattern: str) -> list:
    """A constant list, from its declaration to its `];`. Full-line comments are skipped."""
    start = find_line(lines, pattern)
    line_no = start + 1
    tokens = tokenize(lines[start].split("=", 1)[1], line_no)
    index = start
    while not tokens or tokens[-1][0] != ";":
        index += 1
        if index >= len(lines):
            raise ReadError(line_no, "the constant has no ];")
        text = lines[index].strip()
        if text and not text.startswith("//"):
            tokens += tokenize(text, index + 1)
    return parse_items(Stream(tokens, line_no))


def read_source(path: Path) -> tuple[list[Lex], list[tuple[str, list]], list[tuple[str, list]]]:
    lines = path.read_text(encoding="utf-8").splitlines()
    lex = read_lex(lines)
    words = [
        ("FUNCTION", read_const(lines, r"pub\(super\) const FUNCTION: &\[&str\] = ")),
        ("ONES", read_const(lines, r"pub\(super\) const ONES: \[&str; 20\] = ")),
        ("UNITS", read_const(lines, r"pub const UNITS: ")),
    ]
    pairs = [
        ("QUALITY_WORDS", read_const(lines, r"pub const QUALITY_WORDS: ")),
        ("TIME_UNITS", read_const(lines, r"pub const TIME_UNITS: ")),
    ]
    if len(words[1][1]) != 20 or not all(isinstance(x, str) for _, items in words for x in items):
        raise ReadError(0, "the word lists are not lists of strings of the expected size")
    if not all(isinstance(x, tuple) for _, items in pairs for x in items):
        raise ReadError(0, "the pair lists are not lists of pairs")
    return lex, words, pairs


# ---- writers of the RON files --------------------------------------------------------------------

def core_text(rows: list[Lex]) -> str:
    out = [CORE_COMMENT, CORE_ENABLE, "", "Core(rows: ["]
    for row in rows:
        forms = list(row.w)
        while forms and forms[-1] == "":
            forms.pop()
        fields = [f"concept: {quote(row.concept)}"]
        if row.verb:
            fields.append("verb: true")
        fields.append(f"forms: {debug_list(forms)}")
        if row.alt:
            fields.append(f"alt: {debug_list(row.alt)}")
        if row.alt_pl:
            fields.append(f"alt_pl: {debug_list(row.alt_pl)}")
        if row.gen is not None:
            fields.append(f"gen: {quote(row.gen)}")
        if row.mass:
            fields.append("mass: true")
        if row.person:
            fields.append("person: true")
        out.append("    (" + ", ".join(fields) + "),")
    out.append("])")
    return "\n".join(out) + "\n"


def lists_text(words: list[tuple[str, list]], pairs: list[tuple[str, list]]) -> str:
    out = [LISTS_COMMENT, "Lists(", "    words: ["]
    for name, items in words:
        out.append(f"        (name: {quote(name)}, words: [")
        for start in range(0, len(items), WORDS_PER_LINE):
            chunk = items[start:start + WORDS_PER_LINE]
            out.append("            " + ", ".join(quote(w) for w in chunk) + ",")
        out.append("        ]),")
    out.append("    ],")
    out.append("    pairs: [")
    for name, items in pairs:
        out.append(f"        (name: {quote(name)}, rows: [")
        for word, variant in items:
            out.append(f"            ({quote(word)}, {quote(variant)}),")
        out.append("        ]),")
    out.append("    ],")
    out.append(")")
    return "\n".join(out) + "\n"


# ---- reader of the RON files written above -------------------------------------------------------

class RonReader:
    """Reads the subset of RON that the two files use: structs, tuples, lists, strings and bools."""

    def __init__(self, text: str) -> None:
        self.tokens: list[tuple[str, str]] = []
        pos = 0
        while pos < len(text):
            m = RON_TOKEN.match(text, pos)
            if m is None:
                raise ValueError(f"RON not understood at offset {pos}: {text[pos:pos + 30]!r}")
            pos = m.end()
            if m.group(1) is not None:
                self.tokens.append(("str", unescape(m.group(1)[1:-1])))
            elif m.group(2) is not None:
                self.tokens.append(("id", m.group(2)))
            elif m.group(3) is not None:
                self.tokens.append((m.group(3), m.group(3)))
        self.pos = 0

    def kind(self) -> str | None:
        return self.tokens[self.pos][0] if self.pos < len(self.tokens) else None

    def advance(self, expected: str) -> None:
        if self.kind() != expected:
            raise ValueError(f"RON: expected {expected!r}, found {self.kind()!r}")
        self.pos += 1

    def skip_comma(self) -> None:
        if self.kind() == ",":
            self.pos += 1

    def value(self):
        kind = self.kind()
        if kind == "str":
            self.pos += 1
            return self.tokens[self.pos - 1][1]
        if kind == "id":
            word = self.tokens[self.pos][1]
            self.pos += 1
            if word in ("true", "false"):
                return word == "true"
            return self.group()  # the struct name, then its group
        if kind == "(":
            return self.group()
        if kind == "[":
            self.pos += 1
            items = []
            while self.kind() != "]":
                items.append(self.value())
                self.skip_comma()
            self.pos += 1
            return items
        raise ValueError(f"RON: a value cannot start with {kind!r}")

    def group(self):
        self.advance("(")
        named = self.kind() == "id" and self.pos + 1 < len(self.tokens) and self.tokens[self.pos + 1][0] == ":"
        if named:
            fields: dict = {}
            while self.kind() != ")":
                key = self.tokens[self.pos][1]
                self.advance("id")
                self.advance(":")
                fields[key] = self.value()
                self.skip_comma()
            self.pos += 1
            return fields
        items = []
        while self.kind() != ")":
            items.append(self.value())
            self.skip_comma()
        self.pos += 1
        return tuple(items)


def read_ron(text: str):
    reader = RonReader(text)
    value = reader.value()
    if reader.pos != len(reader.tokens):
        raise ValueError("RON: text after the top-level value")
    return value


def lex_from_ron(d: dict) -> Lex:
    forms = list(d["forms"])
    if not 1 <= len(forms) <= 5:
        raise ValueError(f"RON: a row of {d['concept']} has {len(forms)} forms")
    return Lex(
        concept=d["concept"],
        verb=d.get("verb", False),
        w=forms + [""] * (5 - len(forms)),
        alt=d.get("alt", []),
        alt_pl=d.get("alt_pl", []),
        gen=d.get("gen"),
        mass=d.get("mass", False),
        person=d.get("person", False),
    )


# ---- the lines the engine's dump has for these tables --------------------------------------------

def lex_line(row: Lex) -> str:
    gen = f"Some({row.gen})" if row.gen is not None else "None"
    return "\t".join([
        "LEX", row.concept, str(row.verb).lower(), debug_list(row.w), debug_list(row.alt),
        debug_list(row.alt_pl), gen, str(row.mass).lower(), str(row.person).lower(),
    ])


def list_lines(name: str, items: list) -> list[str]:
    if name in ("FUNCTION", "ONES"):
        return [f"{name}\t{w}" for w in items]
    if name == "UNITS":
        return [f"UNITS\t{quote(w)}" for w in items]
    if name == "TIME_UNITS":
        return [f"TIME_UNITS\t{quote(w)}\t{v}" for w, v in items]
    return [f"{name}\t{w}\t{v}" for w, v in items]  # QUALITY_WORDS


def compare(ours: list[str], theirs: list[str]) -> list[tuple[int, str | None, str | None]]:
    bad = []
    for i in range(max(len(ours), len(theirs))):
        a = ours[i] if i < len(ours) else None
        b = theirs[i] if i < len(theirs) else None
        if a != b:
            bad.append((i + 1, a, b))
    return bad


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Convert the lexicon tables of lexicon.rs to RON and prove them equal.")
    parser.add_argument("--root", required=True, type=Path, help="the checkout root")
    parser.add_argument("--out", required=True, type=Path, help="the language folder, e.g. languages/en")
    parser.add_argument("--dump", required=True, type=Path, help="the engine dump of the tables (tables.txt)")
    parser.add_argument("--proof", type=Path, help="optional file for the lines rebuilt from the RON files")
    args = parser.parse_args(argv)

    try:
        lex, words, pairs = read_source(args.root / RUST_SOURCE)
    except ReadError as err:
        print(f"error: {err}", file=sys.stderr)
        return 1

    core_path = args.out / "lexicon" / "core.ron"
    lists_path = args.out / "function" / "lists.ron"
    core_path.parent.mkdir(parents=True, exist_ok=True)
    lists_path.parent.mkdir(parents=True, exist_ok=True)
    core_path.write_text(core_text(lex), encoding="utf-8", newline="\n")
    lists_path.write_text(lists_text(words, pairs), encoding="utf-8", newline="\n")

    back_lex = [lex_from_ron(d) for d in read_ron(core_path.read_text(encoding="utf-8"))["rows"]]
    back_lists = read_ron(lists_path.read_text(encoding="utf-8"))
    back_words = [(d["name"], d["words"]) for d in back_lists["words"]]
    back_pairs = [(d["name"], [tuple(r) for r in d["rows"]]) for d in back_lists["pairs"]]
    same_as_source = back_lex == lex and back_words == words and back_pairs == pairs

    ours: dict[str, list[str]] = {"LEX": [lex_line(r) for r in back_lex]}
    for name, items in back_words + back_pairs:
        ours[name] = list_lines(name, items)

    dump: dict[str, list[str]] = {name: [] for name in DUMP_TABLES}
    for line in args.dump.read_text(encoding="utf-8").splitlines():
        head = line.split("\t", 1)[0]
        if head in dump:
            dump[head].append(line)

    total_bad = 0
    for name in DUMP_TABLES:
        bad = compare(ours[name], dump[name])
        total_bad += len(bad)
        print(f"{name}: rebuilt {len(ours[name])}, dump {len(dump[name])}, differing {len(bad)}")
        for index, a, b in bad[:5]:
            print(f"  line {index}: rebuilt {a!r} / dump {b!r}")

    if args.proof is not None:
        args.proof.parent.mkdir(parents=True, exist_ok=True)
        proof_lines = [line for name in DUMP_TABLES for line in ours[name]]
        args.proof.write_text("\n".join(proof_lines) + "\n", encoding="utf-8", newline="\n")

    print(f"rows of LEX: {len(back_lex)} (source {len(lex)}); lists: {len(back_words)}; pair lists: {len(back_pairs)}")
    print(f"items: FUNCTION {len(words[0][1])}, ONES {len(words[1][1])}, UNITS {len(words[2][1])}, "
          f"QUALITY_WORDS {len(pairs[0][1])}, TIME_UNITS {len(pairs[1][1])}")
    print(f"RON read-back equal to the Rust source: {same_as_source}")
    print(f"differing lines in total: {total_bad}")
    print(f"written: {core_path} ({len(core_path.read_text(encoding='utf-8').splitlines())} lines), "
          f"{lists_path} ({len(lists_path.read_text(encoding='utf-8').splitlines())} lines)")
    return 0 if total_bad == 0 and same_as_source else 1


if __name__ == "__main__":
    sys.exit(main())
