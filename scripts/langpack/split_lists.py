"""Cuts languages/en/function/lists.ron into three files: lists-1.ron, lists-2.ron and lists-3.ron.

The word lists keep their order. The first third (30 lists) goes to lists-1.ron, the second third (30) to
lists-2.ron, the rest (29) to lists-3.ron, which also takes the two pair lists. Each file starts with the header
comment and the enable line. Run once; it writes the three files and leaves lists.ron for the caller to delete.

Usage: python split_lists.py
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTION = ROOT / "languages" / "en" / "function"
SOURCE = FUNCTION / "lists.ron"
PARTS = 3
HEADER = [
    "// The constant word lists of the English lexicon, included by crates/lingua/src/english/mod.rs, every item in source "
    "order. A list of pairs keeps the second item as the variant name.",
    "#![enable(implicit_some, unwrap_variant_newtypes)]",
]
ENTRY = "        (name: "


def fail(message):
    sys.exit(f"split_lists: {message}")


def entries(block):
    """The lines of a block of lists, cut into one group of lines per list."""
    groups = []
    for line in block:
        if line.startswith(ENTRY):
            groups.append([line])
        elif groups:
            groups[-1].append(line)
        else:
            fail(f"a line before the first list: {line!r}")
    for group in groups:
        if group[-1] != "        ]),":
            fail(f"a list does not end with '        ]),': {group[-1]!r}")
    return groups


def main():
    lines = SOURCE.read_text(encoding="utf-8").splitlines()
    if not lines[0].startswith("//") or lines[1] != "Lists(":
        fail("the first lines are not the comment and 'Lists('")
    words_open = lines.index("    words: [")
    words_close = lines.index("    ],", words_open)
    pairs_open = lines.index("    pairs: [")
    pairs_close = lines.index("    ],", pairs_open)
    if lines[-1] != ")" or not words_close < pairs_open < pairs_close:
        fail("the layout is not words, then pairs, then ')'")

    words = entries(lines[words_open + 1 : words_close])
    pairs = entries(lines[pairs_open + 1 : pairs_close])
    if len(words) != 89 or len(pairs) != 2:
        fail(f"expected 89 word lists and 2 pair lists, found {len(words)} and {len(pairs)}")

    per_part = -(-len(words) // PARTS)
    for part in range(1, PARTS + 1):
        chunk = words[(part - 1) * per_part : part * per_part]
        out = HEADER + ["Lists(", "    words: ["]
        out += [line for group in chunk for line in group]
        out += ["    ],"]
        if part == PARTS:
            out += ["    pairs: ["]
            out += [line for group in pairs for line in group]
            out += ["    ],"]
        out += [")"]
        target = FUNCTION / f"lists-{part}.ron"
        target.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
        print(f"{target.name}: {len(chunk)} word lists" + (f", {len(pairs)} pair lists" if part == PARTS else ""))


if __name__ == "__main__":
    main()
