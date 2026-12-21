"""Tests of the groups, the recipe lines and the inventory of scripts/constructions.py, and of the read-only run on this
checkout (ID B03F). Every test works on a disposable copy of the fixture tree, except RealTree, which only reads it.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_kit import sources as sources_kit  # noqa: E402
from constructions_testkit import GRAMMAR, QUESTIONS_HEADER, QUESTIONS_TXT, RECIPE_BLOCK, RECIPE_VALUES, REPO, WriteCase, run  # noqa: E402

BUILD_RS = "crates/lingua/build.rs"
VERBS_TXT = "languages/en/verbs.txt"


class RealTree(unittest.TestCase):
    """Read-only runs on this checkout: the sources of the grammar texts and the inventory of every construction."""

    def test_the_checkout_has_five_grammar_texts_in_four_groups_and_two_semantic_inputs(self):
        sources, problems = sources_kit.discover(REPO)
        self.assertEqual(problems, [])
        self.assertEqual([s["path"] for s in sources if s["group"] is not None],
                         ["languages/en/grammar.txt", "languages/en/complex.txt", "languages/en/questions.txt",
                          "languages/en/turns.txt", "languages/en/turns-2.txt"])
        groups = sources_kit.grammar_groups(sources)
        self.assertEqual(list(groups), ["grammar", "complex", "questions", "turns"])
        self.assertEqual([s["path"] for s in groups["turns"]], ["languages/en/turns.txt", "languages/en/turns-2.txt"],
                         "turns.txt and turns-2.txt are one grammar, in the order the runtime joins them")
        self.assertEqual([s["path"] for s in sources if s["group"] is None],
                         ["languages/en/families.txt", "languages/en/verbs.txt"])

    def test_inventory_lists_272_constructions_with_no_problem_and_flags_the_45_blocks_that_keep_both_means_and_meaning(self):
        # The R2 texts keep `means` beside a `meaning` recipe in 45 blocks: allowed (lead decision, R3), flagged as information.
        code, out = run(REPO, "inventory")
        self.assertEqual(out["contract"], "constructions-2")
        self.assertEqual((code, out["problems"]), (0, []), out["problems"])
        self.assertEqual(sum(1 for c in out["constructions"] if c["both_means"]), 45)
        self.assertEqual(out["count"], 272, "45 grammar + 38 questions + 6 complex + 98 turns + 85 turns-2")
        self.assertEqual(len(out["constructions"]), 272)
        turns2 = [c for c in out["constructions"] if c["file"] == "languages/en/turns-2.txt"]
        self.assertEqual(len(turns2), 85)
        self.assertTrue(all(c["id"].startswith("en/turns:") for c in turns2), "turns-2 constructions are in group turns")
        lines = (REPO / "languages/en/turns-2.txt").read_text(encoding="utf-8").count("\n")
        self.assertTrue(all(1 <= c["line"] <= lines for c in turns2), "a line is the line in its own file")
        self.assertTrue(all(c["direction"] for c in out["constructions"]))


class Groups(WriteCase):
    """Groups, qualified IDs, recipe lines and the inventory, on disposable copies of the fixture grammar."""


    def test_the_fixture_has_the_grammar_group_and_the_questions_group_in_runtime_order(self):
        self.add_questions_group()
        sources, problems = sources_kit.discover(self.root)
        self.assertEqual(problems, [])
        self.assertEqual(list(sources_kit.grammar_groups(sources)), ["grammar", "questions"])

    def test_a_bare_name_in_two_groups_is_refused_and_both_qualified_IDs_work(self):
        self.add_questions_group()
        code, out = run(self.root, "context", "i-see")
        self.assertEqual(code, 1)
        self.assertFalse(out["ok"])
        self.assertEqual(out["candidates"], ["en/grammar:i-see", "en/questions:i-see"])
        self.assertIn("2 grammar groups", out["error"])
        for qid, path in (("en/grammar:i-see", GRAMMAR), ("en/questions:i-see", QUESTIONS_TXT)):
            code, out = run(self.root, "context", qid)
            self.assertEqual((code, out["id"], out["construction"]["source"]), (0, qid, path), out)
        self.assertEqual(run(self.root, "context", "en/ghost:i-see")[0], 1, "an unknown group is an unknown ID")
        self.assertEqual(run(self.root, "validate")[0], 0, "two groups may use one name: the IDs differ")

    def test_a_bare_name_in_one_group_keeps_working_and_reports_its_qualified_ID(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertEqual((out["id"], out["requested"]), ("en/grammar:simple-statement", "simple-statement"))

    def test_a_semantic_input_is_hashed_into_the_input_digest_and_has_no_constructions(self):
        self.put(BUILD_RS, 'const VERBS: &str = "../../languages/en/verbs.txt";\n')
        self.put(VERBS_TXT, "verb walk walk walked\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        verbs = next(s for s in out["sources"] if s["path"] == VERBS_TXT)
        self.assertEqual((verbs["group"], verbs["constructions"]), (None, 0))
        before = run(self.root, "context", "i-see")[1]["input_digest"]
        self.put(VERBS_TXT, "verb walk walk walked\nverb run run ran\n")
        self.assertNotEqual(run(self.root, "context", "i-see")[1]["input_digest"], before, "the verbs file is an input")

    def test_a_block_with_both_means_and_meaning_is_accepted_and_flagged_on_the_inventory_item(self):
        self.append_construction("\nconstruction both-ways\n  seq PRON:S END\n  means none\n  meaning Assert Have\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["problems"], [])
        code, out = run(self.root, "inventory")
        item = {c["id"]: c for c in out["constructions"]}["en/grammar:both-ways"]
        self.assertTrue(item["both_means"] and item["recipe"], item)

    def test_recipe_lines_are_accepted_and_context_shows_them_with_their_own_lines(self):
        self.append_construction(RECIPE_BLOCK)
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        code, out = run(self.root, "context", "recipe-one")
        self.assertEqual(code, 0, out)
        start = out["construction"]["line"]
        self.assertEqual(out["construction"]["semantics"], RECIPE_VALUES)
        self.assertEqual(out["construction"]["semantics_lines"], list(range(start + 2, start + 8)))
        self.assertIsNone(out["construction"]["means"])

    def test_a_malformed_recipe_line_is_refused_at_its_line(self):
        self.append_construction("\nconstruction bad-recipe\n  seq PRON:S END\n  meaning Assert\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        line = self.read(GRAMMAR).split("\n").index("  meaning Assert") + 1
        self.assertTrue(any(p.get("line") == line and "bad meaning line" in p["message"] for p in out["problems"]), out)

    def test_a_direction_given_twice_is_refused(self):
        self.append_construction(RECIPE_BLOCK + "  direction output\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("direction is given twice" in m for m in self.messages(out)), out)

    def test_inventory_gives_the_recipe_lines_direction_and_groups_and_is_read_only(self):
        self.append_construction(RECIPE_BLOCK)
        before = self.snapshot()
        code, out = run(self.root, "inventory", "--group", "direction")
        self.assertEqual(code, 0, out)
        self.assertEqual(self.changed(before), [], "inventory writes nothing")
        self.assertEqual(out["groups"]["input"], ["en/grammar:recipe-one"])
        self.assertIn("en/grammar:i-see", out["groups"]["unverified"])
        item = next(c for c in out["constructions"] if c["id"] == "en/grammar:recipe-one")
        self.assertEqual((item["direction"], item["means"], item["examples"]), ("input", None, 0))
        self.assertEqual(item["semantics"], RECIPE_VALUES)
        code, out = run(self.root, "inventory", "--group", "meaning")
        self.assertEqual(out["groups"]["recipe"], ["en/grammar:recipe-one"])
        self.assertIn("en/grammar:simple-statement", out["groups"]["means"])

    def test_inventory_filters_by_source_and_refuses_an_unknown_source(self):
        self.add_questions_group()
        code, out = run(self.root, "inventory", "--source", "questions")
        self.assertEqual(code, 0, out)
        self.assertEqual([(c["id"], c["file"], c["line"]) for c in out["constructions"]],
                         [("en/questions:i-see", QUESTIONS_TXT, 1)])
        code, out = run(self.root, "inventory", "--source", "ghost")
        self.assertEqual((code, out["ok"]), (1, False))
        self.assertEqual(out["problems"][0]["kind"], "unknown_source")


class DuplicateAcrossGroups(WriteCase):
    """`new` and `register` refuse an ID that another grammar group already has (review S2-13)."""

    def test_new_refuses_an_ID_that_another_grammar_group_already_has(self):
        self.add_questions_group()
        self.put(QUESTIONS_TXT, QUESTIONS_HEADER + "construction q-only\n  seq PRON:S END\n  means none\n  example Me.\n")
        code, out = run(self.root, "new", "q-only", "--dry-run")
        self.assertEqual(code, 1, out)
        self.assertIn("duplicate_id", self.kinds(out), out)
        self.assertIn("en/questions:q-only", self.messages(out)[0], out)

    def test_new_still_writes_an_ID_that_no_group_has(self):
        self.add_questions_group()
        code, out = run(self.root, "new", "fresh-one", "--dry-run")
        self.assertEqual(code, 0, out)


if __name__ == "__main__":
    unittest.main()
