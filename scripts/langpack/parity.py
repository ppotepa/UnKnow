"""Parity of the texts the compiler emits with the present texts (contract C2b).

    python -I -B parity.py OLD_DIR NEW_DIR

OLD_DIR holds the present texts under their emitted names; NEW_DIR what the compiler emitted. Each text is compared:
  - entries.rs and valency.rs byte for byte (only when OLD_DIR has them);
  - the grammar texts (grammar.txt, questions.txt, turns.txt, turns-2.txt, complex.txt) by their structure, read with
    constructions_kit.grammar.parse_grammar: the header, the rules in order, and the blocks in order, each block by its
    kind, name, template use, seq, means, level, penalty, examples, its other fields, and its recipe lines per kind;
  - turns-meaning.txt by the recipe blocks, compared by name;
  - classes.tsv, families.txt, peel.txt, intents.txt and intents-2.txt line by line, after dropping the `#` lines and the
    empty lines (the readers of the tables skip both) and collapsing white space.

Prints one line per text (`same` or `DIFFERENT`), then the first 20 differences. Exit 0 when all are the same, 1 on a
difference, 2 when a text is missing.
"""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from constructions_kit.grammar import GrammarError, parse_grammar  # noqa: E402

GRAMMAR_TEXTS = ("grammar.txt", "questions.txt", "turns.txt", "complex.txt")
RECIPE_TEXT = "turns-meaning.txt"
LINE_TEXTS = ("classes.tsv", "families.txt", "peel.txt", "intents.txt", "intents-2.txt")
BYTE_TEXTS = ("entries.rs", "valency.rs")
REQUIRED = GRAMMAR_TEXTS + (RECIPE_TEXT,) + LINE_TEXTS
MAX_SHOWN = 20


class Different(Exception):
    """A text that cannot be compared at all (a parse error): reported as a difference."""


def collapse(text) -> str:
    return " ".join(str(text).split())


def read(folder: str, name: str) -> str:
    with open(os.path.join(folder, name), encoding="utf-8", newline="") as handle:
        return handle.read()


def fields_view(fields) -> dict:
    """The seq, means, level, penalty, examples and other fields of a block, the recipe lines grouped by kind."""
    kinds: dict[str, list[str]] = {}
    for line_no, key, value in fields.recipe:
        kinds.setdefault(key, []).append(collapse(value))
    return {
        "seq": None if fields.seq is None else collapse(fields.seq[1]),
        "means": None if fields.means is None else collapse(fields.means),
        "level": collapse(fields.level or ""),
        "penalty": fields.penalty or 0,
        "examples": [collapse(e) for e in fields.examples],
        "other": sorted((k, collapse(v)) for k, v in fields.other),
        "recipe": kinds,
    }


def construction_view(c: dict) -> dict:
    kinds: dict[str, list[str]] = {}
    for item in c["semantics"]:
        key, _, value = item.partition(" ")
        kinds.setdefault(key, []).append(collapse(value))
    return {
        "name": c["name"],
        "template": c["template"],
        "seq": collapse(c["seq"]),
        "means": None if c["means"] is None else collapse(c["means"]),
        "level": collapse(c["level"]),
        "penalty": c["penalty"],
        "examples": [collapse(e) for e in c["examples"]],
        "other": sorted((k, collapse(v)) for k, v in c["other"]),
        "recipe": kinds,
    }


def grammar_view(text: str, where: str) -> dict:
    try:
        g = parse_grammar(text)
    except GrammarError as error:
        raise Different(f"{where}: line {error.line}: {error.message}") from error
    return {
        "classes": list(g.classes),
        "features": list(g.features),
        "opens": [word for _, word in g.opens],
        "rules": [(rule["name"], [collapse(alt) for _, alt in rule["alts"]]) for rule in g.rules],
        "templates": [{"name": t["name"], "params": list(t["params"]), **fields_view(t["fields"])} for t in g.templates],
        "constructions": [construction_view(c) for c in g.constructions],
    }


def describe_block(view: dict, old: dict, new: dict) -> list[str]:
    """The fields of one block that differ, as text."""
    out = []
    for key in sorted(set(old) | set(new)):
        if old.get(key) != new.get(key):
            out.append(f"{view} {key}: old {old.get(key)!r} / new {new.get(key)!r}")
    return out


def compare_blocks(label: str, old: list[dict], new: list[dict]) -> list[str]:
    if len(old) != len(new):
        return [f"{label}: {len(old)} blocks in OLD, {len(new)} in NEW"]
    out = []
    for index, (a, b) in enumerate(zip(old, new), 1):
        if a != b:
            name = a.get("name", "?")
            out += describe_block(f"{label} #{index} {name}", a, b) or [f"{label} #{index} {name}: differs"]
    return out


def compare_grammar(name: str, old_text: str, new_text: str) -> list[str]:
    old = grammar_view(old_text, f"{name} (OLD)")
    new = grammar_view(new_text, f"{name} (NEW)")
    out = []
    for key in ("classes", "features", "opens"):
        if old[key] != new[key]:
            out.append(f"{name}: header {key}: old {old[key]} / new {new[key]}")
    if len(old["rules"]) != len(new["rules"]):
        out.append(f"{name}: {len(old['rules'])} rules in OLD, {len(new['rules'])} in NEW")
    for a, b in zip(old["rules"], new["rules"]):
        if a != b:
            out.append(f"{name}: rule {a[0]}: old {a[1]} / new {b[1]}")
    out += compare_blocks(f"{name} template", old["templates"], new["templates"])
    out += compare_blocks(f"{name} construction", old["constructions"], new["constructions"])
    return out


def recipe_blocks(text: str, where: str) -> dict[str, dict]:
    """The recipe blocks of turns-meaning.txt: `recipe NAME`, then indented `kind value` lines."""
    blocks: dict[str, dict] = {}
    current = None
    for number, raw in enumerate(text.split("\n"), 1):
        body = raw.strip()
        if not body or body.startswith("#"):
            continue
        if raw[:1] in (" ", "\t"):
            if current is None:
                raise Different(f"{where}: line {number}: a line outside a recipe")
            key, _, value = body.partition(" ")
            current.setdefault(key, []).append(collapse(value))
        elif body.startswith("recipe "):
            name = body[len("recipe "):].strip()
            if name in blocks:
                raise Different(f"{where}: line {number}: recipe {name} is given twice")
            current = blocks[name] = {}
        else:
            raise Different(f"{where}: line {number}: unknown line {body!r}")
    return blocks


def compare_recipes(name: str, old_text: str, new_text: str) -> list[str]:
    old = recipe_blocks(old_text, f"{name} (OLD)")
    new = recipe_blocks(new_text, f"{name} (NEW)")
    out = [f"{name}: recipe {n} only in OLD" for n in sorted(set(old) - set(new))]
    out += [f"{name}: recipe {n} only in NEW" for n in sorted(set(new) - set(old))]
    for n in sorted(set(old) & set(new)):
        if old[n] != new[n]:
            out.append(f"{name}: recipe {n}: old {old[n]} / new {new[n]}")
    return out


def line_items(text: str, name: str) -> list[tuple]:
    """The lines that count: no `#` line, no empty line, white space collapsed. classes.tsv is compared field by field."""
    items = []
    for raw in text.split("\n"):
        line = raw.rstrip("\r")
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if name == "classes.tsv":
            fields = [collapse(f) for f in line.split("\t")]
            items.append(tuple(fields + [""] * (4 - len(fields))))
        else:
            items.append(collapse(line))
    return items


def compare_lines(name: str, old_text: str, new_text: str) -> list[str]:
    old, new = line_items(old_text, name), line_items(new_text, name)
    out = []
    if len(old) != len(new):
        out.append(f"{name}: {len(old)} lines in OLD, {len(new)} in NEW")
    for index, (a, b) in enumerate(zip(old, new), 1):
        if a != b:
            out.append(f"{name}: item {index}: old {a!r} / new {b!r}")
            break
    return out


def compare_bytes(name: str, old_text: str, new_text: str) -> list[str]:
    if old_text == new_text:
        return []
    old_lines, new_lines = old_text.split("\n"), new_text.split("\n")
    for index, (a, b) in enumerate(zip(old_lines, new_lines), 1):
        if a != b:
            return [f"{name}: line {index}: old {a!r} / new {b!r}"]
    return [f"{name}: {len(old_lines)} lines in OLD, {len(new_lines)} in NEW"]


def compare(name: str, old_text: str, new_text: str) -> list[str]:
    if name in BYTE_TEXTS:
        return compare_bytes(name, old_text, new_text)
    if name in GRAMMAR_TEXTS:
        return compare_grammar(name, old_text, new_text)
    if name == RECIPE_TEXT:
        return compare_recipes(name, old_text, new_text)
    return compare_lines(name, old_text, new_text)


def run(old_dir: str, new_dir: str) -> int:
    missing = [os.path.join(folder, name) for folder in (old_dir, new_dir) for name in REQUIRED
               if not os.path.isfile(os.path.join(folder, name))]
    if missing:
        for path in missing:
            print(f"missing: {path}", file=sys.stderr)
        return 2
    optional = [name for name in BYTE_TEXTS if os.path.isfile(os.path.join(old_dir, name))]
    for name in optional:
        if not os.path.isfile(os.path.join(new_dir, name)):
            print(f"missing: {os.path.join(new_dir, name)}", file=sys.stderr)
            return 2
    for name in BYTE_TEXTS:
        if name not in optional:
            print(f"{name}: not in OLD, skipped")
    differences: list[str] = []
    status: list[str] = []
    for name in list(REQUIRED) + optional:
        try:
            found = compare(name, read(old_dir, name), read(new_dir, name))
        except Different as error:
            found = [str(error)]
        status.append(f"{name}: {'DIFFERENT' if found else 'same'}")
        differences += found
    print("\n".join(status))
    if differences:
        print(f"first {min(MAX_SHOWN, len(differences))} differences:")
        for line in differences[:MAX_SHOWN]:
            print("  " + line)
        return 1
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Compare the emitted texts with the present ones (C2b).")
    parser.add_argument("old_dir")
    parser.add_argument("new_dir")
    args = parser.parse_args(argv)
    return run(args.old_dir, args.new_dir)


if __name__ == "__main__":
    sys.exit(main())
