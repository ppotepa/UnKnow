"""Converts the present line tables of English into the RON files of the language package (languages/en/).

Reads the tables of the repository (lexicon, verb overlay, valency, function words, families, and the sections of the
peel and the paraphrase classes) and writes, into the package folder given by --out:

    lexicon/words-1.ron, words-2.ron, overlay.ron
    valency/verbs-1.ron, verbs-2.ron, ...
    function/classes.ron
    semantics/families.ron
    discourse/peel.ron
    paraphrase/intents-1.ron, intents-2.ron
    manifest.ron                      (last: the grammars found in <out>/constructions/)

A row that breaks the rules of its table stops the conversion with its file and line. Nothing is written when one
stops it, and no file may pass 600 lines. The tables are the older text sources of the package: with `--rev REV` they
are read from that git commit (to carry a change made on another branch into the package), else from the working
folder. Standard library only; run as `python -I -B convert_lines.py --root REPO --out DIR [--rev REV]`.
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ronfmt import comment, head, q  # noqa: E402
from sources import SourceError, read  # noqa: E402

MAX_LINES = 600
VALENCY_SPLIT = 560

CATS = ("noun", "verb", "adj", "adv")
REGISTERS = ("neutral", "formal", "informal", "slang")
LEVELS = ("A1", "A2", "B1", "B2", "C1", "C2")
CLASSES = (
    "transfer", "motion", "communication", "cognition", "perception", "creation", "change", "possession", "emotion",
    "consumption", "contact", "labour", "social", "stative",
)
ROLES = (
    "agent", "patient", "theme", "recipient", "source", "goal", "place", "time", "instrument", "cause", "purpose",
    "amount", "quality", "topic", "until", "beneficiary", "side",
)
COMPS = (
    "Np", "Np2", "PpTo", "PpFor", "PpAbout", "PpFrom", "PpWith", "PpAgainst", "PpAlongside", "PpAt", "PpIn", "PpOn",
    "That", "Wh", "ToInf", "Ing", "BareInf", "Adj",
)
FAMILY_KINDS = ("projection", "family", "view", "converse", "sense", "attach")

LEXICON = ("languages/en/lexicon-1.txt", "languages/en/lexicon-2.txt")
VERBS = "languages/en/verbs.txt"
VALENCY = "languages/en/valency.txt"
FUNCTION = "languages/en/classes.tsv"
FAMILIES = "languages/en/families.txt"
PEEL = "languages/en/peel.txt"
INTENTS = ("crates/lingua/data/intents.txt", "crates/lingua/data/intents-2.txt")

LEGEND = "../../docs/mcl-legend.tsv"

# The grammar files of the constructions folder: prefix pattern, emitted name, recipes name (or None).
GRAMMAR_GROUPS = (
    (re.compile(r"chart-(\d+)\.ron"), "grammar.txt", None),
    (re.compile(r"questions-(\d+)\.ron"), "questions.txt", None),
    # The dialogue grammar is one grammar in two source texts (the line limit): one emitted text.
    (re.compile(r"turns-[ab]-(\d+)\.ron"), "turns.txt", "turns-meaning.txt"),
    (re.compile(r"complex(?:-(\d+))?\.ron"), "complex.txt", None),
)


class Stop(Exception):
    """A problem that stops the conversion; the message names the file and the line."""


def variant(word: str) -> str:
    """The Rust and RON name of a lower-case word: `transfer` is `Transfer`."""
    return word[:1].upper() + word[1:]


def read_rows(root: str, rel: str, rev: str | None = None) -> list[tuple[int, bool, str]]:
    """The non-blank lines of a table as (line, is_comment, text). A comment's text is what follows its `#`."""
    try:
        text = read(root, rel, rev)
    except SourceError as error:
        raise Stop(str(error)) from error
    items = []
    for number, raw in enumerate(text.split("\n"), 1):
        line = raw.rstrip("\r")
        if not line.strip():
            continue
        if line.startswith("#"):
            items.append((number, True, line[1:]))
            continue
        if "#" in line:
            raise Stop(f"{rel}:{number}: a '#' inside a row is not read by this converter")
        items.append((number, False, line))
    return items


def leading_comments(items):
    """The comments before the first row are the head of the file; returns (their texts, the rest)."""
    count = 0
    while count < len(items) and items[count][1]:
        count += 1
    return [text for _, _, text in items[:count]], items[count:]


def ron_file(head_comments: list[str], opener: str, body: list[str], closer: str) -> str:
    """A RON file: its head, the opening line, the body lines, the closing line."""
    lines = [opener] + body + [closer]
    return head(head_comments) + "\n".join(lines) + "\n"


def check_words(rel: str, number: int, text: str, allowed: tuple[str, ...], what: str) -> str:
    if text not in allowed:
        raise Stop(f"{rel}:{number}: unknown {what} {text!r}")
    return text


def lexicon_part(root: str, rel: str, seen: set, rev: str | None) -> tuple[str, list[str], int]:
    """One part of the lexicon as a words file: the head, the rows in order, the number of rows."""
    head_comments, body = leading_comments(read_rows(root, rel, rev))
    lines, rows = [], 0
    for number, is_comment, text in body:
        if is_comment:
            lines.append(comment(text))
            continue
        fields = text.split("\t")
        if len(fields) != 7:
            raise Stop(f"{rel}:{number}: expected 7 tab-separated fields, found {len(fields)}")
        lemma, cat, concept, irregular, verb_class, register, level = fields
        if not lemma or not all(c.islower() or c in " -'" for c in lemma):
            raise Stop(f"{rel}:{number}: invalid lemma {lemma!r}")
        cat = check_words(rel, number, cat, CATS, "category")
        if (lemma, cat) in seen:
            raise Stop(f"{rel}:{number}: {lemma} {cat} is given twice")
        seen.add((lemma, cat))
        check_words(rel, number, register, REGISTERS, "register")
        check_words(rel, number, level, LEVELS, "level")
        parts = [f"lemma: {q(lemma)}", f"cat: {variant(cat)}"]
        if concept != "-":
            parts.append(f"concept: {q(concept)}")
        if irregular != "-":
            forms = irregular.split(",")
            if any(not form or " " in form for form in forms):
                raise Stop(f"{rel}:{number}: invalid irregular forms {irregular!r}")
            parts.append("irregular: [" + ", ".join(q(form) for form in forms) + "]")
        if verb_class != "-":
            check_words(rel, number, verb_class, CLASSES, "verb class")
            parts.append(f"class: {variant(verb_class)}")
        if register != "neutral":
            parts.append(f"register: {variant(register)}")
        parts.append(f"level: {level}")
        lines.append("    (" + ", ".join(parts) + "),")
        rows += 1
    return head_comments, lines, rows


def overlay_file(root: str, rev: str | None) -> str:
    head_comments, body = leading_comments(read_rows(root, VERBS, rev))
    lines = []
    for number, is_comment, text in body:
        if is_comment:
            lines.append(comment(text))
            continue
        words = text.split()
        if len(words) != 4 or words[0] != "verb" or words[2] != "concept":
            raise Stop(f"{VERBS}:{number}: a row is `verb LEMMA concept CONCEPT`, not `{text}`")
        lines.append(f"    (lemma: {q(words[1])}, concept: {q(words[3])}),")
    return ron_file(head_comments, "Overlay(verbs: [", lines, "])")


def pattern_text(rel: str, number: int, pattern: str) -> str:
    """One pattern of a valency row as a RON record; checks its parts as the valency reader does."""
    parts = [part.strip() for part in pattern.split("|")]
    if len(parts) != 3:
        raise Stop(f"{rel}:{number}: a pattern is COMPS | ROLES | EXAMPLE, found {pattern!r}")
    comps_text, roles_text, example = parts
    if not example.endswith("."):
        raise Stop(f"{rel}:{number}: an example ends in a full stop: {example!r}")
    comps = [] if comps_text == "-" else comps_text.split()
    roles = [] if roles_text == "-" else roles_text.split()
    if len(comps) != len(roles):
        raise Stop(f"{rel}:{number}: {len(comps)} complements and {len(roles)} roles")
    ron_comps = []
    for token in comps:
        if token.startswith("Particle:"):
            word = token[len("Particle:"):]
            if not word or not all(c.islower() for c in word):
                raise Stop(f"{rel}:{number}: invalid particle {token}")
            ron_comps.append(f"Particle({q(word)})")
        elif token in COMPS:
            ron_comps.append(token)
        else:
            raise Stop(f"{rel}:{number}: unknown complement {token}")
    ron_roles = [variant(check_words(rel, number, role, ROLES, "role")) for role in roles]
    fields = []
    if comps:
        fields.append(f"comps: [{', '.join(ron_comps)}]")
    if roles:
        fields.append(f"roles: [{', '.join(ron_roles)}]")
    fields.append(f"example: {q(example)}")
    return "    (" + ", ".join(fields) + "),"


def valency_blocks(root: str, rev: str | None) -> tuple[list[tuple[list[str], list[str]]], list[str]]:
    """Per verb: its comments and its block of lines. Also the comments after the last verb."""
    pending: list[str] = []
    blocks = []
    lemmas: set[str] = set()
    for number, is_comment, text in read_rows(root, VALENCY, rev):
        if is_comment:
            pending.append(comment(text))
            continue
        fields = text.split("\t")
        if len(fields) < 3:
            raise Stop(f"{VALENCY}:{number}: expected a lemma, a class and at least one pattern")
        lemma, verb_class, *patterns = fields
        if not lemma or not all(c.islower() or c in " -'" for c in lemma):
            raise Stop(f"{VALENCY}:{number}: invalid lemma {lemma!r}")
        if lemma in lemmas:
            raise Stop(f"{VALENCY}:{number}: {lemma} is given twice")
        lemmas.add(lemma)
        check_words(VALENCY, number, verb_class, CLASSES, "verb class")
        block = [f"(lemma: {q(lemma)}, class: {variant(verb_class)}, patterns: ["]
        block += [pattern_text(VALENCY, number, pattern) for pattern in patterns]
        block.append("]),")
        blocks.append((pending, block))
        pending = []
    return blocks, pending


def valency_parts(root: str, rev: str | None) -> list[tuple[list[str], list[str]]]:
    """The valency files: (head comments, body lines), each under VALENCY_SPLIT lines, split before a verb."""
    blocks, trailing = valency_blocks(root, rev)
    first_head, _ = leading_comments(read_rows(root, VALENCY, rev))
    parts: list[tuple[list[str], list[str]]] = []
    for comments, block in blocks:
        chunk = comments + block
        if parts:
            trial = parts[-1][1] + chunk
            if len(ron_file(parts[-1][0], "Valency(verbs: [", trial, "])").splitlines()) <= VALENCY_SPLIT:
                parts[-1] = (parts[-1][0], trial)
                continue
            if not parts[-1][1]:
                raise Stop(f"{VALENCY}: a verb does not fit a file of {VALENCY_SPLIT} lines")
        number = len(parts) + 1
        heads = first_head if number == 1 else [
            f"The valency of English verbs, part {number}: the rows after the earlier parts, in order."]
        parts.append((heads, chunk))
    if not parts:
        parts.append((first_head, []))
    parts[-1] = (parts[-1][0], parts[-1][1] + trailing)
    return parts


def function_file(root: str, rev: str | None) -> str:
    head_comments, body = leading_comments(read_rows(root, FUNCTION, rev))
    lines = []
    for number, is_comment, text in body:
        if is_comment:
            lines.append(comment(text))
            continue
        fields = text.split("\t")
        if len(fields) != 4:
            raise Stop(f"{FUNCTION}:{number}: expected 4 tab-separated fields, found {len(fields)}")
        word, function_class, features, gives = fields
        parts = [f"word: {q(word)}", f"class: {q(function_class)}"]
        if features.split():
            parts.append("features: [" + ", ".join(q(f) for f in features.split()) + "]")
        if gives:
            parts.append(f"gives: {q(gives)}")
        lines.append("    (" + ", ".join(parts) + "),")
    return ron_file(head_comments, "FunctionWords(rows: [", lines, "])")


def role_text(rel: str, number: int, token: str) -> str:
    bits = token.split(":")
    if len(bits) not in (2, 3) or (len(bits) == 3 and bits[2] != "loose"):
        raise Stop(f"{rel}:{number}: a role is name:kind or name:kind:loose, found {token!r}")
    loose = ", loose: true" if len(bits) == 3 else ""
    return f"(name: {q(bits[0])}, kind: {q(bits[1])}{loose})"


def pairs_text(tokens: list[str], rel: str, number: int) -> str:
    out = []
    for token in tokens:
        key, sep, value = token.partition("=")
        if not sep or not key or not value:
            raise Stop(f"{rel}:{number}: expected key=value, found {token!r}")
        out.append(f"({q(key)}, {q(value)})")
    return "[" + ", ".join(out) + "]"


def family_record(rel: str, number: int, words: list[str]) -> str:
    """One record of the families table as a variant of FamilyItem; an unknown kind stops the conversion at its line."""
    kind = words[0] if words else ""
    if kind not in FAMILY_KINDS:
        raise Stop(f"{rel}:{number}: unknown record {kind!r}")
    bad = f"{rel}:{number}: bad {kind} record: {' '.join(words)}"
    if kind == "projection":
        if len(words) < 3 or words[2] != "events":
            raise Stop(bad)
        rest = words[3:]
        cut = rest.index("requires") if "requires" in rest else len(rest)
        events = rest[:cut]
        requires = rest[cut + 1:]
        if not events:
            raise Stop(bad)
        return (f"Projection(name: {q(words[1])}, events: [{', '.join(q(e) for e in events)}], "
                f"requires: {pairs_text(requires, rel, number)}),")
    if kind == "family":
        if len(words) < 3:
            raise Stop(bad)
        roles = ", ".join(role_text(rel, number, token) for token in words[2:])
        return f"Family(name: {q(words[1])}, roles: [{roles}]),"
    if kind == "view":
        if len(words) < 6 or words[2] != "family" or words[4] != "event":
            raise Stop(bad)
        pairs = []
        for token in words[6:]:
            mcl, sep, family = token.partition("=")
            if not sep or not mcl or not family:
                raise Stop(bad)
            pairs.append(f"({q(mcl)}, {q(family)})")
        return (f"View(name: {q(words[1])}, family: {q(words[3])}, event: {q(words[5])}, "
                f"map: [{', '.join(pairs)}]),")
    if kind == "converse":
        if len(words) != 3:
            raise Stop(bad)
        return f"Converse({q(words[1])}, {q(words[2])}),"
    if kind == "sense":
        if len(words) not in (4, 6) or words[2] != "view" or (len(words) == 6 and words[4] != "register"):
            raise Stop(bad)
        register = ""
        if len(words) == 6:
            check_words(rel, number, words[5], REGISTERS, "register")
            register = f", register: {variant(words[5])}"
        return f"Sense(lemma: {q(words[1])}, view: {q(words[3])}{register}),"
    if len(words) != 5:
        raise Stop(bad)
    return (f"Attach(view: {q(words[1])}, prep: {q(words[2])}, kind: {q(words[3])}, role: {q(words[4])}),")


def families_file(root: str, rev: str | None) -> str:
    head_comments, body = leading_comments(read_rows(root, FAMILIES, rev))
    lines = []
    for number, is_comment, text in body:
        lines.append(comment(text) if is_comment else "    " + family_record(FAMILIES, number, text.split()))
    return ron_file(head_comments, "Families(items: [", lines, "])")


HEADER = re.compile(r"\[([^\[\]]*)\]")


def sections_file(root: str, rel: str, rev: str | None) -> str:
    """A table of lines in sections: the preamble and `[name]` sections. Empty lines are dropped: both readers skip them."""
    head_comments, body = leading_comments(read_rows(root, rel, rev))
    preamble: list[str] = []
    sections: list[tuple[list[str], str, list[str]]] = []
    pending: list[str] = []
    for number, is_comment, text in body:
        if is_comment:
            pending.append(comment(text))
            continue
        header = HEADER.fullmatch(text.strip())
        if header:
            sections.append((pending, header.group(1).strip(), []))
            pending = []
            continue
        target = sections[-1][2] if sections else preamble
        target.extend(pending)
        pending = []
        target.append(q(text.rstrip()) + ",")
    if sections:
        sections[-1][2].extend(pending)
    else:
        preamble.extend(pending)
    lines = ["Sections("]
    lines.append("    preamble: " + ("[]," if not preamble else "[") )
    lines += ["        " + item for item in preamble] + (["    ],"] if preamble else [])
    lines.append("    sections: [")
    for before, name, items in sections:
        lines += ["        " + item for item in before]
        lines.append(f"        (name: {q(name)}, lines: [")
        lines += ["            " + item for item in items]
        lines.append("        ]),")
    lines.append("    ],")
    lines.append(")")
    return head(head_comments) + "\n".join(lines) + "\n"


def grammar_entries(out: str) -> list[tuple[str, list[str], str | None]]:
    """The grammar texts of the constructions folder of the package: (emit name, files, recipes name)."""
    folder = os.path.join(out, "constructions")
    if not os.path.isdir(folder):
        raise Stop(f"{out}: no constructions folder; the grammar converter writes it first")
    names = sorted(name for name in os.listdir(folder) if name.endswith(".ron"))
    entries = []
    used: set[str] = set()
    for pattern, emit, recipes in GRAMMAR_GROUPS:
        found = []
        for name in names:
            match = pattern.fullmatch(name)
            if match:
                found.append(((re.sub(r"\d+", "", name), int(match.group(1) or 0)), name))
                used.add(name)
        if not found:
            raise Stop(f"{folder}: no file for {emit} (pattern {pattern.pattern})")
        found.sort()
        entries.append((emit, [f"constructions/{name}" for _, name in found], recipes))
    unknown = [name for name in names if name not in used]
    if unknown:
        raise Stop(f"{folder}: unknown grammar file {unknown[0]}")
    return entries


def manifest_text(out: str, names: dict[str, list[str]]) -> str:
    """`manifest.ron`: the files of the package in the order the loader reads them."""
    lines = ["Manifest(",
             '    language: "en",',
             f"    legend: {q(LEGEND)},",
             "    lexicon: [" + ", ".join(q(p) for p in names["lexicon"]) + "],",
             f"    overlay: {q(names['overlay'][0])},",
             "    valency: [" + ", ".join(q(p) for p in names["valency"]) + "],",
             f"    function: {q(names['function'][0])},",
             "    grammars: ["]
    for emit, files, recipes in grammar_entries(out):
        recipe_text = "" if recipes is None else f", recipes: {q(recipes)}"
        lines.append(f"        GrammarEntry(emit: {q(emit)}, files: [{', '.join(q(f) for f in files)}]{recipe_text}),")
    lines += ["    ],",
              f"    families: {q(names['families'][0])},",
              "    sections: ["]
    for emit, path in names["sections"]:
        lines.append(f"        SectionsEntry(emit: {q(emit)}, file: {q(path)}),")
    lines += ["    ],", ")"]
    return head(["The English package: the manifest (languages/en), read by the compiler in this order."]) + "\n".join(lines) + "\n"


def convert(root: str, out: str, rev: str | None = None) -> dict[str, str]:
    """Every file of the package as text, keyed by its path in the package (checked for size)."""
    files: dict[str, str] = {}
    seen: set = set()
    names: dict[str, list[str]] = {"lexicon": [], "overlay": [], "valency": [], "function": [],
                                   "families": [], "sections": []}
    for index, rel in enumerate(LEXICON, 1):
        head_comments, lines, rows = lexicon_part(root, rel, seen, rev)
        path = f"lexicon/words-{index}.ron"
        files[path] = ron_file(head_comments, "Lexicon(words: [", lines, "])")
        names["lexicon"].append(path)
        print(f"{path}: {rows} words", file=sys.stderr)
    files["lexicon/overlay.ron"] = overlay_file(root, rev)
    names["overlay"].append("lexicon/overlay.ron")
    for number, (heads, body) in enumerate(valency_parts(root, rev), 1):
        path = f"valency/verbs-{number}.ron"
        files[path] = ron_file(heads, "Valency(verbs: [", body, "])")
        names["valency"].append(path)
    files["function/classes.ron"] = function_file(root, rev)
    names["function"].append("function/classes.ron")
    files["semantics/families.ron"] = families_file(root, rev)
    names["families"].append("semantics/families.ron")
    sections = [("peel.txt", PEEL, "discourse/peel.ron"),
                ("intents.txt", INTENTS[0], "paraphrase/intents-1.ron"),
                ("intents-2.txt", INTENTS[1], "paraphrase/intents-2.ron")]
    for emit, source, path in sections:
        files[path] = sections_file(root, source, rev)
        names["sections"].append((emit, path))
    for path, text in files.items():
        count = text.count("\n")
        if count > MAX_LINES:
            raise Stop(f"{path}: {count} lines, more than {MAX_LINES}")
    files["manifest.ron"] = manifest_text(out, names)
    return files


def write(out: str, files: dict[str, str]) -> None:
    for path, text in files.items():
        target = os.path.join(out, *path.split("/"))
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(text)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Convert the English line tables to the RON files of the package.")
    parser.add_argument("--root", required=True, help="the repository root")
    parser.add_argument("--out", required=True, help="the package folder to write (languages/en for the real package)")
    parser.add_argument("--rev", help="read the older tables from this git commit or tag instead of the working folder")
    args = parser.parse_args(argv)
    try:
        files = convert(args.root, args.out, args.rev)
    except Stop as error:
        print(f"convert_lines: {error}", file=sys.stderr)
        return 1
    write(args.out, files)
    for path, text in files.items():
        print(f"{path}: {text.count(chr(10))} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
