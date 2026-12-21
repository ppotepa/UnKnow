#!/usr/bin/env python3
"""Convert the general word classes of the English table into RON data files.

The classes are Rust constants in crates/lingua/src/english/general/*.rs, listed in order by
CLASSES in crates/lingua/src/english/general.rs. This script reads them (one layout only; it stops
with file and line on anything else), writes general-1.ron, general-2.ron, ... with the classes in
that order, then reads those files back and compares every GENERAL_CLASS and GENERAL_WORD line with
the engine's dump of the same tables. It exits 1 on any difference.

Usage (from the repository root):
    python -I -B scripts/langpack/convert_general.py --root . --out languages/en/lexicon
"""

import argparse
import re
import sys
from pathlib import Path

DEFAULT_DUMP = "E:/uknown-lingua-evidence/langpack/baseline/dumps/tables.txt"
MAX_FILE_LINES = 560
WIDTH = 110
INDENT_WORD = " " * 12
CATS = ("Noun", "Verb", "Adj", "Adv")
GROUPS = ("verbs_a", "verbs_b", "nouns_a", "nouns_b", "nouns_c", "words_d", "words_e")
CLASS_KEYS = ("name", "cat", "concept", "reading", "plain", "own")

RUST_TOKEN = re.compile(r'"([^"\n]*)"|::|[:,\[\]()&{};=]|([A-Za-z_][A-Za-z0-9_]*)')
RON_TOKEN = re.compile(r'[ \t\r\n]+|"([^"\\\n]*)"|([A-Za-z_][A-Za-z0-9_]*)|([()\[\]:,])')


class Fail(Exception):
    """Something the script does not understand, or a difference; reported with file and line."""


def fail(path, line, message):
    raise Fail(f"{path}:{line}: {message}")


# ---------------------------------------------------------------- Rust reader

def tokenize_rust(path, text):
    """Tokens as (kind, value, line). Kinds: str, ident, punct, comment."""
    toks = []
    pos, line, n = 0, 1, len(text)
    while pos < n:
        ch = text[pos]
        if ch == "\n":
            line += 1
            pos += 1
            continue
        if ch in " \t\r":
            pos += 1
            continue
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = n if end < 0 else end
            toks.append(("comment", text[pos:end], line))
            pos = end
            continue
        m = RUST_TOKEN.match(text, pos)
        if not m:
            fail(path, line, f"unexpected character {ch!r}")
        if m.group(1) is not None:
            if "\\" in m.group(1):
                fail(path, line, "escape sequence in a string: not read by this script")
            toks.append(("str", m.group(1), line))
        elif m.group(2) is not None:
            toks.append(("ident", m.group(2), line))
        else:
            toks.append(("punct", m.group(0), line))
        pos = m.end()
    return toks


class Cursor:
    def __init__(self, path, toks):
        self.path = path
        self.toks = toks
        self.i = 0

    def peek(self):
        if self.i < len(self.toks):
            return self.toks[self.i]
        return ("eof", "", self.toks[-1][2] if self.toks else 1)

    def take(self):
        tok = self.peek()
        self.i += 1
        return tok

    def wrong(self, tok, want):
        kind, value, line = tok
        if kind == "comment":
            fail(self.path, line, f"a comment inside a constant is not read here; expected {want}")
        fail(self.path, line, f"expected {want}, found {value!r}: layout not understood")

    def punct(self, value):
        tok = self.take()
        if tok[0] != "punct" or tok[1] != value:
            self.wrong(tok, repr(value))
        return tok[2]

    def ident(self, want=None):
        tok = self.take()
        if tok[0] != "ident" or (want is not None and tok[1] != want):
            self.wrong(tok, repr(want) if want else "a name")
        return tok[1]

    def string(self):
        tok = self.take()
        if tok[0] != "str":
            self.wrong(tok, "a string")
        return tok[1]

    def at(self, value):
        tok = self.peek()
        return tok[0] == "punct" and tok[1] == value

    def comma(self):
        if self.at(","):
            self.i += 1

    def path_value(self, prefix, allowed=None):
        self.ident(prefix)
        self.punct("::")
        name = self.ident()
        if allowed is not None and name not in allowed:
            fail(self.path, self.toks[self.i - 1][2], f"{prefix}::{name} is not a known variant")
        return name

    def str_array(self):
        self.punct("&")
        self.punct("[")
        items = []
        while not self.at("]"):
            items.append(self.string())
            self.comma()
        self.punct("]")
        return items


def parse_const(c):
    """One constant from `pub(super) const NAME: Class = Class { ... };`, cursor on `pub`."""
    line = c.toks[c.i][2]
    c.ident("pub")
    c.punct("(")
    c.ident("super")
    c.punct(")")
    c.ident("const")
    name = c.ident()
    c.punct(":")
    c.ident("Class")
    c.punct("=")
    c.ident("Class")
    c.punct("{")
    fields = {}
    c.ident("name")
    c.punct(":")
    fields["name"] = c.string()
    c.punct(",")
    c.ident("cat")
    c.punct(":")
    fields["cat"] = c.path_value("Cat", CATS)
    c.punct(",")
    c.ident("concept")
    c.punct(":")
    fields["concept"] = c.string()
    c.punct(",")
    c.ident("reading")
    c.punct(":")
    tok = c.peek()
    if tok[0] == "ident" and tok[1] == "None":
        c.i += 1
        fields["reading"] = None
    else:
        c.ident("Some")
        c.punct("(")
        fields["reading"] = c.path_value("EConcept")
        c.punct(")")
    c.punct(",")
    c.ident("plain")
    c.punct(":")
    fields["plain"] = c.str_array()
    c.punct(",")
    c.ident("own")
    c.punct(":")
    c.punct("&")
    c.punct("[")
    own = []
    while not c.at("]"):
        c.punct("(")
        word = c.string()
        c.punct(",")
        concept = c.string()
        c.punct(",")
        forms = c.str_array()
        c.comma()
        c.punct(")")
        c.comma()
        own.append((word, concept, forms))
    c.punct("]")
    fields["own"] = own
    c.punct(",")
    c.punct("}")
    c.punct(";")
    fields["line"] = line
    return name, fields


def parse_group(path):
    """Every constant of one group file, by name."""
    toks = tokenize_rust(path, path.read_text(encoding="utf-8"))
    c = Cursor(path, toks)
    consts = {}
    while c.i < len(toks):
        kind, value, line = toks[c.i]
        if kind == "comment":
            c.i += 1
        elif kind == "ident" and value == "use":
            while not c.at(";"):
                c.i += 1
            c.i += 1
        elif kind == "ident" and value == "pub":
            name, fields = parse_const(c)
            if name in consts:
                fail(path, line, f"constant {name} is written twice")
            consts[name] = fields
        else:
            fail(path, line, f"{value!r} outside a constant: layout not understood")
    return consts


def parse_order(gen):
    """The entries of CLASSES in order: (group, constant name, line)."""
    text = gen.read_text(encoding="utf-8")
    head = re.search(r"pub const CLASSES: &\[Class\] = &\[\n", text)
    if head is None:
        fail(gen, 1, "no `pub const CLASSES: &[Class] = &[` list")
    first = text.count("\n", 0, head.end()) + 1
    end = text.find("\n];", head.end())
    if end < 0:
        fail(gen, first, "the CLASSES list does not end with `];`")
    out = []
    for k, raw in enumerate(text[head.end():end].split("\n")):
        line = first + k
        entry = raw.strip()
        if not entry:
            continue
        m = re.fullmatch(r"(\w+)::(\w+),", entry)
        if m is None:
            fail(gen, line, f"unexpected line in CLASSES: {entry!r}")
        out.append((m.group(1), m.group(2), line))
    return out


def load_classes(src):
    gen = src / "general.rs"
    order = parse_order(gen)
    consts = {}
    for group in GROUPS:
        path = src / "general" / f"{group}.rs"
        for name, fields in parse_group(path).items():
            consts[(group, name)] = (path, fields)
    used = set()
    classes = []
    for group, name, line in order:
        key = (group, name)
        if key not in consts:
            fail(gen, line, f"{group}::{name} is not a constant of crates/lingua/src/english/general/{group}.rs")
        used.add(key)
        classes.append(consts[key][1])
    for key, (path, fields) in consts.items():
        if key not in used:
            fail(path, fields["line"], f"constant {key[1]} is not listed in CLASSES")
    return classes


# ---------------------------------------------------------------- RON writer

def quote(text):
    return '"' + text + '"'


def plain_lines(words):
    one = "        plain: [" + ", ".join(quote(w) for w in words) + "],"
    if len(one) <= WIDTH:
        return [one]
    out = ["        plain: ["]
    cur = ""
    for w in words:
        item = quote(w) + ","
        if cur and len(INDENT_WORD + cur + " " + item) > WIDTH:
            out.append(INDENT_WORD + cur)
            cur = item
        else:
            cur = f"{cur} {item}" if cur else item
    if cur:
        out.append(INDENT_WORD + cur)
    out.append("        ],")
    return out


def class_lines(cl):
    head = f'        name: {quote(cl["name"])}, cat: {cl["cat"]}, concept: {quote(cl["concept"])}'
    if cl["reading"] is not None:
        head += f', reading: "{cl["reading"]}"'
    out = ["    (", head + ","]
    if cl["plain"]:
        out += plain_lines(cl["plain"])
    if cl["own"]:
        out.append("        own: [")
        for word, concept, forms in cl["own"]:
            parts = [f"word: {quote(word)}"]
            if concept:
                parts.append(f"concept: {quote(concept)}")
            if forms:
                parts.append("forms: [" + ", ".join(quote(f) for f in forms) + "]")
            out.append("            (" + ", ".join(parts) + "),")
        out.append("        ],")
    out.append("    ),")
    return out


def file_text(number, body):
    head = [
        f"// The general words of English, part {number}: classes of words that share a concept "
        "(crates/lingua/src/english/general.rs).",
        "#![enable(implicit_some, unwrap_variant_newtypes)]",
        "",
        "General(classes: [",
    ]
    return "\n".join(head + body + ["])", ""])


def write_files(classes, out_dir):
    for old in out_dir.glob("general-*.ron"):
        old.unlink()
    overhead = 5  # header lines, the opening and closing lines of the list
    chunks, body = [], []
    for cl in classes:
        block = class_lines(cl)
        if overhead + len(block) > MAX_FILE_LINES:
            fail("(writer)", 0, f"class {cl['name']!r} alone does not fit in one file")
        if body and overhead + len(body) + len(block) > MAX_FILE_LINES:
            chunks.append(body)
            body = []
        body += block
    chunks.append(body)
    paths = []
    for number, chunk in enumerate(chunks, start=1):
        path = out_dir / f"general-{number}.ron"
        path.write_text(file_text(number, chunk), encoding="utf-8", newline="\n")
        paths.append(path)
    return paths


# ---------------------------------------------------------------- RON reader (read-back)

def tokenize_ron(path, text):
    lines = ["" if raw.startswith(("//", "#!")) else raw for raw in text.split("\n")]
    text = "\n".join(lines)
    toks, pos, line = [], 0, 1
    while pos < len(text):
        m = RON_TOKEN.match(text, pos)
        if m is None:
            fail(path, line, f"unexpected character {text[pos]!r}")
        if m.group(1) is not None:
            toks.append(("str", m.group(1), line))
        elif m.group(2) is not None:
            toks.append(("id", m.group(2), line))
        elif m.group(3) is not None:
            toks.append(("p", m.group(3), line))
        line += m.group(0).count("\n")
        pos = m.end()
    return toks


class RonReader:
    def __init__(self, path, toks):
        self.path = path
        self.toks = toks
        self.i = 0

    def take(self):
        if self.i >= len(self.toks):
            fail(self.path, self.toks[-1][2] if self.toks else 1, "unexpected end of file")
        self.i += 1
        return self.toks[self.i - 1]

    def at(self, ch):
        return self.i < len(self.toks) and self.toks[self.i][:2] == ("p", ch)

    def skip_comma(self):
        if self.at(","):
            self.i += 1

    def expect(self, ch):
        kind, value, line = self.take()
        if (kind, value) != ("p", ch):
            fail(self.path, line, f"expected {ch!r}, found {value!r}")

    def value(self):
        kind, value, line = self.take()
        if kind == "str":
            return value
        if kind == "id":
            if self.at("("):
                self.i += 1
                return ("struct", value, self.fields())
            return ("bare", value)
        if (kind, value) == ("p", "["):
            items = []
            while not self.at("]"):
                items.append(self.value())
                self.skip_comma()
            self.i += 1
            return items
        if (kind, value) == ("p", "("):
            return ("tuple", self.fields())
        fail(self.path, line, f"unexpected {value!r}")

    def fields(self):
        pairs = []
        while not self.at(")"):
            kind, key, line = self.take()
            if kind != "id":
                fail(self.path, line, f"expected a field name, found {key!r}")
            self.expect(":")
            pairs.append((key, self.value()))
            self.skip_comma()
        self.i += 1
        return pairs


def field_map(path, line, pairs, allowed, what):
    out = {}
    for key, value in pairs:
        if key not in allowed or key in out:
            fail(path, line, f"{what}: field {key!r} is not allowed here or is repeated")
        out[key] = value
    return out


def read_back(paths):
    classes = []
    for path in paths:
        text = path.read_text(encoding="utf-8")
        reader = RonReader(path, tokenize_ron(path, text))
        top = reader.value()
        if reader.i != len(reader.toks):
            fail(path, reader.toks[reader.i][2], "text after the end of the General list")
        if not (isinstance(top, tuple) and top[0] == "struct" and top[1] == "General"):
            fail(path, 1, "the file does not start with General(")
        listing = field_map(path, 1, top[2], ("classes",), "General")
        for item in listing["classes"]:
            entry = field_map(path, 1, item[1], CLASS_KEYS, "class")
            cat = entry["cat"][1]
            if cat not in CATS:
                fail(path, 1, f"unknown cat {cat!r}")
            reading = entry.get("reading")
            if reading is not None:
                reading = reading if isinstance(reading, str) else (None if reading[1] == "None" else reading[1])
            plain = entry.get("plain", [])
            own = []
            for tup in entry.get("own", []):
                row = field_map(path, 1, tup[1], ("word", "concept", "forms"), "own word")
                own.append((row["word"], row.get("concept", ""), row.get("forms", [])))
            classes.append({
                "name": entry["name"],
                "cat": cat,
                "concept": entry["concept"],
                "reading": reading,
                "plain": plain,
                "own": own,
            })
    return classes


# ---------------------------------------------------------------- proof

def proof_lines(classes):
    out = []
    for cl in classes:
        reading = f"Some({cl['reading']})" if cl["reading"] else "None"
        out.append(f'GENERAL_CLASS\t"{cl["name"]}"\t{cl["cat"]}\t{cl["concept"]}\t{reading}')
        for word in cl["plain"]:
            out.append(f'GENERAL_WORD\t"{cl["name"]}"\t{word}\t""\t[]')
        for word, concept, forms in cl["own"]:
            shown = concept if concept else '""'
            forms_text = "[" + ", ".join(quote(f) for f in forms) + "]"
            out.append(f'GENERAL_WORD\t"{cl["name"]}"\t{word}\t{shown}\t{forms_text}')
    return out


def dump_lines(path):
    text = path.read_text(encoding="utf-8")
    keep = ("GENERAL_CLASS\t", "GENERAL_WORD\t")
    return [raw.rstrip("\r") for raw in text.split("\n") if raw.startswith(keep)]


def compare(ours, dump):
    differing = 0
    shown = 0
    for k in range(max(len(ours), len(dump))):
        a = ours[k] if k < len(ours) else "<missing>"
        b = dump[k] if k < len(dump) else "<missing>"
        if a != b:
            differing += 1
            if shown < 10:
                print(f"DIFF line {k + 1}:\n  ours: {a}\n  dump: {b}", file=sys.stderr)
                shown += 1
    return differing


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--root", required=True, help="repository root")
    parser.add_argument("--out", required=True, help="output folder, relative to the root or absolute")
    parser.add_argument("--dump", default=DEFAULT_DUMP, help="the engine's tables dump to compare with")
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    out_dir = Path(args.out)
    if not out_dir.is_absolute():
        out_dir = root / out_dir
    try:
        classes = load_classes(root / "crates" / "lingua" / "src" / "english")
        out_dir.mkdir(parents=True, exist_ok=True)
        paths = write_files(classes, out_dir)
        back = read_back(paths)
        ours = proof_lines(back)
        for line in ours:
            print(line)
        dump = dump_lines(Path(args.dump))
        differing = compare(ours, dump)
    except Fail as err:
        print(f"convert_general: {err}", file=sys.stderr)
        return 1
    our_classes = sum(1 for line in ours if line.startswith("GENERAL_CLASS\t"))
    our_words = len(ours) - our_classes
    dump_classes = sum(1 for line in dump if line.startswith("GENERAL_CLASS\t"))
    dump_words = len(dump) - dump_classes
    print(
        f"files: {len(paths)} ({', '.join(p.name for p in paths)})\n"
        f"classes: ours {our_classes}, dump {dump_classes}\n"
        f"words: ours {our_words}, dump {dump_words}\n"
        f"differing lines: {differing}",
        file=sys.stderr,
    )
    return 0 if differing == 0 and our_classes == dump_classes else 1


if __name__ == "__main__":
    sys.exit(main())
