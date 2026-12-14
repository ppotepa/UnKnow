import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import compare_runs


WORLD = "e1de0e285041d94d"
STATE = "13ae905c28be1e87"


class CompareRunsTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.out = self.root / "out"
        self.args = []
        for variant in ("reference", "candidate"):
            folder = self.root / variant
            folder.mkdir()
            exe = folder / "headless.exe"
            exe.write_bytes(variant.encode())
            (folder / "trace.exe").write_bytes(b"trace")
            self.args.extend((f"--{variant}", str(exe)))
        self.args.extend(("--out", str(self.out), "--days", "1", "--people", "16", "--size", "44", "--count", "2", "--repeat", "2"))

    def fake_capture(self, command, folder, label):
        status = 0
        if label == "export":
            seed = command[command.index("--seed") + 1]
            assert ("--retain-log" in command) == (folder.parent.name == "reference")
            (folder / "chronicle.log").write_text(
                f"#0 d60 06:00 - RUN seed:{seed} size:44 people:16 days:1 headless build:{WORLD}\n"
                f"#1 d61 06:00 - END hash:{STATE} events:2\n", encoding="utf-8"
            )
            (folder / "town.choices").write_bytes(b"TOWN-CHOICE-1|mock\n")
            stdout = f"world Harbour seed {seed} hash {WORLD}\nstate hash {STATE}\n"
            if folder.parent.name == "candidate":
                if self.issue == "choices":
                    (folder / "town.choices").write_bytes(b"TOWN-CHOICE-1|diff\n")
                if self.issue == "truncated":
                    (folder / "chronicle.log").write_text(
                        f"#0 d60 06:00 - RUN seed:{seed} size:44 people:16 days:1 headless build:{WORLD}\n", encoding="utf-8"
                    )
                    (folder / "town.choices").write_bytes(b"")
                if self.issue == "empty":
                    (folder / "town.choices").write_bytes(b"")
                if self.issue == "exit":
                    status = 1
        elif label == "trace":
            assert command[-2:] == ["complete", "chronicle.log"]
            stdout = "2 events, 0 faults\n"
        else:
            assert command[-2:] == ["--verify-record", "town.choices"]
            stdout = "verified town choices: 1\n"
        (folder / f"{label}.stdout").write_text(stdout, encoding="utf-8")
        (folder / f"{label}.stderr").write_bytes(b"")
        return {"seconds": 0.1, "command": command, "returncode": status}

    def run_case(self, issue=None):
        self.issue = issue
        with patch.object(compare_runs, "capture", self.fake_capture), contextlib.redirect_stdout(io.StringIO()):
            status = compare_runs.main(self.args)
        manifest = json.loads((self.out / "comparison.json").read_text(encoding="utf-8"))
        return status, manifest

    def test_equal_runs_record_both_orders_and_timing_phases(self):
        status, result = self.run_case()
        self.assertEqual(status, 0)
        self.assertEqual(result["status"], "equal")
        self.assertEqual([trial["order"] for trial in result["trials"]], [["reference", "candidate"], ["candidate", "reference"]])
        self.assertEqual(result["failures"], [])
        self.assertRegex(result["tools"]["reference"]["headless_sha256"], r"^[0-9a-f]{64}$")
        self.assertIn("simulation_export_seconds", result["medians_seconds"]["reference"])
        self.assertIn("validation_seconds", result["medians_seconds"]["reference"])

    def test_differing_choice_bytes_fail_despite_matching_state_and_validator_exit(self):
        status, result = self.run_case("choices")
        self.assertEqual(status, 1)
        self.assertEqual(result["status"], "different_or_invalid")
        self.assertTrue(all("town.choices differs at byte" in item["message"] for item in result["failures"]))

    def test_incomplete_chronicle_and_empty_sample_fail(self):
        status, result = self.run_case("truncated")
        self.assertEqual(status, 1)
        messages = {item["message"] for item in result["failures"]}
        self.assertIn("missing final END record", messages)
        self.assertIn("empty town choice sample", messages)

    def test_nonzero_process_exit_fails_even_with_complete_files(self):
        status, result = self.run_case("exit")
        self.assertEqual(status, 1)
        self.assertIn("headless export failed", {item["message"] for item in result["failures"]})

    def test_existing_output_directory_is_preserved(self):
        self.out.mkdir()
        marker = self.out / "comparison.json"
        marker.write_bytes(b"existing")
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(compare_runs.main(self.args), 2)
        self.assertEqual(marker.read_bytes(), b"existing")

    def test_invalid_bounds_and_overflow_are_rejected(self):
        for extra in (("--count", "0"), ("--size", "129"), ("--first", str(compare_runs.U64))):
            with self.subTest(extra=extra), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as caught:
                compare_runs.arguments(self.args + list(extra))
            self.assertEqual(caught.exception.code, 2)
        self.assertFalse(self.out.exists())


if __name__ == "__main__":
    unittest.main()
