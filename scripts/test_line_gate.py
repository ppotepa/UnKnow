"""Controls for scripts/line_gate.py on throwaway repositories. Run with python -I scripts/test_line_gate.py."""

import os
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("line_gate.py")
gate = runpy.run_path(str(SCRIPT))
ENV = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid", "GIT_CONFIG_GLOBAL": os.devnull,
       "GIT_CONFIG_SYSTEM": os.devnull}


def lines(n, ending="\n", last=True):
    return (("x" + ending) * n if last else (("x" + ending) * (n - 1) + "x")).encode()


class LineGate(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = self.tmp.name
        self.git("init", "-q", "-b", "main")
        self.git("config", "core.autocrlf", "false")

    def git(self, *args):
        done = subprocess.run(["git", "-C", self.root, *args], capture_output=True, env=ENV)
        self.assertEqual(done.returncode, 0, done.stderr.decode())
        return done.stdout.decode().strip()

    def put(self, name, data):
        path = Path(self.root, name)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data if isinstance(data, bytes) else data.encode())

    def commit(self, message="c"):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")

    def counts(self, source="commit", rev="HEAD"):
        return gate["measure"](self.root, source, rev if source != "commit" else self.git("rev-parse", rev))[0]

    def report(self, **kw):
        args = dict(root=self.root, source="commit", rev="HEAD", base=None, limit=600)
        args.update(kw)
        return gate["run"](**args)

    def test_the_boundary_counts(self):
        for name, n in (("zero.txt", 0), ("a599.txt", 599), ("a600.txt", 600), ("a601.txt", 601)):
            self.put(name, lines(n))
        self.commit()
        found = self.counts()
        self.assertEqual([found[k] for k in ("zero.txt", "a599.txt", "a600.txt", "a601.txt")], [0, 599, 600, 601])
        self.assertEqual(self.report()["strict"], [("a601.txt", 601)])

    def test_endings_and_the_last_line_without_lf(self):
        self.put("lf.txt", lines(600))
        self.put("crlf.txt", lines(600, "\r\n"))
        self.put("nolf.txt", lines(601, last=False))
        self.put("mixed.txt", b"a\r\nb\nc")
        self.put("blank.txt", b"\n\n\n")
        self.commit()
        found = self.counts()
        self.assertEqual((found["lf.txt"], found["crlf.txt"], found["nolf.txt"], found["mixed.txt"], found["blank.txt"]),
                         (600, 600, 601, 3, 3))

    def test_a_space_and_unicode_in_the_path_and_the_text(self):
        self.put("dir with space/zażółć gęślą.md", ("żółć\n" * 601))
        self.commit()
        self.assertEqual(self.report()["strict"], [("dir with space/zażółć gęślą.md", 601)])

    def test_utf16_is_text_and_other_binary_is_skipped(self):
        self.put("u16.txt", ("a\n" * 602).encode("utf-16"))
        self.put("bom8.md", b"\xef\xbb\xbf" + lines(2))
        self.put("pic.png", b"\x89PNG\0\0\0" + b"\n" * 900)
        self.commit()
        report = self.report()
        self.assertEqual((report["counts"]["u16.txt"], report["counts"]["bom8.md"]), (602, 2))
        self.assertEqual(report["binaries"], ["pic.png"])

    def test_declared_text_that_does_not_decode_is_an_error(self):
        self.put("bad.rs", b"fn main() {}\n\xff\xfe\xfa\n")
        self.commit()
        with self.assertRaises(gate["Failure"]) as caught:
            self.report()
        self.assertIn("bad.rs", str(caught.exception))
        self.put("bad.rs", b"fn main() {\0}\n")
        self.commit()
        with self.assertRaises(gate["Failure"]):
            self.report()

    def test_the_index_and_the_worktree_are_different_sources(self):
        self.put("f.txt", lines(10))
        self.commit()
        self.put("f.txt", lines(700))
        self.git("add", "f.txt")
        self.put("f.txt", lines(5))  # the working tree differs from the index again
        self.put("new.txt", lines(650))  # untracked
        self.assertEqual(self.counts("index")["f.txt"], 700)
        self.assertNotIn("new.txt", self.counts("index"))
        self.assertEqual(self.counts("worktree")["f.txt"], 5)
        self.assertEqual(self.counts("worktree")["new.txt"], 650)
        self.assertEqual(self.counts("commit")["f.txt"], 10)

    def test_ignored_files_and_local_deletions_in_the_worktree(self):
        self.put(".gitignore", "skip.txt\n")
        self.put("gone.txt", lines(700))
        self.commit()
        self.put("skip.txt", lines(900))
        Path(self.root, "gone.txt").unlink()
        found = self.counts("worktree")
        self.assertNotIn("skip.txt", found)
        self.assertNotIn("gone.txt", found)
        self.assertIn("gone.txt", self.counts("commit"))

    def test_migration_new_and_existing_paths(self):
        self.put("old.txt", lines(700))
        self.put("ok.txt", lines(10))
        base = self.commit("base")
        self.put("old.txt", lines(700))
        self.put("ok.txt", lines(601))
        self.put("fresh.txt", lines(601))
        self.put("fresh600.txt", lines(600))
        self.commit("work")
        verdict = self.report(base=base)["migration"]
        self.assertEqual([(p, n, a) for p, n, a, _ in verdict], [("fresh.txt", 601, 600), ("ok.txt", 601, 600)])
        self.put("old.txt", lines(701))
        self.commit("grow")
        self.assertIn(("old.txt", 701, 700, 700), self.report(base=base)["migration"])

    def test_a_rename_counts_against_its_origin(self):
        self.put("big old name.txt", "".join(f"line {i}\n" for i in range(700)))
        base = self.commit("base")
        self.git("mv", "big old name.txt", "ünïcode new name.txt")
        self.commit("rename")
        self.assertEqual(self.report(base=base)["migration"], [])
        self.put("ünïcode new name.txt", "".join(f"line {i}\n" for i in range(701)))
        self.commit("grow")
        self.assertEqual([(p, n, a) for p, n, a, _ in self.report(base=base)["migration"]],
                         [("ünïcode new name.txt", 701, 700)])

    def test_a_bad_base_and_a_base_equal_to_the_commit_are_errors(self):
        head = self.commit_one()
        with self.assertRaises(gate["Failure"]) as caught:
            self.report(base="no-such-ref")
        self.assertIn("not a commit", str(caught.exception))
        with self.assertRaises(gate["Failure"]) as caught:
            self.report(base=head)
        self.assertIn("examined commit", str(caught.exception))
        self.report(base=head, source="worktree")  # the working tree against its own HEAD is a real comparison

    def commit_one(self):
        self.put("a.txt", lines(1))
        return self.commit()

    def test_a_directory_that_is_not_a_checkout_is_blocked_or_an_error(self):
        with tempfile.TemporaryDirectory() as empty:
            with self.assertRaises((gate["Failure"], gate["Blocked"])):
                gate["run"](empty, "commit", "HEAD", None, 600)

    def test_a_missing_object_is_blocked(self):
        self.put("a.txt", lines(3))
        self.commit()
        blob = self.git("rev-parse", "HEAD:a.txt")
        loose = Path(self.root, ".git", "objects", blob[:2], blob[2:])
        os.chmod(loose, 0o666)
        loose.unlink()
        with self.assertRaises(gate["Blocked"]):
            self.report()

    def test_exit_codes_of_the_command_line(self):
        base = self.commit_one()
        self.put("a601.txt", lines(601))
        self.commit()

        def code(*args):
            return subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", self.root, *args],
                                  capture_output=True, text=True, env=ENV)
        self.assertEqual(code().returncode, 0)
        self.assertEqual(code("--mode", "strict").returncode, 1)
        self.assertIn("a601.txt\t601", code().stdout)
        self.assertEqual(code("--mode", "migration", "--base", base).returncode, 1)
        self.assertEqual(code("--mode", "migration").returncode, 2)  # argparse: needs --base
        self.assertEqual(code("--base", "nope").returncode, 2)


if __name__ == "__main__":
    unittest.main()
