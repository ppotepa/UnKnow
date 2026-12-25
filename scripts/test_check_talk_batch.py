"""The one-process way of check-talk.py with a simulated engine. Run with python -I scripts/test_check_talk_batch.py."""

from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest
from unittest import mock


api = runpy.run_path(str(Path(__file__).with_name("check_talk_batch.py")))


def write_script(case, out):
    path = out / f"{case['id']}.chat"
    path.write_bytes(b"Hello.\n")
    return path


def batch_engine(said):
    """subprocess.run for `chat --batch DIR`: writes NAME.out and batch.tsv for `said`, name to (code, bytes)."""
    def ran(command, **_):
        folder = Path(command[3])
        for name, (_, text) in said.items():
            (folder / f"{name}.out").write_bytes(text)
        rows = "".join(f"{name}\t{code}\t1\n" for name, (code, _) in said.items())
        (folder / "batch.tsv").write_text(rows, encoding="utf-8")
        return subprocess.CompletedProcess(command, 0, b"", b"")
    return ran


class Batch(unittest.TestCase):
    def test_the_sample_is_the_same_in_any_order_and_bounded(self):
        names = [f"basic-{n}" for n in range(30)]
        self.assertEqual(api["sample_names"](names, 5), api["sample_names"](names[::-1], 5))
        self.assertEqual(len(api["sample_names"](names, 5)), 5)
        self.assertEqual(sorted(api["sample_names"](names, 99)), sorted(names))

    def test_each_talk_gets_what_its_own_process_would_have_given(self):
        said = {"a": (0, b"> Hello.\n"), "b": (1, b"error: no\n")}
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            with mock.patch.object(subprocess, "run", batch_engine(said)):
                played = api["play_batch"]([{"id": "a"}, {"id": "b"}], "engine", out, 2, write_script)
            self.assertEqual({k: (v.returncode, v.stdout) for k, v in played.items()}, said)
            self.assertFalse((out / "a.out").exists())

    def test_a_talk_that_differs_alone_is_named(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            for name in ("a", "b"):
                write_script({"id": name}, out)
            played = {n: subprocess.CompletedProcess([], 0, b"same\n", b"") for n in ("a", "b")}

            def alone(command, **_):
                text = b"other\n" if command[3].stem == "b" else b"same\n"
                return subprocess.CompletedProcess(command, 0, text, b"")

            with mock.patch.object(subprocess, "run", alone):
                self.assertEqual(api["verify"](["a", "b"], played, "engine", out, 2), ["b"])


if __name__ == "__main__":
    unittest.main()
