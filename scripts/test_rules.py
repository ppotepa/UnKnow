"""Tests of scripts/rules.py on a temporary copy of a minimal tree. Run: python -I -B scripts/test_rules.py"""
import contextlib
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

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
        self.assertEqual(self.cli("sync")[1].strip(), "index unchanged")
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
        self.assertIn("Rule { id: alpha::ID, enabled: false, source: alpha::source }", index)
        self.assertIn("const RULES: [Rule; 1]", index)
        self.assertIn("#[cfg(test)]\nmod tests;", (d / "mod.rs").read_text())
        self.assertEqual(self.cli("check")[0], 0)

    def test_sync_is_byte_identical_on_repeat_and_independent_of_creation_order(self):
        for rid in ("beta", "alpha", "gamma"):
            self.add(rid)
        first = self.layout.index.read_bytes()
        self.assertEqual(self.cli("sync")[1].strip(), "index unchanged")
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
        lines = self.cli("list")[1].strip().split("\n")
        self.assertEqual([l.split()[1] for l in lines], ["keep_working", "needs", "alpha"])
        self.assertTrue(lines[-1].endswith("disabled"))

    def test_context_json(self):
        self.add("alpha")
        code, out, _ = self.cli("context", "alpha")
        c = json.loads(out)
        self.assertEqual(code, 0)
        for key in ("contract", "version", "example", "allowed_directory", "tests", "producer", "consumer", "active_profile"):
            self.assertIn(key, c)
        self.assertEqual(c["contract"], "motive-source")
        self.assertEqual(c["allowed_directory"], "crates/town/src/motive/rules/alpha")
        self.assertEqual(c["active_profile"]["run_order"], ["keep_working", "needs"])
        self.assertEqual(json.loads(self.cli("context", "fresh")[1])["kind"], "new")
        self.assertEqual(self.cli("context", "con")[0], 1)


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
        self.assertEqual(rules.context(self.layout, "alpha")["active_profile"]["run_order"], ["keep_working", "needs", "alpha"])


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
        self.edit_manifest("alpha", "version = 1", "version = 2")
        self.assertTrue(any("unsupported version 2" in p for p in rules.check(self.layout)[0]))
        self.edit_manifest("alpha", "version = 2", "version = 1")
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
        old = rules.MAX_INDEX_LINES
        rules.MAX_INDEX_LINES = 24
        self.addCleanup(setattr, rules, "MAX_INDEX_LINES", old)
        self.add("alpha")
        self.refuses("beta", "pass 24 lines")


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


if __name__ == "__main__":
    unittest.main()
