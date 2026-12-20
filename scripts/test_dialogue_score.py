"""Tests for scripts/dialogue_score.py (B08A, scorer part).

Run from anywhere with: python -I -B <path>/test_dialogue_score.py
Each test builds its verdicts in a temporary directory. Fixtures live in
scripts/fixtures/dialogue_score/. The real R5 handoff is read only if present.
"""

import contextlib
import csv
import io
import json
import shutil
import sys
import tempfile
import unittest
from collections import Counter
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import dialogue_score as ds  # noqa: E402

FIXTURES = SCRIPTS / "fixtures" / "dialogue_score"
REAL_HANDOFF = Path(r"E:\uknown-lingua-evidence\r5\HANDOFF.md")
IDENTITY_OK = FIXTURES / "identity_ok.json"
SCENARIOS_OK = FIXTURES / "scenarios_ok.jsonl"
SCENARIOS_WRONG_SEED = FIXTURES / "scenarios_wrong_seed.jsonl"
SCENARIOS_SEALED = FIXTURES / "scenarios_sealed.jsonl"
REVISION = "rev-test-1"
ENGINE = "engine-test-1"
KIND_CYCLE = ("S", "I", "B", "P", "I", "B", "P", "S", "I", "B")


def make_handoff(extra_before_section_seven=(), extra_section_seven=(), omit=(), kind_override=None):
    """A synthetic handoff: 12 axes x 10 controls. Controls 1-2 of each axis are required."""
    lines = ["# Handoff fixture", ""]
    lines += list(extra_before_section_seven)
    lines += ["## 7. Executable acceptance specification • EN-R5", ""]
    for axis in range(1, 13):
        lines += [f"### O{axis:02d} • Axis {axis}", "",
                  "| Control | Required | Batch | Kind | Minimum test and observable verdict |",
                  "|---|---|---|---|---|"]
        for number in range(1, 11):
            control = f"O{axis:02d}.{number:02d}"
            if control in omit:
                continue
            required = "YES" if number <= 2 else "no"
            kind = (kind_override or {}).get(control, KIND_CYCLE[number - 1])
            lines.append(f"| {control} | {required} | B02A | {kind} | Control text for {control}. |")
        lines.append("")
    lines += list(extra_section_seven)
    return "\n".join(lines) + "\n"


def write_text(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def run_main(argv):
    """Run the CLI, returning (exit code, stderr text)."""
    stderr = io.StringIO()
    with contextlib.redirect_stderr(stderr), contextlib.redirect_stdout(io.StringIO()):
        code = ds.main(argv)
    return code, stderr.getvalue()


def read_tsv(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def statuses_of(out):
    return {row["control_id"]: row["status"] for row in read_tsv(out / "controls.tsv")}


def controls_of(out):
    return {row["control_id"]: row for row in read_tsv(out / "controls.tsv")}


def axes_of(out):
    return {row["axis"]: row for row in read_tsv(out / "axes.tsv")}


def summary_of(out):
    return json.loads((out / "summary.json").read_text(encoding="utf-8"))


class RubricTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="dscore-rubric-"))

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_synthetic_handoff_gives_120_controls_with_ten_per_axis(self):
        path = write_text(self.tmp / "HANDOFF.md", make_handoff())
        controls = ds.build_rubric(path)["controls"]
        self.assertEqual(len(controls), 120)
        per_axis = Counter(control["axis"] for control in controls)
        self.assertEqual(sorted(per_axis), [f"O{n:02d}" for n in range(1, 13)])
        self.assertEqual(set(per_axis.values()), {10})
        first = controls[0]
        self.assertEqual((first["id"], first["required"], first["batch"], first["kind"]),
                         ("O01.01", "YES", "B02A", "S"))
        self.assertEqual(first["text"], "Control text for O01.01.")

    def test_real_handoff_gives_120_distinct_control_ids(self):
        if not REAL_HANDOFF.is_file():
            self.skipTest(f"{REAL_HANDOFF} is not present")
        controls = ds.build_rubric(REAL_HANDOFF)["controls"]
        self.assertEqual(len(controls), 120)
        self.assertEqual(len({control["id"] for control in controls}), 120)

    def test_duplicate_control_row_is_rejected_and_names_both_lines(self):
        path = write_text(self.tmp / "HANDOFF.md",
                          make_handoff(extra_section_seven=["| O05.01 | YES | B02A | I | Second copy. |"]))
        with self.assertRaises(ds.ScoreError) as context:
            ds.build_rubric(path)
        joined = "\n".join(context.exception.problems)
        self.assertIn("'O05.01' has 2 rows", joined)
        code, stderr = run_main(["rubric", "--handoff", str(path), "--out", str(self.tmp / "r.json")])
        self.assertEqual(code, 2)
        self.assertIn("O05.01", stderr)

    def test_axis_with_nine_controls_is_rejected(self):
        path = write_text(self.tmp / "HANDOFF.md", make_handoff(omit={"O07.10"}))
        code, stderr = run_main(["rubric", "--handoff", str(path), "--out", str(self.tmp / "r.json")])
        self.assertEqual(code, 2)
        self.assertIn("axis O07 has 9 controls", stderr)
        self.assertFalse((self.tmp / "r.json").exists())

    def test_unknown_kind_is_rejected_with_the_offending_row(self):
        path = write_text(self.tmp / "HANDOFF.md", make_handoff(kind_override={"O01.03": "Q"}))
        code, stderr = run_main(["rubric", "--handoff", str(path), "--out", str(self.tmp / "r.json")])
        self.assertEqual(code, 2)
        self.assertIn("kind 'Q' is not one of S, I, B, P", stderr)
        self.assertIn("O01.03", stderr)

    def test_rows_outside_section_seven_are_not_counted(self):
        path = write_text(self.tmp / "HANDOFF.md", make_handoff(
            extra_before_section_seven=["| O01.01 | YES | B02A | S | Proposed test in section six. |"]))
        controls = {control["id"]: control for control in ds.build_rubric(path)["controls"]}
        self.assertEqual(len(controls), 120)
        self.assertEqual(controls["O01.01"]["text"], "Control text for O01.01.")

    def test_missing_section_seven_is_rejected(self):
        text = make_handoff().replace("## 7.", "## 8.")
        path = write_text(self.tmp / "HANDOFF.md", text)
        with self.assertRaises(ds.ScoreError) as context:
            ds.build_rubric(path)
        self.assertIn("no section 7", "\n".join(context.exception.problems))

    def test_rubric_command_writes_json_with_version_and_120_controls(self):
        path = write_text(self.tmp / "HANDOFF.md", make_handoff())
        target = self.tmp / "rubric.json"
        code, stderr = run_main(["rubric", "--handoff", str(path), "--out", str(target)])
        self.assertEqual(code, 0, stderr)
        document = json.loads(target.read_text(encoding="utf-8"))
        self.assertEqual(document["rubric"], "EN-R5")
        self.assertEqual(len(document["controls"]), 120)

    def test_wilson_interval_for_ninety_of_hundred_matches_the_formula(self):
        low, high = ds.wilson(90, 100)
        self.assertAlmostEqual(low, 0.8256, delta=0.002)
        self.assertAlmostEqual(high, 0.9448, delta=0.002)

    def test_wilson_interval_is_absent_without_units(self):
        self.assertEqual(ds.wilson(0, 0), (None, None))


class Fixture(unittest.TestCase):
    """A synthetic rubric and a fresh run directory for each test."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="dscore-"))
        handoff = write_text(cls.tmp / "HANDOFF.md", make_handoff())
        cls.rubric = cls.tmp / "rubric.json"
        cls.rubric.write_text(json.dumps(ds.build_rubric(handoff)), encoding="utf-8")
        document = json.loads(cls.rubric.read_text(encoding="utf-8"))
        cls.by_id = {control["id"]: control for control in document["controls"]}

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def setUp(self):
        self.run_dir = Path(tempfile.mkdtemp(prefix="run-", dir=self.tmp))
        self.rows = []
        self.made = set()

    def evidence(self, relative):
        if relative not in self.made:
            write_text(self.run_dir / relative, "evidence\n")
            self.made.add(relative)
        return relative

    def add(self, control, unit, status, arm="-", attempt=1, scenario="scn-1", revision=REVISION,
            engine=ENGINE, failure="", evidence_path=None):
        meta = self.by_id[control]
        relative = self.evidence(f"ev/{unit}-{arm}-{attempt}.txt") if evidence_path is None else evidence_path
        self.rows.append([ds.RUBRIC_VERSION, revision, engine, control, meta["batch"], meta["required"],
                          meta["kind"], scenario, unit, arm, str(attempt), "expected", "actual",
                          status, failure, relative, "owner", ""])
        return relative

    def fill(self, control, passes, total=None):
        """`total` independent units of `control`; the first `passes` pass, the rest fail."""
        kind = self.by_id[control]["kind"]
        if total is None:
            total = 100 if kind in ("B", "P") else 1
        for index in range(total):
            status = "PASS" if index < passes else "FAIL"
            for arm in (("a", "b") if kind == "P" else ("-",)):
                self.add(control, f"u{index:03d}", status, arm=arm, failure="" if status == "PASS" else "failed")

    def pass_all(self, except_controls=()):
        for control in self.by_id:
            if control not in except_controls:
                self.fill(control, passes=10**9)

    def write_verdicts(self):
        path = self.run_dir / "verdicts.tsv"
        with path.open("w", encoding="utf-8", newline="") as stream:
            writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
            writer.writerow(ds.VERDICT_COLUMNS)
            writer.writerows(self.rows)
        return path

    def score(self, *extra):
        out = self.run_dir / "out"
        argv = ["score", "--rubric", str(self.rubric), "--verdicts", str(self.write_verdicts()),
                "--out", str(out), *extra]
        code, stderr = run_main(argv)
        return code, out, stderr


class ScoreTests(Fixture):
    def test_every_control_passing_accepts_all_twelve_axes(self):
        self.pass_all()
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        statuses = statuses_of(out)
        self.assertEqual(len(statuses), 120)
        self.assertEqual(set(statuses.values()), {"PASS"})
        summary = summary_of(out)
        self.assertTrue(summary["accepted"])
        self.assertEqual(summary["axes_accepted"], 12)
        self.assertEqual(summary["revision"], REVISION)
        self.assertEqual(summary["engine_sha"], ENGINE)

    def test_empty_verdicts_leave_every_control_unmeasured(self):
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(set(statuses_of(out).values()), {"UNMEASURED"})
        summary = summary_of(out)
        self.assertFalse(summary["accepted"])
        self.assertEqual(summary["verdict_rows"], 0)
        self.assertIsNone(summary["revision"])

    def test_partial_timeout_blocks_its_control_and_its_axis(self):
        self.pass_all(except_controls=("O03.03",))
        self.fill("O03.03", passes=95, total=95)
        for index in range(95, 100):
            self.add("O03.03", f"u{index:03d}", "BLOCKED", failure="timeout after 60 s")
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O03.03"], "BLOCKED")
        self.assertEqual(axes_of(out)["O03"]["accepted"], "no")
        self.assertFalse(summary_of(out)["accepted"])

    def test_missing_control_arm_blocks_the_pair(self):
        self.pass_all(except_controls=("O03.04",))
        self.add("O03.04", "u000", "PASS", arm="a")
        for index in range(1, 100):
            self.fill_pair("O03.04", index)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        row = controls_of(out)["O03.04"]
        self.assertEqual(row["units"], "100")
        self.assertEqual(row["status"], "BLOCKED")

    def fill_pair(self, control, index):
        for arm in ("a", "b"):
            self.add(control, f"u{index:03d}", "PASS", arm=arm)

    def test_no_eligible_cases_leaves_the_control_unmeasured(self):
        self.pass_all(except_controls=("O06.02",))
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O06.02"], "UNMEASURED")
        self.assertEqual(axes_of(out)["O06"]["unmeasured"], "1")
        self.assertEqual(controls_of(out)["O06.02"]["units"], "0")
        self.assertEqual(axes_of(out)["O06"]["accepted"], "no")

    def test_duplicate_verdict_key_is_rejected(self):
        self.add("O01.01", "u000", "PASS")
        self.add("O01.01", "u000", "PASS")
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("duplicate verdict", stderr)

    def test_duplicate_evidence_across_two_units_is_rejected(self):
        self.add("O01.02", "u000", "PASS")
        self.add("O01.02", "u001", "PASS", evidence_path="ev/u000--1.txt")
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("duplicate evidence", stderr)

    def test_absent_evidence_file_is_rejected(self):
        self.pass_all()
        (self.run_dir / "ev" / "u000--1.txt").unlink()
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("is absent", stderr)

    def test_empty_evidence_path_is_rejected(self):
        self.add("O01.02", "u000", "PASS", evidence_path="")
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("evidence_path is empty", stderr)

    def test_impossible_attempt_count_is_rejected(self):
        self.add("O01.02", "u000", "PASS", attempt=0)
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("is not a count from 1", stderr)

    def test_kind_that_differs_from_the_rubric_is_rejected(self):
        self.add("O01.02", "u000", "PASS")
        self.rows[-1][6] = "S"
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("differs from the rubric value 'I'", stderr)

    def test_later_attempts_are_kept_but_only_the_first_is_counted(self):
        self.add("O01.02", "u000", "FAIL", failure="first attempt failed")
        self.add("O01.02", "u000", "PASS", attempt=2)
        self.add("O02.02", "u000", "PASS")
        self.add("O02.02", "u000", "FAIL", attempt=2, failure="late")
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        statuses = statuses_of(out)
        self.assertEqual(statuses["O01.02"], "FAIL")
        self.assertEqual(statuses["O02.02"], "PASS")
        self.assertEqual(summary_of(out)["attempts_superseded"], 2)

    def test_engine_sha_drift_within_one_run_is_rejected(self):
        self.pass_all(except_controls=("O01.02",))
        self.add("O01.02", "u000", "PASS", engine="engine-other")
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("engine_sha drift within one run", stderr)

    def test_scenario_with_a_wrong_seed_is_rejected_against_the_identity(self):
        self.add("O01.02", "u000", "PASS", scenario="scn-1")
        code, _, stderr = self.score("--identity", str(IDENTITY_OK), "--scenarios", str(SCENARIOS_WRONG_SEED))
        self.assertEqual(code, 2)
        self.assertIn("seed 7 is not in the run identity", stderr)

    def test_sealed_seed_is_rejected_even_without_an_identity(self):
        self.add("O01.02", "u000", "PASS", scenario="scn-1")
        code, _, stderr = self.score("--scenarios", str(SCENARIOS_SEALED))
        self.assertEqual(code, 2)
        self.assertIn("sealed set 21-25", stderr)

    def test_matching_identity_and_scenarios_are_accepted(self):
        self.pass_all()
        code, out, stderr = self.score("--identity", str(IDENTITY_OK), "--scenarios", str(SCENARIOS_OK))
        self.assertEqual(code, 0, stderr)
        summary = summary_of(out)
        self.assertTrue(summary["identity_checked"])
        self.assertTrue(summary["scenarios_checked"])
        self.assertTrue(summary["accepted"])

    def test_tied_answer_that_performed_a_deed_fails_its_critical_row(self):
        self.pass_all(except_controls=("O01.02",))
        self.add("O01.02", "u000", "FAIL", failure="tied answer performed a deed")
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O01.02"], "FAIL")
        self.assertEqual(axes_of(out)["O01"]["accepted"], "no")
        self.assertFalse(summary_of(out)["accepted"])

    def test_one_critical_leak_in_1000_fails_an_invariant_but_not_a_rate(self):
        self.pass_all(except_controls=("O01.02", "O03.03"))
        self.fill("O01.02", passes=999, total=1000)
        self.fill("O03.03", passes=999, total=1000)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        statuses = statuses_of(out)
        self.assertEqual(statuses["O01.02"], "FAIL")
        self.assertEqual(statuses["O03.03"], "PASS")
        self.assertEqual(axes_of(out)["O01"]["accepted"], "no")

    def test_eighty_nine_of_a_hundred_passes_does_not_reach_the_rate(self):
        self.pass_all(except_controls=("O03.03",))
        self.fill("O03.03", passes=89, total=100)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O03.03"], "FAIL")
        self.assertEqual(controls_of(out)["O03.03"]["rate"], "0.8900")

    def test_ninety_of_a_hundred_passes_reaches_the_rate(self):
        self.pass_all(except_controls=("O03.03",))
        self.fill("O03.03", passes=90, total=100)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O03.03"], "PASS")

    def test_a_pair_control_counts_pairs_not_arms(self):
        self.pass_all(except_controls=("O03.04",))
        self.fill("O03.04", passes=100, total=100)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        row = controls_of(out)["O03.04"]
        self.assertEqual(row["units"], "100")
        self.assertEqual(row["status"], "PASS")

    def test_ten_axes_at_ten_and_two_at_eight_are_not_accepted(self):
        open_controls = ("O03.03", "O03.05", "O07.03", "O07.05")
        self.pass_all(except_controls=open_controls)
        self.fill("O03.03", passes=80, total=100)
        self.fill("O03.05", passes=0, total=1)
        self.fill("O07.03", passes=80, total=100)
        self.fill("O07.05", passes=0, total=1)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        axes = axes_of(out)
        self.assertEqual(axes["O03"]["accepted"], "no")
        self.assertEqual(axes["O07"]["accepted"], "no")
        self.assertEqual(sum(row["accepted"] == "yes" for row in axes.values()), 10)
        summary = summary_of(out)
        self.assertFalse(summary["accepted"])
        self.assertEqual(summary["axes_accepted"], 10)

    def test_nine_passes_with_a_failed_mandatory_control_is_not_accepted(self):
        self.pass_all(except_controls=("O05.01",))
        self.fill("O05.01", passes=0, total=1)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(axes_of(out)["O05"]["accepted"], "no")
        self.assertEqual(axes_of(out)["O05"]["mandatory_not_pass"], "1")
        self.assertEqual(summary_of(out)["axes_accepted"], 11)

    def test_nine_passes_with_one_unmeasured_optional_control_is_not_accepted(self):
        self.pass_all(except_controls=("O06.05",))
        self.add("O06.05", "u000", "UNMEASURED")
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(statuses_of(out)["O06.05"], "UNMEASURED")
        self.assertEqual(axes_of(out)["O06"]["accepted"], "no")
        self.assertEqual(axes_of(out)["O06"]["unmeasured"], "1")
        self.assertFalse(summary_of(out)["accepted"])

    def test_nine_passes_with_one_failed_optional_control_is_accepted(self):
        self.pass_all(except_controls=("O08.05",))
        self.fill("O08.05", passes=0, total=1)
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(axes_of(out)["O08"]["accepted"], "yes")
        self.assertTrue(summary_of(out)["accepted"])


class GuardTests(Fixture):
    """Checks added with the B08A evidence measures: scenario schema, sealed identity, attempt gaps, frozen units."""

    def write_units(self, document):
        return write_text(self.run_dir / "units.json", json.dumps(document))

    def test_scenario_without_its_exposures_field_is_rejected(self):
        self.add("O01.02", "u000", "PASS", scenario="scn-1")
        item = json.loads(SCENARIOS_OK.read_text(encoding="utf-8").splitlines()[0])
        del item["exposures"]
        path = write_text(self.run_dir / "scenarios.jsonl", json.dumps(item) + "\n")
        code, _, stderr = self.score("--scenarios", str(path))
        self.assertEqual(code, 2)
        self.assertIn("scenario lacks exposures", stderr)

    def test_identity_that_lists_a_sealed_seed_is_rejected(self):
        self.add("O01.02", "u000", "PASS", scenario="scn-1")
        identity = write_text(self.run_dir / "identity.json", json.dumps(
            {"rubric": "EN-R5", "revision": REVISION, "engine_sha": ENGINE, "seeds": [1, 22]}))
        code, _, stderr = self.score("--identity", str(identity))
        self.assertEqual(code, 2)
        self.assertIn("sealed set 21-25", stderr)

    def test_attempt_two_without_attempt_one_is_an_impossible_count(self):
        self.add("O01.02", "u000", "PASS", attempt=2)
        code, _, stderr = self.score()
        self.assertEqual(code, 2)
        self.assertIn("with no gap", stderr)

    def test_a_unit_added_after_the_freeze_is_refused(self):
        self.add("O01.02", "u000", "PASS")
        self.add("O01.02", "u001", "PASS")
        code, _, stderr = self.score("--units", str(self.write_units({"O01.02": ["u000"]})))
        self.assertEqual(code, 2)
        self.assertIn("retrospective inclusion", stderr)
        self.assertIn("'u001'", stderr)

    def test_a_frozen_unit_without_a_row_stays_in_the_denominator_as_unmeasured(self):
        self.add("O01.02", "u000", "PASS")
        code, out, stderr = self.score("--units", str(self.write_units({"O01.02": ["u000", "u001"]})))
        self.assertEqual(code, 0, stderr)
        row = controls_of(out)["O01.02"]
        self.assertEqual((row["units"], row["pass"], row["unmeasured"]), ("2", "1", "1"))
        self.assertEqual(row["status"], "UNMEASURED")
        self.assertTrue(summary_of(out)["units_frozen"])

    def test_a_frozen_list_naming_an_unknown_control_is_rejected(self):
        code, _, stderr = self.score("--units", str(self.write_units({"O99.01": ["u000"]})))
        self.assertEqual(code, 2)
        self.assertIn("unknown control 'O99.01'", stderr)

    def test_a_frozen_list_with_a_repeated_unit_is_rejected(self):
        code, _, stderr = self.score("--units", str(self.write_units({"O01.02": ["u000", "u000"]})))
        self.assertEqual(code, 2)
        self.assertIn("lists a unit twice", stderr)


if __name__ == "__main__":
    unittest.main()
