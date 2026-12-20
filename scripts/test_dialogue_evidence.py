"""Tests for scripts/dialogue_evidence.py (B08A, evidence part).

Run from anywhere with: python -I -B <path>/test_dialogue_evidence.py
Each test builds one run folder <tmp>/rev-test-1/run-a. Nothing outside the temporary folder is touched.
"""

import contextlib
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import dialogue_evidence as ev  # noqa: E402
import dialogue_score as ds  # noqa: E402

REVISION = "rev-test-1"


def scenario(**changes):
    row = dict(scenario_id="scn-1", family="exchange", independent_unit="u000", partition="development", seed=1,
               profile="core", world_id="world-a", start_tick=0, role_bindings={"giver": "mara"}, exposures=[],
               expected_slots=["price"], prohibited_effects=["sale"], eligible_before=100, stop_tick=200,
               control_ids=["O01.01"], arm="-", twin_id="-")
    row.update(changes)
    return row


def event(**changes):
    row = dict(run="run-a", scenario="scn-1", tick=10, utterance_ordinal=1, speaker="mara", listener="tomas",
               move="ask", attempt=1, delivered_text="Where is the parcel?", missing_reason=None,
               recognized_span=[0, 5], ambiguity=[], graph="g1", basis="reading", memory_delta=[],
               selected_rule="r1", rejected_reasons=[], plan="answer", wording="It is in the hall.", receipt=None,
               effect_id=None, delta=0, digest="sha256:abc")
    row.update(changes)
    return row


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def jsonl(rows):
    return "".join(json.dumps(row) + "\n" for row in rows)


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="evidence-"))
        self.run = self.tmp / REVISION / "run-a"
        write(self.run / "identity.json", json.dumps(
            {"rubric": "EN-R5", "revision": REVISION, "engine_sha": "engine-test-1", "seeds": [1, 2]}))
        write(self.run / "scenarios.jsonl", jsonl([scenario()]))
        write(self.run / "events.jsonl", jsonl([event()]))
        write(self.run / "verdicts.tsv", "\t".join(ds.VERDICT_COLUMNS) + "\n")
        write(self.run / "review.md", "# Review\n")
        (self.run / "failures").mkdir()
        (self.run / "human").mkdir()
        write(self.run / "raw" / "attempt-001.txt", "first raw\n")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def check(self, previous=None):
        return ev.check_run(self.run, previous)

    def events(self, rows):
        write(self.run / "events.jsonl", jsonl(rows))


class RunTests(Base):
    def test_complete_run_folder_has_no_problems_and_lists_its_raw_attempt(self):
        problems, manifest = self.check()
        self.assertEqual(problems, [])
        self.assertEqual(list(manifest), ["raw/attempt-001.txt"])

    def test_missing_review_is_reported_by_name(self):
        (self.run / "review.md").unlink()
        problems, _ = self.check()
        self.assertEqual(problems, ["missing file review.md"])

    def test_missing_human_folder_is_reported_by_name(self):
        (self.run / "human").rmdir()
        problems, _ = self.check()
        self.assertEqual(problems, ["missing directory human/"])

    def test_identity_for_another_revision_is_refused_by_its_folder(self):
        write(self.run / "identity.json", json.dumps(
            {"rubric": "EN-R5", "revision": "rev-other", "engine_sha": "engine-test-1", "seeds": [1]}))
        problems, _ = self.check()
        self.assertTrue(any("identity revision 'rev-other' is not the folder 'rev-test-1'" in p for p in problems),
                        problems)

    def test_scenario_without_its_slot_list_is_refused_with_its_line(self):
        row = scenario()
        del row["expected_slots"]
        write(self.run / "scenarios.jsonl", jsonl([row]))
        problems, _ = self.check()
        self.assertTrue(any(p == "scenarios.jsonl: line 1: scenario lacks expected_slots" for p in problems), problems)

    def test_verdict_file_with_a_wrong_header_is_refused(self):
        write(self.run / "verdicts.tsv", "rubric\tcontrol_id\n")
        problems, _ = self.check()
        self.assertTrue(any("header must be the verdict columns" in p for p in problems), problems)


class EventTests(Base):
    def test_event_without_its_recognized_span_is_refused(self):
        row = event()
        del row["recognized_span"]
        self.events([row])
        problems, _ = self.check()
        self.assertEqual(problems, ["events.jsonl: line 1: event has no value for recognized_span"])

    def test_event_with_a_null_speaker_is_refused_because_speaker_is_part_of_the_join_key(self):
        self.events([event(speaker=None)])
        problems, _ = self.check()
        self.assertEqual(problems, ["events.jsonl: line 1: event has no value for speaker"])

    def test_event_with_neither_delivered_text_nor_a_missing_reason_is_refused(self):
        self.events([event(delivered_text=None, missing_reason=None)])
        problems, _ = self.check()
        self.assertEqual(problems, ["events.jsonl: line 1: neither delivered_text nor missing_reason is given"])

    def test_event_that_says_why_nothing_was_delivered_is_accepted(self):
        row = event(delivered_text=None, missing_reason="the listener was asleep")
        self.assertIsNone(row["delivered_text"])
        self.events([row])
        problems, _ = self.check()
        self.assertEqual(problems, [])

    def test_two_events_with_one_join_key_are_refused(self):
        self.events([event(), event(wording="another reply")])
        problems, _ = self.check()
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("duplicate event key", problems[0])

    def test_event_line_that_is_not_json_is_refused_with_its_line_number(self):
        write(self.run / "events.jsonl", jsonl([event()]) + "{not json\n")
        problems, _ = self.check()
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("line 2: not JSON", problems[0])


class AppendOnlyTests(Base):
    def test_raw_attempt_changed_after_the_manifest_is_refused(self):
        _, manifest = self.check()
        write(self.run / "raw" / "attempt-001.txt", "edited\n")
        problems, _ = self.check(previous=manifest)
        self.assertEqual(problems, ["raw attempt raw/attempt-001.txt was changed"])

    def test_removed_raw_attempt_is_refused(self):
        _, manifest = self.check()
        (self.run / "raw" / "attempt-001.txt").unlink()
        problems, _ = self.check(previous=manifest)
        self.assertEqual(problems, ["raw attempt raw/attempt-001.txt was removed"])

    def test_new_raw_attempt_is_accepted_while_the_old_ones_are_unchanged(self):
        _, manifest = self.check()
        write(self.run / "raw" / "attempt-002.txt", "second\n")
        problems, current = self.check(previous=manifest)
        self.assertEqual(problems, [])
        self.assertEqual(sorted(current), ["raw/attempt-001.txt", "raw/attempt-002.txt"])


def verdict_line(**changes):
    row = dict(rubric="EN-R5", revision=REVISION, engine_sha="engine-test-1", control_id="O01.01", batch="B02A",
               mandatory="YES", kind="S", scenario_id="scn-1", independent_unit="u000", arm="-", attempt="1",
               expected="e", actual="a", status="PASS", first_failure="", evidence_path="raw/attempt-001.txt",
               owner="o", retry_due="")
    row.update(changes)
    return "\t".join(row[column] for column in ds.VERDICT_COLUMNS) + "\n"


class CrossFileTests(Base):
    def verdicts(self, *lines):
        write(self.run / "verdicts.tsv", "\t".join(ds.VERDICT_COLUMNS) + "\n" + "".join(lines))

    def test_verdict_event_scenario_and_evidence_that_agree_are_clean(self):
        self.verdicts(verdict_line())
        problems, _ = self.check()
        self.assertEqual(problems, [])

    def test_event_for_a_scenario_that_is_not_listed_is_refused(self):
        self.events([event(scenario="scn-9")])
        problems, _ = self.check()
        self.assertEqual(problems, ["cross-file: event 1 names unknown scenario 'scn-9'"])

    def test_event_of_another_run_is_refused(self):
        self.events([event(run="run-b")])
        problems, _ = self.check()
        self.assertEqual(problems, ["cross-file: event 1 belongs to run 'run-b', not 'run-a'"])

    def test_verdict_for_an_unknown_scenario_is_refused(self):
        self.verdicts(verdict_line(scenario_id="scn-9", status="UNMEASURED"))
        problems, _ = self.check()
        self.assertEqual(problems, ["cross-file: verdicts line 2: unknown scenario 'scn-9'"])

    def test_pass_or_fail_without_an_event_is_refused_but_unmeasured_is_not(self):
        write(self.run / "scenarios.jsonl", jsonl([scenario(), scenario(scenario_id="scn-2", independent_unit="u001")]))
        self.verdicts(verdict_line(scenario_id="scn-2", status="FAIL", first_failure="x"),
                      verdict_line(scenario_id="scn-2", status="UNMEASURED", independent_unit="u002"))
        problems, _ = self.check()
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("verdicts line 2: FAIL for scenario 'scn-2' that has no event", problems[0])

    def test_evidence_that_is_missing_empty_outside_or_outside_the_run_folders_is_refused(self):
        write(self.run / "raw" / "empty.txt", "")
        write(self.run / "review.md", "# not evidence\n")
        self.verdicts(verdict_line(evidence_path="raw/gone.txt"), verdict_line(evidence_path="raw/empty.txt"),
                      verdict_line(evidence_path="review.md"), verdict_line(evidence_path="../x.txt"))
        problems, _ = self.check()
        self.assertEqual(len(problems), 4, problems)
        self.assertIn("raw/gone.txt' is absent or empty", problems[0])
        self.assertIn("raw/empty.txt' is absent or empty", problems[1])
        self.assertIn("is not under raw/, failures/ or human/", problems[2])
        self.assertIn("is not inside the run folder", problems[3])


class ManifestVerificationTests(Base):
    def test_a_deleted_raw_file_and_an_altered_one_are_both_reported_between_checks(self):
        write(self.run / "raw" / "attempt-002.txt", "second\n")
        _, manifest = self.check()
        self.assertEqual(len(manifest), 2)
        (self.run / "raw" / "attempt-001.txt").unlink()
        write(self.run / "raw" / "attempt-002.txt", "altered\n")
        problems, _ = self.check(previous=manifest)
        self.assertEqual(problems, ["raw attempt raw/attempt-001.txt was removed",
                                    "raw attempt raw/attempt-002.txt was changed"])

    def test_a_manifest_failure_leaves_no_new_manifest_on_disk(self):
        target = self.tmp / "manifest.json"
        _, manifest = self.check()
        previous = write(self.tmp / "previous.json", json.dumps(manifest))
        write(self.run / "raw" / "attempt-001.txt", "altered\n")
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr), contextlib.redirect_stdout(io.StringIO()):
            code = ev.main(["--run", str(self.run), "--previous-manifest", str(previous),
                            "--write-manifest", str(target)])
        self.assertEqual(code, 2)
        self.assertIn("was changed", stderr.getvalue())
        self.assertFalse(target.exists())


class CommandTests(Base):
    def run_cli(self, *argv):
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            code = ev.main(list(argv))
        return code, stdout.getvalue(), stderr.getvalue()

    def test_clean_run_exits_zero_and_writes_the_manifest(self):
        target = self.tmp / "manifest.json"
        code, out, err = self.run_cli("--run", str(self.run), "--write-manifest", str(target))
        self.assertEqual(code, 0, err)
        self.assertEqual(json.loads(out)["raw_attempts"], 1)
        self.assertIn("raw/attempt-001.txt", json.loads(target.read_text(encoding="utf-8")))

    def test_dirty_run_exits_two_and_writes_no_manifest(self):
        (self.run / "review.md").unlink()
        target = self.tmp / "manifest.json"
        code, _, err = self.run_cli("--run", str(self.run), "--write-manifest", str(target))
        self.assertEqual(code, 2)
        self.assertIn("missing file review.md", err)
        self.assertFalse(target.exists())

    def test_previous_manifest_that_is_not_an_object_is_refused(self):
        previous = write(self.tmp / "previous.json", "[1, 2]\n")
        code, _, err = self.run_cli("--run", str(self.run), "--previous-manifest", str(previous))
        self.assertEqual(code, 2)
        self.assertIn("manifest is not a JSON object", err)


if __name__ == "__main__":
    unittest.main()
