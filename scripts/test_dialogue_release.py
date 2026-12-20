"""Tests for the `release` mode of scripts/dialogue_score.py (decision D-R51-2).

Run from anywhere with: python -I -B <path>/test_dialogue_release.py
Every test builds its run in a temporary folder; fixtures are copied there before any change.
"""

import json
import sys
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import dialogue_release as release  # noqa: E402
import dialogue_score as ds  # noqa: E402
from test_dialogue_score import (  # noqa: E402
    ENGINE, FIXTURES, IDENTITY_OK, REVISION, Fixture, run_main, summary_of, write_text,
)

SCENARIO_FIELDS = dict(family="exchange", partition="development", seed=1, profile="core", world_id="world-a",
                       start_tick=0, role_bindings={"giver": "mara"}, exposures=[], expected_slots=["price"],
                       prohibited_effects=["sale"], eligible_before=100, stop_tick=200)


class ReleaseFixture(Fixture):
    """Rows get one scenario each, written to match them; pair arms are twins. Tests then break one thing."""

    def setUp(self):
        super().setUp()
        self.scenarios = {}
        self.identity = json.loads(IDENTITY_OK.read_text(encoding="utf-8"))

    def add(self, control, unit, status, arm="-", attempt=1, scenario="scn-1", **kwargs):
        name = f"scn-{control}-{unit}-{arm}"
        super().add(control, unit, status, arm=arm, attempt=attempt, scenario=name, **kwargs)
        self.scenarios.setdefault(name, dict(SCENARIO_FIELDS, scenario_id=name, independent_unit=unit, arm=arm,
                                             control_ids=[control], twin_id="-"))

    def link_twins(self):
        for name, item in self.scenarios.items():
            if item["arm"] in ("a", "b"):
                other = "b" if item["arm"] == "a" else "a"
                item["twin_id"] = name.rsplit("-", 1)[0] + "-" + other

    def units(self):
        frozen = {}
        for row in self.rows:
            units = frozen.setdefault(row[3], [])
            if row[8] not in units:
                units.append(row[8])
        return frozen

    def release(self, *, identity=None, drop_scenarios=(), units=None, extra=()):
        self.link_twins()
        for name in drop_scenarios:
            del self.scenarios[name]
        identity = self.identity if identity is None else identity
        write_text(self.run_dir / "identity.json", json.dumps(identity))
        write_text(self.run_dir / "scenarios.jsonl", "".join(json.dumps(i) + "\n" for i in self.scenarios.values()))
        write_text(self.run_dir / "units.json", json.dumps(self.units() if units is None else units))
        out = self.run_dir / "out"
        code, stderr = run_main(["release", "--rubric", str(self.rubric), "--verdicts", str(self.write_verdicts()),
                                 "--out", str(out), "--identity", str(self.run_dir / "identity.json"),
                                 "--scenarios", str(self.run_dir / "scenarios.jsonl"),
                                 "--units", str(self.run_dir / "units.json"),
                                 "--evidence-root", str(self.run_dir), *extra])
        return code, out, stderr

    def report(self, out):
        return json.loads((out / "release.json").read_text(encoding="utf-8"))


class ReleaseTests(ReleaseFixture):
    def test_a_complete_passing_run_is_released(self):
        self.pass_all()
        code, out, stderr = self.release()
        self.assertEqual(code, 0, stderr)
        report = self.report(out)
        self.assertEqual((report["release"], report["rubric_accepted"], report["problems"]), (True, True, []))
        self.assertTrue(summary_of(out)["accepted"])

    def test_release_without_identity_scenarios_or_units_is_a_usage_error(self):
        for missing in ("--identity", "--scenarios", "--units", "--evidence-root"):
            argv = ["release", "--rubric", str(self.rubric), "--verdicts", str(self.write_verdicts()),
                    "--out", str(self.run_dir / "out"), "--identity", "i", "--scenarios", "s", "--units", "u",
                    "--evidence-root", "e"]
            argv.pop(argv.index(missing) + 1)
            argv.remove(missing)
            with self.assertRaises(SystemExit, msg=missing):
                run_main(argv)

    def test_an_empty_identity_is_not_released_but_the_same_run_scores_for_exploration(self):
        self.pass_all()
        empty = json.loads((FIXTURES / "identity_empty.json").read_text(encoding="utf-8"))
        code, out, stderr = self.release(identity=empty)
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("identity is empty", stderr)
        self.assertTrue(summary_of(out)["accepted"], "the rubric acceptance is kept apart from the release")
        self.assertFalse(self.report(out)["release"])
        code, _, stderr = self.score("--identity", str(self.run_dir / "identity.json"))
        self.assertEqual(code, 0, stderr)

    def test_identity_without_seeds_or_engine_is_not_released(self):
        self.pass_all()
        code, _, stderr = self.release(identity={"rubric": "EN-R5", "revision": REVISION})
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("identity has no engine_sha", stderr)
        self.assertIn("identity lists no seeds", stderr)

    def test_an_absent_scenario_is_refused_as_invalid_input(self):
        self.pass_all()
        code, _, stderr = self.release(drop_scenarios=("scn-O01.01-u000--",))
        self.assertEqual(code, 2)
        self.assertIn("unknown scenario 'scn-O01.01-u000--'", stderr)

    def test_an_empty_scenario_list_is_not_released(self):
        code, _, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("no scenarios", stderr)
        self.assertIn("no frozen units", stderr)

    def test_a_pair_scenario_without_its_twin_is_not_released(self):
        self.pass_all()
        self.link_twins()
        victim = "scn-O03.04-u000-a"
        self.scenarios[victim]["twin_id"] = "scn-O03.04-u000-zzz"
        run = ds.score_run(self.args())
        problems = release.scenario_problems(run["rows"], run["scenarios"], run["controls"])
        self.assertTrue(any("has no twin 'scn-O03.04-u000-zzz'" in p for p in problems), problems)

    def args(self):
        class Args:
            pass
        args = Args()
        args.rubric, args.verdicts = self.rubric, self.write_verdicts()
        write_text(self.run_dir / "identity.json", json.dumps(self.identity))
        write_text(self.run_dir / "scenarios.jsonl", "".join(json.dumps(i) + "\n" for i in self.scenarios.values()))
        write_text(self.run_dir / "units.json", json.dumps(self.units()))
        args.identity, args.scenarios = self.run_dir / "identity.json", self.run_dir / "scenarios.jsonl"
        args.units, args.evidence_root = self.run_dir / "units.json", self.run_dir
        return args

    def test_a_missing_pair_arm_is_not_released(self):
        self.pass_all(except_controls=("O03.04",))
        self.add("O03.04", "u000", "PASS", arm="a")
        for index in range(1, 100):
            self.fill_pair("O03.04", index)
        code, _, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("pair O03.04 unit 'u000' has 1 arm(s)", stderr)

    def test_a_duplicate_key_is_refused(self):
        self.pass_all(except_controls=("O01.02",))
        self.add("O01.02", "u000", "PASS")
        self.add("O01.02", "u000", "PASS")
        code, _, stderr = self.release()
        self.assertEqual(code, 2)
        self.assertIn("duplicate verdict", stderr)

    def test_a_retry_after_a_pass_is_not_released_and_a_retry_never_rescues_a_failure(self):
        self.pass_all(except_controls=("O01.02", "O02.02"))
        self.add("O01.02", "u000", "PASS")
        self.add("O01.02", "u000", "PASS", attempt=2)
        self.add("O02.02", "u000", "FAIL", failure="first attempt failed")
        self.add("O02.02", "u000", "PASS", attempt=2)
        code, out, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("O01.02, unit 'u000'", stderr)
        self.assertIn("critical control O02.02 is FAIL", stderr)
        self.assertFalse(summary_of(out)["accepted"])

    def test_a_mismatched_engine_is_refused_against_the_identity(self):
        self.pass_all()
        identity = dict(self.identity, engine_sha="engine-other")
        code, _, stderr = self.release(identity=identity)
        self.assertEqual(code, 2)
        self.assertIn(f"engine_sha drift: run identity has 'engine-other', rows have ['{ENGINE}']", stderr)

    def test_a_wrong_revision_and_a_sealed_seed_are_refused_separately(self):
        self.pass_all()
        code, _, stderr = self.release(identity=dict(self.identity, revision="rev-other"))
        self.assertEqual((code, "revision drift" in stderr, "sealed" in stderr), (2, True, False))
        self.rows.clear()
        self.scenarios.clear()
        self.pass_all()
        for item in self.scenarios.values():
            item["seed"] = 21
        code, _, stderr = self.release()
        self.assertEqual((code, "sealed set 21-25" in stderr, "drift" in stderr), (2, True, False))

    def test_89_of_100_is_not_released_and_90_of_100_is(self):
        for passes, expected in ((89, release.EXIT_NOT_RELEASABLE), (90, 0)):
            with self.subTest(passes=passes):
                self.rows.clear()
                self.scenarios.clear()
                self.pass_all(except_controls=("O03.03",))
                self.fill("O03.03", passes=passes, total=100)
                code, out, stderr = self.release()
                self.assertEqual(code, expected, stderr)
                self.assertEqual(summary_of(out)["accepted"], passes == 90)

    def test_a_failed_mandatory_control_is_not_released_even_when_nine_of_ten_pass(self):
        self.pass_all(except_controls=("O05.01",))
        self.fill("O05.01", passes=0, total=1)
        code, out, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("critical control O05.01 is FAIL", stderr)
        self.assertEqual(summary_of(out)["axes_accepted"], 11)

    def test_an_evidence_free_submission_is_not_released(self):
        self.pass_all()
        (self.run_dir / "ev" / "u000--1.txt").write_text("", encoding="utf-8")
        code, _, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("is absent or empty", stderr)

    def test_evidence_outside_the_root_and_a_fail_without_a_reason_are_not_released(self):
        self.pass_all(except_controls=("O08.05",))
        outside = self.run_dir.parent / "outside.txt"
        outside.write_text("evidence\n", encoding="utf-8")
        self.add("O08.05", "u000", "FAIL", failure="", evidence_path="../outside.txt")
        code, _, stderr = self.release()
        self.assertEqual(code, release.EXIT_NOT_RELEASABLE)
        self.assertIn("outside the evidence root", stderr)
        self.assertIn("gives no first_failure", stderr)

    def test_a_summary_that_is_not_accepted_is_rejected_even_when_scoring_exited_zero(self):
        self.pass_all(except_controls=("O06.05",))
        code, out, stderr = self.score()
        self.assertEqual(code, 0, stderr)
        summary = summary_of(out)
        problems = release.summary_problems(summary)
        self.assertIn("summary says identity_checked is false", problems)
        self.assertTrue(any(p.startswith("summary is not accepted") for p in problems), problems)
        self.assertEqual(release.summary_problems(dict(summary, accepted=True, identity_checked=True,
                                                       scenarios_checked=True, units_frozen=True)), [])


if __name__ == "__main__":
    unittest.main()
