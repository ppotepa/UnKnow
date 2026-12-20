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

    def merge_conflict(self, ours, theirs, base=None):
        """Merge two branches that change the same path; each side is bytes, None means 'deleted'. Leaves a conflict."""
        if base is not None:
            self.put("c.txt", base)
        self.put("keep.txt", lines(1))
        self.commit("base")
        self.git("checkout", "-q", "-b", "other")
        self.change("c.txt", theirs)
        self.commit("theirs")
        self.git("checkout", "-q", "main")
        self.change("c.txt", ours)
        self.commit("ours")
        done = subprocess.run(["git", "-C", self.root, "merge", "other"], capture_output=True, env=ENV)
        self.assertNotEqual(done.returncode, 0, "the merge was expected to conflict")

    def change(self, name, data):
        if data is None:
            Path(self.root, name).unlink()
        else:
            self.put(name, data)

    def cli(self, *args):
        return subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", self.root, *args],
                              capture_output=True, text=True, env=ENV)

    def test_stages_1_2_3_block_the_index_and_the_worktree(self):
        self.merge_conflict(lines(601), lines(2), base=lines(1))
        for source in ("index", "worktree"):
            with self.assertRaises(gate["Conflict"]) as caught:
                self.report(source=source)
            self.assertEqual(caught.exception.found, [("c.txt", [1, 2, 3])])
            self.assertIsInstance(caught.exception, gate["Blocked"])
        for mode in ("report", "strict"):
            done = self.cli("--source", "index", "--mode", mode)
            self.assertEqual(done.returncode, 2, mode)
            self.assertIn("BLOCKED: unresolved conflict c.txt (stages 1,2,3)", done.stderr)
        self.assertEqual(self.cli("--source", "worktree").returncode, 2)

    def test_add_add_has_stages_2_and_3(self):
        self.merge_conflict(lines(601), lines(2))
        with self.assertRaises(gate["Conflict"]) as caught:
            self.report(source="index")
        self.assertEqual(caught.exception.found, [("c.txt", [2, 3])])
        self.assertIn("(stages 2,3)", self.cli("--source", "worktree").stderr)

    def test_modify_delete_has_stages_1_and_2(self):
        self.merge_conflict(lines(601), None, base=lines(1))
        with self.assertRaises(gate["Conflict"]) as caught:
            self.report(source="index")
        self.assertEqual(caught.exception.found, [("c.txt", [1, 2])])
        self.assertEqual(self.cli("--source", "index").returncode, 2)

    def test_a_commit_is_measured_during_a_conflict(self):
        self.merge_conflict(lines(601), lines(2), base=lines(1))
        self.assertEqual(self.report()["counts"]["c.txt"], 601)  # HEAD
        self.assertEqual(self.report(rev="other")["counts"]["c.txt"], 2)
        self.assertEqual(self.cli("--rev", "HEAD", "--mode", "strict").returncode, 1)  # the real verdict, not BLOCKED

    def test_a_resolved_index_passes_and_a_plain_deletion_is_no_conflict(self):
        self.merge_conflict(lines(601), lines(2), base=lines(1))
        self.put("c.txt", lines(7))
        self.git("add", "c.txt")
        for source in ("index", "worktree"):
            self.assertEqual(self.counts(source)["c.txt"], 7)
        self.assertEqual(self.cli("--source", "index", "--mode", "strict").returncode, 0)
        self.git("rm", "-q", "keep.txt")
        self.assertNotIn("keep.txt", self.counts("index"))
        self.assertEqual(self.cli("--source", "index", "--mode", "strict").returncode, 0)

    def test_conflicts_of_several_paths_are_all_named_in_order(self):
        self.put("b.txt", lines(1))
        self.put("a.txt", lines(1))
        self.commit("base")
        self.git("checkout", "-q", "-b", "other")
        self.put("b.txt", lines(2))
        self.put("a.txt", lines(2))
        self.commit("theirs")
        self.git("checkout", "-q", "main")
        self.put("b.txt", lines(3))
        self.put("a.txt", lines(3))
        self.commit("ours")
        subprocess.run(["git", "-C", self.root, "merge", "other"], capture_output=True, env=ENV)
        done = self.cli("--source", "index")
        self.assertEqual(done.returncode, 2)
        found = [line for line in done.stderr.splitlines() if "unresolved conflict" in line]
        self.assertEqual([line.split()[4] for line in found], ["a.txt", "b.txt"])

    def test_utf16_and_crlf_still_count_in_the_index_and_the_worktree(self):
        self.put("u16.txt", b"\xff\xfe" + "".join("x\n" for _ in range(3)).encode("utf-16-le"))
        self.put("crlf.txt", lines(4, "\r\n"))
        self.git("add", "-A")
        for source in ("index", "worktree"):
            found = self.counts(source)
            self.assertEqual((found["u16.txt"], found["crlf.txt"]), (3, 4))

    def test_a_tool_error_is_exit_2_in_report_mode_too(self):
        self.commit_one()
        self.assertEqual(self.cli("--mode", "report", "--base", "nope").returncode, 2)
        self.assertEqual(self.cli("--source", "worktree", "--mode", "report", "--base", "nope").returncode, 2)
        with tempfile.TemporaryDirectory() as empty:
            done = subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", empty, "--source", "index"],
                                  capture_output=True, text=True, env=ENV)
            self.assertEqual(done.returncode, 2)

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


    # The checked Rust verdict (--mode rust) over the same run() result: no second counter, exit 2 is never green.
    def rust(self, *args):
        return self.cli("--mode", "rust", *args)

    def test_599_600_and_601_lines_give_the_opposite_verdicts(self):
        self.put("src/a599.rs", lines(599))
        self.put("src/a600.rs", lines(600))
        self.commit()
        done = self.rust()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("rust verdict: 2 .rs files, 0 over 600 lines", done.stdout)
        self.put("src/a601.rs", lines(601))
        self.commit()
        done = self.rust()
        self.assertEqual(done.returncode, 1)
        self.assertIn("RUST OVER LIMIT src/a601.rs\t601", done.stdout)
        self.assertNotIn("a600.rs\t", done.stdout.split("rust verdict")[1])
        self.assertEqual(gate["rust_rows"](self.report()), [("src/a601.rs", 601)])

    def test_the_verdict_reads_the_strict_rows_of_the_run_and_only_rust_paths(self):
        self.put("big.txt", lines(900))
        self.put("src/BIG.RS", lines(601))
        self.put("src/ok.rs", lines(3))
        self.commit()
        report = self.report()
        self.assertEqual(gate["rust_rows"](report), [("src/BIG.RS", 601)])
        self.assertEqual(gate["rust_files"](report), 2)
        self.assertEqual(report["strict"], [("big.txt", 900), ("src/BIG.RS", 601)])

    def test_a_missing_final_newline_counts_the_last_line(self):
        self.put("src/exact.rs", lines(600, last=False))  # 599 LF plus a last line without one
        self.commit()
        self.assertEqual(self.rust().returncode, 0)
        self.assertEqual(self.counts()["src/exact.rs"], 600)
        self.put("src/over.rs", lines(601, last=False))
        self.commit()
        self.assertEqual(self.counts()["src/over.rs"], 601)
        self.assertEqual(self.rust().returncode, 1)

    def test_crlf_counts_once_per_line(self):
        self.put("src/exact.rs", lines(600, "\r\n"))
        self.commit()
        self.assertEqual(self.rust().returncode, 0)
        self.put("src/over.rs", lines(601, "\r\n"))
        self.commit()
        done = self.rust()
        self.assertEqual(done.returncode, 1)
        self.assertIn("src/over.rs\t601", done.stdout)

    def test_a_moved_rust_file_keeps_its_lines_and_the_migration_allowance_does_not_waive_it(self):
        self.put("src/old_name.rs", "".join(f"let a{i} = {i};\n" for i in range(700)))
        self.put("src/small.rs", lines(2))
        base = self.commit("base")
        self.git("mv", "src/old_name.rs", "src/new_name.rs")
        self.commit("move")
        migration = self.cli("--mode", "migration", "--base", base)
        self.assertEqual(migration.returncode, 0, migration.stdout)  # the legacy allowance covers the rename
        done = self.rust("--base", base)
        self.assertEqual(done.returncode, 1)  # but the Rust verdict has no allowance
        self.assertIn("RUST OVER LIMIT src/new_name.rs\t700", done.stdout)
        self.assertNotIn("old_name.rs\t", done.stdout)

    def test_a_new_untracked_rust_file_is_seen_by_the_worktree_and_not_by_the_index(self):
        self.put("src/tracked.rs", lines(5))
        self.commit()
        self.put("src/untracked.rs", lines(601))
        done = self.rust("--source", "worktree")
        self.assertEqual(done.returncode, 1)
        self.assertIn("src/untracked.rs\t601", done.stdout)
        self.assertEqual(self.rust("--source", "index").returncode, 0)  # not in the index, so not in that source
        self.assertEqual(self.rust().returncode, 0)  # nor in the commit

    def test_mixed_legacy_text_debt_cannot_hide_or_cause_a_rust_verdict(self):
        self.put("docs/legacy.txt", lines(900))
        self.put("src/legacy.rs", lines(650))
        self.put("src/fine.rs", lines(10))
        base = self.commit("base")
        self.put("src/touched.rs", lines(1))
        self.commit("work")
        # unchanged text debt: migration is green and the Rust verdict only names the Rust file
        self.assertEqual(self.cli("--mode", "migration", "--base", base).returncode, 0)
        done = self.rust("--base", base)
        self.assertEqual(done.returncode, 1)
        self.assertIn("src/legacy.rs\t650", done.stdout)
        self.assertEqual([r for r in done.stdout.splitlines() if "RUST OVER" in r], ["  RUST OVER LIMIT src/legacy.rs\t650\tlimit 600"])
        # the Rust file gets fixed, the text debt stays: Rust is green although the strict report still lists the text
        self.put("src/legacy.rs", lines(600))
        self.commit("split")
        done = self.rust("--base", base)
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn("docs/legacy.txt\t900", done.stdout)
        # growth of the text debt fails the migration mode only
        self.put("docs/legacy.txt", lines(901))
        self.commit("grow")
        self.assertEqual(self.rust("--base", base).returncode, 0)
        self.assertEqual(self.cli("--mode", "migration", "--base", base).returncode, 1)

    def test_a_tool_error_or_a_missing_rust_enumeration_is_exit_2_never_green(self):
        self.put("docs/only.txt", lines(3))
        self.commit()
        done = self.rust()
        self.assertEqual(done.returncode, 2)  # no .rs file: a verdict over nothing is BLOCKED, not green
        self.assertIn("no .rs file was enumerated", done.stderr)
        self.put("src/a.rs", lines(3))
        self.commit()
        self.assertEqual(self.rust().returncode, 0)
        self.assertEqual(self.rust("--base", "no-such-ref").returncode, 2)
        self.put("src/bad.rs", b"fn main() {}\n\xff\xfe\xfa\n")
        self.commit()
        done = self.rust()
        self.assertEqual(done.returncode, 2)
        self.assertIn("bad.rs", done.stderr)
        with tempfile.TemporaryDirectory() as empty:
            done = subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", empty, "--mode", "rust", "--source", "worktree"],
                                  capture_output=True, text=True, env=ENV)
            self.assertEqual(done.returncode, 2)

    def test_an_unresolved_conflict_blocks_the_rust_verdict(self):
        self.put("c.rs", lines(1))
        self.put("keep.rs", lines(2))
        self.commit("base")
        self.git("checkout", "-q", "-b", "other")
        self.put("c.rs", lines(2))
        self.commit("theirs")
        self.git("checkout", "-q", "main")
        self.put("c.rs", lines(601))
        self.commit("ours")
        subprocess.run(["git", "-C", self.root, "merge", "other"], capture_output=True, env=ENV)
        done = self.rust("--source", "index")
        self.assertEqual(done.returncode, 2)
        self.assertIn("unresolved conflict c.rs", done.stderr)
        self.assertEqual(self.rust("--source", "worktree").returncode, 2)
        self.assertEqual(self.rust("--rev", "HEAD").returncode, 1)  # the commit itself is still measurable

    def test_report_mode_still_exits_0_over_the_limit_and_prints_the_rust_verdict(self):
        self.put("src/a.rs", lines(601))
        self.commit()
        done = self.cli()
        self.assertEqual(done.returncode, 0)
        self.assertIn("src/a.rs\t601", done.stdout)
        self.assertIn("rust verdict: 1 .rs files, 1 over 600 lines", done.stdout)


    def test_the_boundary_holds_for_every_ending_and_final_newline_in_every_source(self):
        cases = []
        for n in (599, 600, 601):
            for ending in ("\n", "\r\n"):
                for last in (True, False):
                    name = f"src/m{n}_{'crlf' if ending == chr(13) + chr(10) else 'lf'}_{'nl' if last else 'bare'}.rs"
                    cases.append((name, n, n > 600))
                    self.put(name, lines(n, ending, last))
        self.assertEqual(len(cases), 12)
        for source in ("worktree",):  # untracked: only the worktree sees them
            found = {path: count for path, count in self.report(source=source)["counts"].items()}
            for name, n, _ in cases:
                self.assertEqual(found[name], n, name)
        self.commit()
        for source, args in (("commit", ()), ("index", ("--source", "index")), ("worktree", ("--source", "worktree"))):
            report = self.report(source=source)
            self.assertEqual([p for p, _ in report["strict"]], sorted(name for name, _, over in cases if over), source)
            self.assertEqual(sorted(gate["rust_rows"](report)), sorted((name, 601) for name, _, over in cases if over), source)
            self.assertEqual(self.rust(*args).returncode, 1, source)
        self.git("rm", "-q", *[name for name, _, over in cases if over])
        self.commit("trim")
        for args in ((), ("--source", "index"), ("--source", "worktree")):
            done = self.rust(*args)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("rust verdict: 6 .rs files, 0 over 600 lines", done.stdout)

    def test_a_new_path_over_the_limit_fails_both_verdicts_while_a_moved_one_keeps_only_its_text_allowance(self):
        self.put("src/seed.rs", lines(3))
        self.put("docs/old.md", lines(700))
        base = self.commit("base")
        self.git("mv", "docs/old.md", "docs/new.md")
        self.put("src/fresh.rs", lines(601, "\r\n", False))  # a new, untracked path, CRLF, no final newline
        done = self.cli("--source", "worktree", "--mode", "migration", "--base", base)
        self.assertEqual(done.returncode, 1)
        self.assertIn("src/fresh.rs\t601\tallowed 600\tbase new", done.stdout)
        self.assertNotIn("docs/new.md\t700\tallowed", done.stdout.split("migration against")[1])  # the move keeps 700
        done = self.rust("--source", "worktree", "--base", base)
        self.assertEqual(done.returncode, 1)
        self.assertEqual([r for r in done.stdout.splitlines() if "RUST OVER" in r], ["  RUST OVER LIMIT src/fresh.rs\t601\tlimit 600"])
        self.put("src/fresh.rs", lines(600, "\r\n", False))
        self.assertEqual(self.rust("--source", "worktree", "--base", base).returncode, 0)
        self.assertEqual(self.cli("--source", "worktree", "--mode", "migration", "--base", base).returncode, 0)


if __name__ == "__main__":
    unittest.main()
