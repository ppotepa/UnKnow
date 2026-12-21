"""Tag the special forms of English words for the next batch (packet B00b-H1, part 2).

Reads the irregular tables of crates/lingua/src/english/irregular.rs and the word
rows of languages/en/lexicon/words-*.ron. Writes one tab-separated report:
a header line, then one line per (lemma, category) that has a special form in the
tables or in the lexicon, then lines that start with '#' that count and list what
disagrees. Nothing is written except the --out file.

Usage:
  python -I -B scripts/langpack/tag_forms.py --out <file> [--repo <checkout>]

Standard library only.
"""

import argparse
import re
import sys
from pathlib import Path

# Table name -> category of the lemmas it holds.
TABLE_CATS = {
    "IRREGULAR_VERBS": "verb",
    "VARIANT_VERBS": "verb",
    "IRREGULAR_NOUNS": "noun",
    "UNCOUNTABLE": "noun",
    "VARIANT_NOUNS": "noun",
    "IRREGULAR_ADJS": "adj",
}
CAT_NAMES = {"Noun": "noun", "Verb": "verb", "Adj": "adj", "Adv": "adv"}
HEADER = [
    "lemma", "cat", "past", "participle", "plural", "comparative", "superlative",
    "mass", "variants", "in_lexicon", "lexicon_irregular",
]

DECL = re.compile(r"pub const (\w+):([^=]*)=\s*\[(.*?)\];", re.S)
TUPLE = re.compile(r"\(([^()]*)\)")
QUOTED = re.compile(r'"([^"]*)"')
LEX_ROW = re.compile(r"\(\s*lemma:([^()]*)\)")
LEX_CAT = re.compile(r"\bcat:\s*(\w+)")
LEX_IRR = re.compile(r"\birregular:\s*\[([^\]]*)\]")


def strip_comments(text):
    """Drop the whole-line comments of a Rust or RON file."""
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


def read_tables(path):
    """Return ({table name: list of row tuples}, {table name: declared length})."""
    text = strip_comments(path.read_text(encoding="utf-8"))
    tables, declared = {}, {}
    for m in DECL.finditer(text):
        name = m.group(1)
        if name not in TABLE_CATS:
            continue
        body = m.group(3)
        if "(" in body:
            tables[name] = [tuple(p.strip().strip('"') for p in t.split(",")) for t in TUPLE.findall(body)]
        else:
            tables[name] = [(s,) for s in QUOTED.findall(body)]
        size = re.search(r";\s*(\d+)\s*\]", m.group(2))
        declared[name] = int(size.group(1)) if size else None
    absent = sorted(set(TABLE_CATS) - set(tables))
    if absent:
        sys.exit("tag_forms: tables not found in irregular.rs: " + ", ".join(absent))
    return tables, declared


def read_lexicon(paths):
    """Return ({(lemma, cat): irregular list}, rows per file, repeated keys, rows not parsed)."""
    entries, per_file, repeated, unparsed = {}, {}, [], 0
    for path in paths:
        text = strip_comments(path.read_text(encoding="utf-8"))
        found = 0
        for m in LEX_ROW.finditer(text):
            body = m.group(1)
            lemma = QUOTED.match(body.lstrip())
            cat = LEX_CAT.search(body)
            if lemma is None or cat is None:
                continue
            irr = LEX_IRR.search(body)
            key = (lemma.group(1), CAT_NAMES.get(cat.group(1), cat.group(1).lower()))
            if key in entries:
                repeated.append("%s/%s" % key)
            entries.setdefault(key, QUOTED.findall(irr.group(1)) if irr else [])
            found += 1
        per_file[path.name] = found
        unparsed += len(re.findall(r"\blemma:", text)) - found
    return entries, per_file, repeated, unparsed


def main():
    ap = argparse.ArgumentParser(description="Tag the special forms of English words.")
    ap.add_argument("--out", required=True, type=Path, help="the tab-separated report to write")
    ap.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[2],
                    help="the checkout root (default: the one this script sits in)")
    args = ap.parse_args()
    repo = args.repo

    tables, declared = read_tables(repo / "crates/lingua/src/english/irregular.rs")
    lex, per_file, repeated, unparsed = read_lexicon(
        sorted((repo / "languages/en/lexicon").glob("words-*.ron")))

    verb_main = {r[0]: (r[1], r[2]) for r in tables["IRREGULAR_VERBS"]}
    noun_main = {r[0]: r[1] for r in tables["IRREGULAR_NOUNS"]}
    adj_main = {r[0]: (r[1], r[2]) for r in tables["IRREGULAR_ADJS"]}
    mass = {r[0] for r in tables["UNCOUNTABLE"]}
    verb_var, noun_var = {}, {}
    for lemma, text, form in tables["VARIANT_VERBS"]:
        verb_var.setdefault(lemma, []).append((form.split("::")[-1], text))
    for lemma, text in tables["VARIANT_NOUNS"]:
        noun_var.setdefault(lemma, []).append(("plural", text))
    variants_of = {"verb": verb_var, "noun": noun_var}

    def expected(lemma, cat):
        """The forms the tables give (main forms, then variants), as the lexicon's list should hold them."""
        if cat == "verb":
            base = list(verb_main.get(lemma, ()))
        elif cat == "noun":
            base = [noun_main[lemma]] if lemma in noun_main else ([lemma] if lemma in mass else [])
        elif cat == "adj":
            base = list(adj_main.get(lemma, ()))
        else:
            base = []
        return base + [text for _, text in variants_of.get(cat, {}).get(lemma, [])]

    keys = set(lex_key for lex_key, items in lex.items() if items)
    for name, rows in tables.items():
        for row in rows:
            keys.add((row[0], TABLE_CATS[name]))

    lines = ["\t".join(HEADER)]
    for lemma, cat in sorted(keys):
        past, part = verb_main.get(lemma, ("-", "-")) if cat == "verb" else ("-", "-")
        plural = noun_main.get(lemma, "-") if cat == "noun" else "-"
        comp, sup = adj_main.get(lemma, ("-", "-")) if cat == "adj" else ("-", "-")
        variants = variants_of.get(cat, {}).get(lemma, [])
        is_mass = cat == "noun" and lemma in mass
        in_lex = (lemma, cat) in lex
        lex_list = lex.get((lemma, cat), [])
        lines.append("\t".join([
            lemma, cat, past, part, plural, comp, sup,
            "yes" if is_mass else "-",
            ";".join("%s=%s" % (form, text) for form, text in variants) or "-",
            "yes" if in_lex else "no",
            ",".join(lex_list) or "-",
        ]))

    counts = []
    for name, cat in TABLE_CATS.items():
        rows = tables[name]
        lemmas = {r[0] for r in rows}
        missing = sorted(l for l in lemmas if (l, cat) not in lex)
        counts.append("# %s: rows %d (declared %s), repeated lemma rows %d, lemmas with no lexicon %s row %d: %s" % (
            name, len(rows), declared[name], len(rows) - len(lemmas), cat, len(missing),
            ", ".join(missing) or "none"))

    disagree = []
    for lemma, cat in sorted(lex):
        want = expected(lemma, cat)
        have = lex[(lemma, cat)]
        if set(want) != set(have):
            disagree.append("#   %s/%s: table %s; lexicon %s" % (
                lemma, cat, ",".join(want) or "-", ",".join(have) or "-"))
    counts.append("# lexicon rows whose irregular list disagrees with the tables: %d" % len(disagree))
    counts.extend(disagree)

    marks = sorted(l for (l, cat), items in lex.items() if cat == "noun" and items == [l] and l not in mass)
    counts.append("# noun rows whose irregular list is the lemma itself, not in UNCOUNTABLE: %d: %s" % (
        len(marks), ", ".join(marks) or "none"))
    counts.append("# lexicon word rows per file: %s; rows with a repeated lemma/cat: %d%s; rows not parsed: %d" % (
        ", ".join("%s %d" % kv for kv in per_file.items()), len(repeated),
        (" (" + ", ".join(repeated) + ")") if repeated else "", unparsed))

    args.out.parent.mkdir(parents=True, exist_ok=True)
    with open(args.out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines + counts) + "\n")
    print("tag_forms: %d form rows, %d count lines -> %s" % (len(lines) - 1, len(counts), args.out))


if __name__ == "__main__":
    main()
