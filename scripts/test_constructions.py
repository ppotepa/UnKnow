"""Tests of scripts/constructions.py on disposable copies of a small fixture grammar (ID B03F, read-only half)."""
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

BASE = HERE / "fixtures" / "constructions" / "base"
GRAMMAR = "languages/en/grammar.txt"
MOD = "crates/lingua/src/english/graph/mod.rs"
TESTS = "crates/lingua/src/english/graph/tests.rs"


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


class ValidGrammar(FixtureCase):
    def test_the_valid_fixture_grammar_passes_validate_with_three_constructions(self):
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0)
        self.assertTrue(out["ok"])
        self.assertEqual(out["problems"], [])
        chart = out["sources"][0]
        self.assertEqual(chart["constructions"], 3, "the chart source must count its constructions")

    def test_context_shows_the_template_substituted_and_the_sample(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertEqual(out["construction"]["template"], "statement")
        self.assertEqual(out["construction"]["seq"], "Np:S V(base):L END", "the template's arguments must be substituted")
        self.assertEqual(out["sample"], "He eats bread.")
        self.assertIsNotNone(out["construction"]["line"])

    def test_context_lists_the_prerequisite_a_construction_requires(self):
        code, out = run(self.root, "context", "ask-about-bread")
        self.assertEqual(code, 0)
        self.assertEqual(out["prerequisites"], ["simple-statement"])
        self.assertEqual(out["state"]["registered"], True)

    def test_context_names_the_test_file_that_mentions_the_construction(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertIn(TESTS, out["affected_tests"], "the test file naming the construction must be listed")

    def test_context_reports_the_lab_override_line_of_load(self):
        _, out = run(self.root, "context", "simple-statement")
        self.assertEqual(out["lab_override"]["path"], MOD)
        self.assertEqual(out["lab_override"]["function"], "load")
        self.assertIsNotNone(out["lab_override"]["line"], "the line of load must be found")

    def test_a_comment_changes_the_input_digest_but_not_the_construction_digest(self):
        before_input = run(self.root, "context", "i-see")[1]["input_digest"]
        before_construction = self.digests()["i-see"]
        self.edit(GRAMMAR, "construction i-see\n", "construction i-see\n  # a note\n")
        after = run(self.root, "context", "i-see")[1]
        self.assertNotEqual(after["input_digest"], before_input, "the input digest covers the raw text")
        self.assertEqual(after["construction_digest"], before_construction, "comments are not part of a construction")

    def test_crlf_line_endings_keep_the_input_digest(self):
        before = run(self.root, "context", "i-see")[1]["input_digest"]
        text = self.read(GRAMMAR)
        (self.root / GRAMMAR).write_bytes(text.replace("\n", "\r\n").encode("utf-8"))
        self.assertEqual(run(self.root, "context", "i-see")[1]["input_digest"], before)

    def test_eight_optional_items_are_within_the_sequence_limit(self):
        seq = " ".join(["ADV?"] * 8 + ["END"])
        self.append_construction(f"\nconstruction eight-optional\n  seq {seq}\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["sources"][0]["constructions"], 4, "the added construction must be counted")


class Rejections(FixtureCase):
    def test_a_duplicate_construction_ID_is_rejected(self):
        self.append_construction("\nconstruction i-see\n  seq PRON:S END\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("i-see is declared twice" in m for m in self.messages(out)), out)

    def test_an_unknown_parent_in_requires_is_rejected(self):
        self.edit(GRAMMAR, "requires simple-statement", "requires ghost")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        kinds = [p["kind"] for p in out["problems"]]
        self.assertIn("unknown_parent", kinds)
        self.assertTrue(any("ghost" in m for m in self.messages(out)))

    def test_a_prerequisite_cycle_is_rejected_with_its_IDs(self):
        self.append_construction(
            "\nconstruction cyc-a\n  seq N:a END\n  means clause ask\n  requires cyc-b\n"
            "\nconstruction cyc-b\n  seq N:a END\n  means clause ask\n  requires cyc-a\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        cycles = [p for p in out["problems"] if p["kind"] == "prerequisite_cycle"]
        self.assertEqual(len(cycles), 1, "the cycle must be reported once")
        self.assertIn("cyc-a", cycles[0]["message"])
        self.assertIn("cyc-b", cycles[0]["message"])

    def test_an_unknown_template_is_rejected(self):
        self.append_construction("\nconstruction bad = nothing<base>\n  level A1\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("unknown template nothing" in m for m in self.messages(out)), out)

    def test_an_unknown_symbol_is_rejected(self):
        self.append_construction("\nconstruction bad-symbol\n  seq Zork END\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("unknown symbol Zork" in m for m in self.messages(out)), out)

    def test_a_sequence_that_can_be_empty_is_rejected(self):
        self.append_construction("\nconstruction empty-one\n  seq ADV?\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("a sequence is empty" in m for m in self.messages(out)), out)

    def test_nine_optional_items_exceed_the_sequence_limit(self):
        seq = " ".join(["ADV?"] * 9 + ["END"])
        self.append_construction(f"\nconstruction nine-optional\n  seq {seq}\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("more than 256 sequences" in m for m in self.messages(out)), out)

    def test_an_include_outside_the_root_is_an_invalid_path(self):
        self.edit(MOD, '"../../../../../languages/en/grammar.txt"', '"../../../../../../outside/grammar.txt"')
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertIn("invalid_path", [p["kind"] for p in out["problems"]])
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 1, "context must report the invalid path instead of a crash")
        self.assertIn("invalid_path", [p["kind"] for p in out["problems"]])

    def test_an_unknown_ID_exits_one_with_a_JSON_error(self):
        code, out = run(self.root, "context", "ghost")
        self.assertEqual(code, 1)
        self.assertFalse(out["ok"])
        self.assertIn("ghost", out["error"])

    def test_a_missing_bundled_consumer_file_is_a_tool_error(self):
        (self.root / MOD).unlink()
        code, out = run(self.root, "validate")
        self.assertEqual(code, 2)
        self.assertFalse(out["ok"])


class Drift(FixtureCase):
    def test_register_without_an_index_reports_no_derived_index(self):
        code, out = run(self.root, "register", "--check")
        self.assertEqual(code, 0)
        self.assertEqual(out["status"], "no derived index")
        self.assertEqual(out["drift"], [])

    def test_an_index_that_matches_the_sources_has_no_drift(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": constructions.CONTRACT,
                                     "constructions": {k: {"digest": v} for k, v in self.digests().items()}}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 0)
        self.assertEqual(out["drift"], [])
        self.assertEqual(out["constructions"], 3, "the three constructions must be compared")

    def test_a_stale_digest_is_drift_for_only_the_changed_construction(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": constructions.CONTRACT,
                                     "constructions": {k: {"digest": v} for k, v in self.digests().items()}}))
        self.edit(GRAMMAR, "N:a V(fin):L ADV? END", "N:a V(fin):L END")
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        self.assertEqual([(d["kind"], d["id"]) for d in out["drift"]], [("stale", "ask-about-bread")])

    def test_an_ID_missing_from_the_index_and_one_missing_from_the_sources_are_drift(self):
        index = self.root / "index.json"
        entries = {"i-see": {"digest": self.digests()["i-see"]}, "ask-about-bread": {"digest": "sha256:0"}, "ghost": {"digest": "x"}}
        index.write_text(json.dumps({"contract": constructions.CONTRACT, "constructions": entries}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        kinds = sorted((d["kind"], d["id"]) for d in out["drift"])
        self.assertIn(("missing_in_index", "simple-statement"), kinds)
        self.assertIn(("missing_in_sources", "ghost"), kinds)
        self.assertIn(("stale", "ask-about-bread"), kinds)

    def test_an_index_of_another_contract_is_drift(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": "constructions-0", "constructions": {}}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        self.assertIn("contract", [d["kind"] for d in out["drift"]])


if __name__ == "__main__":
    unittest.main()
