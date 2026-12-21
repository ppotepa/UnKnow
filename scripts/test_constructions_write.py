"""Tests of the write half of scripts/constructions.py (ID B03F): drafts (`new`) and registration (`register`).

Every test works on a disposable tree; no test touches the real one. The helpers are in constructions_testkit.py.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_kit import draft as drafts  # noqa: E402
from constructions_testkit import DRAFTS, FAMILIES, GRAMMAR, QUESTIONS_HEADER, QUESTIONS_TXT, TESTS, WriteCase, run  # noqa: E402


class NewDraft(WriteCase):
    def test_a_dry_run_prints_the_draft_and_writes_nothing(self):
        before = self.snapshot()
        code, out = run(self.root, "new", "bread-offer", "--requires", "simple-statement", "--dry-run")
        self.assertEqual(code, 0, out)
        self.assertEqual(self.changed(before), [], "no file is written, changed or made")
        self.assertFalse((self.root / DRAFTS).exists(), "not even the folder")
        self.assertTrue(out["dry_run"] and not out["written"])
        self.assertIn("construction bread-offer\n", out["draft"])
        self.assertIn("# requires: simple-statement\n", out["draft"])
        self.assertEqual(out["source_digest"], run(self.root, "context", "i-see")[1]["input_digest"], "the digest `context` reports")

    def test_new_writes_the_draft_and_nothing_else_and_the_runtime_does_not_see_it(self):
        before = self.snapshot()
        code, out = run(self.root, "new", "bread-offer", "--requires", "simple-statement")
        self.assertEqual(code, 0, out)
        self.assertEqual(self.changed(before), [f"{DRAFTS}/bread-offer.txt"], "only the draft is new: grammar and consumers stay")
        self.assertEqual(self.read(f"{DRAFTS}/bread-offer.txt"), out["draft"])
        code, valid = run(self.root, "validate")
        self.assertEqual((code, valid["sources"][0]["constructions"]), (0, 3), "a draft is not in the active text")
        self.assertEqual(run(self.root, "context", "bread-offer")[0], 1, "it is no registered construction")
        self.assertEqual(run(self.root, "context", "i-see")[1]["state"]["draft"], None)

    def test_new_twice_changes_nothing_and_never_overwrites_an_edited_draft(self):
        run(self.root, "new", "bread-offer")
        before = self.snapshot()
        code, out = run(self.root, "new", "bread-offer")
        self.assertEqual((code, out["status"]), (0, "unchanged"))
        self.assertEqual(self.changed(before), [])
        path = self.root / DRAFTS / "bread-offer.txt"
        path.write_text(path.read_text(encoding="utf-8") + "# my notes\n", encoding="utf-8")
        before = self.snapshot()
        code, out = run(self.root, "new", "bread-offer")
        self.assertEqual((code, self.kinds(out)), (1, ["draft_exists"]))
        self.assertEqual(self.changed(before), [], "the edited draft is kept")

    def test_new_refuses_a_bad_ID_a_duplicate_and_unknown_or_circular_prerequisites_before_writing(self):
        for ident in ("", "../escape", "a b", "x/y", "..", "a.txt"):
            out = self.refused("new", ident)
            self.assertEqual(self.kinds(out), ["invalid_id"], ident)
        self.assertEqual(self.kinds(self.refused("new", "i-see")), ["duplicate_id"])
        out = self.refused("new", "fresh", "--requires", "ghost,simple-statement")
        self.assertEqual(self.kinds(out), ["unknown_parent"])
        self.assertIn("ghost", out["problems"][0]["message"])
        self.assertEqual(self.kinds(self.refused("new", "fresh", "--requires", "fresh")), ["prerequisite_cycle"])
        self.assertFalse((self.root / DRAFTS).exists(), "no refusal made the folder")


class Register(WriteCase):
    def test_a_valid_draft_is_inserted_at_the_end_and_nothing_else_changes(self):
        path = self.make_draft()
        digests = self.digests()
        before_text, before = self.read(GRAMMAR), self.snapshot()
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual(code, 0, out)
        self.assertEqual((out["status"], out["written"]), ("registered", True))
        self.assertEqual(self.changed(before), [GRAMMAR], "the draft, the bundled include and every other file stay")
        self.assertEqual(self.read(GRAMMAR), self.expected_after(before_text, path, "bread-offer"))
        self.assertEqual(self.read(GRAMMAR).split("\n")[out["line"] - 1], "construction bread-offer")
        self.assertEqual(self.digests(), digests, "the constructions that were there are untouched")
        code, valid = run(self.root, "validate")
        self.assertEqual((code, valid["sources"][0]["constructions"]), (0, 4))
        code, ctx = run(self.root, "context", "bread-offer")
        self.assertEqual((code, ctx["prerequisites"], ctx["sample"]), (0, ["simple-statement"], "Do you have flour?"))
        self.assertEqual(ctx["construction_digest"], out["construction_digest"])
        self.assertEqual(ctx["state"]["draft"], f"{DRAFTS}/bread-offer.txt")

    def test_registering_again_gives_a_zero_diff_every_time(self):
        self.make_draft()
        self.assertEqual(run(self.root, "register", "bread-offer")[0], 0)
        before = self.snapshot()
        for _ in range(3):
            code, out = run(self.root, "register", "bread-offer")
            self.assertEqual((code, out["status"], out["written"]), (0, "already registered", False))
        self.assertEqual(self.changed(before), [], "no byte and no modification time moved")
        self.assertEqual(self.read(GRAMMAR).count("construction bread-offer\n"), 1)

    def test_a_draft_that_differs_from_the_registered_block_is_a_duplicate_and_replaces_nothing(self):
        path = self.make_draft()
        self.assertEqual(run(self.root, "register", "bread-offer")[0], 0)
        path.write_text(path.read_text(encoding="utf-8").replace("level   A1", "level   B2"), encoding="utf-8")
        out = self.refused("register", "bread-offer")
        self.assertEqual(self.kinds(out), ["duplicate_id"])

    def test_a_changed_source_digest_refuses_and_a_fresh_one_from_context_accepts(self):
        self.make_draft()
        self.append_construction("\nconstruction other\n  seq PRON:S \"see\" END\n  means none\n")
        out = self.refused("register", "bread-offer")
        self.assertEqual(self.kinds(out), ["stale_source"])
        self.assertNotEqual(out["problems"][0]["expected"], out["problems"][0]["current"])
        fresh = run(self.root, "context", "i-see")[1]["input_digest"]
        self.assertEqual(out["problems"][0]["current"], fresh)
        out = self.refused("register", "bread-offer", "--source-digest", "sha256:0")
        self.assertEqual(self.kinds(out), ["stale_source"])
        code, out = run(self.root, "register", "bread-offer", "--source-digest", fresh)
        self.assertEqual((code, out["status"]), (0, "registered"), out)

    def test_an_interrupted_registration_leaves_the_grammar_whole_and_a_rerun_finishes_it(self):
        path = self.make_draft()
        before_text, before = self.read(GRAMMAR), self.snapshot()

        def crash(tmp, target):
            raise drafts.SimulatedCrash(tmp.name)

        drafts.before_replace = crash
        self.addCleanup(setattr, drafts, "before_replace", None)
        with self.assertRaises(drafts.SimulatedCrash):
            run(self.root, "register", "bread-offer")
        self.assertEqual(self.changed(before), [f"{GRAMMAR}.bread-offer.tmp"], "only the temporary file is new; the grammar was not touched")
        self.assertEqual(self.read(GRAMMAR), before_text)
        self.assertEqual(run(self.root, "validate")[0], 0, "the active text still compiles")
        drafts.before_replace = None
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual((code, out["status"], out["removed_stale_temp"]), (0, "registered", "grammar.txt.bread-offer.tmp"))
        self.assertEqual(self.read(GRAMMAR), self.expected_after(before_text, path, "bread-offer"), "the same result as an undisturbed run")
        self.assertFalse(list((self.root / "languages/en").glob("*.tmp")), "no temporary file is left")

    def test_a_failed_write_is_a_tool_error_that_leaves_neither_a_change_nor_a_temporary_file(self):
        self.make_draft()
        before = self.snapshot()

        def full_disk(tmp, target):
            raise OSError("disk full")

        drafts.before_replace = full_disk
        self.addCleanup(setattr, drafts, "before_replace", None)
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual(code, 2, out)
        self.assertIn("disk full", out["error"])
        self.assertEqual(self.changed(before), [])

    def test_a_crlf_grammar_keeps_its_line_ends(self):
        self.make_draft()
        (self.root / GRAMMAR).write_bytes(self.read(GRAMMAR).replace("\n", "\r\n").encode("utf-8"))
        digest = run(self.root, "context", "i-see")[1]["input_digest"]
        self.assertEqual(run(self.root, "register", "bread-offer", "--source-digest", digest)[0], 0)
        data = (self.root / GRAMMAR).read_bytes()
        self.assertIn(b"construction bread-offer\r\n", data)
        self.assertEqual(data.count(b"\n"), data.count(b"\r\n"), "no bare LF was added to a CRLF file")


class RegisterRefusals(WriteCase):
    def test_an_unknown_prerequisite_is_refused_with_its_ID(self):
        path = self.make_draft()
        path.write_text(path.read_text(encoding="utf-8").replace("requires simple-statement", "requires ghost")
                        .replace("# requires: simple-statement", "# requires: ghost"), encoding="utf-8")
        out = self.refused("register", "bread-offer")
        self.assertIn("unknown_parent", self.kinds(out))
        self.assertTrue(any("ghost" in p["message"] for p in out["problems"]), out)

    def test_a_prerequisite_cycle_is_refused_with_both_IDs(self):
        self.append_construction("\nconstruction old\n  seq N:a END\n  means clause ask\n  requires bread-offer\n")
        self.make_draft(requires="old")
        out = self.refused("register", "bread-offer")
        cycles = [p for p in out["problems"] if p["kind"] == "prerequisite_cycle"]
        self.assertEqual(len(cycles), 1, out)
        self.assertTrue("old" in cycles[0]["message"] and "bread-offer" in cycles[0]["message"], cycles)

    def test_a_draft_with_no_example_or_with_examples_that_disagree_with_its_header_is_refused(self):
        run(self.root, "new", "bread-offer")
        self.assertEqual(self.kinds(self.refused("register", "bread-offer")), ["no_example"], "the placeholder is not a construction")
        self.make_draft("second", header=("accepted: Another line.",))
        self.assertIn("draft_header", self.kinds(self.refused("register", "second")))

    def test_a_draft_that_is_more_than_one_construction_or_names_another_ID_is_refused(self):
        path = self.make_draft()
        path.write_text(path.read_text(encoding="utf-8") + "\nrule Extra := N:h\n", encoding="utf-8")
        self.assertIn("draft_shape", self.kinds(self.refused("register", "bread-offer")))
        other = self.make_draft("renamed")
        other.write_text(other.read_text(encoding="utf-8").replace("construction renamed", "construction i-see-too"), encoding="utf-8")
        self.assertIn("draft_shape", self.kinds(self.refused("register", "renamed")))

    def test_a_draft_that_does_not_compile_is_refused_with_the_compiler_message(self):
        path = self.make_draft()
        path.write_text(path.read_text(encoding="utf-8").replace("N:a V(fin):L ADV? END", "Zork END"), encoding="utf-8")
        out = self.refused("register", "bread-offer")
        self.assertEqual(self.kinds(out), ["compile"])
        self.assertIn("unknown symbol Zork", out["problems"][0]["message"])

    def test_a_missing_draft_a_bad_ID_and_a_path_outside_the_root_are_refused(self):
        self.assertEqual(self.kinds(self.refused("register", "ghost")), ["no_draft"])
        self.assertEqual(self.kinds(self.refused("register", "../grammar")), ["invalid_id"])
        for test in ("crates/missing/tests.rs", "../outside.rs"):
            path = self.make_draft(header=(f"affected-tests: {test}",))
            self.assertIn("invalid_path", self.kinds(self.refused("register", "bread-offer")), test)
            path.unlink()
        self.make_draft(header=(f"affected-tests: {TESTS}",))
        self.assertEqual(run(self.root, "register", "bread-offer")[0], 0, "an existing test file is a valid path")

    def test_binding_rows_are_checked_for_shape_template_view_and_duplicates(self):
        (self.root / FAMILIES).write_text("view Buy family Exchange event Buy agent=buyer\nview Sell family Exchange event Sell\n", encoding="utf-8")
        for row, kind in (("statement", "bad_binding"), ("ghost-template Buy Pat", "bad_binding"), ("statement Ghost Pat", "bad_binding"),
                          ("statement Buy a/b", "bad_binding")):
            path = self.make_draft(header=(f"binding: {row}",))
            self.assertIn(kind, self.kinds(self.refused("register", "bread-offer")), row)
            path.unlink()
        self.make_draft(header=("binding: statement Buy Np+Np", "binding: statement Buy Np+Np"))
        out = self.refused("register", "bread-offer")
        self.assertEqual(self.kinds(out), ["duplicate_binding"])
        self.assertIn("1 and 2", out["problems"][0]["message"], "the conflicting rows")
        (self.root / DRAFTS / "bread-offer.txt").unlink()
        self.make_draft(header=("binding: statement Buy Np+Np", "binding: statement Sell Np+Np"))
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual(code, 0, out)

    def test_binding_rows_without_a_families_file_are_accepted_with_a_note(self):
        self.make_draft(header=("binding: statement Buy Np+Np",))
        code, out = run(self.root, "register", "bread-offer")
        self.assertEqual(code, 0, out)
        self.assertTrue(any("views not checked" in n for n in out["notes"]), out)


class RegisterAcrossGroups(WriteCase):
    """`register` refuses an ID that another grammar group already has, and changes nothing (review S2-13)."""

    def test_register_refuses_an_ID_that_another_grammar_group_has_and_changes_nothing(self):
        self.add_questions_group()
        self.make_draft("bread-offer")
        self.put(QUESTIONS_TXT, QUESTIONS_HEADER + "construction bread-offer\n  seq PRON:S END\n  means none\n  example Me.\n")
        out = self.refused("register", "bread-offer")
        self.assertIn("duplicate_id", self.kinds(out), out)


if __name__ == "__main__":
    unittest.main()
