"""Checks the English inflection rules in languages/en/morphology/rules.ron against crates/lingua/src/english/morph.rs.

The rules are read from the RON file by a small reader for the layout that file uses. Each rule's example is run.
Every lemma of languages/en/lexicon/words-*.ron is then given its forms by category, and so are the words of
EXTRA_WORDS, which are chosen to reach every branch. The reference is a Python port of the rule branches of
verb_form, noun_form and adj_form in morph.rs; its word lists and irregular tables are read from the Rust sources.

Skipped, because the rules do not give their forms: a lexicon row with an `irregular` list, and a word that is in an
irregular table of irregular.rs. Mass nouns are the Rust UNCOUNTABLE list and the irregular plurals are the second
column of IRREGULAR_NOUNS, standing in for the classes the compiler will make from the lexicon.

Run: rtk proxy python -I -B scripts/langpack/morph_check.py    (exit code 1 on any difference or failed example)
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RON_PATH = ROOT / "languages/en/morphology/rules.ron"
MORPH_RS = ROOT / "crates/lingua/src/english/morph.rs"
IRREGULAR_RS = ROOT / "crates/lingua/src/english/irregular.rs"
LEXICON = [ROOT / "languages/en/lexicon/words-1.ron", ROOT / "languages/en/lexicon/words-2.ron"]

# Sixty words chosen to hit every branch of the rules; (category, lemma).
EXTRA_WORDS = [
    ("verb", "walk"), ("verb", "kiss"), ("verb", "fix"), ("verb", "buzz"), ("verb", "watch"),
    ("verb", "echo"), ("verb", "carry"), ("verb", "hurry"), ("verb", "hope"), ("verb", "agree"),
    ("verb", "tie"), ("verb", "dye"), ("verb", "hoe"), ("verb", "panic"), ("verb", "stop"),
    ("verb", "plan"), ("verb", "admit"), ("verb", "visit"), ("verb", "open"), ("verb", "travel"),
    ("verb", "kidnap"), ("verb", "parallel"), ("verb", "quiz"), ("verb", "rain"), ("verb", "study"),
    ("noun", "water"), ("noun", "information"), ("noun", "children"), ("noun", "men"),
    ("noun", "chairman"), ("noun", "businesswoman"), ("noun", "human"), ("noun", "ottoman"),
    ("noun", "quiz"), ("noun", "bus"), ("noun", "box"), ("noun", "waltz"), ("noun", "church"),
    ("noun", "dish"), ("noun", "potato"), ("noun", "piano"), ("noun", "city"), ("noun", "day"),
    ("noun", "cat"),
    ("adj", "left"), ("adj", "beautiful"), ("adj", "tall"), ("adj", "big"), ("adj", "large"),
    ("adj", "happy"), ("adj", "simple"), ("adj", "yellow"), ("adj", "clever"), ("adj", "polite"),
    ("adj", "pleasant"), ("adj", "shy"), ("adj", "gray"), ("adj", "new"), ("adj", "alive"),
    ("adj", "modern"),
]

FORMS = {
    "verb": ["third", "past", "part", "ing"],
    "noun": ["plural"],
    "adj": ["comparative", "superlative"],
}


# ---------------------------------------------------------------- reader for the RON layout of rules.ron

TOKEN = re.compile(r'\s+|//[^\n]*|#[^\n]*|"([^"]*)"|(\d+)|([A-Za-z_]\w*)|([()\[\],:])')


def tokenize(text):
    """Tokens as (kind, value): str, int, id or punct. Whitespace, comments and the enable line are dropped."""
    toks, pos = [], 0
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m:
            raise SyntaxError(f"unexpected character at {pos}: {text[pos]!r}")
        pos = m.end()
        if m.group(1) is not None:
            toks.append(("str", m.group(1)))
        elif m.group(2):
            toks.append(("int", int(m.group(2))))
        elif m.group(3):
            toks.append(("id", m.group(3)))
        elif m.group(4):
            toks.append(("punct", m.group(4)))
    return toks


class Reader:
    def __init__(self, toks):
        self.toks = toks
        self.pos = 0

    def peek(self, k=0):
        i = self.pos + k
        return self.toks[i] if i < len(self.toks) else (None, None)

    def take(self):
        tok = self.peek()
        if tok[0] is None:
            raise SyntaxError("unexpected end of the rules file")
        self.pos += 1
        return tok


def read_value(r):
    kind, val = r.take()
    if kind in ("str", "int"):
        return val
    if kind == "punct" and val == "[":
        items = []
        while r.peek() != ("punct", "]"):
            items.append(read_value(r))
            if r.peek() == ("punct", ","):
                r.take()
        r.take()
        return items
    if kind == "punct" and val == "(":
        return read_group(r)
    if kind == "id":
        if r.peek() == ("punct", "("):
            r.take()
            return (val, read_group(r))
        return (val, None)
    raise SyntaxError(f"unexpected token {val!r}")


def read_group(r):
    """A named group (field: value, ...) as a dict, or a positional one as a list."""
    if r.peek() == ("punct", ")"):
        r.take()
        return []
    if r.peek()[0] == "id" and r.peek(1) == ("punct", ":"):
        fields = {}
        while r.peek() != ("punct", ")"):
            _, key = r.take()
            r.take()
            fields[key] = read_value(r)
            if r.peek() == ("punct", ","):
                r.take()
        r.take()
        return fields
    items = []
    while r.peek() != ("punct", ")"):
        items.append(read_value(r))
        if r.peek() == ("punct", ","):
            r.take()
    r.take()
    return items


def read_ron(text):
    r = Reader(tokenize(text))
    value = read_value(r)
    if r.pos != len(r.toks):
        raise SyntaxError("text after the Morphology value")
    return value


# ---------------------------------------------------------------- the interpreter of the rules

class Rules:
    """The letters and classes of one language, and the condition and operation semantics of schema/morphology.rs."""

    def __init__(self, letters, classes):
        self.vowels = letters["vowels"]
        self.not_after = [tuple(p) for p in letters.get("not_after", [])]
        self.not_first = letters.get("not_first", "")
        self.silent_final = letters.get("silent_final", "")
        self.silent_kept_after = letters.get("silent_kept_after", "")
        self.never_doubled = letters.get("never_doubled", "")
        self.classes = classes  # name -> list of words, in order
        self.sets = {name: set(words) for name, words in classes.items()}

    def is_vowel(self, w, i):
        c = w[i]
        if c not in self.vowels:
            return False
        if i == 0 and c in self.not_first:
            return False
        for letter, before in self.not_after:
            if c == letter and i > 0 and w[i - 1] == before:
                return False
        return True

    def syllables(self, w):
        n, in_group = 0, False
        for i in range(len(w)):
            v = self.is_vowel(w, i)
            if v and not in_group:
                n += 1
            in_group = v
        ln = len(w)
        if ln >= 3 and w[ln - 1] == self.silent_final and not self.is_vowel(w, ln - 2):
            after_le = w[ln - 2] in self.silent_kept_after and not self.is_vowel(w, ln - 3)
            if not after_le and n > 1:
                n -= 1
        return max(n, 1)

    def cvc(self, w):
        n = len(w)
        if n < 3:
            return False
        if self.is_vowel(w, n - 1) or w[n - 1] in self.never_doubled:
            return False
        if not self.is_vowel(w, n - 2) or self.is_vowel(w, n - 3):
            return False
        return True

    def consonant_before(self, w, text):
        if not w.endswith(text) or len(w) <= len(text):
            return False
        return not self.is_vowel(w, len(w) - len(text) - 1)

    def holds(self, cond, w):
        name, args = cond
        if name == "Always":
            return True
        if name == "Is":
            return w == args[0]
        if name == "EndsWith":
            return w.endswith(args[0])
        if name == "EndsWithAny":
            return any(w.endswith(s) for s in args[0])
        if name == "InClass":
            return w in self.sets[args[0]]
        if name == "EndsWithClass":
            return any(w.endswith(s) for s in self.classes[args[0]])
        if name == "ConsonantBefore":
            return self.consonant_before(w, args[0])
        if name == "Cvc":
            return self.cvc(w)
        if name == "Syllables":
            return self.syllables(w) == args[0]
        if name == "Not":
            return not self.holds(args[0], w)
        if name == "All":
            return all(self.holds(c, w) for c in args[0])
        if name == "Any":
            return any(self.holds(c, w) for c in args[0])
        raise ValueError(f"unknown condition {name}")

    @staticmethod
    def apply(op, w):
        name, args = op
        if name == "Keep":
            return w
        if name == "Append":
            return w + args[0]
        if name == "Replace":
            drop, text = args
            if drop > len(w):
                raise ValueError(f"Replace({drop}) on {w!r}")
            return w[:len(w) - drop] + text
        if name == "Double":
            return w + w[-1] + args[0]
        if name == "Nothing":
            return None
        raise ValueError(f"unknown operation {name}")

    def run(self, rules, w):
        """The index of the first rule that holds, and the form it gives (None: no form)."""
        for idx, rule in enumerate(rules):
            if self.holds(rule["when"], w):
                return idx, self.apply(rule["then"], w)
        return None, None


# ---------------------------------------------------------------- reference: morph.rs, the rule branches

def rust_array(text, name):
    m = re.search(r"const " + name + r": \[&str; \d+\]\s*=\s*\[(.*?)\];", text, re.S)
    return re.findall(r'"([^"]*)"', m.group(1))


def rust_block(text, name):
    m = re.search(r"pub const " + name + r"\b[^=]*=\s*\[(.*?)\];", text, re.S)
    return m.group(1)


def rust_tuples(text, name):
    return [re.findall(r'"([^"]*)"', t) for t in re.findall(r"\(([^()]*)\)", rust_block(text, name))]


def ref_vowel(w, i):
    c = w[i]
    if c in "aeio":
        return True
    if c == "u":
        return not (i > 0 and w[i - 1] == "q")
    if c == "y":
        return i > 0
    return False


def ref_syllables(word):
    n, in_group = 0, False
    for i in range(len(word)):
        v = ref_vowel(word, i)
        if v and not in_group:
            n += 1
        in_group = v
    ln = len(word)
    if ln >= 3 and word[-1] == "e" and not ref_vowel(word, ln - 2):
        after_le = word[ln - 2] == "l" and not ref_vowel(word, ln - 3)
        if not after_le and n > 1:
            n -= 1
    return max(n, 1)


def ref_consonant_before_y(w):
    n = len(w)
    return n >= 2 and w[-1] == "y" and not ref_vowel(w, n - 2) and w[n - 2] != "y"


class Reference:
    """A port of morph.rs (verb_form, noun_form, adj_form) with the irregular lookups kept."""

    def __init__(self, src, irr):
        self.stressed_last = rust_array(src, "STRESSED_LAST")
        self.doubling_extra = rust_array(src, "DOUBLING_EXTRA")
        self.c_to_ck = rust_array(src, "C_TO_CK")
        self.es_o = rust_array(src, "ES_O")
        self.two_syllable_er = rust_array(src, "TWO_SYLLABLE_ER")
        self.no_grade = rust_array(src, "NO_GRADE")
        self.not_man = re.findall(r'"([^"]*)"', re.search(r"matches!\(lemma, ([^)]*)\)", src).group(1))
        self.irr_verbs = {t[0]: (t[1], t[2]) for t in rust_tuples(irr, "IRREGULAR_VERBS")}
        self.irr_nouns = {t[0]: t[1] for t in rust_tuples(irr, "IRREGULAR_NOUNS")}
        self.irr_adjs = {t[0]: (t[1], t[2]) for t in rust_tuples(irr, "IRREGULAR_ADJS")}
        self.uncountable = re.findall(r'"([^"]*)"', rust_block(irr, "UNCOUNTABLE"))

    def doubles(self, word):
        w = word
        n = len(w)
        if n < 3:
            return False
        last = w[-1]
        if ref_vowel(w, n - 1) or last in "wxy":
            return False
        if not ref_vowel(w, n - 2) or ref_vowel(w, n - 3):
            return False
        if ref_syllables(word) == 1:
            return True
        if word.endswith("parallel"):
            return False
        if last == "l":
            return True
        return any(word.endswith(s) for s in self.stressed_last + self.doubling_extra)

    def add_suffix(self, word, suffix):
        if word in self.c_to_ck:
            return word + "k" + suffix
        if self.doubles(word):
            return word + word[-1] + suffix
        return word + suffix

    def verb(self, lemma, form):
        if form in ("past", "part") and lemma in self.irr_verbs:
            return self.irr_verbs[lemma][0 if form == "past" else 1]
        if (lemma, form) == ("be", "third"):
            return "is"
        if (lemma, form) == ("be", "ing"):
            return "being"
        if (lemma, form) == ("have", "third"):
            return "has"
        if form == "third":
            if lemma.endswith(("s", "x", "z", "ch", "sh", "o")):
                return lemma + "es"
            if ref_consonant_before_y(lemma):
                return lemma[:-1] + "ies"
            return lemma + "s"
        if form in ("past", "part"):
            if lemma.endswith("e"):
                return lemma + "d"
            if ref_consonant_before_y(lemma):
                return lemma[:-1] + "ied"
            return self.add_suffix(lemma, "ed")
        if form == "ing":
            if lemma.endswith("ie"):
                return lemma[:-2] + "ying"
            if lemma.endswith("e") and not lemma.endswith(("ee", "ye", "oe")):
                return lemma[:-1] + "ing"
            return self.add_suffix(lemma, "ing")
        raise ValueError(form)

    def noun(self, lemma):
        if lemma in self.uncountable:
            return lemma
        if lemma in self.irr_nouns:
            return self.irr_nouns[lemma]
        if lemma in self.irr_nouns.values():
            return lemma
        for key, pl in (("woman", "women"), ("man", "men")):
            if len(lemma) > len(key) and lemma.endswith(key) and lemma not in self.not_man:
                return lemma[: len(lemma) - len(key)] + pl
        if lemma == "quiz":
            return "quizzes"
        if lemma.endswith(("s", "x", "z", "ch", "sh")) or lemma in self.es_o:
            return lemma + "es"
        if ref_consonant_before_y(lemma):
            return lemma[:-1] + "ies"
        return lemma + "s"

    def adj(self, lemma, grade):
        if lemma in self.irr_adjs:
            return self.irr_adjs[lemma][0 if grade == "comparative" else 1]
        if lemma in self.no_grade:
            return None
        n = len(lemma)
        syl = ref_syllables(lemma)
        le = lemma.endswith("le") and n >= 3 and not ref_vowel(lemma, n - 3)
        ok = syl == 1 or (
            syl == 2
            and (ref_consonant_before_y(lemma) or le or lemma.endswith("ow") or lemma in self.two_syllable_er)
        )
        if not ok:
            return None
        sfx = "er" if grade == "comparative" else "est"
        if ref_consonant_before_y(lemma):
            return lemma[:-1] + "i" + sfx
        if lemma.endswith("e"):
            return lemma + sfx[1:]
        if syl == 1 and self.doubles(lemma):
            return self.add_suffix(lemma, sfx)
        return lemma + sfx


# ---------------------------------------------------------------- the checks

def main():
    ron_value = read_ron(RON_PATH.read_text(encoding="utf-8"))
    assert ron_value[0] == "Morphology", "the file must hold one Morphology(...) value"
    morph = ron_value[1]
    morph_src = MORPH_RS.read_text(encoding="utf-8")
    irr_src = IRREGULAR_RS.read_text(encoding="utf-8")
    ref = Reference(morph_src, irr_src)
    failures = 0

    # Classes: the RON lists must equal the lists of morph.rs, in order.
    rust_lists = {
        "stressed_last": ref.stressed_last, "doubling_extra": ref.doubling_extra, "c_to_ck": ref.c_to_ck,
        "es_o": ref.es_o, "two_syllable_er": ref.two_syllable_er, "no_grade": ref.no_grade, "not_man": ref.not_man,
    }
    ron_classes = {c["name"]: c["words"] for c in morph["classes"]}
    print("classes:")
    for name, words in rust_lists.items():
        same = ron_classes.get(name) == words
        failures += 0 if same else 1
        print(f"  {name:16} {len(words):3} words  {'same as morph.rs' if same else 'DIFFERENT from morph.rs'}")
    if set(ron_classes) != set(rust_lists):
        failures += 1
        print("  DIFFERENT SET OF CLASS NAMES:", sorted(ron_classes))

    # The two classes the compiler makes from the lexicon, stood in by the Rust tables.
    classes = dict(ron_classes)
    classes["@mass"] = ref.uncountable
    classes["@plural_forms"] = list(ref.irr_nouns.values())
    lang = Rules(morph["letters"], classes)

    paradigms = {p["name"]: p["rules"] for p in morph["paradigms"]}
    expected = {f"{cat}.{form}" for cat, forms in FORMS.items() for form in forms}
    if set(paradigms) != expected:
        failures += 1
        print("PARADIGM NAMES DIFFER:", sorted(paradigms))

    # Each rule's example: the first rule that holds for it is this one, and it gives the example form.
    examples_ok, examples_total = 0, 0
    for pname, rules in paradigms.items():
        for i, rule in enumerate(rules):
            word, form = rule["example"]
            examples_total += 1
            ridx, out = lang.run(rules, word)
            if ridx == i and (out or "") == form:
                examples_ok += 1
            else:
                failures += 1
                print(f"  EXAMPLE FAILS {pname} rule {i}: {word!r} -> rule {ridx}, {out!r}, expected {form!r}")
    print(f"examples: {examples_ok}/{examples_total} rules take their own example")

    coverage = {(p, i): [0, 0] for p, rules in paradigms.items() for i in range(len(rules))}
    totals = {"lexicon": [0, 0, 0], "extra": [0, 0, 0]}  # comparisons, differences, words
    diffs = []

    def compare(source, cat, lemma):
        for form in FORMS[cat]:
            pname = f"{cat}.{form}"
            if cat == "verb":
                want = ref.verb(lemma, form)
            elif cat == "noun":
                want = ref.noun(lemma)
            else:
                want = ref.adj(lemma, form)
            ridx, got = lang.run(paradigms[pname], lemma)
            coverage[(pname, ridx)][0 if source == "lexicon" else 1] += 1
            totals[source][0] += 1
            if got != want:
                totals[source][1] += 1
                diffs.append(f"  DIFF [{source}] {cat} {lemma!r} {form}: morph.rs={want!r} rules={got!r} (rule {ridx})")

    # Lexicon rows: skip a row with an irregular list, and a word that is in an irregular table.
    row = re.compile(r'\s*\(\s*lemma:\s*"([^"]+)"\s*,\s*cat:\s*(\w+)(.*)$')
    table = {"Verb": ref.irr_verbs, "Noun": ref.irr_nouns, "Adj": ref.irr_adjs}
    rows, matched, skipped_irr, skipped_table, cat_counts = 0, 0, 0, 0, {}
    lexicon_irregular_plurals = set()
    for path in LEXICON:
        text = path.read_text(encoding="utf-8")
        rows += text.count("(lemma:")
        for line in text.splitlines():
            m = row.match(line)
            if not m:
                continue
            matched += 1
            lemma, cat, rest = m.group(1), m.group(2), m.group(3)
            listed = re.search(r"irregular:\s*\[([^\]]*)\]", rest)
            if cat == "Noun" and listed:
                lexicon_irregular_plurals.update(re.findall(r'"([^"]*)"', listed.group(1)))
            if cat not in FORMS_BY_LEX:
                continue
            if re.search(r'irregular:\s*\[\s*"', rest):
                skipped_irr += 1
                continue
            if lemma in table.get(cat, {}):
                skipped_table += 1
                continue
            cat_counts[cat] = cat_counts.get(cat, 0) + 1
            compare("lexicon", FORMS_BY_LEX[cat], lemma)
    print(f"lexicon: {matched} rows read of {rows} '(lemma:' rows; "
          f"checked by category {cat_counts}; skipped {skipped_irr} with an irregular list, "
          f"{skipped_table} in an irregular table")
    code_plurals = set(ref.irr_nouns.values())
    print(f"  irregular plurals in the lexicon not in IRREGULAR_NOUNS: "
          f"{len(lexicon_irregular_plurals - code_plurals)} {sorted(lexicon_irregular_plurals - code_plurals)}")

    # Extra words: none may be in an irregular table, so that each is checked by the rules.
    extra_count = 0
    lex_cat = {"verb": "Verb", "noun": "Noun", "adj": "Adj"}
    for cat, lemma in EXTRA_WORDS:
        if lemma in table[lex_cat[cat]]:
            failures += 1
            print(f"  EXTRA WORD IN AN IRREGULAR TABLE: {cat} {lemma}")
            continue
        extra_count += 1
        compare("extra", cat, lemma)
    print(f"extra words: {extra_count} of {len(EXTRA_WORDS)} checked")

    print("coverage (rule: lexicon words, extra words):")
    never_hit = 0
    for (pname, i), (lex, extra) in coverage.items():
        if lex + extra == 0:
            never_hit += 1
        print(f"  {pname:18} rule {i}: {lex:4}, {extra:3}")
    print(f"rules taken by no word: {never_hit}")
    failures += never_hit

    for line in diffs:
        print(line)
    comps = totals["lexicon"][0] + totals["extra"][0]
    diff_n = totals["lexicon"][1] + totals["extra"][1]
    print(f"TOTALS: comparisons {comps} (lexicon {totals['lexicon'][0]}, extra {totals['extra'][0]}); "
          f"differences {diff_n} (lexicon {totals['lexicon'][1]}, extra {totals['extra'][1]})")
    failures += diff_n
    print("RESULT:", "OK" if failures == 0 else f"{failures} problem(s)")
    return 0 if failures == 0 else 1


FORMS_BY_LEX = {"Verb": "verb", "Noun": "noun", "Adj": "adj"}

if __name__ == "__main__":
    sys.exit(main())
