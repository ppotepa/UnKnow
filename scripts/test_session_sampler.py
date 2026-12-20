"""Whole-session sampling for the blind review: complete pairs, pairing, seeded labels, key separation and redaction."""

import importlib.util
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest


SPEC = importlib.util.spec_from_file_location(
    "analyze_dialogue_campaign_review", Path(__file__).with_name("analyze_dialogue_campaign_review.py"))
review = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(review)


def session(case, group="core", seed=1, expected=2, recorded=None, **changes):
    row = dict(case=case, group=group, seed=seed, result_present=True, result_error=None, faults=[],
               matches_repeat=True, expected_turns=expected,
               recorded_turns=expected if recorded is None else recorded)
    row.update(changes)
    return row


def turns(case, group="core", seed=1, count=2, text="reply", speaker="Mara", **changes):
    rows = []
    for step in range(1, count + 1):
        row = dict(case=case, group=group, seed=seed, step=step, input=f"line {step}",
                   audible=[[speaker, f"{text} {step}"]], faults=[])
        row.update(changes)
        rows.append(row)
    return rows


def run_pair(cases, before_overrides=None, after_overrides=None):
    """Two runs of the same cases; overrides replace the rows of one case in one run."""
    before_sessions, after_sessions, before_turns, after_turns = [], [], [], []
    for case in cases:
        before_sessions.append(session(case))
        after_sessions.append(session(case))
        before_turns += turns(case)
        after_turns += turns(case, text="other")
    for overrides, sessions_out, turns_out in ((before_overrides, before_sessions, before_turns),
                                               (after_overrides, after_sessions, after_turns)):
        for case, change in (overrides or {}).items():
            for row in sessions_out:
                if row["case"] == case:
                    row.update(change.get("session", {}))
            turns_out[:] = [row for row in turns_out if row["case"] != case] + (change.get("turns") or [])
    return before_sessions, after_sessions, before_turns, after_turns


def write_run(folder, sessions, turn_rows):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "sessions.jsonl").write_text("".join(json.dumps(r) + "\n" for r in sessions), encoding="utf-8")
    (folder / "turns.jsonl").write_text("".join(json.dumps(r) + "\n" for r in turn_rows), encoding="utf-8")


class SessionSampleTests(unittest.TestCase):
    def test_complete_pairs_are_all_sampled_when_count_matches(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b", "zz-c"])
        sheet, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 3, 7, minimum=1)
        self.assertEqual(len(sheet), 3)
        self.assertEqual(skipped, [])
        self.assertEqual({row["case"] for row in key}, {"zz-a", "zz-b", "zz-c"})
        for pair in sheet:
            self.assertEqual(len(pair["A"]), 2)
            self.assertEqual(len(pair["B"]), 2)

    def test_incomplete_pair_is_excluded_and_reported(self):
        before_s, after_s, before_t, after_t = run_pair(
            ["zz-a", "zz-b", "zz-c"],
            before_overrides={"zz-b": {"session": {"recorded_turns": 1},
                                       "turns": turns("zz-b", count=1)}})
        sheet, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 2, 7, minimum=1)
        self.assertEqual({row["case"] for row in key}, {"zz-a", "zz-c"})
        self.assertEqual(len(sheet), 2)
        self.assertEqual([row["case"] for row in skipped], ["zz-b"])
        self.assertIn("before:truncated", skipped[0]["reasons"])

    def test_too_few_complete_pairs_raises_instead_of_truncating(self):
        before_s, after_s, before_t, after_t = run_pair(
            ["zz-a", "zz-b"], before_overrides={"zz-b": {"session": {"result_error": "crash"}}})
        with self.assertRaisesRegex(ValueError, "only 1 complete session pairs for 2 requested"):
            review.session_sample(before_s, after_s, before_t, after_t, 2, 7, minimum=1)

    def test_sample_below_minimum_is_refused(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        with self.assertRaisesRegex(ValueError, "at least 100 pairs"):
            review.session_sample(before_s, after_s, before_t, after_t, 2, 7)

    def test_session_with_a_missing_turn_is_excluded(self):
        before_s, after_s, before_t, after_t = run_pair(
            ["zz-a", "zz-b"], before_overrides={"zz-a": {"turns": turns("zz-a", count=2)[:1]}})
        _, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 1, 7, minimum=1)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        self.assertIn("before:truncated", skipped[0]["reasons"])

    def test_unpaired_session_is_reported_on_the_side_that_has_it(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        after_s = [row for row in after_s if row["case"] != "zz-b"]
        _, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 1, 7, minimum=1)
        self.assertEqual(skipped[0]["case"], "zz-b")
        self.assertEqual(skipped[0]["reasons"], ["unpaired:before_only"])

    def test_adaptive_branch_may_differ_but_scripted_input_may_not(self):
        before_s = [session("zz-a", group="adaptive"), session("zz-b")]
        after_s = [session("zz-a", group="adaptive"), session("zz-b")]
        before_t = turns("zz-a", group="adaptive") + turns("zz-b")
        after_t = turns("zz-a", group="adaptive") + turns("zz-b")
        after_t[0]["input"] = "a different branch"
        after_t[2]["input"] = "a different scripted line"
        _, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 1, 7, minimum=1)
        self.assertEqual([row["case"] for row in key], ["zz-a"])
        self.assertEqual(skipped[0]["reasons"], ["input_diverged"])

    def test_label_randomisation_is_reproducible_by_seed(self):
        before_s, after_s, before_t, after_t = run_pair([f"zz-{n:02d}" for n in range(12)])
        first = review.session_sample(before_s, after_s, before_t, after_t, 12, 42, minimum=1)
        again = review.session_sample(before_s, after_s, before_t, after_t, 12, 42, minimum=1)
        self.assertEqual(first[0], again[0])
        self.assertEqual(first[1], again[1])
        labels = {row["A"] for row in first[1]}
        self.assertEqual(labels, {"before", "after"}, "both runs must appear on side A across the sample")

    def test_key_rows_hold_the_labels_and_the_blinded_sheet_does_not(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        sheet, key, _ = review.session_sample(before_s, after_s, before_t, after_t, 2, 3, minimum=1)
        self.assertEqual(set(sheet[0]), {"review", "A", "B"})
        self.assertEqual(set(key[0]), {"review", "case", "group", "seed", "A", "B"})
        self.assertNotIn("zz-a", json.dumps(sheet))
        self.assertNotIn("zz-b", json.dumps(sheet))

    def test_redaction_hides_version_debug_and_player_identifiers(self):
        text = "Mara: I saw 3f9ac2d1 at v1.4.2, [debug trace: frame 9] player-42 told Tomas"
        redacted = review.redact_text(text, identifiers=("Tomas",))
        for leaked in ("3f9ac2d1", "v1.4.2", "debug", "player-42", "Tomas"):
            self.assertNotIn(leaked, redacted)
        self.assertIn("[redacted]", redacted)

    def test_speakers_are_replaced_by_roles_and_names_never_reach_the_sheet(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a"])
        for row in before_t + after_t:
            row["audible"] = [["Mara", "Tomas, I saw it."], ["player", "Yes."]]
        sheet, _, _ = review.session_sample(before_s, after_s, before_t, after_t, 1, 3, identifiers=("Tomas",),
                                            minimum=1)
        text = json.dumps(sheet)
        self.assertNotIn("Mara", text)
        self.assertNotIn("Tomas", text)
        speakers = {speaker for turn in sheet[0]["A"] for speaker, _ in turn["heard"]}
        self.assertEqual(speakers, {"resident-1", "player"}, "the speaker labels must stay distinct")


class SessionPairRefusalTests(unittest.TestCase):
    def sample(self, runs, count=1):
        return review.session_sample(*runs, count, 7, minimum=1)

    def test_unequal_input_histories_are_refused_for_a_scripted_session(self):
        runs = run_pair(["zz-a", "zz-b"], after_overrides={"zz-a": {"session": {"expected_turns": 3, "recorded_turns": 3},
                                                                      "turns": turns("zz-a", count=3)}})
        _, key, skipped = self.sample(runs)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        reasons = skipped[0]["reasons"]
        self.assertIn("expected_turns_diverged", reasons)
        self.assertIn("input_diverged", reasons)

    def test_a_missing_tail_is_refused_even_when_the_session_claims_to_be_complete(self):
        runs = run_pair(["zz-a", "zz-b"], after_overrides={"zz-a": {"turns": turns("zz-a", count=2)[:1]}})
        _, key, skipped = self.sample(runs)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        self.assertIn("after:truncated", skipped[0]["reasons"])

    def test_a_turn_gap_and_a_duplicate_turn_are_refused(self):
        gap = turns("zz-a")
        gap[1]["step"] = 3
        dup = turns("zz-b")
        dup[1]["step"] = 1
        runs = run_pair(["zz-a", "zz-b", "zz-c"], before_overrides={"zz-a": {"turns": gap}, "zz-b": {"turns": dup}})
        _, key, skipped = self.sample(runs)
        self.assertEqual([row["case"] for row in key], ["zz-c"])
        found = {row["case"]: row["reasons"] for row in skipped}
        self.assertIn("before:turn_gap", found["zz-a"])
        self.assertIn("before:duplicate_turn", found["zz-b"])

    def test_a_leaked_version_label_excludes_the_pair_instead_of_being_sampled(self):
        leaked = turns("zz-a", text="the build is v2.1.0 and revision: abc")
        runs = run_pair(["zz-a", "zz-b"], after_overrides={"zz-a": {"turns": leaked}})
        sheet, key, skipped = self.sample(runs)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        self.assertEqual(skipped[0]["reasons"], ["after:version_label_leak"])
        self.assertNotIn("v2.1.0", json.dumps(sheet))

    def test_a_leaked_label_in_the_typed_input_is_refused_too(self):
        leaked = turns("zz-a")
        leaked[0]["input"] = "tell me about version 2"
        runs = run_pair(["zz-a", "zz-b"], before_overrides={"zz-a": {"turns": leaked}})
        _, key, skipped = self.sample(runs)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        self.assertIn("before:version_label_leak", skipped[0]["reasons"])

    def test_turns_without_a_session_and_mismatched_session_ids_are_reported(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        after_s = [dict(row, group="other") if row["case"] == "zz-a" else row for row in after_s]
        after_t += turns("zz-ghost")
        _, key, skipped = review.session_sample(before_s, after_s, before_t, after_t, 1, 7, minimum=1)
        self.assertEqual([row["case"] for row in key], ["zz-b"])
        reasons = {}
        for row in skipped:
            reasons.setdefault((row["case"], row["group"]), []).extend(row["reasons"])
        self.assertIn("unpaired:before_only", reasons[("zz-a", "core")])
        self.assertEqual(reasons[("zz-a", "other")], ["unpaired:after_only"])
        self.assertEqual(reasons[("zz-ghost", "core")], ["orphan_turns:after_has_turns_without_a_session"])

    def test_two_sessions_with_one_identity_are_refused(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a"])
        with self.assertRaisesRegex(ValueError, "duplicate session"):
            review.session_sample(before_s + before_s, after_s, before_t, after_t, 1, 7, minimum=1)

    def test_the_blinded_sheet_never_names_a_run_and_review_numbers_are_unique(self):
        runs = run_pair([f"zz-{n:02d}" for n in range(10)])
        sheet, key, _ = self.sample(runs, count=10)
        text = json.dumps(sheet)
        for word in ("before", "after"):
            self.assertNotIn(word, text)
        self.assertEqual(len({pair["review"] for pair in sheet}), 10)
        self.assertEqual([pair["review"] for pair in sheet], [row["review"] for row in key])
        self.assertEqual(len({(row["case"], row["group"], row["seed"]) for row in key}), 10)


class BlindReviewPrefixTests(unittest.TestCase):
    def test_a_prefix_sample_with_a_missing_earlier_turn_is_refused(self):
        def turn(case, step):
            return dict(case=case, step=step, input=f"line {step}", audible=[["Mara", "ok"]],
                        decision={})
        before = {("zz-a", 1): turn("zz-a", 1), ("zz-a", 3): turn("zz-a", 3)}
        after = {("zz-a", 1): turn("zz-a", 1), ("zz-a", 2): turn("zz-a", 2), ("zz-a", 3): turn("zz-a", 3)}
        comparison = [dict(case="zz-a", step=3, status="paired")]
        with self.assertRaisesRegex(ValueError, "lacks turns \\[2\\]"):
            review.blind_review(comparison, before, after, {}, 1, 1)


class SessionSampleCommandTests(unittest.TestCase):
    def test_command_writes_sheet_and_separate_key_then_refuses_overwrite(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_run(root / "before", before_s, before_t)
            write_run(root / "after", after_s, after_t)
            out, key = root / "sheet" / "blind.json", root / "keys" / "key.json"
            review.session_sample_command(["session-sample", "--before", str(root / "before"),
                                           "--after", str(root / "after"), "--out", str(out), "--key", str(key),
                                           "--count", "2", "--minimum", "1", "--seed", "5"])
            sheet = json.loads(out.read_text(encoding="utf-8"))
            answer = json.loads(key.read_text(encoding="utf-8"))
            self.assertEqual(len(sheet["pairs"]), 2)
            self.assertEqual(len(answer["pairs"]), 2)
            self.assertNotIn("zz-a", out.read_text(encoding="utf-8"))
            with self.assertRaises(SystemExit):
                review.session_sample_command(["session-sample", "--before", str(root / "before"),
                                               "--after", str(root / "after"), "--out", str(out),
                                               "--key", str(root / "keys" / "other.json"), "--minimum", "1",
                                               "--count", "2"])

    def test_key_inside_the_sheet_folder_is_refused(self):
        before_s, after_s, before_t, after_t = run_pair(["zz-a", "zz-b"])
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_run(root / "before", before_s, before_t)
            write_run(root / "after", after_s, after_t)
            with self.assertRaises(SystemExit):
                review.session_sample_command(["session-sample", "--before", str(root / "before"),
                                               "--after", str(root / "after"), "--out", str(root / "blind.json"),
                                               "--key", str(root / "key.json"), "--minimum", "1", "--count", "2"])
            self.assertFalse((root / "blind.json").exists())

    def test_sealed_inputs_are_refused(self):
        with TemporaryDirectory() as tmp:
            with self.assertRaises(SystemExit):
                review.session_sample_command(["session-sample", "--before", str(Path(tmp) / "sealed-run"),
                                               "--after", str(Path(tmp) / "after"), "--out",
                                               str(Path(tmp) / "o.json"), "--key", str(Path(tmp) / "k.json")])


class SealedSeedGuardTests(unittest.TestCase):
    def test_cases_with_a_seed_of_the_sealed_set_are_named_for_refusal(self):
        cases = [dict(id="core-a-s01", seed=1), dict(id="core-b-s21", seed=21), dict(id="core-c-s25", seed=25),
                 dict(id="core-d-s26", seed=26)]
        self.assertEqual(review.sealed_case_ids(cases), ["core-b-s21", "core-c-s25"])

    def test_a_sealed_flag_refuses_a_case_whatever_its_seed(self):
        self.assertEqual(review.sealed_case_ids([dict(id="x-s03", seed=3, sealed=True)]), ["x-s03"])

    def test_the_campaign_seeds_are_all_outside_the_sealed_set(self):
        campaign_seeds = list(range(1, 16)) + list(range(16, 21))
        self.assertEqual(review.sealed_case_ids([dict(id=f"c{seed}", seed=seed) for seed in campaign_seeds]), [])


if __name__ == "__main__":
    unittest.main()
