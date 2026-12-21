"""Type the irregular forms of the English lexicon rows (packet B03-H1).

Reads the six hand tables (a copy of crates/lingua/src/english/irregular.rs, given
with --tables) and the lexicon parts languages/en/lexicon/words-1.ron and words-2.ron.
The forms come from the tables, by word and category (C3 of the langpack contracts):

  verb:  IRREGULAR_VERBS gives past and part; VARIANT_VERBS gives variants.
  noun:  UNCOUNTABLE gives mass; IRREGULAR_NOUNS gives plural; VARIANT_NOUNS gives variants.
  adj:   IRREGULAR_ADJS gives comparative and superlative.

A word that has `irregular: [...]` and that no table gives is typed from its own list when
it is a noun with one form (speech); any other such word stops the run.

Without --write the script only reports. With --write it replaces each `irregular: [...]`
by typed fields, adds `mass: true` where a mass noun has no list, and writes forms.ron
(words that give forms and have no row in the word table). Nothing is written when a
check finds a problem outside the expected difference (grain).

Checks, on the text it would write:
  - rows changed per file;
  - each of the six tables rebuilt from the typed fields, compared as sets with the hand table;
  - the old irregular list of each row, rebuilt by the rule of C3, compared with the list it had.

Usage:
  python -I -B scripts/langpack/tag_forms.py --tables <copy of irregular.rs> [--write] [--repo <checkout>]

Standard library only.
"""

import argparse
import re
import sys
from pathlib import Path

LEXICON_FILES = ["words-1.ron", "words-2.ron"]
FORMS_FILE = "forms.ron"
FORMS_HEAD = [
    "// Words that give forms and have no row of their own in the word table yet.",
    "#![enable(implicit_some, unwrap_variant_newtypes)]",
    "",
    "Lexicon(words: [",
]
FORMS_ROWS = [
    '    (lemma: "many", cat: Adj, comparative: "more", superlative: "most", level: A1, forms_only: true),',
    '    (lemma: "much", cat: Adj, comparative: "more", superlative: "most", level: A1, forms_only: true),',
]
TABLE_NAMES = ["IRREGULAR_VERBS", "VARIANT_VERBS", "IRREGULAR_NOUNS", "UNCOUNTABLE", "VARIANT_NOUNS", "IRREGULAR_ADJS"]
# Forms the engine still keeps in code until batch B04 (C3): the packet gives them per word.
EXTRA = {("be", "Verb"): {"third": "is", "ing": "being"}, ("have", "Verb"): {"third": "has"}}
# The order of the typed fields in a row, after `concept`.
ORDER = ["third", "past", "part", "ing", "plural", "comparative", "superlative", "variants", "mass"]
# Rows the packet expects to differ between the old lists and the rebuilt lists.
EXPECTED_DIFF = {("grain", "Noun")}

DECL = re.compile(r"pub const (\w+):([^=]*)=\s*\[(.*?)\];", re.S)
TUPLE = re.compile(r"\(([^()]*)\)")
QUOTED = re.compile(r'"([^"]*)"')
ROW = re.compile(r"^(\s*)\((lemma: .*)\)(,?)\s*$")
IRR = re.compile(r"irregular: \[[^\]]*\]")
STRING_FIELDS = ["third", "past", "part", "ing", "plural", "comparative", "superlative"]


def read_tables(path):
    """Return {table name: list of row tuples} and {table name: declared length}."""
    lines = [l for l in path.read_text(encoding="utf-8").split("\n") if not l.lstrip().startswith("//")]
    text = "\n".join(lines)
    tables, declared = {}, {}
    for m in DECL.finditer(text):
        name, body = m.group(1), m.group(3)
        if name not in TABLE_NAMES:
            continue
        if "(" in body:
            rows = [tuple(p.strip().strip('"') for p in t.split(",")) for t in TUPLE.findall(body)]
            if name == "VARIANT_VERBS":
                rows = [(l, t, f.split("::")[-1]) for l, t, f in rows]
        else:
            rows = [(s,) for s in QUOTED.findall(body)]
        size = re.search(r";\s*(\d+)\s*\]", m.group(2))
        tables[name] = rows
        declared[name] = int(size.group(1)) if size else None
    missing = [n for n in TABLE_NAMES if n not in tables]
    if missing:
        sys.exit("tag_forms: tables not found: " + ", ".join(missing))
    return tables, declared


def parse_row(body):
    """The lemma, category, old irregular list (None when absent) and typed fields of a row body."""
    row = {
        "lemma": re.match(r'lemma: "([^"]*)"', body).group(1),
        "cat": re.search(r"\bcat: (\w+)", body).group(1),
    }
    irr = re.search(r"irregular: \[([^\]]*)\]", body)
    row["irregular"] = QUOTED.findall(irr.group(1)) if irr else None
    typed = {}
    for key in STRING_FIELDS:
        m = re.search(r'\b%s: "([^"]*)"' % key, body)
        if m:
            typed[key] = m.group(1)
    v = re.search(r"variants: \[([^\]]*)\]", body)
    typed["variants"] = re.findall(r'\((\w+), "([^"]*)"\)', v.group(1)) if v else []
    if re.search(r"\bmass: true", body):
        typed["mass"] = True
    row["typed"] = typed
    return row


def scan(name, text, problems):
    """The lines of a part, and for each row line its index, indent, body and comma."""
    lines = text.split("\n")
    rows = []
    for i, line in enumerate(lines):
        if not re.match(r"\s*\(lemma: ", line):
            continue
        m = ROW.match(line)
        if m is None:
            problems.append("%s:%d: a row not in the one-line form" % (name, i + 1))
            continue
        rows.append({"file": name, "line": i, "indent": m.group(1), "body": m.group(2), "comma": m.group(3)})
    return lines, rows


def derive(lemma, cat, tables):
    """The typed fields the hand tables give a word, by its category (C3)."""
    typed, variants = {}, []
    if cat == "Verb":
        for l, past, part in tables["IRREGULAR_VERBS"]:
            if l == lemma:
                typed["past"], typed["part"] = past, part
        variants = [(f, t) for l, t, f in tables["VARIANT_VERBS"] if l == lemma]
    elif cat == "Noun":
        if lemma in {r[0] for r in tables["UNCOUNTABLE"]}:
            typed["mass"] = True
        for l, plural in tables["IRREGULAR_NOUNS"]:
            if l == lemma and "mass" not in typed:
                typed["plural"] = plural
        variants = [("Plural", t) for l, t in tables["VARIANT_NOUNS"] if l == lemma]
    elif cat == "Adj":
        for l, comp, sup in tables["IRREGULAR_ADJS"]:
            if l == lemma:
                typed["comparative"], typed["superlative"] = comp, sup
    if variants:
        typed["variants"] = variants
    typed.update(EXTRA.get((lemma, cat), {}))
    return typed


def render(typed):
    """The typed fields as RON text, in the order of ORDER."""
    out = []
    for key in ORDER:
        if key not in typed:
            continue
        if key == "variants":
            out.append("variants: [" + ", ".join('(%s, "%s")' % (f, t) for f, t in typed[key]) + "]")
        elif key == "mass":
            out.append("mass: true")
        else:
            out.append('%s: "%s"' % (key, typed[key]))
    return out


def rewrite(row, tables, problems):
    """The new body of a row: typed fields in place of `irregular`, or after `concept` when there was none."""
    body, old = row["body"], row["irregular"]
    typed = derive(row["lemma"], row["cat"], tables)
    if old is not None and not typed:
        if row["cat"] == "Noun" and len(old) == 1:
            typed = {"plural": old[0]}
        else:
            problems.append("%s:%d %s/%s: irregular %s and no table gives its forms"
                            % (row["file"], row["line"] + 1, row["lemma"], row["cat"], old))
            return body
    fields = render(typed)
    if old is not None:
        return IRR.sub(lambda m: ", ".join(fields), body, count=1)
    if fields:
        m = re.search(r'concept: "[^"]*"', body) or re.search(r"\bcat: \w+", body)
        return body[:m.end()] + ", " + ", ".join(fields) + body[m.end():]
    return body


def rebuilt(row):
    """The old irregular list of a row, rebuilt by the rule of C3."""
    t, cat = row["typed"], row["cat"]
    if cat == "Verb":
        base = [x for x in (t.get("past"), t.get("part")) if x]
    elif cat == "Noun":
        base = [row["lemma"]] if t.get("mass") else ([t["plural"]] if "plural" in t else [])
    elif cat == "Adj":
        base = [x for x in (t.get("comparative"), t.get("superlative")) if x]
    else:
        base = []
    return base + [text for _, text in t["variants"]]


def table_sets(rows, problems):
    """The rows of the six tables, rebuilt from the typed fields of the rows."""
    sets = {n: [] for n in TABLE_NAMES}
    for r in rows:
        t, lemma, cat = r["typed"], r["lemma"], r["cat"]
        if cat == "Verb":
            if "past" in t:
                sets["IRREGULAR_VERBS"].append((lemma, t["past"], t["part"]))
            sets["VARIANT_VERBS"] += [(lemma, text, f) for f, text in t["variants"] if f in ("Base", "Past", "Participle")]
        elif cat == "Noun":
            if t.get("mass"):
                sets["UNCOUNTABLE"].append(lemma)
            if "plural" in t:
                sets["IRREGULAR_NOUNS"].append((lemma, t["plural"]))
            sets["VARIANT_NOUNS"] += [(lemma, text) for f, text in t["variants"] if f == "Plural"]
        elif cat == "Adj" and "comparative" in t:
            sets["IRREGULAR_ADJS"].append((lemma, t["comparative"], t["superlative"]))
        for f, text in t["variants"]:
            if (cat, f) not in {("Verb", "Base"), ("Verb", "Past"), ("Verb", "Participle"), ("Noun", "Plural")}:
                problems.append("%s/%s: variant %s not placed in a table" % (lemma, cat, f))
    return sets


def check_tables(tables, declared, rows, problems):
    """Compare the rebuilt tables with the hand tables as sets; return the report lines."""
    sets = table_sets(rows, problems)
    out = []
    for name in TABLE_NAMES:
        hand = tables[name]
        want = {r if len(r) > 1 else r[0] for r in hand}
        got_list = sets[name]
        got = set(got_list)
        line = "TABLE %s: hand %d rows (declared %s), rebuilt %d rows" % (
            name, len(hand), declared[name], len(got_list))
        if want == got and len(got_list) == len(got):
            out.append(line + ": equal as sets")
        else:
            only_hand = sorted(want - got)
            only_ron = sorted(got - want)
            out.append(line + ": DIFFERS; only in hand table: %s; only in RON: %s" % (
                ", ".join(map(str, only_hand)) or "none", ", ".join(map(str, only_ron)) or "none"))
    return out


def main():
    ap = argparse.ArgumentParser(description="Type the irregular forms of the English lexicon rows.")
    ap.add_argument("--tables", required=True, type=Path, help="a copy of irregular.rs with the six hand tables")
    ap.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[2],
                    help="the checkout root (default: the one this script sits in)")
    ap.add_argument("--write", action="store_true", help="write the changed parts and forms.ron")
    args = ap.parse_args()

    tables, declared = read_tables(args.tables)
    lex_dir = args.repo / "languages/en/lexicon"
    problems = []

    old_texts, new_texts, rows_by_file = {}, {}, {}
    all_rows, old_lists = [], []
    for name in LEXICON_FILES:
        text = (lex_dir / name).read_bytes().decode("utf-8")
        if "\r" in text:
            problems.append("%s: carriage returns in the file" % name)
        lines, rows = scan(name, text, problems)
        old_texts[name] = lines
        changed = 0
        for r in rows:
            r.update(parse_row(r["body"]))
            new_body = rewrite(r, tables, problems)
            if new_body != r["body"]:
                changed += 1
            lines[r["line"]] = "%s(%s)%s" % (r["indent"], new_body, r["comma"])
            old_lists.append((r["file"], r["line"] + 1, r["lemma"], r["cat"], r["irregular"] or []))
        rows_by_file[name] = (len(rows), changed)
        new_texts[name] = "\n".join(lines)

    forms_text = "\n".join(FORMS_HEAD + FORMS_ROWS + ["])", ""])
    new_texts[FORMS_FILE] = forms_text
    _, forms_rows = scan(FORMS_FILE, forms_text, problems)

    # Check the text that would be written: parse the new rows back from it.
    checked = []
    for name in LEXICON_FILES + [FORMS_FILE]:
        _, rows = scan(name, new_texts[name], problems)
        for r in rows:
            r.update(parse_row(r["body"]))
            checked.append(r)
    leftover = sum(1 for r in checked if "irregular" in r["body"])

    diffs = []
    for file, line, lemma, cat, old in old_lists:
        new = next(r for r in checked if r["file"] == file and r["line"] == line - 1)
        want = rebuilt(new)
        if want != old:
            diffs.append((lemma, cat, file, line, old, want))
    unexpected = [d for d in diffs if (d[0], d[1]) not in EXPECTED_DIFF]

    report = []
    report.append("tag_forms: mode %s; tables %s" % ("write" if args.write else "report", args.tables))
    for name in LEXICON_FILES:
        n, changed = rows_by_file[name]
        report.append("ROWS %s: %d rows, %d changed" % (name, n, changed))
    report.append("ROWS %s: %d rows (new file)" % (FORMS_FILE, len(forms_rows)))
    report.append("ROWS with irregular after the rewrite: %d" % leftover)
    report += check_tables(tables, declared, checked, problems)
    report.append("OLD LISTS: %d rows whose rebuilt list differs from the list they had: %d"
                  % (len(old_lists), len(diffs)))
    for lemma, cat, file, line, old, want in diffs:
        tag = "expected" if (lemma, cat) in EXPECTED_DIFF else "UNEXPECTED"
        report.append("  %s %s/%s (%s:%d): had %s; rebuilt %s" % (
            tag, lemma, cat, file, line, old or "-", want or "-"))
    for p in problems:
        report.append("PROBLEM " + p)

    print("\n".join(report))

    if not args.write:
        print("not written (report mode)")
        return 0
    if problems or unexpected:
        print("NOT WRITTEN: %d problems, %d unexpected list differences" % (len(problems), len(unexpected)))
        return 1
    for name in LEXICON_FILES + [FORMS_FILE]:
        with open(lex_dir / name, "wb") as fh:
            fh.write(new_texts[name].encode("utf-8"))
        on_disk = (lex_dir / name).read_bytes().decode("utf-8")
        print("WRITTEN %s: %s" % (name, "identical to the checked text" if on_disk == new_texts[name] else "DIFFERENT"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
