"""Tests for turn-trace.py against a fake engine that speaks the serve protocol."""

import importlib.util
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest


SPEC = importlib.util.spec_from_file_location("turn_trace", Path(__file__).with_name("turn-trace.py"))
turn_trace = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(turn_trace)

# The mode comes first on the command line. Every frame ends with `done`, as in the real engine.
FAKE_ENGINE = r'''
import sys
import time

mode = sys.argv[1]
out = sys.stdout.buffer
WHY = [
    ["why", "read", "Greet, confidence 80"],
    ["why", "chosen", "mcl1 Greet sp:speaker ad:addressee c:Sure s:None"],
    ["why", "choice", "construction, Ordinary, graph greet, anchor None, attention 44, gap None, prior question None"],
    ["why", "turn_graph", "greet"],
    ["why", "unknown", "none"],
    ["why", "verdict", "unread"],
    ["why", "reply", "mcl1 Greet sp:speaker ad:addressee c:Sure s:None"],
    ["why", "deeds", "none"],
    ["why", "focus", "-"],
]


def send(rows):
    for row in rows:
        out.write(("\t".join(row) + "\n").encode("utf-8"))
    out.write(b"done\n")
    out.flush()


def answer(line):
    if line == "/digest":
        return [["why", "tick", "5220000"], ["why", "world_hash", "c4ec30862ba436f0"], ["why", "town_hash", "3c91175dbbe5401e"]]
    if line == "/why":
        return [row for row in WHY if not (mode == "missing" and row[1] == "deeds")]
    if line.startswith("/"):
        return [["status", "seed", "1"]]
    if mode == "dies":
        sys.exit(3)
    if mode == "hang":
        time.sleep(60)
    if mode == "refuse":
        return [["err", "cannot read that"]]
    if mode == "silent":
        return [["info", "no reply"]]
    return [["say", "Wina", "Hello."]]


send([["hello", "1"]])
for raw in sys.stdin.buffer:
    send(answer(raw.decode("utf-8").rstrip("\r\n")))
'''

SETUP = ["/seed 1", "/profile full", "/time 10:00", "/cast keeper"]


def trace_with(mode, lines, setup=SETUP, **options):
    """Run the fake engine in `mode` through turn-trace; the argv is built here, not as a shell string."""
    with TemporaryDirectory() as directory:
        script = Path(directory) / "fake_engine.py"
        script.write_text(FAKE_ENGINE, encoding="utf-8")
        argv = [sys.executable, "-I", "-B", str(script), mode, "chat", "--serve"]
        return list(turn_trace.trace(argv, setup, lines, **options))


class TurnTraceTests(unittest.TestCase):
    def test_normal_turn_has_audible_lines_and_decision_fields(self):
        records = trace_with("normal", ["Hi."])
        self.assertEqual(len(records), 1)
        turn = records[0]
        self.assertEqual(turn["input"], "Hi.")
        self.assertEqual(turn["audible"], [{"speaker": "Wina", "text": "Hello."}])
        self.assertEqual(turn["errors"], [])
        why = turn["why"]
        self.assertEqual(why["read"], "Greet, confidence 80")
        self.assertEqual(why["graph"], "greet")
        self.assertEqual(why["gap"], "None")
        self.assertEqual(why["anchor"], "None")
        self.assertEqual(why["deeds"], "none")
        self.assertEqual(set(why), set(turn_trace.WHY_FIELDS))

    def test_silent_turn_has_no_audible_line_and_keeps_why(self):
        turn = trace_with("silent", ["Hi."])[0]
        self.assertEqual(turn["audible"], [])
        self.assertEqual(turn["why"]["chosen"], "mcl1 Greet sp:speaker ad:addressee c:Sure s:None")

    def test_missing_field_is_null_never_empty(self):
        turn = trace_with("missing", ["Hi."])[0]
        self.assertIsNone(turn["why"]["deeds"])
        self.assertIsNotNone(turn["why"]["chosen"])
        self.assertNotIn("", turn["why"].values())

    def test_refused_input_is_reported_without_why(self):
        turn = trace_with("refuse", ["Hi."])[0]
        self.assertEqual(turn["errors"], ["cannot read that"])
        self.assertIsNone(turn["why"])

    def test_dead_engine_ends_with_an_error_record(self):
        records = trace_with("dies", ["Hi.", "Bye."])
        self.assertEqual(len(records), 1)
        self.assertIn("error", records[0])
        self.assertIn("ended", records[0]["error"])

    def test_hung_engine_is_killed_after_the_timeout(self):
        records = trace_with("hang", ["Hi."], timeout=1)
        self.assertIn("exceeded 1 seconds", records[-1]["error"])

    def test_digest_is_the_same_with_and_without_why(self):
        with_why = trace_with("normal", ["Hi."], digest=True)
        without_why = trace_with("normal", ["Hi."], digest=True, why=False)
        digests = [r for r in with_why if "digest" in r]
        self.assertEqual(len(digests), 2)
        self.assertEqual(digests, [r for r in without_why if "digest" in r])
        self.assertIsNone(without_why[1]["why"])
        self.assertEqual(digests[0]["tick"], "5220000")

    def test_table_line_shows_the_turn(self):
        line = turn_trace.table_line(trace_with("normal", ["Hi."])[0])
        self.assertIn("Wina: Hello.", line)
        self.assertIn("greet", line)


if __name__ == "__main__":
    unittest.main()
