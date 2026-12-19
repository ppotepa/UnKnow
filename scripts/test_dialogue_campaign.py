"""Controls for the campaign protocol and scenario expansion."""

from argparse import Namespace
import importlib.util
import json
import re
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("dialogue_campaign", Path(__file__).with_name("dialogue-campaign.py"))
campaign = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(campaign)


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
            campaign.validate_case(case)
            if case["group"] == "repeat":
                agreed = ("seed", "role", "lines", "bystanders")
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
                self.assertEqual(chat.commands[-1], expected)
                self.assertEqual(inputs[-1], expected)

    def test_adaptive_replay_retains_frozen_branch(self):
        case = dict(seed=1, bystanders=["smith at 3"], lines=[])
        replay = ["/to @1 What is your name?", "Sorry to interrupt."]
        chat = FixtureChat(False)
        inputs = []
        campaign.turns(chat, case, "full", False, campaign.Counter(), inputs, replay, False)
        self.assertEqual(chat.commands[-1], replay[-1])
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


if __name__ == "__main__":
    unittest.main()
