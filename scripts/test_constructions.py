"""Tests of scripts/constructions.py on disposable copies of a small fixture grammar (ID B03F, read and write halves)."""
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import constructions  # noqa: E402
from constructions_kit import draft as drafts  # noqa: E402
from constructions_kit import sources as sources_kit  # noqa: E402

BASE = HERE / "fixtures" / "constructions" / "base"
GRAMMAR = "languages/en/grammar.txt"
MOD = "crates/lingua/src/english/graph/mod.rs"
TESTS = "crates/lingua/src/english/graph/tests.rs"


def run(root, *args):
    out = io.StringIO()
    code = constructions.main(["--root", str(root), *args], out=out)
    return code, json.loads(out.getvalue())


class FixtureCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name) / "repo"
        shutil.copytree(BASE, self.root)

    def tearDown(self):
        self._tmp.cleanup()

    def read(self, rel):
        return (self.root / rel).read_text(encoding="utf-8")

    def write(self, rel, text):
        (self.root / rel).write_text(text, encoding="utf-8")

    def edit(self, rel, old, new):
        text = self.read(rel)
        self.assertEqual(text.count(old), 1, f"fixture text is not unique: {old!r}")
        self.write(rel, text.replace(old, new))

    def append_construction(self, text):
        self.write(GRAMMAR, self.read(GRAMMAR) + text)

    def digests(self):
        return {ident: run(self.root, "context", ident)[1]["construction_digest"]
                for ident in ("i-see", "simple-statement", "ask-about-bread")}

    def messages(self, out):
        return [p["message"] for p in out["problems"]]


class ValidGrammar(FixtureCase):
    def test_the_valid_fixture_grammar_passes_validate_with_three_constructions(self):
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0)
        self.assertTrue(out["ok"])
        self.assertEqual(out["problems"], [])
        chart = out["sources"][0]
        self.assertEqual(chart["constructions"], 3, "the chart source must count its constructions")

    def test_context_shows_the_template_substituted_and_the_sample(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertEqual(out["construction"]["template"], "statement")
        self.assertEqual(out["construction"]["seq"], "Np:S V(base):L END", "the template's arguments must be substituted")
        self.assertEqual(out["sample"], "He eats bread.")
        self.assertIsNotNone(out["construction"]["line"])

    def test_context_lists_the_prerequisite_a_construction_requires(self):
        code, out = run(self.root, "context", "ask-about-bread")
        self.assertEqual(code, 0)
        self.assertEqual(out["prerequisites"], ["simple-statement"])
        self.assertEqual(out["state"]["registered"], True)

    def test_context_names_the_test_file_that_mentions_the_construction(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertIn(TESTS, out["affected_tests"], "the test file naming the construction must be listed")

    def test_context_reports_the_lab_override_line_of_load(self):
        _, out = run(self.root, "context", "simple-statement")
        self.assertEqual(out["lab_override"]["path"], MOD)
        self.assertEqual(out["lab_override"]["function"], "load")
        self.assertIsNotNone(out["lab_override"]["line"], "the line of load must be found")

    def test_a_comment_changes_the_input_digest_but_not_the_construction_digest(self):
        before_input = run(self.root, "context", "i-see")[1]["input_digest"]
        before_construction = self.digests()["i-see"]
        self.edit(GRAMMAR, "construction i-see\n", "construction i-see\n  # a note\n")
        after = run(self.root, "context", "i-see")[1]
        self.assertNotEqual(after["input_digest"], before_input, "the input digest covers the raw text")
        self.assertEqual(after["construction_digest"], before_construction, "comments are not part of a construction")

    def test_crlf_line_endings_keep_the_input_digest(self):
        before = run(self.root, "context", "i-see")[1]["input_digest"]
        text = self.read(GRAMMAR)
        (self.root / GRAMMAR).write_bytes(text.replace("\n", "\r\n").encode("utf-8"))
        self.assertEqual(run(self.root, "context", "i-see")[1]["input_digest"], before)

    def test_eight_optional_items_are_within_the_sequence_limit(self):
        seq = " ".join(["ADV?"] * 8 + ["END"])
        self.append_construction(f"\nconstruction eight-optional\n  seq {seq}\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["sources"][0]["constructions"], 4, "the added construction must be counted")


class Rejections(FixtureCase):
    def test_a_duplicate_construction_ID_is_rejected(self):
        self.append_construction("\nconstruction i-see\n  seq PRON:S END\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("i-see is declared twice" in m for m in self.messages(out)), out)

    def test_an_unknown_parent_in_requires_is_rejected(self):
        self.edit(GRAMMAR, "requires simple-statement", "requires ghost")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        kinds = [p["kind"] for p in out["problems"]]
        self.assertIn("unknown_parent", kinds)
        self.assertTrue(any("ghost" in m for m in self.messages(out)))

    def test_a_prerequisite_cycle_is_rejected_with_its_IDs(self):
        self.append_construction(
            "\nconstruction cyc-a\n  seq N:a END\n  means clause ask\n  requires cyc-b\n"
            "\nconstruction cyc-b\n  seq N:a END\n  means clause ask\n  requires cyc-a\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        cycles = [p for p in out["problems"] if p["kind"] == "prerequisite_cycle"]
        self.assertEqual(len(cycles), 1, "the cycle must be reported once")
        self.assertIn("cyc-a", cycles[0]["message"])
        self.assertIn("cyc-b", cycles[0]["message"])

    def test_an_unknown_template_is_rejected(self):
        self.append_construction("\nconstruction bad = nothing<base>\n  level A1\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("unknown template nothing" in m for m in self.messages(out)), out)

    def test_an_unknown_symbol_is_rejected(self):
        self.append_construction("\nconstruction bad-symbol\n  seq Zork END\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("unknown symbol Zork" in m for m in self.messages(out)), out)

    def test_a_sequence_that_can_be_empty_is_rejected(self):
        self.append_construction("\nconstruction empty-one\n  seq ADV?\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("a sequence is empty" in m for m in self.messages(out)), out)

    def test_nine_optional_items_exceed_the_sequence_limit(self):
        seq = " ".join(["ADV?"] * 9 + ["END"])
        self.append_construction(f"\nconstruction nine-optional\n  seq {seq}\n  means none\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("more than 256 sequences" in m for m in self.messages(out)), out)

    def test_an_include_outside_the_root_is_an_invalid_path(self):
        self.edit(MOD, '"../../../../../languages/en/grammar.txt"', '"../../../../../../outside/grammar.txt"')
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertIn("invalid_path", [p["kind"] for p in out["problems"]])
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 1, "context must report the invalid path instead of a crash")
        self.assertIn("invalid_path", [p["kind"] for p in out["problems"]])

    def test_an_unknown_ID_exits_one_with_a_JSON_error(self):
        code, out = run(self.root, "context", "ghost")
        self.assertEqual(code, 1)
        self.assertFalse(out["ok"])
        self.assertIn("ghost", out["error"])

    def test_a_missing_bundled_consumer_file_is_a_tool_error(self):
        (self.root / MOD).unlink()
        code, out = run(self.root, "validate")
        self.assertEqual(code, 2)
        self.assertFalse(out["ok"])


class Drift(FixtureCase):
    def test_register_without_an_index_reports_no_derived_index(self):
        code, out = run(self.root, "register", "--check")
        self.assertEqual(code, 0)
        self.assertEqual(out["status"], "no derived index")
        self.assertEqual(out["drift"], [])

    def test_an_index_that_matches_the_sources_has_no_drift(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": constructions.CONTRACT,
                                     "constructions": {k: {"digest": v} for k, v in self.digests().items()}}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 0)
        self.assertEqual(out["drift"], [])
        self.assertEqual(out["constructions"], 3, "the three constructions must be compared")

    def test_a_stale_digest_is_drift_for_only_the_changed_construction(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": constructions.CONTRACT,
                                     "constructions": {k: {"digest": v} for k, v in self.digests().items()}}))
        self.edit(GRAMMAR, "N:a V(fin):L ADV? END", "N:a V(fin):L END")
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        self.assertEqual([(d["kind"], d["id"]) for d in out["drift"]], [("stale", "ask-about-bread")])

    def test_an_ID_missing_from_the_index_and_one_missing_from_the_sources_are_drift(self):
        index = self.root / "index.json"
        entries = {"i-see": {"digest": self.digests()["i-see"]}, "ask-about-bread": {"digest": "sha256:0"}, "ghost": {"digest": "x"}}
        index.write_text(json.dumps({"contract": constructions.CONTRACT, "constructions": entries}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        kinds = sorted((d["kind"], d["id"]) for d in out["drift"])
        self.assertIn(("missing_in_index", "simple-statement"), kinds)
        self.assertIn(("missing_in_sources", "ghost"), kinds)
        self.assertIn(("stale", "ask-about-bread"), kinds)

    def test_an_index_of_another_contract_is_drift(self):
        index = self.root / "index.json"
        index.write_text(json.dumps({"contract": "constructions-0", "constructions": {}}))
        code, out = run(self.root, "register", "--check", "--index", str(index))
        self.assertEqual(code, 1)
        self.assertIn("contract", [d["kind"] for d in out["drift"]])


DRAFTS = "languages/en/drafts"
FAMILIES = "languages/en/families.txt"


class WriteCase(FixtureCase):
    """The write half: drafts and registration, on disposable trees. No test touches the real tree."""

    def snapshot(self):
        """Every file of the tree with its bytes and its modification time: a rewrite shows, even of equal bytes."""
        return {p.relative_to(self.root).as_posix(): (p.read_bytes(), p.stat().st_mtime_ns)
                for p in sorted(self.root.rglob("*")) if p.is_file()}

    def changed(self, before):
        after = self.snapshot()
        return sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))

    def make_draft(self, ident="bread-offer", requires="simple-statement", example="Do you have flour?", header=()):
        """`new`, then the draft filled in the way its header asks: a real sequence, an example and its header line."""
        code, out = run(self.root, "new", ident, "--requires", requires, "--view", "polar question")
        self.assertEqual(code, 0, out)
        path = self.root / DRAFTS / f"{ident}.txt"
        text = path.read_text(encoding="utf-8")
        text = text.replace("  seq     END\n  means   none", "  seq     N:a V(fin):L ADV? END\n  means   clause ask")
        self.assertIn("clause ask", text)
        text = text.replace("# Fill in before", "".join(f"# {h}\n" for h in (f"accepted: {example}", *header)) + "# Fill in before", 1)
        path.write_text(text + f"  example {example}\n", encoding="utf-8")
        return path

    def expected_after(self, before_text, path, ident):
        body = path.read_text(encoding="utf-8")
        body = body[body.index(f"construction {ident}"):].strip("\n")
        return before_text + ("" if before_text.endswith("\n") else "\n") + "\n" + body + "\n"

    def refused(self, *args):
        before = self.snapshot()
        code, out = run(self.root, *args)
        self.assertEqual(code, 1, out)
        self.assertFalse(out["ok"])
        self.assertFalse(out.get("written", False))
        self.assertEqual(self.changed(before), [], "a refusal changes no file")
        return out

    def kinds(self, out):
        return [p["kind"] for p in out["problems"]]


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


REPO = HERE.parent
QUESTIONS_RS = "crates/lingua/src/english/questions.rs"
QUESTIONS_TXT = "languages/en/questions.txt"
OVERLAY_RS = "crates/lingua/src/english/entry/overlay.rs"
VERBS_TXT = "languages/en/verbs.txt"
RECIPE_BLOCK = ("\nconstruction recipe-one\n  seq PRON:S END\n  meaning Assert Have neg\n"
                "  bind theme <- S.h : Thing|Material\n  bind place <- Rest.Pp.o : Place opt\n"
                "  fixed agent = unknown\n  require S.d = \"no\"\n  direction input\n")
RECIPE_VALUES = ["meaning Assert Have neg", "bind theme <- S.h : Thing|Material", "bind place <- Rest.Pp.o : Place opt",
                 "fixed agent = unknown", 'require S.d = "no"', "direction input"]


class RealTree(unittest.TestCase):
    """Read-only runs on this checkout: the sources of the grammar texts and the inventory of every construction."""

    def test_the_checkout_has_five_grammar_texts_in_four_groups_and_two_semantic_inputs(self):
        sources, problems = sources_kit.discover(REPO)
        self.assertEqual(problems, [])
        self.assertEqual([s["path"] for s in sources if s["group"] is not None],
                         ["languages/en/grammar.txt", "languages/en/complex.txt", "languages/en/questions.txt",
                          "languages/en/turns.txt", "languages/en/turns-2.txt"])
        groups = sources_kit.grammar_groups(sources)
        self.assertEqual(list(groups), ["grammar", "complex", "questions", "turns"])
        self.assertEqual([s["path"] for s in groups["turns"]], ["languages/en/turns.txt", "languages/en/turns-2.txt"],
                         "turns.txt and turns-2.txt are one grammar, in the order the runtime joins them")
        self.assertEqual([s["path"] for s in sources if s["group"] is None],
                         ["languages/en/families.txt", "languages/en/verbs.txt"])

    def test_inventory_lists_272_constructions_on_the_checkout(self):
        code, out = run(REPO, "inventory")
        self.assertEqual((code, out["ok"], out["contract"]), (0, True, "constructions-2"), out.get("problems"))
        self.assertEqual(out["count"], 272, "45 grammar + 38 questions + 6 complex + 98 turns + 85 turns-2")
        self.assertEqual(len(out["constructions"]), 272)
        turns2 = [c for c in out["constructions"] if c["file"] == "languages/en/turns-2.txt"]
        self.assertEqual(len(turns2), 85)
        self.assertTrue(all(c["id"].startswith("en/turns:") for c in turns2), "turns-2 constructions are in group turns")
        lines = (REPO / "languages/en/turns-2.txt").read_text(encoding="utf-8").count("\n")
        self.assertTrue(all(1 <= c["line"] <= lines for c in turns2), "a line is the line in its own file")
        self.assertTrue(all(c["direction"] for c in out["constructions"]))


class Groups(WriteCase):
    """Groups, qualified IDs, recipe lines and the inventory, on disposable copies of the fixture grammar."""

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def add_questions_group(self):
        self.put(QUESTIONS_RS, 'const QUESTIONS: &str = include_str!("../../../../languages/en/questions.txt");\n')
        self.put(QUESTIONS_TXT, "construction i-see\n  seq PRON:S END\n  means none\n")

    def test_the_fixture_has_the_grammar_group_and_the_questions_group_in_runtime_order(self):
        self.add_questions_group()
        sources, problems = sources_kit.discover(self.root)
        self.assertEqual(problems, [])
        self.assertEqual(list(sources_kit.grammar_groups(sources)), ["grammar", "questions"])

    def test_a_bare_name_in_two_groups_is_refused_and_both_qualified_IDs_work(self):
        self.add_questions_group()
        code, out = run(self.root, "context", "i-see")
        self.assertEqual(code, 1)
        self.assertFalse(out["ok"])
        self.assertEqual(out["candidates"], ["en/grammar:i-see", "en/questions:i-see"])
        self.assertIn("2 grammar groups", out["error"])
        for qid, path in (("en/grammar:i-see", GRAMMAR), ("en/questions:i-see", QUESTIONS_TXT)):
            code, out = run(self.root, "context", qid)
            self.assertEqual((code, out["id"], out["construction"]["source"]), (0, qid, path), out)
        self.assertEqual(run(self.root, "context", "en/ghost:i-see")[0], 1, "an unknown group is an unknown ID")
        self.assertEqual(run(self.root, "validate")[0], 0, "two groups may use one name: the IDs differ")

    def test_a_bare_name_in_one_group_keeps_working_and_reports_its_qualified_ID(self):
        code, out = run(self.root, "context", "simple-statement")
        self.assertEqual(code, 0)
        self.assertEqual((out["id"], out["requested"]), ("en/grammar:simple-statement", "simple-statement"))

    def test_a_semantic_input_is_hashed_into_the_input_digest_and_has_no_constructions(self):
        self.put(OVERLAY_RS, 'const DATA: &str = include_str!("../../../../../languages/en/verbs.txt");\n')
        self.put(VERBS_TXT, "verb walk walk walked\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        verbs = next(s for s in out["sources"] if s["path"] == VERBS_TXT)
        self.assertEqual((verbs["group"], verbs["constructions"]), (None, 0))
        before = run(self.root, "context", "i-see")[1]["input_digest"]
        self.put(VERBS_TXT, "verb walk walk walked\nverb run run ran\n")
        self.assertNotEqual(run(self.root, "context", "i-see")[1]["input_digest"], before, "the verbs file is an input")

    def test_a_block_with_both_means_and_meaning_is_refused(self):
        self.append_construction("\nconstruction both-ways\n  seq PRON:S END\n  means none\n  meaning Assert Have\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("has both means and meaning" in m for m in self.messages(out)), out)

    def test_recipe_lines_are_accepted_and_context_shows_them_with_their_own_lines(self):
        self.append_construction(RECIPE_BLOCK)
        code, out = run(self.root, "validate")
        self.assertEqual(code, 0, out)
        code, out = run(self.root, "context", "recipe-one")
        self.assertEqual(code, 0, out)
        start = out["construction"]["line"]
        self.assertEqual(out["construction"]["semantics"], RECIPE_VALUES)
        self.assertEqual(out["construction"]["semantics_lines"], list(range(start + 1, start + 7)))
        self.assertIsNone(out["construction"]["means"])

    def test_a_malformed_recipe_line_is_refused_at_its_line(self):
        self.append_construction("\nconstruction bad-recipe\n  seq PRON:S END\n  meaning Assert\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        line = self.read(GRAMMAR).split("\n").index("  meaning Assert") + 1
        self.assertTrue(any(p.get("line") == line and "bad meaning line" in p["message"] for p in out["problems"]), out)

    def test_a_direction_given_twice_is_refused(self):
        self.append_construction(RECIPE_BLOCK + "  direction output\n")
        code, out = run(self.root, "validate")
        self.assertEqual(code, 1)
        self.assertTrue(any("direction is given twice" in m for m in self.messages(out)), out)

    def test_inventory_gives_the_recipe_lines_direction_and_groups_and_is_read_only(self):
        self.append_construction(RECIPE_BLOCK)
        before = self.snapshot()
        code, out = run(self.root, "inventory", "--group", "direction")
        self.assertEqual(code, 0, out)
        self.assertEqual(self.changed(before), [], "inventory writes nothing")
        self.assertEqual(out["groups"]["input"], ["en/grammar:recipe-one"])
        self.assertIn("en/grammar:i-see", out["groups"]["unverified"])
        item = next(c for c in out["constructions"] if c["id"] == "en/grammar:recipe-one")
        self.assertEqual((item["direction"], item["means"], item["examples"]), ("input", None, 0))
        self.assertEqual(item["semantics"], RECIPE_VALUES)
        code, out = run(self.root, "inventory", "--group", "meaning")
        self.assertEqual(out["groups"]["recipe"], ["en/grammar:recipe-one"])
        self.assertIn("en/grammar:simple-statement", out["groups"]["means"])

    def test_inventory_filters_by_source_and_refuses_an_unknown_source(self):
        self.add_questions_group()
        code, out = run(self.root, "inventory", "--source", "questions")
        self.assertEqual(code, 0, out)
        self.assertEqual([(c["id"], c["file"], c["line"]) for c in out["constructions"]],
                         [("en/questions:i-see", QUESTIONS_TXT, 1)])
        code, out = run(self.root, "inventory", "--source", "ghost")
        self.assertEqual((code, out["ok"]), (1, False))
        self.assertEqual(out["problems"][0]["kind"], "unknown_source")


if __name__ == "__main__":
    unittest.main()
