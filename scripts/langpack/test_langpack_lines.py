"""Tests of the line-table converter and the parity check (run with `python -I -B -m unittest` from this folder).

The older text sources are read from the tag langpack-B01 (git history), so the tests run after they are deleted.
The scratch folder is LANGPACK_WORK when set (use a folder outside the repository), else the system temp folder.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import ronfmt  # noqa: E402
from sources import read  # noqa: E402

REV = "langpack-B01"  # the tag that holds the older text sources
CONVERT = os.path.join(HERE, "convert_lines.py")
PARITY = os.path.join(HERE, "parity.py")
PACKAGE_TEXTS = ("grammar.txt", "questions.txt", "turns.txt", "complex.txt", "turns-meaning.txt",
                 "classes.tsv", "families.txt", "peel.txt", "intents.txt", "intents-2.txt")
GRAMMAR_NAMES = {
    "chart-1.ron": "chart", "questions-1.ron": "questions", "turns-a-1.ron": "turns-a",
    "turns-b-1.ron": "turns-b", "complex.ron": "complex",
}


def scratch() -> str:
    return tempfile.mkdtemp(prefix="langpack-h1-", dir=os.environ.get("LANGPACK_WORK") or None)


def run_py(script: str, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, "-I", "-B", script, *args], capture_output=True, text=True,
                          encoding="utf-8")


def unescape(literal: str) -> str:
    """The text of a RON string literal, given with its quotes."""
    body = literal[1:-1]
    escapes = {"n": "\n", "r": "\r", "t": "\t"}
    return re.sub(r"\\(.)", lambda m: escapes.get(m.group(1), m.group(1)), body)


def ron_rows(text: str) -> list[str]:
    """The row lines of a RON file: the indented or top-level records, and the `]),` that closes a verb."""
    return [line for line in text.split("\n") if line.startswith(("    (", "(")) or line == "]),"]


def input_rows(rel: str) -> list[str]:
    """The rows of a table at REV: no `#` line, no blank line."""
    return [line for line in read(REPO, rel, REV).split("\n") if line.strip() and not line.startswith("#")]


def old_path(name: str) -> str:
    """The path of an older source file: languages/en, or crates/lingua/data for the paraphrase sections."""
    return ("crates/lingua/data/" if name.startswith("intents") else "languages/en/") + name


def make_stand_ins(out: str) -> None:
    folder = os.path.join(out, "constructions")
    os.makedirs(folder, exist_ok=True)
    for name in GRAMMAR_NAMES:
        with open(os.path.join(folder, name), "w", encoding="utf-8") as handle:
            handle.write("// stand-in for the grammar converter\n")


class QuoteAndHead(unittest.TestCase):
    def test_q_escapes_backslash_and_quote(self):
        self.assertEqual(ronfmt.q('a\\b"c'), '"a\\\\b\\"c"')
        self.assertEqual(ronfmt.q(""), '""')

    def test_head_lines(self):
        self.assertEqual(ronfmt.head(["x", "   1 lemma"]),
                         "// x\n//   1 lemma\n#![enable(implicit_some, unwrap_variant_newtypes)]\n\n")


class Converted(unittest.TestCase):
    """Converts the real inputs once into a scratch package and keeps the folder for the tests."""

    @classmethod
    def setUpClass(cls):
        cls.out = scratch()
        make_stand_ins(cls.out)
        result = run_py(CONVERT, "--root", REPO, "--out", cls.out, "--rev", REV)
        cls.result = result
        cls.files = {}
        for folder, _, names in os.walk(cls.out):
            for name in names:
                path = os.path.join(folder, name)
                rel = os.path.relpath(path, cls.out).replace(os.sep, "/")
                if rel.endswith(".ron") and not rel.startswith("constructions/"):
                    with open(path, encoding="utf-8") as handle:
                        cls.files[rel] = handle.read()

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.out, ignore_errors=True)

    def test_converter_succeeds(self):
        self.assertEqual(self.result.returncode, 0, self.result.stderr)

    def test_counts_and_sizes(self):
        words = sum(len([r for r in ron_rows(self.files[f]) if r.startswith("    (lemma:")])
                    for f in self.files if f.startswith("lexicon/words"))
        self.assertEqual(words, 1028)
        verbs = sum(len([r for r in ron_rows(self.files[f]) if r.startswith("(lemma:")])
                    for f in self.files if f.startswith("valency/"))
        self.assertEqual(verbs, 298)
        for name, text in self.files.items():
            self.assertLessEqual(text.count("\n"), 600, name)

    def test_lexicon_inverse_gives_the_input_rows(self):
        rows = []
        for name in ("lexicon/words-1.ron", "lexicon/words-2.ron"):
            for line in ron_rows(self.files[name]):
                fields = dict(re.findall(r'(\w+): ("(?:[^"\\]|\\.)*"|\[[^\]]*\]|\w+)', line))
                forms = re.findall(r'"((?:[^"\\]|\\.)*)"', fields.get("irregular", ""))
                rows.append("\t".join([
                    unescape(fields["lemma"]),
                    fields["cat"].lower(),
                    unescape(fields["concept"]) if "concept" in fields else "-",
                    ",".join(unescape('"' + form + '"') for form in forms) if forms else "-",
                    fields["class"].lower() if "class" in fields else "-",
                    fields.get("register", "Neutral").lower(),
                    fields["level"],
                ]))
        expected = input_rows("languages/en/lexicon-1.txt") + input_rows("languages/en/lexicon-2.txt")
        self.assertEqual(rows, expected)

    def test_overlay_inverse_gives_the_input_rows(self):
        rows = []
        for line in ron_rows(self.files["lexicon/overlay.ron"]):
            match = re.fullmatch(r'    \(lemma: ("[^"]*"), concept: ("[^"]*")\),', line)
            self.assertIsNotNone(match, line)
            rows.append(f"verb {unescape(match.group(1))} concept {unescape(match.group(2))}")
        self.assertEqual(rows, [r for r in input_rows("languages/en/verbs.txt") if r.startswith("verb ")])

    def test_valency_inverse_gives_the_input_rows(self):
        rows = []
        for name in sorted(f for f in self.files if f.startswith("valency/")):
            for line in ron_rows(self.files[name]):
                if line.startswith("(lemma:"):
                    match = re.fullmatch(r'\(lemma: ("[^"]*"), class: (\w+), patterns: \[', line)
                    self.assertIsNotNone(match, line)
                    rows.append([unescape(match.group(1)), match.group(2).lower()])
                elif line == "]),":
                    continue
                else:
                    match = re.fullmatch(r"    \((?:comps: \[([^\]]*)\], )?(?:roles: \[([^\]]*)\], )?"
                                         r'example: ("(?:[^"\\]|\\.)*")\),', line)
                    self.assertIsNotNone(match, line)
                    comps = [] if not match.group(1) else [
                        ("Particle:" + c[len("Particle("):-1].strip('"')) if c.startswith("Particle(") else c
                        for c in match.group(1).split(", ")]
                    roles = [] if not match.group(2) else [r.lower() for r in match.group(2).split(", ")]
                    comps_text = " ".join(comps) if comps else "-"
                    roles_text = " ".join(roles) if roles else "-"
                    rows[-1].append(f"{comps_text} | {roles_text} | {unescape(match.group(3))}")
        rebuilt = ["\t".join(row) for row in rows]
        self.assertEqual(rebuilt, input_rows("languages/en/valency.txt"))

    def test_manifest_names_every_file(self):
        manifest = self.files["manifest.ron"]
        for name in self.files:
            if name != "manifest.ron":
                self.assertIn(f'"{name}"', manifest, name)
        self.assertIn('GrammarEntry(emit: "turns.txt", files: ["constructions/turns-a-1.ron", "constructions/turns-b-1.ron"], '
                      'recipes: "turns-meaning.txt")', manifest)
        self.assertIn('SectionsEntry(emit: "intents-2.txt", file: "paraphrase/intents-2.ron")', manifest)

    def test_section_headers_and_rows(self):
        headers = 0
        for path in ("crates/lingua/data/intents.txt", "crates/lingua/data/intents-2.txt"):
            headers += sum(1 for line in read(REPO, path, REV).split("\n") if re.fullmatch(r"\[[^\[\]]*\]", line.strip()))
        sections = sum(self.files[f].count("        (name: ") for f in ("paraphrase/intents-1.ron", "paraphrase/intents-2.ron"))
        self.assertEqual(sections, headers)
        self.assertIn('            "[may|can|could] i ask your name",', self.files["paraphrase/intents-1.ron"])


class MissingGrammar(unittest.TestCase):
    def test_missing_group_stops(self):
        out = scratch()
        try:
            os.makedirs(os.path.join(out, "constructions"))
            result = run_py(CONVERT, "--root", REPO, "--out", out, "--rev", REV)
            self.assertEqual(result.returncode, 1)
            self.assertIn("no file for", result.stderr)
            self.assertFalse(os.path.exists(os.path.join(out, "manifest.ron")))
        finally:
            shutil.rmtree(out, ignore_errors=True)


class Parity(unittest.TestCase):
    def setUp(self):
        self.old = scratch()
        for name in PACKAGE_TEXTS:
            with open(os.path.join(self.old, name), "w", encoding="utf-8", newline="\n") as handle:
                handle.write(read(REPO, old_path(name), REV))

    def tearDown(self):
        shutil.rmtree(self.old, ignore_errors=True)

    def copy_of_old(self) -> str:
        new = scratch()
        for name in PACKAGE_TEXTS:
            shutil.copy(os.path.join(self.old, name), os.path.join(new, name))
        return new

    def test_same_against_itself(self):
        result = run_py(PARITY, self.old, self.old)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("grammar.txt: same", result.stdout)

    def test_changed_seq_is_different(self):
        new = self.copy_of_old()
        try:
            path = os.path.join(new, "grammar.txt")
            with open(path, encoding="utf-8") as handle:
                lines = handle.read().split("\n")
            index = next(i for i, line in enumerate(lines) if re.match(r"\s+seq\s", line))
            lines[index] = lines[index] + " zzz"
            with open(path, "w", encoding="utf-8") as handle:
                handle.write("\n".join(lines))
            result = run_py(PARITY, self.old, new)
            self.assertEqual(result.returncode, 1, result.stdout)
            self.assertIn("grammar.txt: DIFFERENT", result.stdout)
        finally:
            shutil.rmtree(new, ignore_errors=True)

    def test_comment_and_blank_line_change_nothing(self):
        new = self.copy_of_old()
        try:
            for name in ("grammar.txt", "classes.tsv", "families.txt", "peel.txt", "intents.txt"):
                path = os.path.join(new, name)
                with open(path, encoding="utf-8") as handle:
                    text = handle.read()
                with open(path, "w", encoding="utf-8") as handle:
                    handle.write("# a comment added for the test\n\n" + text + "\n")
            result = run_py(PARITY, self.old, new)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        finally:
            shutil.rmtree(new, ignore_errors=True)

    def test_missing_text_exits_two(self):
        new = self.copy_of_old()
        try:
            os.remove(os.path.join(new, "families.txt"))
            result = run_py(PARITY, self.old, new)
            self.assertEqual(result.returncode, 2)
        finally:
            shutil.rmtree(new, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
