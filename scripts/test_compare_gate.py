"""Controls for scripts/compare-gate.py. Run with python -I scripts/test_compare_gate.py."""

import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("compare-gate.py")
gate = runpy.run_path(str(SCRIPT))
HEADER = "package\tkind\ttarget\ttest\toutcome\n"
PLAN = ("#### A1. Historical workspace baseline\n\n"
        "| sim library | `a::old_fail` |\n| sim library | `a::old_pass` |\n")


def row(test, outcome):
    return f"sim\tlib\tsim\t{test}\t{outcome}\n"


class CompareGate(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.plan = Path(self.dir.name, "plan.md")
        self.plan.write_text(PLAN, encoding="utf-8")

    def tsv(self, text):
        path = Path(self.dir.name, "outcomes.tsv")
        path.write_text(text, encoding="utf-8")
        return path

    def run_script(self, results):
        return subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), str(self.plan), str(results)],
                              capture_output=True, text=True)

    def refused(self, text):
        with self.assertRaises(ValueError) as caught:
            gate["read_outcomes"](self.tsv(text))
        return str(caught.exception)

    def test_a_missing_file_is_an_explicit_error(self):
        result = self.run_script(Path(self.dir.name, "absent.tsv"))
        self.assertEqual(result.returncode, 1)
        self.assertIn("cannot read the outcome record", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_a_header_alone_names_no_test(self):
        self.assertIn("nothing was observed", self.refused(HEADER))
        result = self.run_script(self.tsv(HEADER))
        self.assertEqual(result.returncode, 1)
        self.assertNotIn("Observed", result.stdout)

    def test_an_empty_file_and_wrong_columns_are_refused(self):
        self.assertIn("needs the columns", self.refused(""))
        self.assertIn("needs the columns", self.refused("package\tkind\ttarget\ttest\n" + "sim\tlib\tsim\tt\n"))
        self.assertIn("needs the columns", self.refused("package\tkind\ttarget\ttest\toutcome\textra\n"))
        self.assertIn("needs the columns", self.refused("package\tkind\ttest\ttarget\toutcome\n"))

    def test_a_short_or_long_row_is_refused(self):
        self.assertIn("invalid outcome row", self.refused(HEADER + "sim\tlib\tsim\tt\n"))
        self.assertIn("invalid outcome row", self.refused(HEADER + "sim\tlib\tsim\tt\tok\textra\n"))
        self.assertIn("invalid outcome row", self.refused(HEADER + row("t", "passed")))
        self.assertIn("invalid outcome row", self.refused(HEADER + row("", "ok")))

    def test_conflicting_outcomes_are_refused(self):
        self.assertIn("conflicting outcomes", self.refused(HEADER + row("t", "ok") + row("t", "FAILED")))

    def test_a_repeated_identical_outcome_is_one_observation(self):
        found = gate["read_outcomes"](self.tsv(HEADER + row("t", "ok") + row("t", "ok")))
        self.assertEqual(len(found), 1)

    def test_ok_failed_and_ignored_are_read_and_classified(self):
        path = self.tsv(HEADER + row("a::old_fail", "FAILED") + row("a::old_pass", "ok") + row("a::new", "ignored")
                        + row("a::newer", "FAILED"))
        self.assertEqual(sorted(gate["read_outcomes"](path).values()), ["FAILED", "FAILED", "ignored", "ok"])
        result = self.run_script(path)
        self.assertEqual(result.returncode, 0, result.stderr)
        for line in ("Observed 4 named test outcomes", "still failing (1)", "now passing (1)", "new failures (1)"):
            self.assertIn(line, result.stdout)

    def test_a_missing_plan_is_an_error_too(self):
        self.plan.unlink()
        result = self.run_script(self.tsv(HEADER + row("t", "ok")))
        self.assertEqual(result.returncode, 1)
        self.assertIn("compare-gate:", result.stderr)


if __name__ == "__main__":
    unittest.main()
