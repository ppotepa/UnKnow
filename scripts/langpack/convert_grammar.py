"""Converts the English grammar texts and the dialogue recipe text into the RON constructions of the language package.

Carries the older English grammar texts (grammar.txt, questions.txt, turns.txt, turns-2.txt, complex.txt and the
recipe text turns-meaning.txt) into the RON constructions of the package. With --rev REV they are read from that git
commit, to carry a change made on another branch; else from languages/en under --root. Writes DIR/constructions/*.ron
(CONTRACTS C2a). Nothing is written unless --out is given. Standard library only (Python 3.11+). It stops at the first
problem with `file:line: message` and status 1.

    python -I -B scripts/langpack/convert_grammar.py --root REPO --out DIR [--rev REV]

The syntax read is the one of crates/grammar/src/lib.rs. The fields of a block and of a recipe are the ones of
crates/lingua-compiler/src/schema/grammar.rs; a key that has no field stops the script.
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ronfmt  # noqa: E402  (q: a RON string; comment: a `//` line; head: the top of a RON file)
from sources import SourceError, read  # noqa: E402

MAX_LINES = 560  # a file is started anew before it would pass this; the packages limit is 600
LEVELS = ("A1", "A2", "B1", "B2", "C1", "C2")
SOURCES = (  # (input file, output stem), in the order of the packet's table
    ("grammar.txt", "chart"),
    ("questions.txt", "questions"),
    ("turns.txt", "turns-a"),
    ("turns-2.txt", "turns-b"),
    ("complex.txt", "complex"),
)
RECIPES = "turns-meaning.txt"
DIALOGUE = ("turns.txt", "turns-2.txt")
DECLARATIONS = ("classes", "features", "open")
BLOCK_KEYS = ("seq", "means", "level", "penalty", "example", "meaning", "ignore", "bind", "fixed", "require", "direction")
RECIPE_KEYS = ("meaning", "ignore", "bind", "fixed", "require", "direction")
NAME = re.compile(r"[A-Za-z0-9_-]+")
BIND = re.compile(r"(\S+)\s*<-\s*([^\s:]+)\s*:\s*(.+?)(\s+opt)?")
FIXED = re.compile(r"(\S+?)\s*=\s*(.+)")
REQUIRE = re.compile(r"(\S+?)\s*=\s*(.+?)(\s+opt)?")
WORDS = re.compile(r'"[^"]*"(\s*\|\s*"[^"]*")*')
DIRECTIONS = {"input": "Input", "output": "Output", "both": "Both"}
IND = "    "


class ConvertError(Exception):
    """A problem with its place: the message starts with `file:line:`."""

    def __init__(self, file, line, message):
        super().__init__(f"{file}:{line}: {message}")
        self.file, self.line, self.message = file, line, message


class Entry:
    """One indented field line of a block or a recipe, with the comment lines before it."""

    def __init__(self, key, value, file, line, comments):
        self.key, self.value, self.file, self.line, self.comments = key, value, file, line, comments


class Item:
    """A rule, a template, a construction or a recipe block; `comments` are the lines before its first line."""

    def __init__(self, kind, name, file, line, comments):
        self.kind, self.name, self.file, self.line, self.comments = kind, name, file, line, comments
        self.alts = []     # rule
        self.params = []   # template
        self.use = None    # (template name, args) of a construction made from a template
        self.entries = []  # the field lines, in order
        self.block = None  # Block, once built


class Source:
    """One input text: its head comment, its declarations, its items in order and the comments after the last."""

    def __init__(self, file):
        self.file = file
        self.head = []
        self.declared = False
        self.classes, self.features, self.open = [], [], []
        self.items = []
        self.trailing, self.trailing_line = [], 0


class Recipe:
    """A meaning recipe. Each element is (comments, RON text); `head` is (comments, text)."""

    def __init__(self):
        self.head = None
        self.ignore, self.bind, self.fixed, self.require = [], [], [], []
        self.direction = None


class Block:
    """A template or a construction as RON-ready parts: scalars are (comments, RON text) by key."""

    def __init__(self):
        self.scalars = {}
        self.examples = []
        self.recipe = None


def collapse(text):
    return " ".join(text.split())


def comment_line(text, indent):
    return indent + ronfmt.comment(text)


def strip_comment(raw):
    """The line without its inline comment: a `#` after white space, outside double quotes, starts one."""
    quoted, after_space = False, True
    for i, c in enumerate(raw):
        if c == '"':
            quoted = not quoted
        elif c == "#" and not quoted and after_space:
            return raw[:i]
        after_space = c in " \t"
    return raw


def split_top(text, file, line):
    """Splits at each `|` that is outside double quotes."""
    pieces, cur, quoted = [], [], False
    for c in text:
        if c == '"':
            quoted = not quoted
        elif c == "|" and not quoted:
            pieces.append("".join(cur))
            cur = []
            continue
        cur.append(c)
    if quoted:
        raise ConvertError(file, line, "an unclosed double quote")
    pieces.append("".join(cur))
    return pieces


def alternatives(text, file, line):
    out = []
    for piece in split_top(text, file, line):
        if not piece.split():
            raise ConvertError(file, line, "an empty alternative")
        out.append(collapse(piece))
    return out


def check_name(name, file, line):
    if not NAME.fullmatch(name):
        raise ConvertError(file, line, f"bad name '{name}'")
    return name


def parse_call(text, file, line):
    """`name` or `name<A, B>`: the name and its comma-separated arguments."""
    text = text.strip()
    if "<" not in text:
        return check_name(text, file, line), []
    name, inner = text.split("<", 1)
    if not inner.endswith(">"):
        raise ConvertError(file, line, f"'{text}' lacks '>'")
    inner = inner[:-1]
    args = [check_name(a.strip(), file, line) for a in inner.split(",")] if inner.strip() else []
    return check_name(name.strip(), file, line), args


def parse_source(file, text, recipes=False):
    """Reads a text the way crates/grammar/src/spec.rs does, keeping its comments and its order."""
    src = Source(file)
    pending, block, last_rule, first, seen = [], None, None, True, set()
    for number, raw in enumerate(text.split("\n"), 1):
        raw = raw.rstrip("\r")
        if not raw.strip():
            if recipes and pending:
                # A comment block that a blank line separates from the next recipe does not stand above it:
                # it describes the whole text, so it is the head of the first dialogue file (see convert).
                src.head.extend(pending)
                pending = []
            continue
        if raw.lstrip().startswith("#"):
            pending.append(raw.lstrip()[1:].rstrip())
            continue
        body = strip_comment(raw)
        if body.rstrip() != raw.rstrip():
            raise ConvertError(file, number, "an inline comment: put the comment on a line of its own")
        body = body.strip()
        if body.startswith("|"):
            if last_rule is None:
                raise ConvertError(file, number, "'|' with no rule before it")
            last_rule.alts.extend(alternatives(body[1:], file, number))
            continue
        parts = body.split(None, 1)
        word = parts[0]
        rest = parts[1].strip() if len(parts) > 1 else ""
        if raw[:1] in (" ", "\t"):
            if block is None:
                raise ConvertError(file, number, "a field outside a block")
            allowed = RECIPE_KEYS if block.kind == "recipe" else BLOCK_KEYS
            if word not in allowed:
                raise ConvertError(file, number, f"unknown key '{word}'")
            if not rest:
                raise ConvertError(file, number, f"'{word}' has no value")
            block.entries.append(Entry(word, rest, file, number, pending))
            pending = []
            continue
        block, last_rule = None, None
        if first:
            first = False
            if word in DECLARATIONS and not recipes:
                src.head, pending = pending, []
        if word in DECLARATIONS and not recipes:
            if not rest:
                raise ConvertError(file, number, f"'{word}' has no names")
            names = rest.split()
            for name in names:
                check_name(name, file, number)
            getattr(src, word).extend(names)
            src.declared = True
            continue
        if word == "rule":
            if ":=" not in rest:
                raise ConvertError(file, number, "a rule needs ':='")
            name, alt_text = rest.split(":=", 1)
            name = check_name(name.strip(), file, number)
            if ("rule", name) in seen:
                raise ConvertError(file, number, f"rule {name} is declared twice")
            seen.add(("rule", name))
            item = Item("rule", name, file, number, pending)
            item.alts = alternatives(alt_text, file, number)
            last_rule = item
        elif word in ("template", "construction", "recipe"):
            item = make_block_item(word, rest, file, number, pending, recipes, seen)
            block = item
        else:
            raise ConvertError(file, number, f"unknown line '{word}'")
        pending = []
        src.items.append(item)
    if pending and recipes:
        raise ConvertError(file, len(text.split("\n")), "a comment with no recipe after it")
    if pending:
        src.trailing, src.trailing_line = pending, len(text.split("\n"))
    return src


def make_block_item(word, rest, file, number, pending, recipes, seen):
    """The header line of a template, a construction or a recipe block."""
    if word == "recipe":
        if not recipes:
            raise ConvertError(file, number, "'recipe' is only read from turns-meaning.txt")
        return Item("recipe", check_name(rest, file, number), file, number, pending)
    if word == "template" and recipes:
        raise ConvertError(file, number, "'template' is not read from a recipe text")
    if word == "template":
        name, params = parse_call(rest, file, number)
        kind = "template"
    else:
        call = None
        if "=" in rest:
            rest, call = rest.split("=", 1)
        name = check_name(rest.strip(), file, number)
        params = []
        kind = "construction"
    if (kind, name) in seen:
        raise ConvertError(file, number, f"{kind} {name} is declared twice")
    seen.add((kind, name))
    item = Item(kind, name, file, number, pending)
    if word == "template":
        item.params = params
    elif call is not None:
        item.use = parse_call(call, file, number)
    return item


def once(scalars, entry, what):
    if entry.key in scalars:
        raise ConvertError(entry.file, entry.line, f"a second {entry.key} in {what}")


def build_block(item):
    """The fields of a template or a construction, in RON form."""
    block, recipe_entries = Block(), []
    what = f"{item.kind} {item.name}"
    for e in item.entries:
        if e.key == "seq":
            once(block.scalars, e, what)
            block.scalars["seq"] = (e.comments, ronfmt.q(collapse(e.value)))
        elif e.key == "means":
            once(block.scalars, e, what)
            block.scalars["means"] = (e.comments, ronfmt.q(collapse(e.value)))
        elif e.key == "level":
            once(block.scalars, e, what)
            if e.value not in LEVELS:
                raise ConvertError(e.file, e.line, f"unknown level '{e.value}'")
            block.scalars["level"] = (e.comments, e.value)
        elif e.key == "penalty":
            once(block.scalars, e, what)
            if not re.fullmatch(r"[0-9]+", e.value):
                raise ConvertError(e.file, e.line, f"penalty {e.value} is not a number")
            block.scalars["penalty"] = (e.comments, str(int(e.value)))
        elif e.key == "example":
            block.examples.append((e.comments, ronfmt.q(e.value)))
        else:
            recipe_entries.append(e)
    if recipe_entries:
        block.recipe = build_recipe(recipe_entries)
    return block


def build_recipe(entries):
    """The recipe lines of a block, in the order of the RON fields (CONTRACTS C2a)."""
    rec = Recipe()
    for e in entries:
        c, v, where = e.comments, e.value, (e.file, e.line)
        if e.key == "meaning":
            if rec.head is not None:
                raise ConvertError(*where, "a second meaning line")
            rec.head = (c, collapse(v))
        elif e.key == "ignore":
            for i, word in enumerate(v.split()):
                rec.ignore.append((c if i == 0 else [], ronfmt.q(word)))
        elif e.key == "bind":
            m = BIND.fullmatch(v)
            if not m:
                raise ConvertError(*where, f"bad bind line: '{v}'")
            opt = ", opt: true" if m.group(4) else ""
            text = (f"(role: {ronfmt.q(m.group(1))}, from: {ronfmt.q(m.group(2))}, "
                    f"read: {ronfmt.q(collapse(m.group(3)))}{opt})")
            rec.bind.append((c, text))
        elif e.key == "fixed":
            m = FIXED.fullmatch(v)
            if not m:
                raise ConvertError(*where, f"bad fixed line: '{v}'")
            rec.fixed.append((c, f"(role: {ronfmt.q(m.group(1))}, value: {ronfmt.q(collapse(m.group(2)))})"))
        elif e.key == "require":
            rec.require.append((c, require_text(v, where)))
        elif e.key == "direction":
            if rec.direction is not None:
                raise ConvertError(*where, "direction is given twice")
            if v in DIRECTIONS:
                text = DIRECTIONS[v]
            else:
                m = re.fullmatch(r"lossy\s+(.+)", v)
                if not m:
                    raise ConvertError(*where, f"bad direction line: '{v}'")
                text = f"Lossy({ronfmt.q(collapse(m.group(1)))})"
            rec.direction = (c, text)
    return rec


def require_text(value, where):
    """`AT = "a"|"b" [opt]` as `(at: "AT", words: ["a", "b"], opt: true)`."""
    m = REQUIRE.fullmatch(value)
    if not m or not WORDS.fullmatch(m.group(2).strip()):
        raise ConvertError(*where, f"bad require line: '{value}'")
    words = re.findall(r'"([^"]*)"', m.group(2))
    opt = ", opt: true" if m.group(3) else ""
    listed = ", ".join(ronfmt.q(w) for w in words)
    return f"(at: {ronfmt.q(m.group(1))}, words: [{listed}]{opt})"


def field_lines(indent, key, elements):
    """A list field: on one line, or with each element under its comment lines when any has a comment."""
    if not elements:
        return []
    if not any(comments for comments, _ in elements):
        return [f"{indent}{key}: [{', '.join(text for _, text in elements)}],"]
    lines = [f"{indent}{key}: ["]
    for comments, text in elements:
        lines += [comment_line(c, indent + IND) for c in comments]
        lines.append(f"{indent}{IND}{text},")
    lines.append(f"{indent}],")
    return lines


def scalar_lines(indent, key, text, comments=()):
    return [comment_line(c, indent) for c in comments] + [f"{indent}{key}: {text},"]


def recipe_lines(rec, indent):
    """`meaning: (...)`; the comments above the head stand before the field."""
    lines = []
    if rec.head is not None:
        lines += [comment_line(c, indent) for c in rec.head[0]]
    lines.append(f"{indent}meaning: (")
    inner = indent + IND
    if rec.head is not None:
        lines.append(f"{inner}head: {ronfmt.q(rec.head[1])},")
    lines += field_lines(inner, "ignore", rec.ignore)
    lines += field_lines(inner, "bind", rec.bind)
    lines += field_lines(inner, "fixed", rec.fixed)
    lines += field_lines(inner, "require", rec.require)
    if rec.direction is not None:
        lines += scalar_lines(inner, "direction", rec.direction[1], rec.direction[0])
    lines.append(f"{indent}),")
    return lines


def rule_lines(item):
    alts = ", ".join(ronfmt.q(a) for a in item.alts)
    return [comment_line(c, IND) for c in item.comments] + [f"{IND}Rule(name: {ronfmt.q(item.name)}, alts: [{alts}]),"]


def block_lines(item):
    """A Template or a Construction, its fields one a line: name, template, params, seq, means, meaning, level,
    penalty, examples."""
    block, inner = item.block, IND * 2
    kind = "Template" if item.kind == "template" else "Construction"
    lines = [comment_line(c, IND) for c in item.comments] + [f"{IND}{kind}("]
    lines += scalar_lines(inner, "name", ronfmt.q(item.name))
    if item.use is not None:
        tname, args = item.use
        listed = ", ".join(ronfmt.q(a) for a in args)
        lines += scalar_lines(inner, "template", f"(name: {ronfmt.q(tname)}, args: [{listed}])")
    if item.params:
        lines += field_lines(inner, "params", [((), ronfmt.q(p)) for p in item.params])
    for key in ("seq", "means"):
        if key in block.scalars:
            lines += scalar_lines(inner, key, block.scalars[key][1], block.scalars[key][0])
    if block.recipe is not None:
        lines += recipe_lines(block.recipe, inner)
    for key in ("level", "penalty"):
        if key in block.scalars:
            lines += scalar_lines(inner, key, block.scalars[key][1], block.scalars[key][0])
    lines += field_lines(inner, "examples", block.examples)
    lines.append(f"{IND}),")
    return lines


def units_of(src):
    """(line, RON lines) per item in order, then the comments after the last item."""
    units = []
    for item in src.items:
        if item.kind == "rule":
            units.append((item.line, rule_lines(item)))
        else:
            units.append((item.line, block_lines(item)))
    if src.trailing:
        units.append((src.trailing_line, [comment_line(c, IND) for c in src.trailing]))
    return units


def render_file(src, part, units):
    """One RON file: the head, the header (first file of a grammar that has declarations), the items."""
    comments = [f"Constructions from {src.file}, part {part}."]
    if part == 1:
        comments += src.head
    out = [ronfmt.head(comments), "GrammarFile(\n"]
    if part == 1 and src.declared:
        out.append("    header: (\n")
        out.append(f"        classes: [{', '.join(ronfmt.q(c) for c in src.classes)}],\n")
        out.append(f"        features: [{', '.join(ronfmt.q(f) for f in src.features)}],\n")
        if src.open:
            out.append(f"        open: [{', '.join(ronfmt.q(o) for o in src.open)}],\n")
        out.append("    ),\n")
    out.append("    items: [\n")
    for _, lines in units:
        out.extend(IND + line + "\n" for line in lines)
    out.append("    ],\n)\n")
    return "".join(out)


def pack(src, units):
    """Groups the units into files of at most MAX_LINES lines, cut at item boundaries."""
    parts, current = [], []
    for unit in units:
        trial = current + [unit]
        if render_file(src, len(parts) + 1, trial).count("\n") <= MAX_LINES:
            current = trial
            continue
        if not current:
            raise ConvertError(src.file, unit[0], f"one item needs more than {MAX_LINES} lines")
        parts.append(current)
        current = [unit]
    parts.append(current)
    return parts


def part_name(stem, index, total):
    if stem == "complex" and total == 1:
        return "complex.ron"
    return f"{stem}-{index}.ron"


def link_recipes(sources, recipes):
    """Each `recipe NAME` block becomes the `meaning` of the construction NAME of turns.txt or turns-2.txt."""
    targets = {}
    for name in DIALOGUE:
        for item in sources[name].items:
            if item.kind == "construction":
                if item.name in targets:
                    raise ConvertError(name, item.line, f"construction {item.name} is in two dialogue files")
                targets[item.name] = item
    for item in recipes.items:
        target = targets.get(item.name)
        if target is None:
            raise ConvertError(RECIPES, item.line, f"recipe {item.name} has no construction in turns.txt or turns-2.txt")
        if target.block.recipe is not None:
            raise ConvertError(RECIPES, item.line, f"construction {item.name} would get a second meaning")
        rec = build_recipe(item.entries)
        if rec.head is None:
            raise ConvertError(RECIPES, item.line, f"recipe {item.name} has no meaning line")
        rec.head = (item.comments + rec.head[0], rec.head[1])
        target.block.recipe = rec


def read_text(root, name, rev=None):
    try:
        return read(root, f"languages/en/{name}", rev)
    except SourceError as exc:
        raise ConvertError(name, 0, str(exc)) from exc


def build_items(src):
    for item in src.items:
        if item.kind != "rule":
            item.block = build_block(item)


def emit(src, stem):
    """The RON files of one source: [(file name, text)]."""
    parts = pack(src, units_of(src))
    return [(part_name(stem, index, len(parts)), render_file(src, index, units))
            for index, units in enumerate(parts, 1)]


def convert_texts(texts):
    """Converts the texts of the inputs (name -> text; a missing input is empty).
    Returns [(file name, RON text)] for the constructions folder."""
    sources = {name: parse_source(name, texts.get(name, "")) for name, _ in SOURCES}
    recipes = parse_source(RECIPES, texts.get(RECIPES, ""), recipes=True)
    for src in sources.values():
        build_items(src)
    link_recipes(sources, recipes)
    sources["turns.txt"].head = recipes.head + sources["turns.txt"].head
    files = []
    for name, stem in SOURCES:
        files += emit(sources[name], stem)
    return files


def convert_source(file, text, stem):
    """Converts one grammar text without recipes: [(file name, RON text)]."""
    src = parse_source(file, text)
    build_items(src)
    return emit(src, stem)


def convert(root, rev=None):
    """Converts the older texts under ROOT/languages/en, or at the commit REV: [(file name, RON text)]."""
    texts = {name: read_text(root, name, rev) for name, _ in SOURCES}
    texts[RECIPES] = read_text(root, RECIPES, rev)
    return convert_texts(texts)


def write_files(out_dir, files):
    """Writes the files; the generated names from an earlier run are removed first."""
    os.makedirs(out_dir, exist_ok=True)
    stale = re.compile(r"(chart|questions|turns-a|turns-b|complex)(-[0-9]+)?\.ron")
    for old in os.listdir(out_dir):
        if stale.fullmatch(old):
            os.remove(os.path.join(out_dir, old))
    for name, text in files:
        if text.count("\n") > 600:
            raise ConvertError(name, 0, "the file would pass 600 lines")
        with open(os.path.join(out_dir, name), "w", encoding="utf-8", newline="\n") as handle:
            handle.write(text)


def main(argv=None):
    ap = argparse.ArgumentParser(description="Convert the English grammar texts to RON constructions.")
    ap.add_argument("--root", required=True, help="the repository root (reads languages/en)")
    ap.add_argument("--out", required=True, help="the output folder (writes OUT/constructions)")
    ap.add_argument("--rev", help="read the older texts from this git commit or tag instead of the working folder")
    args = ap.parse_args(argv)
    try:
        files = convert(args.root, args.rev)
    except ConvertError as exc:
        print(exc, file=sys.stderr)
        return 1
    write_files(os.path.join(args.out, "constructions"), files)
    for name, text in files:
        print(f"{name}: {text.count(chr(10))} lines")  # the size of each file, for the build report
    return 0


if __name__ == "__main__":
    sys.exit(main())
