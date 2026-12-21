"""Shared helpers of the tests of scripts/constructions.py (test_constructions*.py) (ID B03F): the fixture tree, the runner
of the CLI, the base class of the write-half tests and the constants of the fixtures. It holds no test of its own.
"""
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import constructions  # noqa: E402

REPO = HERE.parent
BASE = HERE / "fixtures" / "constructions" / "base"
GRAMMAR = "languages/en/grammar.txt"
MOD = "crates/lingua/src/english/graph/mod.rs"
TESTS = "crates/lingua/src/english/graph/tests.rs"
DRAFTS = "languages/en/drafts"
FAMILIES = "languages/en/families.txt"
QUESTIONS_RS = "crates/lingua/src/english/questions.rs"
QUESTIONS_TXT = "languages/en/questions.txt"
# The header every fixture questions text needs: the classes, features and open class its constructions name.
QUESTIONS_HEADER = "classes N V PRON ADV END\nfeatures base fin\nopen N\n"
RECIPE_BLOCK = ("\nconstruction recipe-one\n  seq PRON:S END\n  meaning Assert Have neg\n"
                "  bind theme <- S.h : Thing|Material\n  bind place <- Rest.Pp.o : Place opt\n"
                "  fixed agent = unknown\n  require S.d = \"no\"\n  direction input\n")
RECIPE_VALUES = ["meaning Assert Have neg", "bind theme <- S.h : Thing|Material", "bind place <- Rest.Pp.o : Place opt",
                 "fixed agent = unknown", 'require S.d = "no"', "direction input"]

def run(root, *args):
    out = io.StringIO()
    code = constructions.main(["--root", str(root), *args], out=out)
    return code, json.loads(out.getvalue())


class FixtureCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name) / "repo"
        shutil.copytree(BASE, self.root)

    def tearDown(self):
        self._tmp.cleanup()

    def read(self, rel):
        return (self.root / rel).read_text(encoding="utf-8")

    def write(self, rel, text):
        (self.root / rel).write_text(text, encoding="utf-8")

    def edit(self, rel, old, new):
        text = self.read(rel)
        self.assertEqual(text.count(old), 1, f"fixture text is not unique: {old!r}")
        self.write(rel, text.replace(old, new))

    def append_construction(self, text):
        self.write(GRAMMAR, self.read(GRAMMAR) + text)

    def digests(self):
        return {ident: run(self.root, "context", ident)[1]["construction_digest"]
                for ident in ("i-see", "simple-statement", "ask-about-bread")}

    def messages(self, out):
        return [p["message"] for p in out["problems"]]

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def add_questions_group(self):
        self.put(QUESTIONS_RS, 'const QUESTIONS: &str = include_str!("../../../../languages/en/questions.txt");\n')
        self.put(QUESTIONS_TXT, QUESTIONS_HEADER + "construction i-see\n  seq PRON:S END\n  means none\n")


class WriteCase(FixtureCase):
    """The write half: drafts and registration, on disposable trees. No test touches the real tree."""

    def snapshot(self):
        """Every file of the tree with its bytes and its modification time: a rewrite shows, even of equal bytes."""
        return {p.relative_to(self.root).as_posix(): (p.read_bytes(), p.stat().st_mtime_ns)
                for p in sorted(self.root.rglob("*")) if p.is_file()}

    def changed(self, before):
        after = self.snapshot()
        return sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))

    def make_draft(self, ident="bread-offer", requires="simple-statement", example="Do you have flour?", header=()):
        """`new`, then the draft filled in the way its header asks: a real sequence, an example and its header line."""
        code, out = run(self.root, "new", ident, "--requires", requires, "--view", "polar question")
        self.assertEqual(code, 0, out)
        path = self.root / DRAFTS / f"{ident}.txt"
        text = path.read_text(encoding="utf-8")
        text = text.replace("  seq     END\n  means   none", "  seq     N:a V(fin):L ADV? END\n  means   clause ask")
        self.assertIn("clause ask", text)
        text = text.replace("# Fill in before", "".join(f"# {h}\n" for h in (f"accepted: {example}", *header)) + "# Fill in before", 1)
        path.write_text(text + f"  example {example}\n", encoding="utf-8")
        return path

    def expected_after(self, before_text, path, ident):
        body = path.read_text(encoding="utf-8")
        lines = body.split("\n")  # the header comment names the construction too: match the whole line
        body = "\n".join(lines[lines.index(f"construction {ident}"):]).strip("\n")
        return before_text + ("" if before_text.endswith("\n") else "\n") + "\n" + body + "\n"

    def refused(self, *args):
        before = self.snapshot()
        code, out = run(self.root, *args)
        self.assertEqual(code, 1, out)
        self.assertFalse(out["ok"])
        self.assertFalse(out.get("written", False))
        self.assertEqual(self.changed(before), [], "a refusal changes no file")
        return out

    def kinds(self, out):
        return [p["kind"] for p in out["problems"]]
