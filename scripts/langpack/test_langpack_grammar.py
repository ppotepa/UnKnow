"""Tests of convert_grammar.py: the real inputs, the order of the items, a small text character for character,
a `|` inside quotes, and the three stops (an unknown key, a recipe without its construction, a second seq).
The older grammar texts are read from the tag langpack-B01 (git history), so the test runs after their deletion.

Run: python -I -B scripts/langpack/test_langpack_grammar.py   (output goes under F:\\Build, never into the repository)
"""
import contextlib
import io
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import convert_grammar as cg  # noqa: E402
from sources import read as read_source  # noqa: E402

REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
REV = "langpack-B01"  # the tag that holds the older grammar texts
WORK = os.path.join("F:\\", "Build", "uknown-lingua", "langpack", "work", "H2")
ITEM_NAME = re.compile(r'^        (?:Rule\(name: |(?:Template|Construction)\(\n            name: )"([^"]*)"', re.M)
SOURCE_NAME = re.compile(r"^(rule|template|construction) +([A-Za-z0-9_-]+)", re.M)

SMALL = """# A small grammar for the converter test.
classes  N V END
features base past

# Two lines make one rule.
rule Np := N:h | "the" N:h
  | "it"
# A template.
template verb<AUX, VF>
  seq     AUX:x V(VF):L END
  means   clause tell
  level   A2
# A construction made from the template.
construction i-do = verb<N, base>
  level   A1
  example I do.
# Every recipe line, and two comments.
construction full-recipe
  seq     Np:S END
  means   none
  # The recipe of the construction.
  meaning AskIf Have t=@x
  ignore  x y
  bind    theme <- S : Thing|Material opt
  fixed   agent = desc Bread given
  require S.d = "no"|"nil" opt
  direction lossy the reason here
  penalty 3
  example Is there bread?
"""

EXPECTED_SMALL = """// Constructions from small.txt, part 1.
// A small grammar for the converter test.
#![enable(implicit_some, unwrap_variant_newtypes)]

GrammarFile(
    header: (
        classes: ["N", "V", "END"],
        features: ["base", "past"],
    ),
    items: [
        // Two lines make one rule.
        Rule(name: "Np", alts: ["N:h", "\\"the\\" N:h", "\\"it\\""]),
        // A template.
        Template(
            name: "verb",
            params: ["AUX", "VF"],
            seq: "AUX:x V(VF):L END",
            means: "clause tell",
            level: A2,
        ),
        // A construction made from the template.
        Construction(
            name: "i-do",
            template: (name: "verb", args: ["N", "base"]),
            level: A1,
            examples: ["I do."],
        ),
        // Every recipe line, and two comments.
        Construction(
            name: "full-recipe",
            seq: "Np:S END",
            means: "none",
            // The recipe of the construction.
            meaning: (
                head: "AskIf Have t=@x",
                ignore: ["x", "y"],
                bind: [(role: "theme", from: "S", read: "Thing|Material", opt: true)],
                fixed: [(role: "agent", value: "desc Bread given")],
                require: [(at: "S.d", words: ["no", "nil"], opt: true)],
                direction: Lossy("the reason here"),
            ),
            penalty: 3,
            examples: ["Is there bread?"],
        ),
    ],
)
"""


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


class Converter(unittest.TestCase):
    OUT = os.path.join(WORK, "test-run")

    @classmethod
    def setUpClass(cls):
        with contextlib.redirect_stdout(io.StringIO()):
            assert cg.main(["--root", REPO, "--out", cls.OUT, "--rev", REV]) == 0

    def test_real_inputs_counts_and_limits(self):
        folder = os.path.join(self.OUT, "constructions")
        texts = {n: read(os.path.join(folder, n)) for n in os.listdir(folder)}
        for name, text in texts.items():
            self.assertLessEqual(text.count("\n"), 600, name)
        everything = "".join(texts.values())
        self.assertEqual(len(re.findall(r"^        Construction\(", everything, re.M)), 272)
        self.assertEqual(len(re.findall(r"^        Template\(", everything, re.M)), 2)
        rules = 0
        for name in ("grammar.txt", "questions.txt", "turns.txt", "turns-2.txt", "complex.txt"):
            rules += len(re.findall(r"^rule ", read_source(REPO, f"languages/en/{name}", REV), re.M))
        self.assertEqual(rules, 152)
        self.assertEqual(len(re.findall(r"^        Rule\(name: ", everything, re.M)), rules)
        dialogue = "".join(t for n, t in texts.items() if n.startswith(("turns-a", "turns-b")))
        self.assertEqual(len(re.findall(r"^            meaning: \(", dialogue, re.M)), 67)

    def test_item_order_follows_each_input(self):
        folder = os.path.join(self.OUT, "constructions")
        for name, stem in cg.SOURCES:
            wanted = [m.group(2) for m in SOURCE_NAME.finditer(read_source(REPO, f"languages/en/{name}", REV))]
            parts = sorted((f for f in os.listdir(folder) if re.fullmatch(stem + r"(-[0-9]+)?\.ron", f)),
                           key=lambda f: [int(p) if p.isdigit() else p for p in re.split(r"(\d+)", f)])
            got = []
            for part in parts:
                got += ITEM_NAME.findall(read(os.path.join(folder, part)))
            self.assertEqual(got, wanted, name)

    def test_small_text_converts_character_for_character(self):
        files = cg.convert_source("small.txt", SMALL, "small")
        self.assertEqual(files, [("small-1.ron", EXPECTED_SMALL)])

    def test_bar_inside_quotes_does_not_split(self):
        text = 'classes N\nfeatures base\nrule Bar := "|" | "a"\n'
        files = cg.convert_source("bar.txt", text, "bar")
        self.assertIn('Rule(name: "Bar", alts: ["\\"|\\"", "\\"a\\""]),', files[0][1])

    def test_unknown_key_stops_with_its_place(self):
        text = 'classes N\nfeatures base\nconstruction x\n  seq "a" END\n  frob 1\n'
        with self.assertRaisesRegex(cg.ConvertError, r"^bad\.txt:5: unknown key 'frob'$"):
            cg.convert_source("bad.txt", text, "bad")

    def test_second_seq_stops_with_its_place(self):
        text = 'classes N\nfeatures base\nconstruction x\n  seq "a" END\n  seq "b" END\n  means none\n'
        with self.assertRaisesRegex(cg.ConvertError, r"^two\.txt:5: a second seq"):
            cg.convert_source("two.txt", text, "two")

    def test_recipe_without_construction_stops_with_its_name(self):
        texts = {"turns.txt": "construction a\n  seq \"x\" END\n  means none\n",
                 cg.RECIPES: "recipe nothing\n  meaning AskIf Have\n"}
        with self.assertRaisesRegex(cg.ConvertError, r"turns-meaning\.txt:1: recipe nothing has no construction"):
            cg.convert_texts(texts)


if __name__ == "__main__":
    unittest.main()
