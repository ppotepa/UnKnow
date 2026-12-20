"""Drive the real run() of check-talk.py with a simulated engine. Run with python -I scripts/test_check_talk_run.py."""

from copy import deepcopy
from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest
from unittest import mock


api = runpy.run_path(str(Path(__file__).with_name("check-talk.py")))
CASES = api["cases"](api["EXCHANGE"].read_text(encoding="utf-8-sig"), exchange=True)
ENGINE = Path("simulated-engine")
CLEAN = {"choice_schema": "1", "deeds": "none", "change": "none", "counterpart": "none", "obligations": "none"}
MUTANT = {"deeds": "applied sell thing=3 qty=1 coins=3", "change": "coins -3",
          "counterpart": "resident coins +3", "obligations": "promise +1"}
EFFECT_KINDS = {"deeds", *api["EFFECTS"]}


def spoken(case):
    """(number, line, silent) for each spoken turn of a case, numbered as run() numbers them."""
    steps = [step for step in case["steps"] if step[0] == "turn"]
    return [(number, line, silent) for number, (_, _, line, silent) in enumerate(steps, 1)]


SILENT = [(case, number) for case in CASES.values() for number, _, silent in spoken(case) if silent]
PLAIN = [case for case in CASES.values() if not any(silent for _, _, silent in spoken(case))]


def trace(values):
    """The /why lines: None drops a line, a list repeats it."""
    lines = []
    for key, value in values.items():
        items = [] if value is None else [value] if isinstance(value, str) else value
        lines.extend(f"  {key}: {item}\n" for item in items)
    return "".join(lines)


def transcript(case, edits, answer_silence):
    """The stdout the lab prints for a case: setup echoes, then each step in order."""
    out = [f"> {line}\n" for line in api["setup_lines"](case)]
    number = 0
    for kind, command, line, silent in case["steps"]:
        if kind == "state":
            out.append(f"> {command}\n")
            continue
        number += 1
        reply = "  (info) no reply\n" if silent and not answer_silence else "Wina: I don't know.\n"
        values = {**CLEAN, **edits.get(number, {})}
        out.append(f"> {command}\n{reply}> /why\n{trace(values)}> /parse {line}\n"
                   "  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n")
    return "".join(out).encode("utf-8")


def run_case(case, edits=None, answer_silence=False):
    """The rows that run() returns for one case, with the engine's stdout simulated."""
    output = subprocess.CompletedProcess([], 0, transcript(case, edits or {}, answer_silence), b"")
    with tempfile.TemporaryDirectory() as folder, mock.patch.object(subprocess, "run", return_value=output):
        return api["run"](case, ENGINE, Path(folder))[1]


def row(rows, number):
    return next(found for found in rows if found["turn"] == number)


def parts(issue):
    return issue.split("; ") if issue else []


class SilentTurns(unittest.TestCase):
    def test_correct_silence_is_observed_and_clean(self):
        self.assertTrue(SILENT)
        for case, number in SILENT:
            with self.subTest(case=case["id"], turn=number):
                found = row(run_case(case), number)
                self.assertEqual((found["issue"], found["evidence"]), ("", "Observed"))

    def test_each_mutated_effect_breaks_silence(self):
        for case, number in SILENT:
            for key, value in MUTANT.items():
                with self.subTest(case=case["id"], turn=number, field=key):
                    found = row(run_case(case, {number: {key: value}}), number)
                    self.assertIn("wrong", found["issue"])

    def test_missing_and_duplicate_fields_are_unobserved(self):
        for case, number in SILENT:
            for key in MUTANT:
                for edit in (None, ["none", "none"]):
                    with self.subTest(case=case["id"], turn=number, field=key, duplicate=edit is not None):
                        found = row(run_case(case, {number: {key: edit}}), number)
                        self.assertEqual(found["evidence"], "Unobserved")
                        self.assertIn(f"Unobserved {key}", found["issue"])

    def test_an_answer_where_silence_was_due_is_reported_with_effects(self):
        for case, number in SILENT:
            with self.subTest(case=case["id"], turn=number):
                clean = row(run_case(case, answer_silence=True), number)
                self.assertEqual(clean["issue"], "answered where silence was due")
            for key, value in MUTANT.items():
                with self.subTest(case=case["id"], turn=number, field=key):
                    found = row(run_case(case, {number: {key: value}}, answer_silence=True), number)
                    items = parts(found["issue"])
                    self.assertEqual(items[0], "answered where silence was due")
                    self.assertTrue(any(item.startswith("wrong") for item in items[1:]), found["issue"])


class PlainTurns(unittest.TestCase):
    def test_a_mutated_effect_is_wrong(self):
        for case in PLAIN:
            for number, _, _ in spoken(case):
                for key, value in MUTANT.items():
                    with self.subTest(case=case["id"], turn=number, field=key):
                        found = row(run_case(case, {number: {key: value}}), number)
                        self.assertIn("wrong", found["issue"])

    def test_a_clean_turn_without_expectations_has_no_issue(self):
        checked = 0
        for case in PLAIN:
            rows = run_case(case)
            for number, _, _ in spoken(case):
                if {kind for kind, _ in case["checks"][number]} <= EFFECT_KINDS:
                    checked += 1
                    with self.subTest(case=case["id"], turn=number):
                        found = row(rows, number)
                        self.assertEqual((found["issue"], found["evidence"]), ("", "Observed"))
        self.assertGreater(checked, 0)

    def test_a_repeated_report_keeps_an_effect_failure(self):
        checked = 0
        for case in PLAIN:
            numbers = [number for number, _, _ in spoken(case)]
            repeated = deepcopy(case)
            repeated["distinct"] = set(numbers)
            for number in numbers[1:]:
                checked += 1
                with self.subTest(case=case["id"], turn=number):
                    found = row(run_case(repeated, {number: {"change": "coins -3"}}), number)
                    self.assertIn("repeated report", parts(found["issue"]))
                    self.assertIn("wrong visitor change", parts(found["issue"]))
        self.assertGreater(checked, 0)


class EveryTurn(unittest.TestCase):
    def test_each_field_set_to_applied_changes_the_row(self):
        misses, checked = [], 0
        for case in CASES.values():
            base = run_case(case)
            for number, _, _ in spoken(case):
                for key in MUTANT:
                    checked += 1
                    mutated = run_case(case, {number: {key: "applied"}})
                    if row(mutated, number)["issue"] == row(base, number)["issue"]:
                        misses.append(f"{case['id']}.{number}.{key}")
        self.assertGreater(checked, 0)
        self.assertEqual(misses, [], f"{len(misses)} of {checked} mutations not caught: {', '.join(misses)}")


if __name__ == "__main__":
    unittest.main()
