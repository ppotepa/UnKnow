"""Tests of the handler anchors and the recipe field of `inventory` (ID B03F, lingua-graph R3): the static search of the
arms that dispatch on a means tag, and UNKNOWN where it finds none. Fixture tests work on disposable copies of the fixture
tree; RealTree only reads the checkout.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_testkit import REPO, RECIPE_BLOCK, WriteCase, run  # noqa: E402

MEANING_RS = "crates/lingua/src/english/graph/meaning.rs"
TOLD = "en/grammar:told-news"
UNKNOWN = ["UNKNOWN"]


class Anchors(WriteCase):
    def inventory(self):
        self.append_construction("\nconstruction told-news\n  seq PRON:S END\n  means told-news\n  example I told the news.\n")
        code, out = run(self.root, "inventory")
        self.assertEqual(out["contract"], "constructions-2")
        return {c["id"]: c for c in out["constructions"]}

    def test_a_match_arm_that_names_the_means_tag_is_the_anchor_as_path_and_line(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> u8 {\n    match t {\n        "told-news" => 1,\n        _ => 0,\n    }\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], [f"{MEANING_RS}:3"])

    def test_an_or_pattern_and_a_guarded_arm_are_anchors_too(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> u8 {\n    match t {\n        "x" | "told-news" => 1,\n        "told-news" if t.len() > 1 => 2,\n        _ => 0,\n    }\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], [f"{MEANING_RS}:3", f"{MEANING_RS}:4"])

    def test_a_literal_that_is_only_compared_is_not_an_anchor(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> bool {\n    t == "told-news"\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], UNKNOWN)

    def test_a_commented_out_arm_is_not_an_anchor(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> u8 {\n    match t {\n        // "told-news" => 1,\n        _ => 0,\n    }\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], UNKNOWN)

    def test_a_tag_with_no_arm_in_the_handler_files_is_UNKNOWN_as_one_cell(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> u8 {\n    match t {\n        "other" => 1,\n        _ => 0,\n    }\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], UNKNOWN)

    def test_an_arm_in_a_town_source_file_is_an_anchor(self):
        self.put("crates/town/src/answers/told.rs", 'fn f(t: &str) -> u8 {\n    match t {\n        "told-news" => 1,\n        _ => 0,\n    }\n}\n')
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], ["crates/town/src/answers/told.rs:3"])

    def test_the_flag_parser_and_the_test_files_are_not_searched(self):
        arm = 'fn f(t: &str) -> u8 {\n    match t {\n        "told-news" => 1,\n        _ => 0,\n    }\n}\n'
        self.put("crates/town/src/features.rs", arm)
        self.put("crates/town/src/speech/tests.rs", arm)
        self.put("crates/town/src/speech/tests/told.rs", arm)
        self.put("crates/town/src/answers/told_tests.rs", arm)
        self.assertEqual(self.inventory()[TOLD]["handler_anchors"], UNKNOWN)

    def test_a_construction_with_a_recipe_and_no_means_tag_has_no_means_and_UNKNOWN_anchors(self):
        self.put(MEANING_RS, 'fn read(t: &str) -> u8 {\n    match t {\n        "told-news" => 1,\n        _ => 0,\n    }\n}\n')
        self.append_construction(RECIPE_BLOCK + "  example I have bread.\n")
        code, out = run(self.root, "inventory")
        item = {c["id"]: c for c in out["constructions"]}["en/grammar:recipe-one"]
        self.assertTrue(item["recipe"])
        self.assertIsNone(item["means"])
        self.assertEqual(item["handler_anchors"], UNKNOWN)

    def test_a_means_construction_has_recipe_false(self):
        self.assertFalse(self.inventory()[TOLD]["recipe"])

    def test_a_block_that_keeps_both_means_and_a_recipe_is_listed_with_both_and_no_problem(self):
        self.append_construction("\nconstruction both-told\n  seq PRON:S END\n  means told-news\n  meaning Assert Have\n"
                                 "  fixed agent = unknown\n  example I have it.\n")
        code, out = run(self.root, "inventory")
        item = {c["id"]: c for c in out["constructions"]}["en/grammar:both-told"]
        self.assertTrue(item["recipe"])
        self.assertTrue(item["both_means"])
        self.assertEqual(out["problems"], [], out["problems"])


class RealTree(unittest.TestCase):
    def test_the_price_tag_is_dispatched_by_the_dialogue_reader_on_this_checkout(self):
        code, out = run(REPO, "inventory")
        priced = [c for c in out["constructions"] if c["means"] == "price"]
        self.assertTrue(priced, "the checkout has constructions with the price tag")
        for c in priced:
            self.assertTrue(any(a.startswith("crates/lingua/src/english/dialogue/meaning.rs:") for a in c["handler_anchors"]), c)

    def test_the_there_is_recipe_on_this_checkout_is_a_recipe_without_a_means_tag(self):
        code, out = run(REPO, "inventory")
        there = {c["id"]: c for c in out["constructions"]}["en/grammar:there-is"]
        self.assertTrue(there["recipe"])
        self.assertIsNone(there["means"])
        self.assertEqual(there["handler_anchors"], UNKNOWN)


if __name__ == "__main__":
    unittest.main()
