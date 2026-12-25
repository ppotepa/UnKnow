"""Controls for the campaign protocol and scenario expansion."""

from argparse import Namespace
import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("dialogue_campaign", Path(__file__).with_name("dialogue-campaign.py"))
campaign = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(campaign)
ANALYZER_SPEC = importlib.util.spec_from_file_location(
    "analyze_dialogue_campaign", Path(__file__).with_name("analyze-dialogue-campaign.py"))
analyzer = importlib.util.module_from_spec(ANALYZER_SPEC)
ANALYZER_SPEC.loader.exec_module(analyzer)

# A tiny engine for the runner's protocol. The mode comes first on its command line; each frame ends with `done`.
FAKE_ENGINE = r'''
import sys
import time

mode = sys.argv[1]
out = sys.stdout.buffer


def send(rows, done=True):
    for row in rows:
        out.write(("\t".join(row) + "\n").encode("utf-8"))
    if done:
        out.write(b"done\n")
    out.flush()


def answer(line):
    if line == "/who":
        if mode == "hang":
            time.sleep(60)
        if mode == "unterminated":
            send([["info", "standing by: Pat Vale (smith)"]], done=False)
            sys.exit(0)
        return [["info", "standing by: Pat Vale (smith)"]]
    if line == "/why":
        rows = [["why", "read", "Greet, confidence 80"], ["why", "reply", "mcl1 Greet sp:speaker"], ["why", "deeds", "none"]]
        if mode == "leaves":
            rows[2] = ["why", "deeds", "applied leave"]
        return [row for row in rows if not (mode == "no-decision" and row[1] == "reply")]
    if line.startswith("/knows ") or line.startswith("/trouble "):
        return [["info", "kept"]]
    if line.startswith("/request "):
        return [["info", line]] if line == "/request kill-boar Wina" else [["err", "no such person"]]
    if line.startswith("/parse "):
        rows = [["info", "construction: none"], ["info", "verdict: unread"], ["info", "message: none"]]
        return [row for row in rows if not (mode == "no-grammar" and row[1].startswith("construction: "))]
    if line.startswith("/"):
        return [["status", "seed", "1"]]
    if mode == "dies":
        sys.exit(3)
    if mode == "refuse":
        return [["err", "cannot read that"]]
    return [["say", "Wina", "Hello."]]


send([["hello", "1"], ["status", "seed", "1"], ["status", "profile", "full"], ["status", "cast", "Wina Day, keeper"]])
for raw in sys.stdin.buffer:
    if mode == "exit":
        sys.exit(3)
    send(answer(raw.decode("utf-8").rstrip("\r\n")))
'''


def fake_case(lines=("Hi.",)):
    return dict(id="fake-case", group="core", seed=1, role="keeper", goal="Greet.",
                lines=list(lines), bystanders=["smith at 1"])


def play_fake(mode, lines=("Hi.",), timeout=10, diagnostic=True):
    """Run one session against the fake engine. The argv is built here: the mode and the script come first."""
    with TemporaryDirectory() as directory:
        root = Path(directory)
        script = root / "fake_engine.py"
        script.write_text(FAKE_ENGINE, encoding="utf-8")
        real_popen = subprocess.Popen

        def launch(argv, **options):
            return real_popen([sys.executable, "-I", "-B", str(script), mode, *argv[1:]], **options)

        out = root / "out"
        out.mkdir()
        with patch.object(campaign.subprocess, "Popen", side_effect=launch):
            return campaign.play(fake_case(lines), "fake-engine", out, "full", timeout, diagnostic, None, False)


class FixtureChat:
    def __init__(self, no_reply):
        self.no_reply = no_reply
        self.commands = []

    def frame(self, command, kind, **metadata):
        self.commands.append(command)
        if command is None:
            return [["hello", "1"], ["status", "seed", "1"], ["status", "profile", "full"],
                    ["status", "cast", "Wina Day, keeper"]]
        if command == "/who":
            return [["info", "standing by: Pat Vale (smith)"]]
        if command == "/to Pat What is your name?":
            if self.no_reply:
                return [["say", "Wina", "My name is Wina."], ["info", "no reply"]]
            return [["say", "Pat", "My name is Pat."], ["say", "Wina", "Go away."]]
        return []


class CampaignTests(unittest.TestCase):
    def test_manifest_counts_and_fresh_repeat_inputs(self):
        cases = campaign.freeze(campaign.ROOT / "docs/dialogs/campaign.json")
        counts = campaign.Counter(case["group"] for case in cases)
        self.assertEqual(counts, {"core": 500, "language": 150, "noise": 75, "long": 100,
                                  "group": 100, "adaptive": 50, "repeat": 25})
        ids = {case["id"]: case for case in cases}
        for case in cases:
            time_of_day, place, fact, questions = campaign.SCENES[case["role"]]
            self.assertRegex(case["time"], r"^\d\d:\d\d$")
            self.assertIn(case["place"], (place, "any"))
            self.assertEqual(case["knows"], [fact])
            self.assertEqual(case["lines"][-2:], list(questions))
        for case in cases:
            campaign.validate_case(case)
            if case["group"] == "repeat":
                agreed = ("seed", "role", "lines", "bystanders", "time", "place", "knows", "boar")
                for field in agreed:
                    self.assertEqual(case[field], ids[case["repeat_of"]][field])

    def test_adaptive_branch_requires_the_addressed_reply(self):
        case = dict(seed=1, bystanders=["smith at 3"], lines=[
            "/to @1 What is your name?",
            {"match": "my name is", "then": "Did you tell me your whole name?", "else": "Sorry to interrupt."},
        ])
        for silent, expected in [(False, "Did you tell me your whole name?"), (True, "Sorry to interrupt.")]:
            with self.subTest(silent=silent):
                chat = FixtureChat(silent)
                inputs = []
                campaign.turns(chat, case, "full", False, campaign.Counter(), inputs, None, False)
                self.assertEqual(chat.commands[-2:], [expected, "/why"])
                self.assertEqual(inputs[-1], expected)

    def test_adaptive_replay_retains_frozen_branch(self):
        case = dict(seed=1, bystanders=["smith at 3"], lines=[])
        replay = ["/to @1 What is your name?", "Sorry to interrupt."]
        chat = FixtureChat(False)
        inputs = []
        campaign.turns(chat, case, "full", False, campaign.Counter(), inputs, replay, False)
        self.assertEqual(chat.commands[-2:], [replay[-1], "/why"])
        self.assertEqual(inputs, replay)

    def test_promise_policy_checks_affirmative_need(self):
        cases = campaign.freeze(campaign.ROOT / "docs/dialogs/campaign.json")
        case = next(case for case in cases if case["id"] == "adaptive-branch-promise-s16")
        pattern = re.compile(case["lines"][1]["match"], re.I)
        for positive in ["Yes.", "Well, I do need some wood.", "Yes, I need wood."]:
            self.assertIsNotNone(pattern.search(positive), positive)
        for negative in ["I don't need wood.", "No, I do not need wood.", "Try the smith if you need wood."]:
            self.assertIsNone(pattern.search(negative), negative)

    def test_expired_budget_preserves_pending_sessions(self):
        case = dict(id="core-example", group="core", seed=1, role="keeper", goal="Greet.", lines=["Hi."] * 8)
        with TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "manifest.json"
            manifest.write_text(json.dumps(dict(profile="full", cases=[case])), encoding="utf-8")
            engine = root / "engine"
            engine.touch()
            args = Namespace(manifest=manifest, engine=engine, out=root / "report", only=None,
                             timeout=10, no_diagnostics=False, replay_from=None,
                             state_digests=False, budget_seconds=1, focus_first=True)
            with patch.object(campaign.time, "monotonic", side_effect=[0, 2]), patch.object(campaign, "play") as play:
                status = campaign.run(args)
            play.assert_not_called()
            self.assertEqual(status, 2)
            summary = json.loads((args.out / "summary.json").read_text(encoding="utf-8"))
            self.assertEqual((summary["requested"], summary["attempted"], summary["pending"]), (1, 0, 1))


class FailureDetectionTests(unittest.TestCase):
    """Each failure the runner must report, against the fake engine."""

    def test_clean_session_reports_no_fault(self):
        result = play_fake("normal")
        self.assertIsNone(result["error"])
        self.assertEqual((result["counts"]["turns"], result["counts"]["any_audible"]), (1, 1))
        for key in ("missing_decision_trace", "missing_grammar_trace", "refused_input"):
            self.assertEqual(result["counts"].get(key, 0), 0, key)

    def test_script_stops_when_the_resident_has_left(self):
        result = play_fake("leaves", lines=("Hi.", "Still there?"))
        self.assertIsNone(result["error"])
        self.assertEqual((result["counts"]["left"], result["inputs"]), (1, ["Hi."]))

    def test_knows_facts_and_the_boar_are_prepared_before_the_talk(self):
        chat = FixtureChat(False)
        case = dict(seed=1, bystanders=["smith at 3"], boar=True, knows=["The well is dry."], lines=["Hi."])
        campaign.turns(chat, case, "full", False, campaign.Counter(), [], None, False)
        self.assertEqual(chat.commands[2:6], ['/knows "The well is dry."', "/trouble boar",
                                              "/request kill-boar Wina", "Hi."])

    def test_missing_decision_trace_is_counted(self):
        result = play_fake("no-decision")
        self.assertIsNone(result["error"])
        self.assertEqual(result["counts"]["missing_decision_trace"], 1)

    def test_missing_grammar_trace_is_counted(self):
        result = play_fake("no-grammar")
        self.assertIsNone(result["error"])
        self.assertEqual(result["counts"]["missing_grammar_trace"], 1)

    def test_refused_input_is_counted(self):
        result = play_fake("refuse")
        self.assertIsNone(result["error"])
        self.assertEqual(result["counts"]["refused_input"], 1)

    def test_engine_that_exits_early_is_an_error(self):
        result = play_fake("exit")
        self.assertIn("incomplete", result["error"])
        self.assertIsNone(result["trace_digest"])

    def test_engine_that_dies_mid_turn_is_an_error(self):
        result = play_fake("dies")
        self.assertIn("incomplete", result["error"])
        self.assertIsNone(result["observed_digest"])

    def test_frame_without_its_done_row_is_an_error(self):
        result = play_fake("unterminated")
        self.assertIn("incomplete setup frame", result["error"])

    def test_hung_engine_is_killed_at_the_timeout(self):
        result = play_fake("hang", timeout=1)
        self.assertIn("engine exceeded 1 seconds", result["error"])

    def test_refused_session_makes_the_run_fail(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "manifest.json"
            manifest.write_text(json.dumps(dict(profile="full", cases=[fake_case(["Hi."] * 8)])), encoding="utf-8")
            engine = root / "engine"
            engine.touch()
            args = Namespace(manifest=manifest, engine=engine, out=root / "report", only=None,
                             timeout=10, no_diagnostics=False, replay_from=None,
                             state_digests=False, budget_seconds=None, focus_first=False)
            real_popen = subprocess.Popen
            script = root / "fake_engine.py"
            script.write_text(FAKE_ENGINE, encoding="utf-8")

            def launch(argv, **options):
                return real_popen([sys.executable, "-I", "-B", str(script), "refuse", *argv[1:]], **options)

            with patch.object(campaign.subprocess, "Popen", side_effect=launch):
                status = campaign.run(args)
            summary = json.loads((args.out / "summary.json").read_text(encoding="utf-8"))
            self.assertEqual(status, 1)
            self.assertEqual(summary["counts"]["refused_input"], 8)


class ManifestChangeTests(unittest.TestCase):
    def test_archive_written_for_another_manifest_is_rejected(self):
        with TemporaryDirectory() as directory:
            run = Path(directory)
            (run / "run.json").write_text(json.dumps(dict(manifest_sha256="0" * 64, requested=[])), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "manifest hash mismatch"):
                analyzer.read_run(run, "1" * 64)
            # The same archive still reads with the manifest it was made from.
            self.assertEqual(analyzer.read_run(run, "0" * 64)[1], {})

    def test_adaptive_replay_rejects_a_changed_manifest(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "manifest.json"
            manifest.write_text(json.dumps(dict(profile="full", cases=[fake_case(["Hi."] * 8)])), encoding="utf-8")
            original = root / "original"
            original.mkdir()
            (original / "run.json").write_text(json.dumps(dict(manifest_sha256="0" * 64)), encoding="utf-8")
            (original / "results.jsonl").write_text("", encoding="utf-8")
            engine = root / "engine"
            engine.touch()
            args = Namespace(manifest=manifest, engine=engine, out=root / "report", only=None,
                             timeout=10, no_diagnostics=False, replay_from=original,
                             state_digests=False, budget_seconds=None, focus_first=False)
            with self.assertRaisesRegex(ValueError, "original manifest"):
                campaign.run(args)
            self.assertFalse((root / "report").exists())


if __name__ == "__main__":
    unittest.main()
