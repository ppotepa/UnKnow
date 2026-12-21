"""Tests of `audit --missing-proofs` (ID B03F): no example, no recipe, or `means none` not classified in the none-rows file.
Every test works on a disposable copy of the fixture tree; the rows file is written inside that copy.
"""
import contextlib
import io
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_testkit import RECIPE_BLOCK, WriteCase, run  # noqa: E402

ROWS = "none-rows.tsv"
EMPTY_NONE = "\nconstruction empty-two\n  seq PRON:S END\n  means none\n  example Me.\n"


class MissingProofs(WriteCase):
    def audit(self, *extra):
        return run(self.root, "audit", "--missing-proofs", *extra)

    def findings(self, out):
        return {f["id"]: f["reasons"] for f in out["findings"]}

    def rows(self, text):
        self.write(ROWS, text)
        return str(self.root / ROWS)

    def test_every_construction_that_still_states_a_means_tag_is_a_finding_and_the_exit_is_one(self):
        code, out = self.audit()
        self.assertEqual((code, out["ok"], out["contract"]), (1, False, "constructions-2"), out)
        self.assertEqual(out["constructions"], 3)
        self.assertEqual(out["summary"], {"no_example": 0, "no_recipe": 3, "means_none_unclassified": 0})
        self.assertTrue(all(r == ["no_recipe"] for r in self.findings(out).values()), out["findings"])

    def test_a_construction_with_no_example_is_a_finding_with_that_reason(self):
        self.append_construction("\nconstruction bare\n  seq PRON:S END\n  means clause tell\n")
        code, out = self.audit()
        self.assertEqual(code, 1)
        self.assertEqual(self.findings(out)["en/grammar:bare"], ["no_example", "no_recipe"], out)

    def test_a_recipe_construction_with_an_example_has_no_finding(self):
        self.append_construction(RECIPE_BLOCK + "  example I have bread.\n")
        code, out = self.audit()
        self.assertNotIn("en/grammar:recipe-one", self.findings(out), out)

    def test_without_a_rows_file_the_means_none_classification_is_not_checked_and_the_answer_says_so(self):
        self.append_construction(EMPTY_NONE)
        code, out = self.audit()
        self.assertFalse(out["none_rows_checked"])
        self.assertEqual(out["summary"]["means_none_unclassified"], 0)
        self.assertIn("no --none-rows file was given", out["notes"][0])
        self.assertNotIn("means_none_unclassified", [r for rs in self.findings(out).values() for r in rs])

    def test_a_means_none_construction_missing_from_the_rows_file_is_a_finding(self):
        self.append_construction(EMPTY_NONE)
        path = self.rows("id\tclassification\n# the classified rows\nen/grammar:i-see\tdeliberately empty\n")
        code, out = self.audit("--none-rows", path)
        self.assertEqual(code, 1, out)
        self.assertTrue(out["none_rows_checked"])
        self.assertEqual(self.findings(out)["en/grammar:empty-two"], ["no_recipe", "means_none_unclassified"], out)
        self.assertNotIn("en/grammar:i-see", [f["id"] for f in out["findings"] if "means_none_unclassified" in f["reasons"]])
        self.assertEqual(out["summary"]["means_none_unclassified"], 1)

    def test_a_bare_name_in_the_rows_file_classifies_a_construction_and_an_unknown_row_is_reported(self):
        self.append_construction(EMPTY_NONE)
        path = self.rows("i-see\tdeliberately empty\nempty-two\tdeliberately empty\nen/grammar:ghost\tstale row\n")
        code, out = self.audit("--none-rows", path)
        self.assertEqual(out["summary"]["means_none_unclassified"], 0, out)
        self.assertEqual(out["none_rows_unused"], ["en/grammar:ghost"])

    def test_a_row_without_a_classification_does_not_classify(self):
        self.append_construction(EMPTY_NONE)
        path = self.rows("i-see\tdeliberately empty\nempty-two\t\n")
        code, out = self.audit("--none-rows", path)
        self.assertEqual(out["summary"]["means_none_unclassified"], 1, out)

    def test_a_missing_rows_file_is_not_checked_and_the_answer_says_so(self):
        self.append_construction(EMPTY_NONE)
        code, out = self.audit("--none-rows", str(self.root / "absent.tsv"))
        self.assertFalse(out["none_rows_checked"])
        self.assertIn("does not exist", out["notes"][0])

    def test_audit_writes_nothing(self):
        before = self.snapshot()
        self.audit()
        self.assertEqual(self.changed(before), [], "audit is read-only")

    def test_audit_refuses_to_run_without_the_missing_proofs_check(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as caught:
            run(self.root, "audit")
        self.assertEqual(caught.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
