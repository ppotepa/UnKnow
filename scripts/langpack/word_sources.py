#!/usr/bin/env python3
"""Count the English words written in the four places of the language package.

L is the lexicon (languages/en/lexicon/words-1.ron, words-2.ron), C the core table
(core.ron), G the general words (general-1.ron to general-4.ron), W the world pack
words (world/packs/core/en/words.txt). A key is (spelling, category).

Writes word-sources.tsv and word-sources-summary.txt under --out; read only otherwise.
Special forms are the forms the rules of English spelling do not give (is_regular).
Concepts are compared as text. A reader stops with file and line on what it does not
understand.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from collections import Counter, defaultdict, namedtuple

PLACES = ("L", "C", "G", "W")
PLACE_NAMES = {"L": "lexicon", "C": "core", "G": "general", "W": "world"}
LEX_FILES = ("languages/en/lexicon/words-1.ron", "languages/en/lexicon/words-2.ron")
CORE_FILE = "languages/en/lexicon/core.ron"
GEN_FILES = tuple(f"languages/en/lexicon/general-{i}.ron" for i in range(1, 5))
WORLD_FILE = "world/packs/core/en/words.txt"
LEX_CATS = {"Noun": "noun", "Verb": "verb", "Adj": "adjective", "Adv": "adverb"}
WORLD_CATS = {"n": "noun", "v": "verb", "adj": "adjective", "adv": "adverb", "phr": "phrase"}
TYPED_KEYS = ("third", "past", "part", "ing", "plural", "comparative", "superlative", "variants")
LEX_KEYS = {"lemma", "cat", "concept", "irregular", "class", "register", "level", "mass"} | set(TYPED_KEYS)
CORE_KEYS = {"concept", "verb", "forms", "alt", "alt_pl", "gen", "person", "mass"}
GEN_KEYS = {"name", "cat", "concept", "reading", "plain", "own"}
OWN_KEYS = {"word", "concept", "forms"}
VOWELS = frozenset("aeiou")

Entry = namedtuple("Entry", "place spelling category concept forms where")
AltRef = namedtuple("AltRef", "spelling category concept forms where")


class Ident(str):
    """An unquoted name such as Noun or A1."""


class Positional(list):
    """A tuple without field names, such as (Past, "lay")."""


class Stop(Exception):
    """A file:line message; the script stops with it."""

    def __init__(self, path, line, message):
        super().__init__(f"{path}:{line}: {message}")


# ---------------------------------------------------------------- RON subset

ESCAPES = {'"': '"', "\\": "\\", "n": "\n", "t": "\t"}


def tokenize(text, path):
    """Tokens are (kind, value, line). Only #! headers and // notes are skipped."""
    toks, i, line, n = [], 0, 1, len(text)
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
        elif c in " \t\r":
            i += 1
        elif text.startswith("//", i) or text.startswith("#!", i):
            end = text.find("\n", i)
            i = n if end < 0 else end
        elif c == '"':
            j, buf = i + 1, []
            while True:
                if j >= n or text[j] == "\n":
                    raise Stop(path, line, "unterminated string")
                if text[j] == '"':
                    break
                if text[j] == "\\":
                    if text[j + 1:j + 2] not in ESCAPES:
                        raise Stop(path, line, "unknown escape")
                    buf.append(ESCAPES[text[j + 1]])
                    j += 2
                else:
                    buf.append(text[j])
                    j += 1
            toks.append(("str", "".join(buf), line))
            i = j + 1
        elif c in "()[],:":
            toks.append((c, c, line))
            i += 1
        elif c.isalpha() or c == "_":
            j = i
            while j < n and (text[j].isalnum() or text[j] == "_"):
                j += 1
            toks.append(("ident", text[i:j], line))
            i = j
        else:
            raise Stop(path, line, f"unexpected character {c!r}")
    return toks


class Parser:
    def __init__(self, toks, path):
        self.toks, self.pos, self.path = toks, 0, path

    def peek(self, ahead=0):
        q = self.pos + ahead
        if q < len(self.toks):
            return self.toks[q]
        return (None, "end of file", self.toks[-1][2] if self.toks else 1)

    def fail(self, message):
        kind, val, line = self.peek()
        raise Stop(self.path, line, f"{message}, found {val!r}")

    def take(self, kind):
        if self.peek()[0] != kind:
            self.fail(f"expected {kind!r}")
        self.pos += 1

    def close_or_comma(self, closer):
        if self.peek()[0] == ",":
            self.pos += 1
        elif self.peek()[0] != closer:
            self.fail(f"expected ',' or {closer!r}")

    def document(self):
        value = self.value()
        if self.pos != len(self.toks) or not isinstance(value, dict) or "__name__" not in value:
            raise Stop(self.path, 1, "the file must be one named structure")
        return value

    def value(self):
        kind, val, line = self.peek()
        if kind == "str":
            self.pos += 1
            return val
        if kind == "[":
            self.pos += 1
            items = []
            while self.peek()[0] != "]":
                items.append(self.value())
                self.close_or_comma("]")
            self.pos += 1
            return items
        if kind == "(":
            self.pos += 1
            after_name = self.peek(1)[0]
            if self.peek()[0] == "ident" and after_name == ":":
                return self.fields(line)
            return self.positional()
        if kind == "ident":
            self.pos += 1
            if self.peek()[0] == "(":
                self.pos += 1
                if val == "Some":
                    inner = self.value()
                    self.take(")")
                    return inner
                named = self.fields(line)
                named["__name__"] = val
                return named
            if val in ("true", "false"):
                return val == "true"
            return Ident(val)
        self.fail("expected a value")

    def positional(self):
        items = []
        while self.peek()[0] != ")":
            items.append(self.value())
            self.close_or_comma(")")
        self.pos += 1
        return Positional(items)

    def fields(self, line):
        out = {"__line__": line}
        while self.peek()[0] != ")":
            kind, key, key_line = self.peek()
            if kind != "ident":
                self.fail("expected a field name")
            self.pos += 1
            self.take(":")
            if key in out:
                raise Stop(self.path, key_line, f"field {key} given twice")
            out[key] = self.value()
            self.close_or_comma(")")
        self.pos += 1
        return out


def load_rows(root, rel, name, list_key):
    with open(os.path.join(root, *rel.split("/")), encoding="utf-8") as fh:
        top = Parser(tokenize(fh.read(), rel), rel).document()
    extra = set(top) - {"__name__", "__line__", list_key}
    if top["__name__"] != name or extra or not isinstance(top.get(list_key), list):
        raise Stop(rel, top["__line__"], f"expected {name}({list_key}: [...])")
    return top[list_key]


# ------------------------------------------------------------ field helpers

def check_keys(row, allowed, path):
    for key in row:
        if key not in allowed and not key.startswith("__"):
            raise Stop(path, row["__line__"], f"unknown field {key}")


def _plain(x):
    return isinstance(x, str) and not isinstance(x, Ident)


def text_of(row, key, path, required=True):
    if key not in row:
        if required:
            raise Stop(path, row["__line__"], f"missing field {key}")
        return None
    if not _plain(row[key]):
        raise Stop(path, row["__line__"], f"{key} must be a string")
    return row[key]


def forms_of(row, key, path):
    """A string, a list of strings, or a list of (Tag, "word") tuples; [] when absent."""
    if key not in row:
        return []
    value = row[key]
    if _plain(value):
        return [value]
    out = []
    for item in value if isinstance(value, list) else []:
        if _plain(item):
            out.append(item)
        elif (isinstance(item, Positional) and len(item) == 2
              and isinstance(item[0], Ident) and _plain(item[1])):
            out.append(item[1])
        else:
            raise Stop(path, row["__line__"], f"{key} must hold strings or (Tag, \"word\") tuples")
    if not isinstance(value, list) and not _plain(value):
        raise Stop(path, row["__line__"], f"{key} must be a string or a list")
    return out


def bool_of(row, key, path):
    value = row.get(key, False)
    if not isinstance(value, bool):
        raise Stop(path, row["__line__"], f"{key} must be true or false")
    return value


def cat_of(row, path, table):
    value = row.get("cat")
    if not isinstance(value, Ident) or value not in table:
        raise Stop(path, row["__line__"], f"cat must be one of {sorted(table)}")
    return table[value]


# ------------------------------------------------------- regular spellings

def _cvc(w):
    return (len(w) >= 3 and w[-1] not in VOWELS and w[-1] not in "wxy"
            and w[-2] in VOWELS and w[-3] not in VOWELS)


def _consonant_y(w):
    return w.endswith("y") and len(w) > 1 and w[-2] not in VOWELS


def _s_form(w):
    return {w + "s", w + "es"} | ({w[:-1] + "ies"} if _consonant_y(w) else set())


def _ed_form(w):
    out = {w + "ed"} | ({w + "d"} if w.endswith("e") else set())
    out |= {w[:-1] + "ied"} if _consonant_y(w) else set()
    return out | ({w + w[-1] + "ed"} if _cvc(w) else set())


def _ing_form(w):
    out = {w + "ing"} | ({w[:-1] + "ing"} if w.endswith("e") and not w.endswith("ee") else set())
    return out | ({w + w[-1] + "ing"} if _cvc(w) else set())


def _adj_form(w):
    out = {w + "er", w + "est"} | ({w + "r", w + "st"} if w.endswith("e") else set())
    out |= {w[:-1] + "ier", w[:-1] + "iest"} if _consonant_y(w) else set()
    return out | ({w + w[-1] + "er", w + w[-1] + "est"} if _cvc(w) else set())


def _with_last(phrase, rule):
    """A noun of several words changes its last word."""
    head, space, last = phrase.rpartition(" ")
    return {head + space + c for c in rule(last)}


def _with_first(phrase, rule):
    """A verb of several words changes its first word."""
    first, space, rest = phrase.partition(" ")
    return {c + space + rest for c in rule(first)}


def is_regular(base, category, form, anchor=None):
    """True when the rules of English spelling give the form of the base (or of its anchor)."""
    word = base if anchor is None else anchor
    if category == "noun":
        return form in _with_last(word, _s_form)
    if category == "verb":
        return any(form in _with_first(word, rule) for rule in (_s_form, _ed_form, _ing_form))
    if category == "adjective":
        return form in _with_last(word, _adj_form)
    return False


def special_forms(base, category, forms, anchor=None):
    """The forms the rules do not give. A noun form equal to its base is not special: the
    places do not mark mass nouns alike, and such a form is how a mass noun is written."""
    word = base if anchor is None else anchor
    return {f for f in forms
            if not is_regular(base, category, f, anchor)
            and not (category == "noun" and f == word)}


# ------------------------------------------------------------------ readers

def read_lexicon(root, entries):
    for rel in LEX_FILES:
        for row in load_rows(root, rel, "Lexicon", "words"):
            check_keys(row, LEX_KEYS, rel)
            spelling = text_of(row, "lemma", rel)
            category = cat_of(row, rel, LEX_CATS)
            concept = text_of(row, "concept", rel, required=False)
            bool_of(row, "mass", rel)
            forms = set(forms_of(row, "irregular", rel))
            for key in TYPED_KEYS:
                forms.update(forms_of(row, key, rel))
            special = frozenset(special_forms(spelling, category, forms))
            entries.append(Entry("L", spelling, category, concept, special,
                                 f"{rel}:{row['__line__']}"))


def read_core(root, entries, alts):
    for row in load_rows(root, CORE_FILE, "Core", "rows"):
        check_keys(row, CORE_KEYS, CORE_FILE)
        concept = text_of(row, "concept", CORE_FILE)
        forms = forms_of(row, "forms", CORE_FILE)
        is_verb = bool_of(row, "verb", CORE_FILE)
        bool_of(row, "mass", CORE_FILE)
        bool_of(row, "person", CORE_FILE)
        text_of(row, "gen", CORE_FILE, required=False)
        alt_one = forms_of(row, "alt", CORE_FILE)
        alt_pl = forms_of(row, "alt_pl", CORE_FILE)
        where = f"{CORE_FILE}:{row['__line__']}"
        if not forms or not forms[0]:
            raise Stop(CORE_FILE, row["__line__"], "a row needs its base form first")
        base = forms[0]
        if is_verb:
            if len(forms) != 5:
                raise Stop(CORE_FILE, row["__line__"], "a verb row needs five forms")
            category = "verb"
            special = special_forms(base, category, forms[1:])
        else:
            if len(forms) not in (1, 2):
                raise Stop(CORE_FILE, row["__line__"], "a noun row needs one or two forms")
            category = "noun"
            special = special_forms(base, category, forms[1:])
            # An alternative plural is judged against its own alternative singular.
            for index, plural in enumerate(alt_pl):
                anchor = alt_one[index] if index < len(alt_one) else base
                special |= special_forms(base, category, [plural], anchor=anchor)
        special = frozenset(special)
        entries.append(Entry("C", base, category, concept, special, where))
        for spelling in alt_one + alt_pl:
            alts.append(AltRef(spelling, category, concept, special, where))


def read_general(root, entries):
    for rel in GEN_FILES:
        for cls in load_rows(root, rel, "General", "classes"):
            check_keys(cls, GEN_KEYS, rel)
            category = cat_of(cls, rel, LEX_CATS)
            class_concept = text_of(cls, "concept", rel, required=False)
            for word in forms_of(cls, "plain", rel):
                entries.append(Entry("G", word, category, class_concept, frozenset(),
                                     f"{rel}:{cls['__line__']}"))
            own_rows = cls.get("own", [])
            if not isinstance(own_rows, list) or not all(isinstance(o, dict) for o in own_rows):
                raise Stop(rel, cls["__line__"], "own must be a list of tuples")
            for own in own_rows:
                check_keys(own, OWN_KEYS, rel)
                word = text_of(own, "word", rel)
                own_concept = text_of(own, "concept", rel, required=False)
                concept = own_concept if own_concept is not None else class_concept
                forms = special_forms(word, category, forms_of(own, "forms", rel))
                entries.append(Entry("G", word, category, concept, frozenset(forms),
                                     f"{rel}:{own['__line__']}"))


WORLD_LINE = re.compile(r"^(n|v|adj|adv|phr)\s+(.+?)\s*=\s*(\S+)\s*$")
WORLD_WORD = re.compile(r"[A-Za-z][A-Za-z' -]*")


def read_world(root, entries):
    with open(os.path.join(root, *WORLD_FILE.split("/")), encoding="utf-8") as fh:
        lines = fh.read().splitlines()
    for number, raw in enumerate(lines, 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        match = WORLD_LINE.match(line)
        if not match:
            raise Stop(WORLD_FILE, number, "not a word line: n|v|adj|adv|phr word = concept")
        tag, head, concept = match.groups()
        head = re.sub(r"\[[^\]]*\]", "", head)
        groups = re.findall(r"\(([^()]*)\)", head)
        if len(groups) > 1:
            raise Stop(WORLD_FILE, number, "more than one bracket of forms")
        forms = set()
        for group in groups:
            for item in group.split(","):
                if not item.strip():
                    raise Stop(WORLD_FILE, number, "empty form")
                forms.add(item.strip())
        spelling = " ".join(re.sub(r"\([^()]*\)", "", head).split())
        if not WORLD_WORD.fullmatch(spelling):
            raise Stop(WORLD_FILE, number, f"cannot read the word {spelling!r}")
        category = WORLD_CATS[tag]
        special = frozenset(special_forms(spelling, category, forms))
        entries.append(Entry("W", spelling, category, concept, special,
                             f"{WORLD_FILE}:{number}"))


# ----------------------------------------------------------------- analysis

def verdict_of(slots):
    """slots: place -> {'concepts': set, 'forms': set}, for the places that stand."""
    standing = [p for p in PLACES if p in slots]
    concepts = {p: frozenset(slots[p]["concepts"]) for p in standing if slots[p]["concepts"]}
    forms = {p: frozenset(slots[p]["forms"]) for p in standing if slots[p]["forms"]}
    concept_conflict = len(set(concepts.values())) > 1
    forms_conflict = len(set(forms.values())) > 1
    forms_missing = bool(forms) and len(forms) < len(standing)
    parts = []
    if concept_conflict:
        parts.append("concept")
    if forms_conflict:
        parts.append("forms")
    elif forms_missing:
        parts.append("forms-missing")
    folded = {frozenset(c.lower() for c in v) for v in concepts.values()}
    return {"verdict": "+".join(parts) or "same", "parts": parts,
            "concept_places": frozenset(concepts) if concept_conflict else frozenset(),
            "lc_differ": "L" in concepts and "C" in concepts and concepts["L"] != concepts["C"],
            "fold_differ": len(folded) > 1}


def line_of(kind, key, slots, verdict):
    places = [p for p in PLACES if p in slots]
    concepts = " ".join(f"{p}={'|'.join(sorted(slots[p]['concepts'])) or '-'}" for p in places)
    forms = " ".join(f"{p}={'|'.join(sorted(slots[p]['forms'])) or '-'}" for p in places)
    return [kind, key[0], key[1], "".join(places), concepts, forms, verdict]


def analyse(entries, alts):
    slots = defaultdict(dict)
    core_base = set()
    per_file = Counter(e.where.rsplit(":", 1)[0] for e in entries)
    for e in entries:
        slot = slots[(e.spelling, e.category)].setdefault(
            e.place, {"concepts": set(), "forms": set()})
        if e.concept:
            slot["concepts"].add(e.concept)
        slot["forms"].update(e.forms)
        if e.place == "C":
            core_base.add((e.spelling, e.category))

    rows, verdicts, places_count = [], {}, Counter()
    for key in sorted(slots):
        for p in slots[key]:
            places_count[p] += 1
        if len(slots[key]) >= 2:
            verdicts[key] = verdict_of(slots[key])
            rows.append(line_of("key", key, slots[key], verdicts[key]["verdict"]))

    alt_map, core_only = {}, set()
    for ref in alts:
        key = (ref.spelling, ref.category)
        if key in core_base:
            continue
        others = {p: v for p, v in slots.get(key, {}).items() if p != "C"}
        if not others:
            core_only.add((ref.spelling, ref.category, "alt"))
            continue
        merged = alt_map.setdefault(key, {"C": {"concepts": set(), "forms": set()}})
        if ref.concept:
            merged["C"]["concepts"].add(ref.concept)
        merged["C"]["forms"].update(ref.forms)
        merged.update(others)
    alt_rows, alt_verdicts = [], Counter()
    for key in sorted(alt_map):
        result = verdict_of(alt_map[key])
        alt_verdicts[result["verdict"]] += 1
        alt_rows.append(line_of("alt", key, alt_map[key], result["verdict"]))
    for key in sorted(core_base):
        if not [p for p in slots[key] if p != "C"]:
            core_only.add((key[0], key[1], "base"))

    return {"rows": rows, "alt_rows": alt_rows, "alt_verdicts": alt_verdicts,
            "verdicts": verdicts, "places_count": places_count, "per_file": per_file,
            "keys_by_count": Counter(len(s) for s in slots.values()),
            "core_only": sorted(core_only)}


def summarise(result):
    rows, alt_rows, verdicts = result["rows"], result["alt_rows"], result["verdicts"]
    lines = ["word-sources summary (scripts/langpack/word_sources.py; read only)", "",
             "Rows read per file:"]
    lines += [f"  {name}: {count}" for name, count in sorted(result["per_file"].items())]
    lines += ["", "Keys in each place (distinct spelling and category):"]
    lines += [f"  {p} ({PLACE_NAMES[p]}): {result['places_count'][p]}" for p in PLACES]
    lines += ["", "Keys by number of places (all keys):"]
    lines += [f"  in {n} place(s): {result['keys_by_count'][n]}" for n in range(1, 5)]
    lines += ["", "Shared keys per pair of places, by verdict (key lines):"]
    for i, a in enumerate(PLACES):
        for b in PLACES[i + 1:]:
            counts = Counter(r[6] for r in rows if a in r[3] and b in r[3])
            detail = ", ".join(f"{v} {c}" for v, c in sorted(counts.items())) or "none"
            lines.append(f"  {a}-{b}: {sum(counts.values())} ({detail})")
    lines += ["", f"Verdicts of key lines ({len(rows)}):"]
    lines += [f"  {v}: {c}" for v, c in sorted(Counter(r[6] for r in rows).items())]
    lines += ["", f"Verdicts of alt lines ({len(alt_rows)}):"]
    lines += [f"  {v}: {c}" for v, c in sorted(result["alt_verdicts"].items())]
    concept_rows = [r for r in rows if "concept" in r[6].split("+")]
    keyed = [verdicts[(r[1], r[2])] for r in concept_rows]
    lc_only = sum(1 for v in keyed if v["concept_places"] <= frozenset("LC"))
    lc_differ = sum(1 for v in verdicts.values() if v["lc_differ"])
    case_only = sum(1 for v in keyed if not v["fold_differ"])
    lines += ["", f"Concept disagreements (key lines): {len(concept_rows)}; with only L and C "
              f"giving a concept: {lc_only}; with G or W also giving one: {len(concept_rows) - lc_only}."
              f" Keys where the lexicon and core concepts differ as text: {lc_differ}. Concept "
              f"disagreements that vanish when case is ignored: {case_only}."]
    forms_rows = [r for r in rows if "forms" in r[6].split("+")]
    lines += ["", f"Concept lines, first 20 of {len(concept_rows)} in order:"]
    lines += ["\t".join(r) for r in concept_rows[:20]]
    lines += ["", f"Forms lines, first 20 of {len(forms_rows)} in order:"]
    lines += ["\t".join(r) for r in forms_rows[:20]]
    lines += ["", f"Core words that stand in no other place ({len(result['core_only'])}); "
              "kind base = a core form, alt = an alt or alt_pl spelling:"]
    lines += [f"  {s} ({c}, {k})" for s, c, k in result["core_only"]]
    lines += ["", "Notes:",
              "  A form equal to a noun's base is not special. Regular forms (is_regular) are",
              "  dropped in every place. Core verb rows compare third person, past, participle",
              "  and -ing; the lexicon states them in its typed fields.",
              "  Not read: languages/en/lexicon/overlay.ron (one verb, hand = Give), since the",
              "  packet names the four places. World words have no category '?'; a phr line is",
              "  kept as category phrase."]
    return "\n".join(lines) + "\n"


def write_outputs(out_dir, result):
    os.makedirs(out_dir, exist_ok=True)
    header = "\t".join(["kind", "spelling", "category", "places", "concepts", "forms", "verdict"])
    body = [header] + ["\t".join(r) for r in result["rows"] + result["alt_rows"]]
    with open(os.path.join(out_dir, "word-sources.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(body) + "\n")
    with open(os.path.join(out_dir, "word-sources-summary.txt"), "w", encoding="utf-8",
              newline="\n") as fh:
        fh.write(summarise(result))


def main(argv=None):
    parser = argparse.ArgumentParser(description="Count the words of the four places.")
    parser.add_argument("--root", required=True, help="the repository checkout")
    parser.add_argument("--out", required=True, help="folder for the two output files")
    args = parser.parse_args(argv)
    entries, alts = [], []
    try:
        read_lexicon(args.root, entries)
        read_core(args.root, entries, alts)
        read_general(args.root, entries)
        read_world(args.root, entries)
    except Stop as stop:
        print(f"STOP {stop}", file=sys.stderr)
        return 2
    result = analyse(entries, alts)
    write_outputs(args.out, result)
    print(f"wrote {len(result['rows'])} key lines and {len(result['alt_rows'])} alt lines to {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
