"""Tests of the duplicate check of `validate` (ID B03F): two constructions of one group with the same expanded sequence are
a conflict when their meanings differ, and a note when they are the same. Disposable copies of the fixture tree only.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_testkit import GRAMMAR, QUESTIONS_HEADER, QUESTIONS_TXT, FixtureCase, run  # noqa: E402


class SameSequence(FixtureCase):
    def line_of(self, name):
        return self.read(GRAMMAR).split("\n").index(f"construction {name}") + 1

    def test_one_sequence_with_two_different_means_is_a_conflict_with_both_IDs_and_both_lines(self):
        self.append_construction("\nconstruction ask-tell\n  seq N:a V(fin):L ADV? END\n  means clause tell\n")
        code, out = run(self.root, "validate")
        self.assertEqual((code, out["ok"]), (1, False), out)
        conflicts = [p for p in out["problems"] if p["kind"] == "conflict"]
        self.assertEqual(len(conflicts), 1, out)
        conflict = conflicts[0]
        self.assertEqual(conflict["ids"], ["en/grammar:ask-about-bread", "en/grammar:ask-tell"])
        self.assertEqual(conflict["lines"], [self.line_of("ask-about-bread"), self.line_of("ask-tell")])
        self.assertEqual((conflict["source"], conflict["line"]), (GRAMMAR, self.line_of("ask-tell")))
        self.assertIn("en/grammar:ask-about-bread", conflict["message"])
        self.assertIn("en/grammar:ask-tell", conflict["message"])

    def test_one_sequence_with_a_recipe_and_a_means_is_a_conflict_because_the_meanings_differ(self):
        self.append_construction("\nconstruction ask-recipe\n  seq N:a V(fin):L ADV? END\n  meaning AskIf Have\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1, out)
        self.assertTrue(any(p["kind"] == "conflict" and "recipe" in p["message"] for p in out["problems"]), out)

    def test_one_sequence_with_the_same_meaning_is_a_note_and_not_a_problem(self):
        self.append_construction("\nconstruction ask-again\n  seq N:a V(fin):L ADV? END\n  means clause ask\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertTrue(out["ok"])
        self.assertEqual([n["kind"] for n in out["notes"]], ["same_meaning"])
        self.assertEqual(out["notes"][0]["ids"], ["en/grammar:ask-about-bread", "en/grammar:ask-again"])

    def test_a_template_instance_is_compared_by_its_expanded_sequence_not_its_template_name(self):
        self.append_construction("\nconstruction simple-copy = statement<base>\n  level   A1\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["notes"][0]["ids"], ["en/grammar:simple-statement", "en/grammar:simple-copy"])

    def test_a_template_argument_that_changes_the_sequence_is_no_duplicate(self):
        self.append_construction("\nconstruction simple-fin = statement<fin>\n  level   A1\n")
        code, out = run(self.root, "validate")
        self.assertEqual((code, out["notes"]), (0, []), out)

    def test_the_same_sequence_in_two_groups_is_not_compared(self):
        self.add_questions_group()
        self.put(QUESTIONS_TXT, QUESTIONS_HEADER + "construction ask-about-bread\n  seq N:a V(fin):L ADV? END\n  means clause tell\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertEqual([p for p in out["problems"] if p["kind"] == "conflict"], [])
        self.assertEqual(out["notes"], [])


if __name__ == "__main__":
    unittest.main()
