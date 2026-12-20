"""Tests of scripts/rules.py on a temporary copy of a minimal tree. Run: python -I -B scripts/test_rules.py"""
import contextlib
import importlib.util
import io
import itertools
import json
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parent / "rules.py"
spec = importlib.util.spec_from_file_location("rules_cli", SCRIPT)
rules = importlib.util.module_from_spec(spec)
sys.modules["rules_cli"] = rules
spec.loader.exec_module(rules)

CANDIDATES = '''//! minimal
#[path = "rules/index.rs"]
mod rules;

pub(super) const SOURCES: [(&str, Source); 2] = [
    ("keep_working", Life::src_keep_working),
    ("needs", Life::src_needs),
];

fn run() { for rule in rules::RULES.iter().filter(|r| r.enabled) { (rule.source)(); } }
'''


def snapshot(root):
    return {p.relative_to(root).as_posix(): p.read_bytes() for p in sorted(Path(root).rglob("*")) if p.is_file()}


class Tree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="rules-test-")
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.layout = rules.Layout(self.tmp)
        (self.layout.rules_dir).mkdir(parents=True)
        self.layout.candidates.write_text(CANDIDATES, encoding="utf-8")
        self.layout.index.write_bytes(rules.render_index({}, []))

    def add(self, rid, after=(), **kw):
        return rules.add_rule(self.layout, rid, after, **kw)

    def cli(self, *argv):
        out = io.StringIO()
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            code = rules.main(["--root", self.tmp, *argv], out=out)
        return code, out.getvalue(), err.getvalue()

    def manifest(self, rid):
        return self.layout.rules_dir / rid / "manifest.txt"

    def edit_manifest(self, rid, old, new):
        p = self.manifest(rid)
        text = p.read_text(encoding="utf-8")
        self.assertIn(old, text)
        p.write_text(text.replace(old, new), encoding="utf-8")

    def refuses(self, rid, fragment="", after=()):
        before = snapshot(self.tmp)
        with self.assertRaises(rules.RuleError) as cm:
            self.add(rid, after)
        self.assertIn(fragment, str(cm.exception))
        self.assertEqual(before, snapshot(self.tmp), "a refused add must write nothing")


class Basics(Tree):
    def test_empty_tree_checks_clean_and_sync_is_a_noop(self):
        self.assertEqual(self.cli("check")[0], 0)
        before = self.layout.index.read_bytes()
        self.assertEqual(self.cli("sync", "--text")[1].strip(), "index unchanged")
        info = json.loads(self.cli("sync")[1])
        self.assertEqual((info["ok"], info["changed"], info["contract"]), (True, False, 3))
        self.assertEqual(before, self.layout.index.read_bytes())

    def test_builtin_ids_are_read_from_sources(self):
        self.assertEqual(rules.builtin_ids(self.layout), ["keep_working", "needs"])

    def test_dry_run_writes_nothing_and_reports_the_plan(self):
        before = snapshot(self.tmp)
        code, out, _ = self.cli("add", "motive", "alpha", "--dry-run")
        self.assertEqual(code, 0)
        plan = json.loads(out)
        self.assertFalse(plan["writes"])
        self.assertEqual(plan["order"], ["keep_working", "needs", "alpha"])
        self.assertEqual(plan["files"], ["manifest.txt", "mod.rs", "tests.rs"])
        self.assertEqual(before, snapshot(self.tmp))

    def test_add_creates_a_disabled_compiled_rule_and_the_index(self):
        self.assertEqual(self.cli("add", "motive", "alpha")[0], 0)
        d = self.layout.rules_dir / "alpha"
        self.assertEqual(sorted(p.name for p in d.iterdir()), ["manifest.txt", "mod.rs", "tests.rs"])
        self.assertIn("enabled = false", self.manifest("alpha").read_text())
        index = self.layout.index.read_text()
        self.assertIn('#[path = "alpha/mod.rs"]\nmod alpha;', index)
        self.assertIn('Rule { id: "alpha", enabled: false, source: alpha::source }', index)
        self.assertIn("const RULES: [Rule; 1]", index)
        self.assertIn("const MODULE_IDS: [&str; 1] = [\n    alpha::ID,\n];", index)
        self.assertIn("pub(super) const CONTRACT: u32 = 3;", index)
        self.assertIn("use super::Rule;", index)
        self.assertIn("#[cfg(test)]\nmod tests;", (d / "mod.rs").read_text())
        self.assertEqual(self.cli("check")[0], 0)

    def test_sync_is_byte_identical_on_repeat_and_independent_of_creation_order(self):
        for rid in ("beta", "alpha", "gamma"):
            self.add(rid)
        first = self.layout.index.read_bytes()
        self.assertEqual(self.cli("sync", "--text")[1].strip(), "index unchanged")
        self.layout.index.unlink()
        rules.sync(self.layout)
        self.assertEqual(first, self.layout.index.read_bytes())
        self.assertEqual(rules.render_index(*self._load()), first)

    def _load(self):
        a = rules.analyze(self.layout)
        return a.rules, a.order

    def test_crlf_checkout_is_not_stale(self):
        self.add("alpha")
        self.layout.index.write_bytes(self.layout.index.read_bytes().replace(b"\n", b"\r\n"))
        self.assertEqual(self.cli("check")[0], 0)

    def test_list_shows_builtins_then_rules(self):
        self.add("alpha")
        lines = self.cli("list", "--text")[1].strip().split("\n")
        self.assertEqual([l.split()[1] for l in lines], ["keep_working", "needs", "alpha"])
        self.assertTrue(lines[-1].endswith("disabled"))

    def test_context_json(self):
        self.add("alpha")
        code, out, _ = self.cli("context", "alpha")
        c = json.loads(out)
        self.assertEqual(code, 0)
        for key in ("contract", "version", "example", "allowed_directory", "tests", "producer", "consumer", "requested_profile", "index_profile"):
            self.assertIn(key, c)
        self.assertEqual(c["contract"], "motive-source")
        self.assertEqual(c["allowed_directory"], "crates/town/src/motive/rules/alpha")
        self.assertEqual(c["requested_profile"]["run_order"], ["keep_working", "needs"])
        self.assertEqual((c["status"], c["evidence"]), ("current", "source-text"))
        self.assertEqual(json.loads(self.cli("context", "fresh")[1])["kind"], "new")
        code, out, _ = self.cli("context", "con")
        self.assertEqual(code, 1)
        self.assertEqual(json.loads(out)["ok"], False)  # a failure is still JSON


class Order(Tree):
    def test_ties_by_id_and_dependencies_first(self):
        self.add("zeta")
        self.add("alpha", after=("zeta",))
        self.add("mid")
        a = rules.analyze(self.layout)
        self.assertEqual(a.order, ["mid", "zeta", "alpha"])
        self.assertEqual(self.cli("check")[0], 0)

    def test_dependency_on_a_builtin_is_allowed(self):
        self.add("alpha", after=("needs",))
        self.assertEqual(self.cli("check")[0], 0)

    def test_enabled_rules_run_after_the_builtins(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = true")
        rules.sync(self.layout)
        self.assertIn("enabled: true", self.layout.index.read_text())
        c = rules.context(self.layout, "alpha")
        self.assertEqual(c["requested_profile"]["run_order"], ["keep_working", "needs", "alpha"])
        self.assertEqual(c["index_profile"]["run_order"], ["keep_working", "needs", "alpha"])
        self.assertEqual(c["status"], "current")


class Guards(Tree):
    def test_repeated_id(self):
        self.add("alpha")
        self.refuses("alpha", "already")

    def test_builtin_and_reserved_names(self):
        for rid in ("keep_working", "needs", "mod", "fn", "index", "tests", "std", "self", "crate", "rules"):
            self.refuses(rid)

    def test_windows_device_names(self):
        for rid in ("con", "prn", "aux", "nul", "com1", "lpt9", "com0"):
            self.refuses(rid, "reserved Windows")

    def test_trailing_dot_and_space(self):
        self.refuses("alpha.", "trailing")
        self.refuses("alpha ", "trailing")

    def test_case_and_separators_and_escapes(self):
        for rid in ("Alpha", "ALPHA", "a/b", "a\\b", "..", ".", "../x", "x/..", "c:x", "/abs", "\\abs", "a:b", "a b", "", "1a", "x" * 33):
            self.refuses(rid)

    def test_case_collision_with_an_existing_directory(self):
        (self.layout.rules_dir / "Alpha").mkdir()
        problems, _ = rules.check(self.layout)
        self.assertTrue(any("Alpha" in p for p in problems))

    def test_unknown_dependency(self):
        self.refuses("alpha", "unknown dependency", after=("nope",))

    def test_disabled_dependency_of_an_enabled_rule(self):
        self.add("base")
        self.add("top", after=("base",))
        self.edit_manifest("top", "enabled = false", "enabled = true")
        problems, _ = rules.check(self.layout)
        self.assertTrue(any("enabled rule depends on disabled" in p for p in problems))
        with self.assertRaises(rules.RuleError):
            rules.sync(self.layout)

    def test_cycle(self):
        self.add("a1")
        self.add("b1", after=("a1",))
        self.edit_manifest("a1", "after = ", "after = b1")
        problems, _ = rules.check(self.layout)
        self.assertTrue(any("cycle" in p and "a1" in p and "b1" in p for p in problems))

    def test_self_dependency_is_a_cycle(self):
        self.add("a1")
        self.edit_manifest("a1", "after = ", "after = a1")
        self.assertTrue(any("cycle" in p for p in rules.check(self.layout)[0]))

    def test_unsupported_version_and_contract(self):
        self.add("alpha")
        self.edit_manifest("alpha", "version = 3", "version = 4")
        self.assertTrue(any("unsupported version 4" in p for p in rules.check(self.layout)[0]))
        self.edit_manifest("alpha", "version = 4", "version = 3")
        self.edit_manifest("alpha", "contract = motive-source", "contract = answer-family")
        self.assertTrue(any("contract" in p for p in rules.check(self.layout)[0]))

    def test_manifest_id_must_match_the_directory(self):
        self.add("alpha")
        self.edit_manifest("alpha", "id = alpha", "id = other")
        self.assertTrue(any("differs from the directory" in p for p in rules.check(self.layout)[0]))

    def test_unknown_and_repeated_manifest_keys(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = false\nenabled = true\nextra = 1")
        problems = rules.check(self.layout)[0]
        self.assertTrue(any("repeated key" in p for p in problems) and any("unknown key" in p for p in problems))

    def test_mod_rs_must_declare_its_id(self):
        self.add("alpha")
        p = self.layout.rules_dir / "alpha" / "mod.rs"
        p.write_text(p.read_text().replace('const ID: &str = "alpha";', 'const ID: &str = "beta";'))
        self.assertTrue(any("const ID" in x for x in rules.check(self.layout)[0]))

    def test_missing_file_in_a_rule_directory(self):
        self.add("alpha")
        (self.layout.rules_dir / "alpha" / "tests.rs").unlink()
        self.assertTrue(any("missing tests.rs" in p for p in rules.check(self.layout)[0]))

    def test_missing_wiring_in_candidates(self):
        self.layout.candidates.write_text(CANDIDATES.replace('#[path = "rules/index.rs"]\n', ""), encoding="utf-8")
        self.assertTrue(any("not wired" in p for p in rules.check(self.layout)[0]))

    def test_index_over_the_line_limit_is_refused(self):
        old = rules.core.MAX_INDEX_LINES
        rules.core.MAX_INDEX_LINES = 20  # an empty index is 13 lines, one rule 18, two 22
        self.addCleanup(setattr, rules.core, "MAX_INDEX_LINES", old)
        self.add("alpha")
        self.refuses("beta", "pass 20 lines")


class Failure(Tree):
    def test_check_is_read_only_and_fails_on_a_stale_index(self):
        self.add("alpha")
        self.layout.index.write_bytes(rules.render_index({}, []))
        before = snapshot(self.tmp)
        code, out, _ = self.cli("check")
        self.assertEqual(code, 1)
        self.assertIn("stale", out)
        self.assertEqual(before, snapshot(self.tmp))
        self.assertEqual(self.cli("sync")[0], 0)
        self.assertEqual(self.cli("check")[0], 0)

    def test_missing_index_fails_check(self):
        self.layout.index.unlink()
        self.assertEqual(self.cli("check")[0], 1)

    def test_crash_between_the_directory_and_the_index_fails_check(self):
        with self.assertRaises(rules.SimulatedCrash):
            self.add("alpha", crash_after_dir=True)
        self.assertTrue((self.layout.rules_dir / "alpha" / "mod.rs").is_file())
        code, out, _ = self.cli("check")
        self.assertEqual(code, 1)
        self.assertIn("stale", out)
        self.assertEqual(self.cli("add", "motive", "beta")[0], 1, "add refuses on an unclean tree")
        self.assertEqual(self.cli("sync")[0], 0)
        self.assertEqual(self.cli("check")[0], 0)
        self.assertIn("alpha::ID", self.layout.index.read_text())

    def test_leftover_temp_directory_fails_check_and_blocks_sync(self):
        (self.layout.rules_dir / ".tmp-alpha").mkdir()
        self.assertEqual(self.cli("check")[0], 1)
        self.assertEqual(self.cli("sync")[0], 1)

    def test_stray_file_and_symlink_free_directory(self):
        (self.layout.rules_dir / "notes.txt").write_text("x")
        self.assertTrue(any("stray file" in p for p in rules.check(self.layout)[0]))

    def test_two_worktrees_adding_different_rules_converge_after_sync(self):
        other = tempfile.mkdtemp(prefix="rules-test-b-")
        self.addCleanup(shutil.rmtree, other, ignore_errors=True)
        shutil.copytree(self.tmp, other, dirs_exist_ok=True)
        self.add("alpha")
        rules.add_rule(rules.Layout(other), "beta")
        # a merge brings both rule directories into one tree and leaves the index of one side
        shutil.copytree(Path(other) / "crates", Path(self.tmp) / "crates", dirs_exist_ok=True)
        self.assertEqual(self.cli("check")[0], 1)
        self.assertEqual(self.cli("sync")[0], 0)
        self.assertEqual(self.cli("check")[0], 0)
        self.assertEqual(rules.analyze(self.layout).order, ["alpha", "beta"])

    def test_same_id_in_two_worktrees_is_a_file_conflict_not_a_silent_merge(self):
        # the second add sees the directory only after the merge; a plain repeat is refused
        self.add("alpha")
        self.refuses("alpha", "already")


class GraphFaults(Tree):
    """B02E: a broken graph is refused before anything is published, the conflicting ids are named, the last index stays."""

    SCENARIOS = (  # name, rule edited, old text, new text, the exact problem that names the ids
        ("unknown dependency", "beta", "after = alpha", "after = alpha, ghost", "beta: unknown dependency `ghost`"),
        ("cycle", "alpha", "after = ", "after = beta", "dependency cycle among: alpha, beta"),
        ("self-edge", "beta", "after = alpha", "after = beta", "dependency cycle among: beta"),
        ("duplicate dependency", "beta", "after = alpha", "after = alpha, alpha", "beta/manifest.txt: repeated dependency in `after`"),
        ("disabled prerequisite", "beta", "enabled = false", "enabled = true", "beta: enabled rule depends on disabled rule `alpha`"),
    )

    def fresh_tree(self):
        tmp = tempfile.mkdtemp(prefix="rules-test-")
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        layout = rules.Layout(tmp)
        layout.rules_dir.mkdir(parents=True)
        layout.candidates.write_text(CANDIDATES, encoding="utf-8")
        layout.index.write_bytes(rules.render_index({}, []))
        return layout

    def test_every_valid_creation_order_gives_the_same_order_and_the_same_bytes(self):
        specs = {"alpha": (), "beta": ("alpha",), "gamma": (), "delta": ("gamma", "needs")}  # `needs` is a built-in
        orders = [p for p in itertools.permutations(specs) if all(p.index(d) < p.index(r) for r in p for d in specs[r] if d in specs)]
        self.assertEqual(len(orders), 6, "the selection of creation orders must not be empty or lose a case")
        results = set()
        for perm in orders:
            layout = self.fresh_tree()
            for rid in perm:
                rules.add_rule(layout, rid, specs[rid])
            self.assertEqual(rules.analyze(layout).order, ["alpha", "beta", "gamma", "delta"], perm)
            manifests = tuple((rid, (layout.rules_dir / rid / "manifest.txt").read_bytes()) for rid in sorted(specs))
            results.add((layout.index.read_bytes(), manifests))
        self.assertEqual(len(results), 1, "the index and the manifests must not depend on the order of creation")

    def test_a_refused_registration_names_the_ids_and_keeps_the_last_valid_graph(self):
        self.add("alpha")
        self.add("beta", ("alpha",))
        index = self.layout.index.read_bytes()
        for name, rid, old, new, fragment in self.SCENARIOS:
            with self.subTest(name):
                original = self.manifest(rid).read_bytes()
                self.edit_manifest(rid, old, new)
                broken = snapshot(self.tmp)
                with self.assertRaises(rules.RuleError) as caught:
                    rules.sync(self.layout)
                self.assertIn(fragment, str(caught.exception))
                self.refuses("gamma", fragment)  # nor can a new rule be added on top of it
                self.assertEqual(index, self.layout.index.read_bytes(), "the last valid index is kept")
                self.assertEqual(broken, snapshot(self.tmp), "nothing is published")
                self.manifest(rid).write_bytes(original)
        self.assertEqual(rules.check(self.layout)[0], [])

    def test_malformed_manifests_are_problems_of_their_rule_and_never_a_crash(self):
        self.add("alpha")
        good = self.manifest("alpha").read_bytes()
        for name, data, fragment in (
                ("empty", b"", "missing key `contract`"),
                ("no equals sign", b"contract motive-source\n", "expected `key = value`"),
                ("a BOM before the first key", b"\xef\xbb\xbf" + good, "alpha/manifest.txt"),
                ("a non-numeric version", good.replace(b"version = 3", b"version = two"), "is not a number"),
                ("a flag that is not a boolean", good.replace(b"enabled = false", b"enabled = maybe"), "enabled must be"),
                ("a missing id", good.replace(b"id = alpha\n", b""), "missing key `id`")):
            with self.subTest(name):
                self.manifest("alpha").write_bytes(data)
                problems = rules.check(self.layout)[0]
                self.assertTrue(any(fragment in p for p in problems), problems)
                self.assertTrue(any(p.startswith("alpha/manifest.txt") for p in problems), problems)
        self.manifest("alpha").write_bytes(good.replace(b"\n", b"\r\n"))
        self.assertEqual(rules.check(self.layout)[0], [], "a CRLF manifest is the same manifest")

    def test_an_interrupted_index_write_keeps_the_old_index_and_blocks_until_the_stray_file_is_removed(self):
        self.add("alpha")
        index = self.layout.index.read_bytes()
        real = os.replace

        def flaky(src, dst):
            if Path(dst).name == "index.rs":
                raise OSError("disk full")
            return real(src, dst)
        with mock.patch("os.replace", flaky), self.assertRaises(OSError):
            self.add("beta")
        self.assertEqual(index, self.layout.index.read_bytes())
        self.assertTrue((self.layout.rules_dir / "beta" / "mod.rs").is_file(), "the rule directory was renamed into place first")
        self.assertTrue(any("stray file index.rs.tmp" in p for p in rules.check(self.layout)[0]))
        self.assertEqual(self.cli("sync")[0], 1, "register refuses while a stray file is there")
        (self.layout.rules_dir / "index.rs.tmp").unlink()
        self.assertTrue(any("stale" in p for p in rules.check(self.layout)[0]))
        self.assertTrue(rules.sync(self.layout))
        self.assertEqual(rules.check(self.layout)[0], [])
        self.assertIn("beta::ID", self.layout.index.read_text())

    def test_an_interrupted_rule_write_leaves_only_a_temporary_directory(self):
        self.add("alpha")
        index = self.layout.index.read_bytes()
        original = Path.write_bytes

        def flaky(path, data):
            if path.name == "mod.rs":
                raise OSError("disk full")
            return original(path, data)
        with mock.patch.object(Path, "write_bytes", flaky), self.assertRaises(OSError):
            self.add("beta")
        self.assertFalse((self.layout.rules_dir / "beta").exists())
        self.assertTrue((self.layout.rules_dir / ".tmp-beta").is_dir())
        self.assertEqual(index, self.layout.index.read_bytes())
        self.assertTrue(any("leftover temporary directory .tmp-beta" in p for p in rules.check(self.layout)[0]))
        self.refuses("beta", "leftover temporary directory .tmp-beta")
        with self.assertRaises(rules.RuleError):
            rules.sync(self.layout)


BUILTINS8 = ["keep_working", "needs", "customer", "volunteer", "greeting", "murmur", "player", "variants"]
CANDIDATES8 = CANDIDATES.replace(
    '    ("keep_working", Life::src_keep_working),\n    ("needs", Life::src_needs),\n',
    "".join(f'    ("{b}", Life::src_{b}),\n' for b in BUILTINS8)).replace("[(&str, Source); 2]", "[(&str, Source); 8]")
CANDIDATES8 += "\n".join(f"    fn src_{b}(&mut self) {{}}" for b in BUILTINS8) + "\n"
REGISTRY = """//! registry tests
#[test]
fn the_registry_gives_the_candidates_ranks_and_winner_of_the_direct_path() {}

// #[test] fn only_in_a_comment() {}
#[test]
fn the_sources_run_in_one_fixed_order_and_silence_stays_first() {
    let names = ["keep_working", "needs"];
}
"""


class Builtins(Tree):
    """A41: a built-in source points at real files, a real symbol and a filter that selects tests."""

    def setUp(self):
        super().setUp()
        self.layout.candidates.write_text(CANDIDATES8, encoding="utf-8")
        self.layout.registry.parent.mkdir(parents=True)
        self.layout.registry.write_text(REGISTRY, encoding="utf-8")

    def test_each_of_the_eight_builtins(self):
        self.assertEqual(rules.builtin_ids(self.layout), BUILTINS8)
        for rid in BUILTINS8:
            code, out, _ = self.cli("context", rid)
            c = json.loads(out)
            self.assertEqual((code, c["kind"], c["allowed_directory"], c["allowed_files"]), (0, "builtin", None, []), rid)
            t = c["tests"]
            self.assertEqual(t["file"], "crates/town/src/motive/tests/registry.rs")
            self.assertTrue(t["exists"] and not t["planned"] and (self.layout.root / t["file"]).is_file(), rid)
            self.assertEqual(t["functions"], ["the_registry_gives_the_candidates_ranks_and_winner_of_the_direct_path",
                                              "the_sources_run_in_one_fixed_order_and_silence_stays_first"])
            self.assertEqual(t["matches"], [f"motive::tests::registry::{n}" for n in t["functions"]], "the filter selects the tests")
            self.assertIn(t["cargo_filter"], t["command"])
            self.assertEqual(c["implementation"]["symbol"], f"src_{rid}")
            self.assertIsInstance(c["implementation"]["line"], int)
        self.assertTrue(json.loads(self.cli("context", "needs")[1])["tests"]["named_in_test_file"])
        self.assertFalse(json.loads(self.cli("context", "variants")[1])["tests"]["named_in_test_file"])

    def test_a_missing_test_file_is_not_claimed(self):
        self.layout.registry.unlink()
        t = json.loads(self.cli("context", "needs")[1])["tests"]
        self.assertEqual((t["exists"], t["functions"], t["matches"], t["planned"]), (False, [], [], False))
        self.assertIn("missing", t["note"])

    def test_a_new_rule_has_planned_paths_and_an_existing_one_real_tests(self):
        c = json.loads(self.cli("context", "fresh")[1])
        self.assertEqual((c["kind"], c["planned"], c["tests"]["exists"], c["tests"]["planned"]), ("new", True, False, True))
        self.assertEqual(c["tests"]["file"], "crates/town/src/motive/rules/fresh/tests.rs")
        self.add("alpha")
        t = json.loads(self.cli("context", "alpha")[1])["tests"]
        self.assertEqual((t["exists"], t["planned"], t["functions"]), (True, False, ["registered_in_the_generated_index"]))
        self.assertEqual(t["matches"], ["motive::candidates::rules::alpha::tests::registered_in_the_generated_index"])

    def test_the_requested_and_the_index_profile_are_kept_apart(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = true")  # the manifest only; the index is not synced
        for argv in (("check",), ("context", "alpha"), ("list",)):
            code, out, _ = self.cli(*argv)
            c = json.loads(out)
            self.assertEqual((code, c["ok"], c["status"], c["evidence"]), (1, False, "stale", "source-text"), argv)
            self.assertTrue(any("stale" in p for p in c["problems"]), argv)
        c = json.loads(self.cli("context", "alpha")[1])
        self.assertEqual(c["requested_profile"]["run_order"], BUILTINS8 + ["alpha"])
        self.assertEqual(c["index_profile"]["run_order"], BUILTINS8)
        self.assertEqual(self.cli("sync")[0], 0)
        c = json.loads(self.cli("context", "alpha")[1])
        self.assertEqual((c["status"], c["ok"], c["index_profile"]["run_order"]), ("current", True, BUILTINS8 + ["alpha"]))

    def test_a_broken_manifest_gives_json_and_an_unknown_profile(self):
        self.add("alpha")
        self.manifest("alpha").write_text("this is not a manifest\n", encoding="utf-8")
        for argv in (("check",), ("context", "alpha"), ("list",)):
            code, out, _ = self.cli(*argv)
            c = json.loads(out)
            self.assertEqual((code, c["ok"]), (1, False), argv)
            self.assertTrue(c["problems"])
        c = json.loads(self.cli("context", "alpha")[1])
        self.assertEqual((c["status"], c["requested_profile"]), ("unknown", None))
        self.assertIsNotNone(c["index_profile"])

    def test_list_context_and_check_change_nothing(self):
        self.add("alpha")
        self.add("beta")
        self.edit_manifest("beta", "enabled = false", "enabled = true")
        for state in ("stale", "synced", "broken"):
            if state == "synced":
                rules.sync(self.layout)
            if state == "broken":
                self.manifest("alpha").write_text("x\n", encoding="utf-8")
            before = snapshot(self.tmp)
            for argv in (("list",), ("list", "--text"), ("context", "needs"), ("context", "alpha"), ("context", "new_one"),
                         ("context", "con"), ("check",), ("check", "--text")):
                self.cli(*argv)
            self.assertEqual(before, snapshot(self.tmp), state)

    def test_check_names_the_authority_of_the_id_check(self):
        c = json.loads(self.cli("check")[1])
        self.assertIn("generated_rule_ids_match_their_modules", c["id_authority"])


class TextChecks(Tree):
    """A42: the two text checks ignore comments, and say they are text."""

    def mod_text(self, rid="alpha"):
        return self.layout.rules_dir / rid / "mod.rs"

    def test_a_wrong_const_with_the_right_one_in_a_comment_fails(self):
        self.add("alpha")
        p = self.mod_text()
        good = 'const ID: &str = "alpha";'
        text = p.read_text()
        p.write_text(text.replace(good, 'const ID: &str = "wrong"; // ' + good))
        problems = rules.check(self.layout)[0]
        self.assertTrue(any("alpha/mod.rs" in x and "wrong" in x for x in problems), problems)
        p.write_text(text.replace(good, 'const ID: &str = "wrong";\n/* ' + good + " */"))
        self.assertTrue(any("alpha/mod.rs" in x for x in rules.check(self.layout)[0]))

    def test_two_declarations_fail_and_other_visibilities_pass(self):
        self.add("alpha")
        p = self.mod_text()
        text = p.read_text()
        p.write_text(text + 'pub(in crate::motive) const ID: &str = "alpha";\n')
        self.assertTrue(any("exactly one" in x for x in rules.check(self.layout)[0]))
        p.write_text(text.replace("pub(in crate::motive) const ID", "pub(super) const ID"))  # the C-RULE v2 form
        self.assertEqual(rules.check(self.layout)[0], [])

    def test_a_disconnected_wire_with_the_name_in_a_comment_fails(self):
        self.layout.candidates.write_text(CANDIDATES.replace("rules::RULES", "DISCONNECTED") + "\n// rules::RULES\n", encoding="utf-8")
        self.assertTrue(any("rules::RULES" in p for p in rules.check(self.layout)[0]))
        bare = CANDIDATES.replace('#[path = "rules/index.rs"]\nmod rules;\n', "")
        self.layout.candidates.write_text('/* #[path = "rules/index.rs"]\nmod rules; */\n' + bare, encoding="utf-8")
        self.assertTrue(any("mod rules" in p for p in rules.check(self.layout)[0]))

    def test_the_comment_stripper(self):
        s = rules.src.strip_comments
        self.assertEqual(s("a // b\nc").split("\n"), ["a ", "c"])
        self.assertEqual(s("a /* b /* nested */ c\n */ d").count("\n"), 1)
        self.assertEqual(s("a /* b /* n */ c */ d").split(), ["a", "d"])
        self.assertEqual(s('let u = "http://x"; // tail'), 'let u = "http://x"; ')
        self.assertEqual(s("let q = '\"'; // c"), "let q = '\"'; ")
        self.assertEqual(s("fn f<'a>(x: &'a str) {} // c"), "fn f<'a>(x: &'a str) {} ")

    def test_the_index_reader_takes_both_id_forms_and_refuses_a_wrong_count(self):
        parse = rules.src.parse_index
        v1 = "pub(super) const RULES: [Rule; 1] = [\n    Rule { id: a::ID, enabled: true, source: a::source },\n];\n"
        v2 = 'pub(super) const RULES: [Rule; 1] = [\n    Rule { id: "a", enabled: false, source: a::source },\n];\n'
        self.assertEqual((parse(v1), parse(v2)), ([("a", True)], [("a", False)]))
        self.assertIsNone(parse(v1.replace("[Rule; 1]", "[Rule; 2]")))
        self.assertIsNone(parse("nothing here"))


if __name__ == "__main__":
    unittest.main()
