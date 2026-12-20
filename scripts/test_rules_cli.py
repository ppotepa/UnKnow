"""Tests of the extension commands of scripts/rules.py (contract v3): one temporary layout per command.

Run: python -I -B scripts/test_rules_cli.py. The layout helpers are those of test_rules.py, loaded by path.
"""
import contextlib
import importlib.util
import io
import json
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("test_rules_base", HERE / "test_rules.py")
base = importlib.util.module_from_spec(spec)
sys.modules["test_rules_base"] = base
spec.loader.exec_module(base)
rules, snapshot = base.rules, base.snapshot

HEADER_END = "use super::Rule;\n"
EMPTY_TAIL = HEADER_END + "\npub(super) const CONTRACT: u32 = 3;\npub(super) const RULES: [Rule; 0] = [\n];\npub(super) const MODULE_IDS: [&str; 0] = [\n];\n"
ONE_TAIL = (HEADER_END + '\n#[path = "alpha/mod.rs"]\nmod alpha;\n\npub(super) const CONTRACT: u32 = 3;\n'
            'pub(super) const RULES: [Rule; 1] = [\n    Rule { id: "alpha", enabled: false, source: alpha::source },\n];\n'
            "pub(super) const MODULE_IDS: [&str; 1] = [\n    alpha::ID,\n];\n")


class Cli(base.Tree):
    def setUp(self):
        super().setUp()
        self.layout.candidates.write_text(base.CANDIDATES8, encoding="utf-8")
        self.layout.registry.parent.mkdir(parents=True)
        self.layout.registry.write_text(base.REGISTRY, encoding="utf-8")

    def js(self, *argv):
        code, out, _ = self.cli(*argv)
        return code, json.loads(out)

    def index_text(self):
        return self.layout.index.read_text(encoding="utf-8")


class Contract(Cli):
    def test_contract_v3_in_json_and_text(self):
        before = snapshot(self.tmp)
        code, c = self.js("contract")
        self.assertEqual((code, c["version"], c["contract"]), (0, 3, "motive-source"))
        text = "\n".join(c["rust_signatures"])
        for needle in ("RuleView<'a>", "Emitter<'a>", "fn emit(&mut self, c: Candidate) -> Option<u16>", "RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>)",
                       "RULE_CONTRACT: u32 = 3", "run_rules"):
            self.assertIn(needle, text)
        self.assertEqual(c["files"]["extension"], "crates/town/src/motive/extension.rs")
        self.assertEqual(c["files"]["candidates"], "crates/town/src/motive/candidates.rs")
        self.assertIn("motive/rank.rs", c["ranking_anchor"])
        self.assertGreaterEqual(len(c["privacy"]), 4)
        self.assertIn("generated_rule_ids_match_their_modules", c["id_authority"])
        code, out, _ = self.cli("contract", "--text")
        self.assertEqual(code, 0)
        self.assertIn("version: 3", out)
        self.assertEqual(before, snapshot(self.tmp))


class NewAndRegister(Cli):
    def test_new_renders_the_v2_rule_and_index(self):
        self.assertEqual(self.index_text().endswith(EMPTY_TAIL), True)
        code, plan = self.js("new", "alpha")
        self.assertEqual((code, plan["contract"], plan["writes"]), (0, 3, True))
        d = self.layout.rules_dir / "alpha"
        mod = (d / "mod.rs").read_text()
        self.assertIn("use crate::motive::candidates::{Emitter, RuleView};", mod)
        self.assertIn('pub(super) const ID: &str = "alpha";', mod)
        self.assertIn("pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>) {", mod)
        self.assertIn("#[cfg(test)]\nmod tests;", mod)
        self.assertIn("version = 3", (d / "manifest.txt").read_text())
        self.assertIn("MODULE_IDS.contains(&super::ID)", (d / "tests.rs").read_text())
        self.assertTrue(self.index_text().endswith(ONE_TAIL), self.index_text())
        self.assertEqual(rules.check(self.layout)[0], [])

    def test_new_dry_run_writes_nothing_and_after_is_checked(self):
        before = snapshot(self.tmp)
        code, plan = self.js("new", "alpha", "--after", "needs", "--dry-run")
        self.assertEqual((code, plan["writes"], plan["order"][-1]), (0, False, "alpha"))
        self.assertEqual(before, snapshot(self.tmp))
        code, out = self.js("new", "alpha", "--after", "nope")
        self.assertEqual((code, out["ok"]), (1, False))
        self.assertEqual(before, snapshot(self.tmp))

    def test_add_is_an_alias_of_new(self):
        self.assertEqual(self.cli("add", "motive", "alpha")[0], 0)
        self.assertTrue(self.index_text().endswith(ONE_TAIL))
        self.assertEqual(self.cli("new", "motive", "beta")[0], 0)
        self.assertEqual(self.cli("new", "alpha")[0], 1)

    def test_register_check_is_read_only_and_register_repairs(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = true")
        before = snapshot(self.tmp)
        code, info = self.js("register", "--check")
        self.assertEqual((code, info["ok"], info["changed"]), (1, False, False))
        self.assertTrue(any("stale" in p for p in info["problems"]))
        self.assertEqual(before, snapshot(self.tmp))
        code, info = self.js("register")
        self.assertEqual((code, info["ok"], info["changed"]), (0, True, True))
        self.assertIn('Rule { id: "alpha", enabled: true, source: alpha::source }', self.index_text())
        self.assertEqual(self.js("register", "--check")[0], 0)
        self.assertEqual(self.js("sync")[1]["changed"], False)  # the alias, nothing left to write

    def test_a_v1_index_fails_the_contract_check_until_registered(self):
        self.layout.index.write_text("use super::Source;\npub(super) const RULES: [Rule; 0] = [\n];\n", encoding="utf-8")
        code, c = self.js("check")
        self.assertEqual(code, 1)
        self.assertTrue(any("no CONTRACT constant" in p for p in c["problems"]))
        self.assertEqual(self.js("register", "--check")[0], 1)
        self.assertEqual(self.js("register")[1]["changed"], True)
        self.assertEqual(self.js("check")[0], 0)
        self.layout.index.write_text(self.index_text().replace("CONTRACT: u32 = 3", "CONTRACT: u32 = 4"), encoding="utf-8")
        self.assertTrue(any("CONTRACT 4" in p for p in self.js("check")[1]["problems"]))

    def test_a_v2_index_and_a_v2_manifest_are_refused_with_a_migration_message(self):
        self.add("alpha")
        self.layout.index.write_text(self.index_text().replace("CONTRACT: u32 = 3", "CONTRACT: u32 = 2"), encoding="utf-8")
        code, c = self.js("check")
        self.assertEqual(code, 1)
        stale = [p for p in c["problems"] if "CONTRACT 2" in p]
        self.assertTrue(stale and "migration" in stale[0] and "RuleView" in stale[0] and "Life" in stale[0], c["problems"])
        self.assertEqual(self.js("register")[1]["changed"], True)
        self.assertEqual(self.js("check")[0], 0)
        self.edit_manifest("alpha", "version = 3", "version = 2")
        code, c = self.js("check")
        old = [p for p in c["problems"] if p.startswith("alpha/manifest.txt: unsupported version 2")]
        self.assertEqual(code, 1)
        self.assertTrue(old and "supported: 3" in old[0] and "To migrate" in old[0] and "version = 3" in old[0], c["problems"])
        self.assertEqual(self.js("register")[0], 1, "a stale manifest is not published")
        self.assertIn("retired_versions", self.js("contract")[1])
        self.assertIn("2", self.js("contract")[1]["retired_versions"])


class Deps(Cli):
    def test_run_order_predecessors_and_dependents(self):
        self.add("zeta")
        self.add("alpha", after=("zeta",))
        self.add("mid", after=("alpha", "needs"))
        before = snapshot(self.tmp)
        code, d = self.js("deps", "mid")
        self.assertEqual((code, d["kind"], d["after"]), (0, "rule", ["alpha", "needs"]))
        self.assertEqual(d["predecessors"], ["needs", "zeta", "alpha"])
        self.assertTrue(d["runs_after_every_builtin"])
        self.assertEqual(d["run_order"], base.BUILTINS8 + ["zeta", "alpha", "mid"])
        self.assertEqual(d["position"], 11)
        self.assertEqual(self.js("deps", "zeta")[1]["dependents"], ["alpha", "mid"])
        b = self.js("deps", "needs")[1]
        self.assertEqual((b["kind"], b["predecessors"], b["dependents"]), ("builtin", ["keep_working"], ["mid"]))
        self.assertEqual(before, snapshot(self.tmp))

    def test_a_cycle_is_diagnosed(self):
        self.add("a1")
        self.add("b1", after=("a1",))
        self.add("c1", after=("b1",))
        self.edit_manifest("a1", "after = ", "after = c1")
        code, d = self.js("deps", "a1")
        self.assertEqual((code, d["ok"], d["cycles"]), (1, False, [["a1", "c1", "b1", "a1"]]))
        self.assertTrue(any("cycle" in p for p in self.js("validate")[1]["problems"]))

    def test_unknown_id_is_json_with_exit_1(self):
        code, d = self.js("deps", "nope")
        self.assertEqual((code, d["ok"]), (1, False))
        self.assertEqual(self.js("deps", "con")[0], 1)


class Tests(Cli):
    def test_existing_planned_and_missing(self):
        self.add("alpha")
        before = snapshot(self.tmp)
        code, t = self.js("tests", "alpha")
        self.assertEqual((code, t["tests"]["exists"], t["tests"]["planned"]), (0, True, False))
        self.assertEqual(t["tests"]["matches"], ["motive::candidates::rules::alpha::tests::registered_in_the_generated_index"])
        self.assertTrue((self.layout.root / t["tests"]["file"]).is_file())
        code, t = self.js("tests", "fresh")
        self.assertEqual((code, t["kind"], t["tests"]["planned"], t["tests"]["exists"]), (0, "new", True, False))
        self.assertEqual(self.js("tests", "needs")[1]["tests"]["file"], "crates/town/src/motive/tests/registry.rs")
        self.assertEqual(before, snapshot(self.tmp))
        self.layout.registry.unlink()
        self.assertEqual(self.js("tests", "needs")[0], 1)


class Validate(Cli):
    def test_clean_tree_runs_no_cargo_and_lists_the_commands_for_k(self):
        self.add("alpha")
        before = snapshot(self.tmp)
        for argv in (("validate",), ("validate", "alpha")):
            code, v = self.js(*argv)
            self.assertEqual((code, v["ok"], v["runs_cargo"], v["contract_version"]), (0, True, False, 3), argv)
            self.assertTrue(all(v["checks"].values()))
            self.assertTrue(all(c.startswith("cargo ") for c in v["cargo_for_k"]))
        self.assertIn("cargo test -p town motive::candidates::rules::alpha::", self.js("validate", "alpha")[1]["cargo_for_k"])
        self.assertEqual(before, snapshot(self.tmp))

    def test_each_group_fails_on_its_own(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = true")
        v = self.js("validate")[1]
        self.assertEqual((v["ok"], v["checks"]["index"], v["checks"]["manifests"]), (False, False, True))
        rules.sync(self.layout)
        p = self.layout.rules_dir / "alpha" / "mod.rs"
        p.write_text(p.read_text().replace('"alpha";', '"beta";'))
        v = self.js("validate", "alpha")[1]
        self.assertEqual((v["checks"]["ids"], v["checks"]["index"]), (False, True))
        p.write_text(p.read_text().replace('"beta";', '"alpha";'))
        self.layout.candidates.write_text(base.CANDIDATES8.replace("rules::RULES", "X"), encoding="utf-8")
        self.assertFalse(self.js("validate")[1]["checks"]["wiring"])
        self.layout.candidates.write_text(base.CANDIDATES8, encoding="utf-8")
        self.layout.index.write_text(self.index_text().replace("CONTRACT: u32 = 3", "CONTRACT: u32 = 1"), encoding="utf-8")
        self.assertFalse(self.js("validate")[1]["checks"]["contract"])

    def test_a_scoped_validate_ignores_other_rules_manifests(self):
        self.add("alpha")
        self.add("beta")
        self.manifest("beta").write_text("garbage\n", encoding="utf-8")
        self.assertEqual(self.js("validate", "alpha")[1]["checks"]["manifests"], True)
        self.assertEqual(self.js("validate")[1]["ok"], False)
        self.assertEqual(self.js("validate", "con")[0], 1)


class Context(Cli):
    def test_the_bundle_for_new_existing_and_builtin(self):
        before = snapshot(self.tmp)
        code, c = self.js("context", "fresh")
        self.assertEqual((code, c["kind"], c["planned"]), (0, "new", True))
        self.assertEqual(c["files"]["create"], [f"crates/town/src/motive/rules/fresh/{f}" for f in ("manifest.txt", "mod.rs", "tests.rs")])
        self.assertEqual(c["files"]["edit"], [])
        self.assertEqual(c["contract_v3"]["version"], 3)
        self.assertIn("pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>)", c["example"])
        self.assertEqual(c["validation"]["register"], "python -I -B scripts/rules.py register")
        self.assertTrue(c["validation"]["cargo_for_k"])
        self.assertEqual(c["tests"]["planned"], True)
        self.add("alpha")
        c = self.js("context", "alpha")[1]
        self.assertEqual((c["files"]["create"], len(c["files"]["edit"]), c["deps"]["kind"]), ([], 3, "rule"))
        self.assertIn("crates/town/src/motive/extension.rs", c["files"]["read"])
        b = self.js("context", "volunteer")[1]
        self.assertEqual((b["kind"], b["files"]["edit"], b["implementation"]["symbol"]), ("builtin", [], "src_volunteer"))
        self.assertEqual(before.keys() <= snapshot(self.tmp).keys(), True)


def stamps(root):
    """Every file and directory of the tree with its modification time and bytes: a write of any kind shows."""
    return {p.relative_to(root).as_posix(): (p.stat().st_mtime_ns, p.read_bytes() if p.is_file() else None) for p in sorted(Path(root).rglob("*"))}


class Faults(Cli):
    """B02E: invalid graphs fail every full check with the conflicting ids, and nothing is published or repaired by accident."""

    def setUp(self):
        super().setUp()
        self.add("alpha")
        self.add("beta", ("alpha",))

    def test_each_invalid_graph_fails_validate_check_list_register_and_new(self):
        for name, rid, old, new, fragment in base.GraphFaults.SCENARIOS:
            with self.subTest(name):
                original = self.manifest(rid).read_bytes()
                self.edit_manifest(rid, old, new)
                before = snapshot(self.tmp)
                for argv in (("validate",), ("check",), ("list",), ("register",), ("new", "gamma")):
                    code, out, _ = self.cli(*argv)
                    self.assertEqual(code, 1, (name, argv))
                    self.assertIn(fragment, json.loads(out)["problems"], (name, argv))
                self.assertEqual(before, snapshot(self.tmp), "refusing writes nothing")
                self.manifest(rid).write_bytes(original)
        self.assertEqual(self.js("validate")[0], 0)

    def test_a_self_edge_is_a_one_node_cycle_and_new_refuses_to_create_one(self):
        before = snapshot(self.tmp)
        code, out, _ = self.cli("new", "gamma", "--after", "gamma")
        self.assertEqual(code, 1)
        self.assertIn("dependency cycle among: gamma", json.loads(out)["problems"])
        self.assertEqual(before, snapshot(self.tmp))
        self.edit_manifest("beta", "after = alpha", "after = beta")
        code, d = self.js("deps", "beta")
        self.assertEqual((code, d["ok"], d["cycles"]), (1, False, [["beta", "beta"]]))

    def test_a_disabled_prerequisite_blocks_enabling_until_it_is_enabled_too(self):
        self.assertEqual(self.js("validate")[0], 0)  # both disabled: fine
        self.edit_manifest("beta", "enabled = false", "enabled = true")
        before = snapshot(self.tmp)
        code, v = self.js("validate")
        self.assertEqual((code, v["ok"], v["checks"]["manifests"]), (1, False, False))
        self.assertEqual(self.js("register")[0], 1)
        self.assertEqual(before, snapshot(self.tmp))
        self.edit_manifest("alpha", "enabled = false", "enabled = true")
        self.assertEqual(self.js("register")[1]["changed"], True)
        c = self.js("context", "beta")[1]
        self.assertEqual((c["status"], c["requested_profile"]["run_order"], c["index_profile"]["run_order"]),
                         ("current", base.BUILTINS8 + ["alpha", "beta"], base.BUILTINS8 + ["alpha", "beta"]))

    def test_a_stale_index_is_exposed_by_context_and_matches_the_compiled_order_after_register(self):
        for rid in ("alpha", "beta"):
            self.edit_manifest(rid, "enabled = false", "enabled = true")
        self.edit_manifest("alpha", "after = ", "after = beta")  # the order of the two reverses; the index still says alpha, beta
        c = self.js("context", "alpha")[1]
        self.assertEqual((c["status"], c["ok"]), ("stale", False))
        self.assertEqual([g["id"] for g in c["requested_profile"]["generated"]], ["beta", "alpha"])
        self.assertEqual([g["id"] for g in c["index_profile"]["generated"]], ["alpha", "beta"])
        self.assertEqual(c["index_profile"]["run_order"], base.BUILTINS8, "the old index runs neither rule")
        self.assertEqual(self.js("validate")[1]["checks"]["index"], False)
        self.assertEqual(self.js("register", "--check")[0], 1)
        self.js("register")
        c = self.js("context", "alpha")[1]
        self.assertEqual(c["status"], "current")
        text = self.index_text()
        compiled = re.findall(r"^    (\w+)::ID,$", text, re.M)  # the order of MODULE_IDS in the generated source
        self.assertEqual(compiled, ["beta", "alpha"])
        self.assertEqual(re.findall(r'Rule \{ id: "(\w+)"', text), compiled)
        self.assertEqual(c["requested_profile"]["run_order"], c["index_profile"]["run_order"])
        self.assertEqual(c["index_profile"]["run_order"], base.BUILTINS8 + compiled)

    def test_dry_run_leaves_every_byte_and_time_untouched_and_is_the_plan_of_the_real_run(self):
        before = stamps(self.tmp)
        code, dry = self.js("new", "gamma", "--after", "beta,needs", "--dry-run")
        self.assertEqual((code, dry["writes"], dry["order"][-3:]), (0, False, ["alpha", "beta", "gamma"]))
        self.assertEqual(before, stamps(self.tmp))
        code, real = self.js("new", "gamma", "--after", "beta,needs")
        self.assertEqual((code, real), (0, {**dry, "writes": True}))
        self.assertEqual(real["index_lines"], self.index_text().count("\n"))
        self.assertEqual(real["files"], sorted(p.name for p in (self.layout.rules_dir / "gamma").iterdir()))
        self.edit_manifest("gamma", "enabled = false", "enabled = true")  # a stale tree: a dry run refuses and still writes nothing
        before = stamps(self.tmp)
        self.assertEqual(self.js("new", "delta", "--dry-run")[0], 1)
        self.assertEqual(before, stamps(self.tmp))

    def test_repeat_registration_is_byte_identical_and_does_not_touch_the_file(self):
        self.assertEqual(self.js("register")[1]["changed"], False, "`new` already wrote the registered form")
        before = stamps(self.tmp)
        for _ in range(2):
            self.assertEqual(self.js("register")[1]["changed"], False)
        self.assertEqual(before, stamps(self.tmp))
        crlf = self.layout.index.read_bytes().replace(b"\n", b"\r\n")
        self.layout.index.write_bytes(crlf)
        self.assertEqual(self.js("register")[1]["changed"], False)
        self.assertEqual(crlf, self.layout.index.read_bytes())
        original = crlf.replace(b"\r\n", b"\n")
        self.layout.index.unlink()
        self.assertEqual(self.js("register")[1]["changed"], True)
        self.assertEqual(original, self.layout.index.read_bytes())
        self.assertEqual(self.js("register")[1]["changed"], False)

    def test_every_test_selection_is_nonempty_for_the_sources_that_have_tests(self):
        for rid in base.BUILTINS8 + ["alpha", "beta"]:
            code, t = self.js("tests", rid)
            found = t["tests"]
            self.assertEqual(code, 0, rid)
            self.assertTrue(found["matches"], f"{rid}: cargo would run no test")
            self.assertTrue(all(found["cargo_filter"] in m for m in found["matches"]), rid)
            self.assertEqual(found["command"], f"cargo test -p town {found['cargo_filter']}")

    def test_a_rule_whose_tests_file_has_no_test_is_reported_with_an_empty_selection(self):
        (self.layout.rules_dir / "alpha" / "tests.rs").write_text("// #[test]\n// fn only_a_comment() {}\n", encoding="utf-8")
        t = self.js("tests", "alpha")[1]["tests"]
        self.assertEqual((t["exists"], t["functions"], t["matches"]), (True, [], []))

    def test_an_empty_test_selection_fails_the_tests_command(self):
        (self.layout.rules_dir / "alpha" / "tests.rs").write_text("// no test here\n", encoding="utf-8")
        code, t = self.js("tests", "alpha")
        self.assertEqual((code, t["ok"], t["tests"]["matches"]), (1, False, []))
        self.assertIn("no test function", t["tests"]["note"])

    def test_a_manifest_that_is_not_utf8_is_reported_as_a_malformed_manifest(self):
        self.manifest("beta").write_bytes(b"\xff\xfe contract = motive-source\n")
        code, out, _ = self.cli("check")
        report = json.loads(out)
        self.assertEqual((code, report["ok"]), (1, False))
        self.assertIn("beta/manifest.txt: not valid UTF-8", report["problems"])

    def test_a_mod_rs_that_is_not_utf8_is_a_problem_of_its_rule_and_never_a_traceback(self):
        (self.layout.rules_dir / "beta" / "mod.rs").write_bytes(b"\xff\xfe const ID\n")
        for argv in (("check",), ("validate",), ("list",), ("register",), ("new", "gamma")):
            code, out, _ = self.cli(*argv)
            self.assertEqual(code, 1, argv)
            self.assertIn("beta/mod.rs: not valid UTF-8", json.loads(out)["problems"], argv)
        self.assertFalse(any("alpha" in p for p in self.js("check")[1]["problems"]), "the other rule is not blamed")

    def test_a_candidates_rs_that_is_not_utf8_is_refused_by_every_command(self):
        self.layout.candidates.write_bytes(b"\xff\xfe\xfd")
        for argv in (("check",), ("validate",), ("list",), ("register",), ("register", "--check"), ("context", "alpha"), ("deps", "alpha"),
                     ("tests", "alpha"), ("new", "gamma", "--dry-run")):
            code, out, _ = self.cli(*argv)
            self.assertEqual(code, 1, argv)
            self.assertEqual(json.loads(out)["problems"], ["crates/town/src/motive/candidates.rs: not valid UTF-8"], argv)

    def test_an_index_rs_that_is_not_utf8_is_reported_and_register_replaces_it(self):
        good = self.layout.index.read_bytes()
        self.layout.index.write_bytes(b"\xff\xfe" + good)
        code, c = self.js("check")
        self.assertEqual(code, 1)
        self.assertTrue(any(p.endswith("index.rs: not valid UTF-8") for p in c["problems"]), c["problems"])
        self.assertEqual(c["status"], "unknown", "no profile is claimed for an unreadable index")
        self.assertEqual(self.js("register", "--check")[0], 1)
        self.assertEqual(self.js("validate")[1]["checks"]["contract"], False)
        self.assertEqual(self.js("register")[1]["changed"], True)
        self.assertEqual(self.layout.index.read_bytes(), good)
        self.assertEqual(self.js("check")[0], 0)

    def test_a_tests_file_that_is_not_utf8_gives_an_empty_selection_and_a_note(self):
        (self.layout.rules_dir / "alpha" / "tests.rs").write_bytes(b"\xff\xfe #[test]")
        code, t = self.js("tests", "alpha")
        self.assertEqual((code, t["ok"], t["tests"]["exists"], t["tests"]["functions"], t["tests"]["matches"]), (1, False, True, [], []))
        self.assertIn("not valid UTF-8", t["tests"]["note"])
        self.layout.registry.write_bytes(b"\xff\xfe")
        code, t = self.js("tests", "needs")
        self.assertEqual((code, t["ok"], t["tests"]["named_in_test_file"], t["tests"]["matches"]), (1, False, False, []))
        self.assertIn("not valid UTF-8", t["tests"]["note"])

    def test_the_whole_workflow_in_a_disposable_tree_runs_no_process_and_enabling_is_deliberate(self):
        with mock.patch("subprocess.Popen", side_effect=AssertionError("a command of rules.py started a process")):
            for argv in (("contract",), ("context", "shortage_probe"), ("new", "shortage_probe", "--after", "needs", "--dry-run")):
                self.assertEqual(self.cli(*argv)[0], 0, argv)
            self.assertEqual(self.cli("new", "shortage_probe", "--after", "needs")[0], 0)
            for argv in (("context", "shortage_probe"), ("deps", "shortage_probe"), ("tests", "shortage_probe"), ("register", "--check"),
                         ("validate",), ("validate", "shortage_probe")):
                self.assertEqual(self.cli(*argv)[0], 0, argv)
        self.assertIn('Rule { id: "shortage_probe", enabled: false,', self.index_text())
        self.assertEqual(self.js("validate")[1]["runs_cargo"], False)
        self.edit_manifest("shortage_probe", "enabled = false", "enabled = true")
        self.assertEqual(self.js("register", "--check")[0], 1, "a deliberate enable is a stale index until K registers it")
        self.assertEqual(self.js("register")[0], 0)
        self.assertIn('Rule { id: "shortage_probe", enabled: true,', self.index_text())
        self.assertEqual(self.js("validate")[0], 0)
        self.assertFalse(str(self.layout.rules_dir).startswith(str(Path(__file__).resolve().parent.parent)), "tests use a disposable tree")


class Utf8Guards(Cli):
    def test_context_called_directly_names_a_candidates_file_that_is_not_utf8(self):
        self.layout.candidates.write_bytes(b"\xff\xfe\xfd")
        with self.assertRaises(rules.RuleError) as error:
            rules.context(self.layout, "alpha")
        self.assertEqual(str(error.exception), "crates/town/src/motive/candidates.rs: not valid UTF-8")

    def test_read_text_turns_crlf_into_lf_and_refuses_bytes_that_are_not_utf8(self):
        good = self.layout.root / "probe-good.txt"
        good.write_bytes(b"alpha\r\nbeta\r\n")
        self.assertEqual(rules.core.read_text(good), "alpha\nbeta\n")
        bad = self.layout.root / "probe-bad.txt"
        bad.write_bytes(b"\xff\xfe")
        with self.assertRaises(rules.core.NotUtf8):
            rules.core.read_text(bad)
        self.assertTrue(issubclass(rules.core.NotUtf8, rules.RuleError), "the CLI reports it as JSON, not a traceback")


class Help(Cli):
    def test_every_command_documents_itself(self):
        words = {"contract": "signatures", "context": "bundle", "new": "manifest.txt", "add": "manifest.txt", "register": "--check",
                 "sync": "--check", "deps": "cycle", "tests": "cargo filter", "validate": "no cargo", "list": "run order", "check": "wiring"}
        for command, word in words.items():
            out = io.StringIO()
            with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as caught:
                rules.main([command, "--help"])
            self.assertEqual(caught.exception.code, 0, command)
            self.assertIn(word, out.getvalue(), command)
            self.assertIn("--text", out.getvalue(), command)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit):
            rules.main(["--help"])
        for command in ("contract", "context", "new", "register", "deps", "tests", "validate"):
            self.assertIn(command, out.getvalue())

    def test_text_mode_prints_every_command_readably(self):
        self.add("alpha")
        for argv in (("contract",), ("context", "alpha"), ("deps", "alpha"), ("tests", "alpha"), ("validate",), ("register", "--check"),
                     ("new", "beta", "--dry-run"), ("list",), ("check",)):
            code, out, _ = self.cli(*argv, "--text")
            self.assertEqual(code, 0, argv)
            self.assertFalse(out.lstrip().startswith("{"), argv)
        self.assertEqual(rules.text_of({"a": [1, {"b": 2}], "c": {"d": []}}), "a:\n  - 1\n  - \n    b: 2\nc:\n  d: []")


if __name__ == "__main__":
    unittest.main()
