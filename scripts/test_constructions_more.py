"""More tests of scripts/constructions.py (B03F, O02.04-O02.07, O07.09): side effects, rollback, negatives, determinism.

Siblings of test_constructions.py, whose fixture helpers they reuse. Every test works on a disposable copy of the
fixture tree; the fixture itself is hashed before and after each test and must not move.
"""
import contextlib
import hashlib
import io
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import test_constructions as base  # noqa: E402
from constructions_kit import draft as drafts  # noqa: E402

run, GRAMMAR, MOD, TESTS, DRAFTS, FAMILIES, BASE = base.run, base.GRAMMAR, base.MOD, base.TESTS, base.DRAFTS, base.FAMILIES, base.BASE


def tree_hash(folder):
    h = hashlib.sha256()
    for p in sorted(Path(folder).rglob("*")):
        if p.is_file():
            h.update(p.relative_to(folder).as_posix().encode() + b"\0" + p.read_bytes() + b"\0")
    return h.hexdigest()


class Disposable(base.WriteCase):
    """Every test leaves the shared fixture tree as it found it (F278: the baseline stays reproducible)."""

    def setUp(self):
        super().setUp()
        self._base_hash = tree_hash(BASE)

    def tearDown(self):
        super().tearDown()
        self.assertEqual(tree_hash(BASE), self._base_hash, "a test wrote into the shared fixture")

    def fill_in(self, root, ident="bread-offer"):
        """The draft `make_draft` writes, in another disposable tree; returns the registered result."""
        old, self.root = self.root, root
        try:
            self.make_draft(ident)
            return run(root, "register", ident)
        finally:
            self.root = old

    def second_checkout(self, name):
        root = Path(tempfile.mkdtemp(prefix=f"constructions-{name}-")) / "checkout"
        self.addCleanup(lambda: shutil.rmtree(root.parent, ignore_errors=True))
        shutil.copytree(BASE, root)
        return root


class CommandsHaveNoSideEffects(Disposable):
    """F270: importing the commands, asking for help and validating write nothing."""

    def scripts_snapshot(self):
        return {p.relative_to(HERE).as_posix(): (p.stat().st_size, p.stat().st_mtime_ns)
                for p in sorted(HERE.rglob("*")) if p.is_file() and "__pycache__" not in p.parts}

    def test_importing_the_modules_prints_and_writes_nothing(self):
        cwd = tempfile.mkdtemp(prefix="constructions-import-")
        self.addCleanup(lambda: shutil.rmtree(cwd, ignore_errors=True))
        before, fixture = self.scripts_snapshot(), self.snapshot()
        code = ("import sys; sys.path.insert(0, sys.argv[1]); import constructions, constructions_kit.draft, "
                "constructions_kit.grammar, constructions_kit.sources")
        done = subprocess.run([sys.executable, "-I", "-B", "-c", code, str(HERE)], cwd=cwd, capture_output=True, text=True, timeout=60)
        self.assertEqual((done.returncode, done.stdout, done.stderr), (0, "", ""))
        self.assertEqual(os.listdir(cwd), [], "the import wrote into the working folder")
        self.assertEqual(before, self.scripts_snapshot(), "the import changed a file of scripts/")
        self.assertEqual(self.changed(fixture), [])

    def test_help_of_every_command_prints_text_and_writes_nothing(self):
        before = self.snapshot()
        for argv in (["--help"], ["context", "--help"], ["validate", "--help"], ["new", "--help"], ["register", "--help"]):
            out = io.StringIO()
            with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as caught:
                run(self.root, *argv)
            self.assertEqual(caught.exception.code, 0, argv)
            self.assertIn("usage:", out.getvalue(), argv)
        self.assertEqual(self.changed(before), [])

    def test_read_only_commands_leave_every_byte_and_time_alone(self):
        before = self.snapshot()
        self.assertEqual(run(self.root, "validate")[0], 0)
        self.assertEqual(run(self.root, "context", "i-see")[0], 0)
        self.assertEqual(run(self.root, "register", "--check")[0], 0)
        self.assertEqual(run(self.root, "context", "ghost")[0], 1)
        self.assertEqual(self.changed(before), [])


class RepeatedGeneration(Disposable):
    """F269, F293: the same draft gives the same bytes in two checkouts; a dry run and a rerun change nothing."""

    def test_the_whole_sequence_in_one_disposable_checkout(self):
        before = self.snapshot()
        code, dry = run(self.root, "new", "bread-offer", "--requires", "simple-statement", "--dry-run")
        self.assertEqual((code, dry["written"]), (0, False))
        self.assertEqual(self.changed(before), [], "the dry run leaves no diff")
        self.make_draft()
        code, first = run(self.root, "register", "bread-offer")
        self.assertEqual((code, first["status"]), (0, "registered"), first)
        after_first = self.snapshot()
        for _ in range(2):
            code, again = run(self.root, "register", "bread-offer")
            self.assertEqual((code, again["status"], again["written"]), (0, "already registered", False))
        self.assertEqual(self.changed(after_first), [], "a repeated registration is a zero diff")
        valid = run(self.root, "validate")[1]
        self.assertEqual((valid["ok"], valid["sources"][0]["constructions"]), (True, 4))
        self.assertEqual(self.read(GRAMMAR).count("construction bread-offer\n"), 1)

    def test_two_checkouts_generate_the_same_bytes(self):
        other = self.second_checkout("other")
        self.assertNotEqual(self.root, other)
        code_a, a = self.fill_in(self.root)
        code_b, b = self.fill_in(other)
        self.assertEqual((code_a, code_b), (0, 0), (a, b))
        self.assertEqual((self.root / GRAMMAR).read_bytes(), (other / GRAMMAR).read_bytes())
        self.assertEqual((self.root / DRAFTS / "bread-offer.txt").read_bytes(), (other / DRAFTS / "bread-offer.txt").read_bytes())
        self.assertEqual((a["construction_digest"], a["lines_added"]), (b["construction_digest"], b["lines_added"]))
        for root in (self.root, other):
            self.assertNotIn(str(root).encode(), (root / GRAMMAR).read_bytes(), "a path leaked into the generated bytes")
            self.assertNotIn(str(root).encode(), (root / DRAFTS / "bread-offer.txt").read_bytes())

    def test_a_crlf_draft_gives_the_same_grammar_bytes_as_an_lf_draft(self):
        other = self.second_checkout("crlf")
        self.fill_in(self.root)
        old, self.root = self.root, other
        try:
            path = self.make_draft()
        finally:
            self.root = old
        path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n").replace(b"\n", b"\r\n"))
        code, out = run(other, "register", "bread-offer")
        self.assertEqual(code, 0, out)
        self.assertEqual((self.root / GRAMMAR).read_bytes(), (other / GRAMMAR).read_bytes())

    def test_the_fixture_tests_stay_discoverable_and_the_registration_is_written_once(self):
        original_mod, original_tests = (BASE / MOD).read_bytes(), (BASE / TESTS).read_bytes()
        self.make_draft(header=(f"affected-tests: {TESTS}",))
        for _ in range(3):
            self.assertEqual(run(self.root, "register", "bread-offer")[0], 0)
            ctx = run(self.root, "context", "simple-statement")[1]
            self.assertIn(TESTS, ctx["affected_tests"], "the expected fixture test is no longer found")
        self.assertEqual((self.root / MOD).read_bytes(), original_mod, "generation never edits the consumer")
        self.assertEqual((self.root / TESTS).read_bytes(), original_tests)
        text = self.read(MOD)
        self.assertEqual((text.count("include_str!"), text.count("pub fn load(")), (1, 1), "registration happens once")
        self.assertEqual(self.read(TESTS).count("#[test]"), 1)
        self.assertIn("fn simple_statement_is_read", self.read(TESTS))
        sources = run(self.root, "validate")[1]["sources"]
        self.assertEqual([(s["path"], s["include_line"]) for s in sources], [(GRAMMAR, 2)])


class MalformedDraftsWriteNothing(Disposable):
    """F269, F293: invalid metadata and malformed bodies are refused with every file, time and byte as it was."""

    def broken_header(self, old, new):
        path = self.make_draft()
        text = path.read_text(encoding="utf-8")
        self.assertEqual(len(re.findall(old, text, re.M)), 1, f"fixture draft has no unique {old!r}")
        path.write_text(re.sub(old, new, text, count=1, flags=re.M), encoding="utf-8")
        return path

    def test_each_wrong_header_key_is_refused_and_named(self):
        cases = (("the id", r"^# id: bread-offer$", "# id: other-one", "id"),
                 ("the digest", r"^# source-digest: .*$", "", "source-digest"),
                 ("the requires", r"^# requires: simple-statement$", "# requires: none", "requires"))
        for name, old, new, word in cases:
            with self.subTest(name):
                path = self.broken_header(old, new)
                out = self.refused("register", "bread-offer")
                headers = [p for p in out["problems"] if p["kind"] == "draft_header"]
                self.assertTrue(headers and any(word in p["message"] for p in headers), out)
                path.unlink()

    def test_an_empty_draft_and_a_draft_that_is_not_text_are_refused_without_a_write(self):
        path = self.make_draft()
        path.write_text("", encoding="utf-8")
        self.assertIn("draft_shape", self.kinds(self.refused("register", "bread-offer")))
        path.write_bytes(b"\xff\xfe construction bread-offer\n")
        before = self.snapshot()
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual((code, out["ok"]), (2, False))
        self.assertIn("cannot read", out["error"])
        self.assertEqual(self.changed(before), [])

    def test_slot_and_production_faults_in_a_draft_are_refused_before_the_grammar_changes(self):
        cases = (("an unknown feature in a slot", "N:a V(fin):L ADV? END", "N:a V(zzz):L ADV? END", "unknown feature zzz"),
                 ("a rule given features", "N:a V(fin):L ADV? END", "Np(base):a END", "rule Np takes no features"),
                 ("a template with the wrong slots", "construction bread-offer\n", "construction bread-offer = statement<base, fin>\n",
                  "takes 1 arguments, not 2"))
        for name, old, new, fragment in cases:
            with self.subTest(name):
                path = self.make_draft()
                path.write_text(path.read_text(encoding="utf-8").replace(old, new, 1), encoding="utf-8")
                out = self.refused("register", "bread-offer")
                compiled = [p for p in out["problems"] if p["kind"] == "compile"]
                self.assertEqual(len(compiled), 1, out)
                self.assertIn(fragment, compiled[0]["message"])
                self.assertIsInstance(compiled[0]["merged_line"], int, "the failing line is named")
                path.unlink()
        self.assertEqual(run(self.root, "validate")[0], 0)

    def test_a_second_block_of_the_same_production_in_a_draft_is_refused(self):
        path = self.make_draft()
        text = path.read_text(encoding="utf-8")
        block = text[text.index("construction bread-offer"):]
        path.write_text(text + "\n" + block, encoding="utf-8")
        self.assertIn("draft_shape", self.kinds(self.refused("register", "bread-offer")))


class InterruptedPublication(Disposable):
    """F271: a crash or a full disk leaves the sources whole; a rerun finishes the same work."""

    def crash_hook(self):
        def crash(tmp, target):
            raise drafts.SimulatedCrash(tmp.name)
        drafts.before_replace = crash
        self.addCleanup(setattr, drafts, "before_replace", None)

    def test_a_crash_while_writing_a_draft_leaves_only_a_temporary_file_and_a_rerun_matches_a_clean_run(self):
        clean = self.second_checkout("clean")
        self.assertEqual(run(clean, "new", "bread-offer", "--requires", "simple-statement")[0], 0)
        before = self.snapshot()
        self.crash_hook()
        with self.assertRaises(drafts.SimulatedCrash):
            run(self.root, "new", "bread-offer", "--requires", "simple-statement")
        self.assertEqual(self.changed(before), [f"{DRAFTS}/bread-offer.txt.bread-offer.tmp"])
        self.assertFalse((self.root / DRAFTS / "bread-offer.txt").exists(), "no half draft under the real name")
        self.assertEqual(run(self.root, "validate")[0], 0)
        self.assertEqual(self.kinds(self.refused("register", "bread-offer")), ["no_draft"])
        drafts.before_replace = None
        self.assertEqual(run(self.root, "new", "bread-offer", "--requires", "simple-statement")[0], 0)
        self.assertEqual((self.root / DRAFTS / "bread-offer.txt").read_bytes(), (clean / DRAFTS / "bread-offer.txt").read_bytes())
        self.assertEqual(sorted(p.name for p in (self.root / DRAFTS).iterdir()), ["bread-offer.txt"], "the stale temporary file is gone")

    def test_a_full_disk_while_writing_a_draft_is_a_tool_error_with_no_file_left(self):
        def full_disk(tmp, target):
            raise OSError("disk full")
        drafts.before_replace = full_disk
        self.addCleanup(setattr, drafts, "before_replace", None)
        before = self.snapshot()
        code, out = run(self.root, "new", "bread-offer")
        self.assertEqual(code, 2, out)
        self.assertIn("disk full", out["error"])
        self.assertEqual(self.changed(before), [])

    def test_a_grammar_changed_after_a_crash_is_never_overwritten_by_the_rerun(self):
        path = self.make_draft()
        draft_bytes = path.read_bytes()
        self.crash_hook()
        with self.assertRaises(drafts.SimulatedCrash):
            run(self.root, "register", "bread-offer")
        drafts.before_replace = None
        self.append_construction("\nconstruction late-arrival\n  seq PRON:S \"see\" END\n  means none\n")
        foreign = (self.root / GRAMMAR).read_bytes()
        out = self.refused("register", "bread-offer")
        self.assertEqual(self.kinds(out), ["stale_source"])
        self.assertEqual((self.root / GRAMMAR).read_bytes(), foreign, "the other change is kept")
        self.assertEqual(path.read_bytes(), draft_bytes, "the draft is kept")
        self.assertEqual((self.root / MOD).read_bytes(), (BASE / MOD).read_bytes())


class SingleMutationsOfTheBaseline(Disposable):
    """F272, F278, O07.09: one valid declaration changed per case; the source line is named; no command writes."""

    MUTATIONS = (  # name, replace-or-append, old, new, the line that must be named, message fragment
        ("a rule declared twice", "append", None, "\nrule Np := N:h\n", "rule Np := N:h", "rule Np is declared twice"),
        ("a template declared twice", "append", None, "\ntemplate statement<VF>\n  seq Np:S END\n  means none\n",
         "template statement<VF>", "template statement is declared twice"),
        ("a class declared twice", "append", None, "\nclasses N\n", "classes N", "class N is declared twice"),
        ("a feature declared twice", "append", None, "\nfeatures fin\n", "features fin", "feature fin is declared twice"),
        ("a slot of an unknown type", "replace", "V(fin):L ADV?", "V(zzz):L ADV?", "seq     N:a V(zzz):L ADV? END", "unknown feature zzz"),
        ("a rule used as a typed slot", "append", None, "\nconstruction typed-rule\n  seq Np(base):S END\n  means none\n",
         "  seq Np(base):S END", "rule Np takes no features"),
        ("too many template arguments", "append", None, "\nconstruction two-slots = statement<base, fin>\n  level A1\n",
         "construction two-slots = statement<base, fin>", "template statement takes 1 arguments, not 2"),
    )

    def line_number(self, text, wanted):
        lines = [" ".join(ln.split()) for ln in text.split("\n")]
        return max(i for i, ln in enumerate(lines, 1) if ln == " ".join(wanted.split()))

    def test_each_mutation_names_its_line_and_no_command_publishes_anything(self):
        original = self.read(GRAMMAR)
        valid = run(self.root, "validate")[1]
        self.assertEqual((valid["problems"], valid["warnings"], valid["sources"][0]["constructions"]), ([], [], 3))
        for name, how, old, new, marker, fragment in self.MUTATIONS:
            with self.subTest(name):
                if how == "append":
                    mutated = original + new
                else:
                    self.assertEqual(original.count(old), 1)
                    mutated = original.replace(old, new)
                self.write(GRAMMAR, mutated)
                before = self.snapshot()
                code, out = run(self.root, "validate")
                self.assertEqual(code, 1, out)
                self.assertEqual(len(out["problems"]), 1, out)
                problem = out["problems"][0]
                self.assertEqual((problem["kind"], problem["source"], problem["line"]), ("compile", GRAMMAR, self.line_number(mutated, marker)))
                self.assertIn(fragment, problem["message"])
                for argv in (("new", "fresh-one"), ("register", "fresh-one"), ("register", "--check", "--index", "missing.json")):
                    code, out = run(self.root, *argv)
                    self.assertIn(code, (1, 2), (name, argv))
                    self.assertFalse(out["ok"], (name, argv))
                self.assertEqual(self.changed(before), [], "a rejected grammar changes no generated output")
                self.write(GRAMMAR, original)
        self.assertEqual(self.read(GRAMMAR), (BASE / GRAMMAR).read_text(encoding="utf-8"), "the baseline is reproduced")
        self.assertEqual(run(self.root, "validate")[0], 0)

    def test_binding_rows_name_their_row_and_header_before_anything_is_registered(self):
        (self.root / FAMILIES).write_text("view Buy family Exchange event Buy\nview Sell family Exchange event Sell\n", encoding="utf-8")
        cases = (("a template of the wrong kind", ("binding: statement Buy Np+Np", "binding: ghost Buy Np+Np"), 2),
                 ("a view that is not declared", ("binding: statement Buy Np+Np", "binding: statement Ghost Np+Np"), 2),
                 ("a duplicate key", ("binding: statement Buy Np+Np", "binding: statement Buy Np+Np"), 2))
        for name, rows, row in cases:
            with self.subTest(name):
                path = self.make_draft(header=rows)
                out = self.refused("register", "bread-offer")
                found = [p for p in out["problems"] if p["kind"] in ("bad_binding", "duplicate_binding")]
                self.assertEqual(len(found), 1, out)
                self.assertEqual((found[0]["row"], found[0]["file"]), (row, "draft header"))
                path.unlink()


class GeneratedReferences(Disposable):
    """F273: every reference the tool gives targets an existing source, and the lists are in one deterministic order."""

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_affected_tests_are_existing_files_in_a_creation_independent_order(self):
        graph = "crates/lingua/src/english/graph"
        for rel in (f"{graph}/zeta.rs", f"{graph}/sub/mid.rs", f"{graph}/alpha.rs", "crates/lingua/target/skip.rs"):
            self.put(rel, "// reads simple-statement\n")
        self.put(f"{graph}/near.rs", "// reads simple-statement-extra only\n")
        first = run(self.root, "context", "simple-statement")[1]["affected_tests"]
        self.assertEqual(first, [f"{graph}/alpha.rs", f"{graph}/tests.rs", f"{graph}/zeta.rs", f"{graph}/sub/mid.rs"])
        self.assertTrue(all((self.root / p).is_file() for p in first), "a reference points at nothing")
        self.assertEqual(run(self.root, "context", "simple-statement")[1]["affected_tests"], first, "the order is stable")

    def test_every_included_source_exists_and_its_include_line_is_the_include(self):
        sources = run(self.root, "validate")[1]["sources"]
        self.assertTrue(sources, "validate reported no source")
        lines = self.read(MOD).split("\n")
        for s in sources:
            self.assertTrue((self.root / s["path"]).is_file(), s)
            self.assertIn("include_str!", lines[s["include_line"] - 1])
        ctx = run(self.root, "context", "i-see")[1]
        self.assertEqual([s["path"] for s in ctx["sources"]], [s["path"] for s in sources])
        self.assertTrue(all(s["present"] for s in ctx["sources"]))

    def test_a_missing_grammar_file_is_reported_with_the_include_line_and_registers_nothing(self):
        (self.root / GRAMMAR).unlink()
        before = self.snapshot()
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        missing = [p for p in out["problems"] if p["kind"] == "invalid_path"]
        self.assertEqual([p["line"] for p in missing], [2], out)
        self.assertEqual(run(self.root, "new", "bread-offer")[0], 2, "no draft is written against a missing grammar")
        self.assertEqual(self.changed(before), [])


if __name__ == "__main__":
    unittest.main()
