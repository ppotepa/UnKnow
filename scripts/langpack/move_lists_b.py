"""Move the English word lists of worker lane B from Rust constants to languages/en/function/lists.ron.

Usage (run from the checkout root, isolated mode):
  python -I scripts/langpack/move_lists_b.py --list    print every string-list constant of the lane with its items
  python -I scripts/langpack/move_lists_b.py --apply   move the lists of MOVES and rewrite the Rust files and lists.ron

A list moves only if it is a plain list of string literals, every item is a lower-case word (letters, space, '-'
and apostrophe, as the compiler check requires) and the count agrees with the declared length. The name is
<MODULE>_<NAME>, MODULE being the file stem in upper case (the parent folder for mod.rs). Each moved list is written
eight items to a line at the end of `words: [`. Rust comments inside a moved list move above its constant.
"""
import ast
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ENGLISH = ROOT / "crates" / "lingua" / "src" / "english"
RON = ROOT / "languages" / "en" / "function" / "lists.ron"

FILES = [
    "roles.rs", "sequence.rs", "peel.rs", "analyze.rs", "frame.rs", "frame/b2.rs", "frame/conjoined.rs",
    "reference/repair.rs", "reference/back.rs", "read/lines.rs", "graph/verdict.rs", "graph/bind_legacy.rs",
]
FILES += sorted(p.relative_to(ENGLISH).as_posix() for p in (ENGLISH / "constructions").rglob("*.rs")
                if not p.stem.endswith("tests"))

# The lists that move, by "file:CONSTANT". Every other string list is kept, with its reason in the report.
MOVES = {
    "roles.rs:AUX", "roles.rs:PRON", "roles.rs:DET", "roles.rs:PREP", "roles.rs:ADV_PLACE", "roles.rs:ADV_TIME",
    "roles.rs:WEATHER_VERBS", "roles.rs:SEASON_WORDS", "roles.rs:OTHER_NOUNS",
    "sequence.rs:SUBJECTS", "sequence.rs:SUBORDINATORS", "sequence.rs:PREPS_WITH", "sequence.rs:PREPS_PLACE",
    "sequence.rs:DETS", "sequence.rs:HOMOGRAPHS",
    "peel.rs:WH", "peel.rs:AUX", "peel.rs:NO_ADDRESS_AFTER", "peel.rs:SUBJECT", "peel.rs:PAST", "peel.rs:AGAIN_IS_TIME",
    "analyze.rs:BE", "analyze.rs:IGNORE", "analyze.rs:PREPS", "analyze.rs:STOP", "analyze.rs:PRONOUNS", "analyze.rs:DETS",
    "frame.rs:PREPS", "frame.rs:DETS", "frame.rs:POSS", "frame.rs:DAY_WORDS", "frame.rs:PRONOUNS",
    "frame/b2.rs:ASKERS", "frame/b2.rs:LINKERS",
    "read/lines.rs:STOCK_PLACES", "graph/verdict.rs:WANTS", "graph/bind_legacy.rs:PLACES",
    "constructions/errors.rs:PREPOSITIONS", "constructions/errors.rs:MODALS", "constructions/errors.rs:NOT_NAMES",
    "constructions/read/hedge.rs:OPENERS", "constructions/read/question.rs:ASKERS",
    "constructions/read/question.rs:OPERATORS", "constructions/simple.rs:DAY_WORDS",
    "constructions/voice.rs:YES", "constructions/voice.rs:NO", "constructions/voice.rs:THANKS",
    "constructions/voice.rs:FAREWELLS",
}

HEAD = re.compile(r"^(\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+([A-Z][A-Z0-9_]*)\s*:\s*([^=]*?)\s*=)(.*)$")
LEMMA = re.compile(r"^[a-z' \-]+$")
ARRAY_LEN = re.compile(r"\[\s*&str\s*;\s*(\d+)\s*\]$")


def blocks(lines):
    """Yield (start, end, name, typ, head, body) for each string-typed constant; 0-based, end inclusive.

    body is the right-hand side with its trailing ';' removed, the lines joined by newlines."""
    i = 0
    while i < len(lines):
        m = HEAD.match(lines[i])
        if not m or "str" not in m.group(3):
            i += 1
            continue
        head, name, typ, rest = m.group(1), m.group(2), m.group(3), m.group(4)
        j, text = i, rest
        depth = 0
        while True:
            depth += sum(text.count(c) for c in "[(") - sum(text.count(c) for c in "])")
            if depth <= 0 and text.rstrip().endswith(";"):
                break
            j += 1
            text = lines[j]
        body_lines = [rest] + lines[i + 1:j + 1]
        body = "\n".join(body_lines).strip()
        body = body[:-1].rstrip() if body.endswith(";") else body
        yield i, j, name, typ, head, body
        i = j + 1


def plain_items(body):
    """The items of a list of string literals, with Rust comment lines set aside; None when it is not one."""
    kept, notes = [], []
    for line in body.split("\n"):
        stripped = line.strip()
        if stripped.startswith("//"):
            notes.append(stripped[2:].strip())
        else:
            if "//" in line:
                return None, notes
            kept.append(line)
    expr = "\n".join(kept).strip()
    if expr.startswith("&"):
        expr = expr[1:].strip()
    if not expr.startswith("["):
        return None, notes
    try:
        value = ast.literal_eval(expr)
    except (ValueError, SyntaxError):
        return None, notes
    if not isinstance(value, list) or not all(isinstance(x, str) for x in value):
        return None, notes
    return value, notes


def module_of(rel):
    parts = Path(rel).with_suffix("").parts
    if parts[-1] == "mod":
        parts = parts[:-1]
    return parts[-1].upper()


def run_list():
    for rel in FILES:
        path = ENGLISH / rel
        lines = path.read_text(encoding="utf-8").split("\n")
        for start, end, name, typ, _head, body in blocks(lines):
            key = f"{rel}:{name}"
            items, notes = plain_items(body)
            if items is None:
                continue
            ok = all(LEMMA.match(x) for x in items)
            print(f"{key} [{start+1}-{end+1}] n={len(items)} type={typ} lemma_ok={ok} "
                  f"move={key in MOVES} notes={notes or '-'}")
            print("    " + " | ".join(items))


def apply_moves():
    ron_lines = RON.read_text(encoding="utf-8").split("\n")
    close = ron_lines.index("    pairs: [") - 1
    assert ron_lines[close] == "    ],", "the words block must end just before pairs"
    new_ron = []
    done = []
    for rel in FILES:
        path = ENGLISH / rel
        lines = path.read_text(encoding="utf-8").split("\n")
        edits = []
        for start, end, name, typ, head, body in blocks(lines):
            key = f"{rel}:{name}"
            if key not in MOVES:
                continue
            items, notes = plain_items(body)
            assert items is not None, f"{key} is not a plain list"
            bad = [x for x in items if not LEMMA.match(x) or '"' in x or "\\" in x]
            assert not bad, f"{key} has items that cannot move: {bad}"
            m = ARRAY_LEN.search(typ)
            if m:
                assert int(m.group(1)) == len(items), f"{key}: declared {m.group(1)}, has {len(items)}"
            elif not typ.strip().startswith("&["):
                raise AssertionError(f"{key}: unexpected type {typ}")
            indent = re.match(r"\s*", lines[start]).group(0)
            full = f"{module_of(rel)}_{name}"
            macro = f"word_list!({full})" if m else f"&word_list!({full})"
            # The head of the declaration already holds its indentation.
            replacement = [f"{indent}// {note}" for note in notes] + [f"{head} {macro};"]
            edits.append((start, end, replacement))
            body_lines = []
            for k in range(0, len(items), 8):
                chunk = ", ".join(f'"{x}"' for x in items[k:k + 8])
                body_lines.append(f"            {chunk},")
            new_ron.append(f"        (name: \"{full}\", words: [")
            new_ron.extend(body_lines)
            new_ron.append("        ]),")
            done.append(full)
        for start, end, replacement in sorted(edits, reverse=True):
            lines[start:end + 1] = replacement
        if edits:
            path.write_text("\n".join(lines), encoding="utf-8")
    ron_lines[close:close] = new_ron
    RON.write_text("\n".join(ron_lines), encoding="utf-8")
    print(f"moved {len(done)} of {len(MOVES)} lists: {', '.join(done)}")


def main():
    if "--list" in sys.argv:
        run_list()
    elif "--apply" in sys.argv:
        apply_moves()
    else:
        print(__doc__)


if __name__ == "__main__":
    main()
