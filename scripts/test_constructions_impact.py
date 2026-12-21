"""Tests of `impact ID` (ID B03F): what refers to one construction, read-only, with UNKNOWN where the text search cannot tell.
Every test works on a disposable copy of the fixture tree.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_testkit import RECIPE_BLOCK, RECIPE_VALUES, TESTS, WriteCase, run  # noqa: E402

NOTES = "crates/lingua/src/english/graph/notes.rs"


class Impact(WriteCase):
    def test_impact_lists_the_constructions_that_require_it_and_the_ones_built_from_its_template(self):
        self.append_construction("\nconstruction simple-two = statement<fin>\n  level   A1\n")
        code, out = run(self.root, "impact", "simple-statement")
        self.assertEqual((code, out["ok"], out["contract"]), (0, True, "constructions-2"), out)
        self.assertEqual(out["refers"]["required_by"], ["en/grammar:ask-about-bread"])
        self.assertEqual(out["refers"]["template_instances"], ["en/grammar:simple-two"])
        self.assertEqual(out["construction"]["template"], "statement")

    def test_impact_names_the_files_under_crates_that_name_the_ID_with_their_line(self):
        code, out = run(self.root, "impact", "simple-statement")
        self.assertEqual(code, 0, out)
        hits = [(h["kind"], h["term"], h["path"], h["line"]) for h in out["text"]["hits"]]
        self.assertIn(("id", "simple-statement", TESTS, 1), hits)
        self.assertEqual(out["text"]["roots"], ["crates", "docs/dialogs"])

    def test_impact_finds_the_means_tag_in_the_text_and_lists_the_constructions_that_share_it(self):
        self.write(NOTES, "// the clause ask reading\n")
        self.append_construction("\nconstruction ask-again\n  seq N:a V(fin):L ADV? END\n  means clause ask\n")
        code, out = run(self.root, "impact", "ask-about-bread")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["refers"]["same_means_tag"], ["en/grammar:ask-again"])
        self.assertIn(("means", "clause ask", NOTES, 1), [(h["kind"], h["term"], h["path"], h["line"]) for h in out["text"]["hits"]])

    def test_impact_shares_rules_and_names_the_constructions_that_use_one_of_them(self):
        self.append_construction("\nconstruction ask-who\n  seq Np:S V(fin):L ADV END\n  means clause ask\n")
        code, out = run(self.root, "impact", "simple-statement")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["refers"]["rules"], ["Np"])
        self.assertEqual(out["refers"]["same_rules"], ["en/grammar:ask-who"])

    def test_the_answer_lists_its_gaps_as_UNKNOWN_entries_with_a_reason(self):
        code, out = run(self.root, "impact", "simple-statement")
        self.assertEqual(code, 0, out)
        self.assertTrue(out["unknown"], "the text search never sees every reader")
        self.assertTrue(all(u["status"] == "UNKNOWN" and u["reason"] for u in out["unknown"]), out["unknown"])

    def test_a_means_none_construction_reports_UNKNOWN_readers_and_does_not_search_none_as_a_tag(self):
        code, out = run(self.root, "impact", "i-see")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["construction"]["means"], "none")
        self.assertNotIn("means", [t["kind"] for t in out["text"]["terms"]])
        self.assertTrue(any(u["status"] == "UNKNOWN" and "means none" in u["what"] for u in out["unknown"]), out["unknown"])

    def test_a_recipe_construction_shows_its_recipe_and_no_means_tag_and_its_readers_are_UNKNOWN(self):
        self.append_construction(RECIPE_BLOCK)
        code, out = run(self.root, "impact", "recipe-one")
        self.assertEqual(code, 0, out)
        self.assertIsNone(out["construction"]["means"])
        self.assertEqual(out["construction"]["recipe"], RECIPE_VALUES)
        self.assertTrue(any(u["what"] == "readers of the recipe" for u in out["unknown"]), out["unknown"])

    def test_impact_writes_nothing(self):
        before = self.snapshot()
        code, _ = run(self.root, "impact", "ask-about-bread")
        self.assertEqual(code, 0)
        self.assertEqual(self.changed(before), [], "impact is read-only")

    def test_an_unknown_ID_exits_one_and_a_bare_name_in_two_groups_asks_for_the_qualified_ID(self):
        code, out = run(self.root, "impact", "ghost")
        self.assertEqual((code, out["ok"]), (1, False))
        self.assertIn("ghost", out["error"])
        self.add_questions_group()
        code, out = run(self.root, "impact", "i-see")
        self.assertEqual(code, 1)
        self.assertEqual(out["candidates"], ["en/grammar:i-see", "en/questions:i-see"])
        code, out = run(self.root, "impact", "en/questions:i-see")
        self.assertEqual((code, out["id"]), (0, "en/questions:i-see"), out)


if __name__ == "__main__":
    unittest.main()
