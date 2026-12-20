"""More tests of scripts/rules.py (B02E, B03F, O02.04-O02.06): contract and context, allowlists, graph faults, the live API.

Run: python -I -B scripts/test_rules_more.py. The layout helpers are those of test_rules.py, loaded by path.
Every command runs on a disposable tree; the production tree is only read, and a test proves it is left alone.
"""
import importlib.util
import itertools
import json
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
if "test_rules_base" in sys.modules:
    base = sys.modules["test_rules_base"]
else:
    spec = importlib.util.spec_from_file_location("test_rules_base", HERE / "test_rules.py")
    base = importlib.util.module_from_spec(spec)
    sys.modules["test_rules_base"] = base
    spec.loader.exec_module(base)
rules, snapshot = base.rules, base.snapshot

MOTIVE = REPO / "crates" / "town" / "src" / "motive"
EXTENSION = MOTIVE / "extension.rs"


def stamps(root):
    """Every file and folder with its modification time and bytes: a write of any kind shows."""
    return {p.relative_to(root).as_posix(): (p.stat().st_mtime_ns, p.read_bytes() if p.is_file() else None) for p in sorted(Path(root).rglob("*"))}


class Cli(base.Tree):
    def setUp(self):
        super().setUp()
        self.layout.candidates.write_text(base.CANDIDATES8, encoding="utf-8")
        self.layout.registry.parent.mkdir(parents=True)
        self.layout.registry.write_text(base.REGISTRY, encoding="utf-8")

    def js(self, *argv):
        code, out, _ = self.cli(*argv)
        return code, json.loads(out)


class ContractAndContext(Cli):
    """F287: built-in, new and stale IDs; a rule made by a test never reaches the production tree."""

    def test_context_of_a_builtin_a_new_and_a_stale_rule_in_a_stale_tree(self):
        self.add("alpha")
        self.edit_manifest("alpha", "enabled = false", "enabled = true")  # the index still says disabled
        before = stamps(self.tmp)
        stale = f"{self.layout.rel(self.layout.index)} is stale: run `register`"
        for rid, kind in (("needs", "builtin"), ("fresh", "new"), ("alpha", "rule")):
            code, c = self.js("context", rid)
            self.assertEqual((code, c["kind"], c["ok"], c["status"]), (1, kind, False, "stale"), rid)
            self.assertIn(stale, c["problems"], rid)
            self.assertEqual(c["contract_v3"]["version"], 3)
            self.assertEqual(c["version"], rules.CONTRACT_VERSION)
            self.assertEqual(c["evidence"], "source-text")
        new = self.js("context", "fresh")[1]
        self.assertEqual((new["planned"], new["tests"]["exists"], new["files"]["edit"]), (True, False, []))
        self.assertEqual(len(new["files"]["create"]), 3)
        built = self.js("context", "needs")[1]
        self.assertEqual((built["allowed_files"], built["files"]["create"], built["files"]["edit"]), ([], [], []))
        self.assertIsInstance(built["implementation"]["line"], int)
        alpha = self.js("context", "alpha")[1]
        self.assertEqual([g["enabled"] for g in alpha["requested_profile"]["generated"]], [True])
        self.assertEqual([g["enabled"] for g in alpha["index_profile"]["generated"]], [False], "the two profiles disagree")
        self.assertEqual(before, stamps(self.tmp), "context writes nothing")

    def test_a_rule_made_in_a_test_never_reaches_the_production_tree(self):
        live = stamps(MOTIVE)
        self.assertEqual(rules.build_parser().parse_args(["list"]).root, str(REPO), "the default root is the production tree")
        self.assertFalse(Path(self.tmp).resolve().is_relative_to(REPO.resolve()), "the test tree is inside the checkout")
        for argv in (("new", "zz_test_rule_9", "--dry-run"), ("new", "zz_test_rule_9"), ("register",), ("validate",), ("context", "zz_test_rule_9")):
            self.assertEqual(self.cli(*argv)[0], 0, argv)
        self.assertTrue((self.layout.rules_dir / "zz_test_rule_9" / "mod.rs").is_file(), "the rule exists in the disposable tree")
        self.assertEqual(live, stamps(MOTIVE), "a command of the test run changed the production tree")
        production = rules.src.parse_index((MOTIVE / "rules" / "index.rs").read_text(encoding="utf-8"))
        self.assertIsNotNone(production, "the production index is not readable")
        self.assertNotIn("zz_test_rule_9", [rid for rid, _ in production])
        self.assertFalse((MOTIVE / "rules" / "zz_test_rule_9").exists())


class Allowlist(Cli):
    """F288: the files `context` allows, the tests it lists and the profile order are what the tool really produces."""

    def test_the_allowed_files_are_exactly_the_files_new_writes(self):
        planned = self.js("context", "gamma")[1]
        before = snapshot(self.tmp)
        code, plan = self.js("new", "gamma")
        self.assertEqual(code, 0, plan)
        written = sorted(set(snapshot(self.tmp)) - set(before))
        index = self.layout.rel(self.layout.index)
        self.assertEqual([p for p in written if p != index], sorted(planned["allowed_files"]))
        self.assertEqual(sorted(planned["files"]["create"]), sorted(planned["allowed_files"]))
        self.assertEqual(sorted(Path(p).name for p in planned["allowed_files"]), sorted(plan["files"]))
        self.assertEqual(planned["allowed_directory"], plan["directory"])
        self.assertEqual([p for p in snapshot(self.tmp) if p in before and snapshot(self.tmp)[p] != before[p]], [index], "only the index moved")
        existing = self.js("context", "gamma")[1]
        self.assertEqual((existing["files"]["create"], sorted(existing["files"]["edit"])), ([], sorted(planned["allowed_files"])))
        for forbidden in existing["never_edit"]:
            self.assertNotIn(forbidden, existing["allowed_files"])
        self.assertIn(index, existing["never_edit"])
        self.assertIn(self.layout.rel(self.layout.candidates), existing["never_edit"])

    def test_the_listed_tests_are_the_functions_of_the_generated_file_and_the_filter_selects_them(self):
        self.assertEqual(self.cli("new", "gamma")[0], 0)
        code, t = self.js("tests", "gamma")
        self.assertEqual(code, 0)
        actual = re.findall(r"#\[test\]\s*fn\s+(\w+)", (self.layout.rules_dir / "gamma" / "tests.rs").read_text(encoding="utf-8"))
        self.assertTrue(actual, "the generated test file has no test")
        found = t["tests"]
        self.assertEqual(found["functions"], actual)
        self.assertEqual(found["matches"], [f"motive::candidates::rules::gamma::tests::{n}" for n in actual])
        self.assertTrue(all(found["cargo_filter"] in m for m in found["matches"]))
        self.assertEqual(found["command"], f"cargo test -p town {found['cargo_filter']}")

    def test_the_filter_of_one_rule_does_not_select_the_tests_of_a_rule_it_is_a_prefix_of(self):
        for rid in ("alpha", "alpha2", "alpha_b"):
            self.assertEqual(self.cli("new", rid)[0], 0)
        everything = []
        for rid in ("alpha", "alpha2", "alpha_b"):
            everything += self.js("tests", rid)[1]["tests"]["matches"]
        self.assertEqual(len(everything), 3, "each generated rule has one test")
        for rid in ("alpha", "alpha2", "alpha_b"):
            t = self.js("tests", rid)[1]["tests"]
            selected = rules.src.filter_matches(t["cargo_filter"], everything)
            self.assertEqual(selected, t["matches"], f"the filter of {rid} selects another rule's tests")
        self.assertIn("cargo test -p town motive::candidates::rules::alpha::", self.js("validate", "alpha")[1]["cargo_for_k"])

    def test_the_profile_order_follows_the_active_index_until_it_is_registered(self):
        for rid, after in (("alpha", ()), ("beta", ("alpha",)), ("gamma", ())):
            self.add(rid, after)
        for rid in ("alpha", "gamma"):
            self.edit_manifest(rid, "enabled = false", "enabled = true")
        self.js("register")
        c = self.js("context", "alpha")[1]
        text = self.layout.index.read_text(encoding="utf-8")
        compiled = re.findall(r"^    (\w+)::ID,$", text, re.M)
        flags = re.findall(r'Rule \{ id: "(\w+)", enabled: (true|false)', text)
        self.assertEqual(compiled, ["alpha", "beta", "gamma"])
        self.assertEqual(flags, [("alpha", "true"), ("beta", "false"), ("gamma", "true")])
        self.assertEqual(c["index_profile"]["run_order"], base.BUILTINS8 + ["alpha", "gamma"], "a disabled rule does not run")
        self.assertEqual(c["requested_profile"]["run_order"], c["index_profile"]["run_order"])
        self.edit_manifest("alpha", "after = ", "after = gamma")  # only the manifests move: the index is the active one
        c = self.js("context", "alpha")[1]
        self.assertEqual((c["status"], c["index_profile"]["run_order"]), ("stale", base.BUILTINS8 + ["alpha", "gamma"]))
        self.assertEqual(c["requested_profile"]["run_order"], base.BUILTINS8 + ["gamma", "alpha"])
        self.js("register")
        c = self.js("context", "alpha")[1]
        self.assertEqual((c["status"], c["index_profile"]["run_order"]), ("current", base.BUILTINS8 + ["gamma", "alpha"]))


class GraphBeforeRendering(Cli):
    """F289: cycles and unknown predecessors are refused before the index is rendered, naming the conflicting IDs."""

    def setUp(self):
        super().setUp()
        self.add("alpha")
        self.add("beta", ("alpha",))
        self.add("gamma", ("beta",))

    def refuse_render(self):
        for owner in (rules.core, rules.commands):
            patcher = mock.patch.object(owner, "render_index", side_effect=AssertionError("the index was rendered for a broken graph"))
            patcher.start()
            self.addCleanup(patcher.stop)

    def test_a_broken_graph_is_refused_before_the_index_is_rendered(self):
        original = self.manifest("alpha").read_bytes()
        before = snapshot(self.tmp)
        for name, old, new, fragment in (("a cycle", "after = ", "after = beta", "dependency cycle among: alpha, beta"),
                                         ("an unknown predecessor", "after = ", "after = ghost", "alpha: unknown dependency `ghost`")):
            with self.subTest(name):
                self.edit_manifest("alpha", old, new)
                broken = snapshot(self.tmp)
                self.refuse_render()
                a = rules.analyze(self.layout)
                self.assertIsNone(a.expected, "an index was rendered for a graph with problems")
                self.assertIn(fragment, a.problems)
                for call in (lambda: rules.sync(self.layout), lambda: rules.add_rule(self.layout, "delta"),
                             lambda: rules.register(self.layout, True)):
                    with self.assertRaises(rules.RuleError) as caught:
                        call()
                    self.assertIn(fragment, str(caught.exception))
                self.assertEqual(broken, snapshot(self.tmp))
                mock.patch.stopall()
                self.manifest("alpha").write_bytes(original)
        self.assertEqual(before, snapshot(self.tmp), "restoring the manifest restores every byte")

    def test_a_new_rule_with_a_bad_predecessor_is_refused_before_rendering_and_writes_nothing(self):
        before = snapshot(self.tmp)
        self.refuse_render()
        for after, fragment in (("ghost",), "unknown dependency `ghost`"), (("delta",), "dependency cycle among: delta"):
            with self.assertRaises(rules.RuleError) as caught:
                rules.add_rule(self.layout, "delta", after)
            self.assertIn(fragment, str(caught.exception))
        self.assertEqual(before, snapshot(self.tmp))

    def test_the_cycle_message_names_only_the_rules_on_the_cycle(self):
        self.edit_manifest("alpha", "after = ", "after = beta")  # alpha and beta wait on each other; gamma only waits on beta
        problems = rules.check(self.layout)[0]
        self.assertIn("dependency cycle among: alpha, beta", problems)
        self.assertFalse([p for p in problems if p.startswith("dependency cycle") and "gamma" in p], "gamma is not on the cycle")
        self.assertIn("gamma: blocked by a dependency cycle", problems)
        code, d = self.js("deps", "gamma")
        self.assertEqual((code, d["ok"]), (1, False))
        code, d = self.js("deps", "beta")
        self.assertEqual((code, d["cycles"]), (1, [["alpha", "beta", "alpha"]]))

    def test_ties_are_broken_by_id_whatever_order_the_rules_are_given_in(self):
        def rule(rid, after=()):
            return rules.core.Rule(rid, 3, True, tuple(after), "digest")
        specs = {"b_": (), "b1": (), "bz": (), "b0": (), "a": (), "m": ("z0", "needs"), "z0": ()}  # `needs` is a built-in
        tried = list(itertools.permutations(specs))[::101]
        self.assertGreater(len(tried), 30, "too few creation orders were tried")
        orders = set()
        for keys in tried:
            order, problems = rules.core.order_rules({k: rule(k, specs[k]) for k in keys}, base.BUILTINS8)
            self.assertEqual(problems, [])
            orders.add(tuple(order))
        self.assertEqual(orders, {("a", "b0", "b1", "b_", "bz", "z0", "m")}, "digits, then `_`, then letters; `m` only after `z0`")


class LiveExtensionApi(Cli):
    """F290: what the tool prints and generates is checked against the extension API the town crate really has."""

    def live(self):
        self.assertTrue(EXTENSION.is_file(), f"{EXTENSION} is missing")
        return rules.src.strip_comments(EXTENSION.read_text(encoding="utf-8"))

    @staticmethod
    def fields(text, name):
        match = re.search(r"struct\s+" + name + r"(?:<[^>]*>)?\s*\{(.*?)\}", text, re.S)
        return re.findall(r"\bpub\s+(\w+)\s*:", match.group(1)) if match else None

    def printed(self, name):
        found = [s for s in rules.commands.RUST_SIGNATURES if re.search(r"struct\s+" + name + r"\b", s)]
        self.assertEqual(len(found), 1, name)
        return found[0]

    def test_the_version_the_tool_renders_is_the_one_the_live_files_declare(self):
        match = re.search(r"const\s+RULE_CONTRACT\s*:\s*u32\s*=\s*(\d+)\s*;", self.live())
        self.assertIsNotNone(match, "the live extension declares no RULE_CONTRACT")
        self.assertEqual(int(match.group(1)), rules.CONTRACT_VERSION)
        self.assertEqual(rules.src.index_contract((MOTIVE / "rules" / "index.rs").read_text(encoding="utf-8")), rules.CONTRACT_VERSION)
        self.assertIn(f"RULE_CONTRACT: u32 = {rules.CONTRACT_VERSION};", rules.commands.RUST_SIGNATURES[0])
        self.assertIn(f"version = {rules.CONTRACT_VERSION}\n", rules.templates.manifest("x", ()))
        self.assertIn(f"CONTRACT: u32 = {rules.CONTRACT_VERSION};", rules.render_index({}, []).decode("utf-8"))

    def test_every_struct_the_contract_prints_has_the_fields_of_the_live_struct(self):
        live = self.live()
        for name in ("RuleView", "Neighbour", "Belief", "Prior", "Rule"):
            wanted = self.fields(live, name)
            self.assertTrue(wanted, f"{name} not found in the live extension")
            self.assertEqual(self.fields(self.printed(name), name), wanted, f"the printed {name} differs from the live one")

    def test_the_printed_function_signatures_are_declared_live(self):
        live = " ".join(self.live().split())
        printed = " ".join(" ".join(rules.commands.RUST_SIGNATURES).split())
        for signature in ("pub(crate) fn emit(&mut self, c: Candidate) -> Option<u16>",
                          "pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);",
                          "pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>) -> u32"):
            self.assertIn(signature, live, "the live extension no longer declares it")
            self.assertIn(signature, printed, "the contract no longer prints it")

    def test_the_generated_module_has_the_live_signature_and_imports_what_the_live_files_export(self):
        live = " ".join(self.live().split())
        args = re.search(r"type RuleSource = fn\((.*?)\);", live).group(1)
        generated = rules.templates.mod_rs("probe")
        found = re.search(r"fn source\(v: (.*?), e: (.*?)\) \{", generated)
        self.assertIsNotNone(found, "the generated module has no source function")
        self.assertEqual(f"{found.group(1)}, {found.group(2)}", args)
        candidates = rules.src.strip_comments((MOTIVE / "candidates.rs").read_text(encoding="utf-8"))
        exported = re.search(r"use\s+extension::\{(.*?)\}\s*;", candidates, re.S).group(1)
        for name in ("Emitter", "RuleView", "RULE_CONTRACT"):
            self.assertRegex(exported, rf"\b{name}\b")
        self.assertIn("use crate::motive::candidates::{Emitter, RuleView};", generated)
        self.assertIn("crate::motive::candidates::RULE_CONTRACT", rules.templates.tests_rs("probe"))
        index = rules.src.strip_comments((MOTIVE / "rules" / "index.rs").read_text(encoding="utf-8"))
        for name in ("CONTRACT", "RULES", "MODULE_IDS"):
            self.assertRegex(index, rf"const\s+{name}\b")


class DuplicatesAndRollback(Cli):
    """F297, F298: duplicate rules fail every command, and restoring the bytes restores a valid tree."""

    def setUp(self):
        super().setUp()
        self.add("alpha")
        self.add("beta")

    def test_a_manifest_id_or_a_module_id_of_another_rule_is_a_duplicate_and_publishes_nothing(self):
        index = self.layout.index.read_bytes()
        cases = (("manifest", self.manifest("beta"), "id = beta", "id = alpha", "beta/manifest.txt: id `alpha` differs from the directory `beta`"),
                 ("module", self.layout.rules_dir / "beta" / "mod.rs", 'const ID: &str = "beta";', 'const ID: &str = "alpha";', "beta/mod.rs: must declare exactly one"))
        for name, path, old, new, fragment in cases:
            with self.subTest(name):
                original = path.read_bytes()
                text = original.decode("utf-8")
                self.assertEqual(text.count(old), 1)
                path.write_bytes(text.replace(old, new).encode("utf-8"))
                broken = snapshot(self.tmp)
                for argv in (("check",), ("validate",), ("list",), ("register",), ("new", "gamma")):
                    code, out, _ = self.cli(*argv)
                    self.assertEqual(code, 1, argv)
                    self.assertTrue(any(fragment in p for p in json.loads(out)["problems"]), (name, argv, out))
                self.assertEqual(broken, snapshot(self.tmp), "refusing writes nothing")
                self.assertEqual(index, self.layout.index.read_bytes())
                path.write_bytes(original)
        self.assertEqual(self.js("validate")[0], 0)
        self.assertEqual(self.js("register")[1]["changed"], False)

    def test_a_stale_index_fails_validate_alone_and_register_is_the_whole_repair(self):
        self.edit_manifest("alpha", "enabled = false", "enabled = true")
        before = stamps(self.tmp)
        code, v = self.js("validate")
        self.assertEqual((code, v["status"]), (1, "stale"))
        self.assertEqual({k: ok for k, ok in v["checks"].items()}, {"manifests": True, "ids": True, "index": False, "wiring": True, "contract": True})
        self.assertEqual(v["by_check"]["index"], [f"{self.layout.rel(self.layout.index)} is stale: run `register`"])
        self.assertEqual(self.js("register", "--check")[0], 1)
        self.assertEqual(before, stamps(self.tmp), "validation repairs nothing")
        self.assertEqual(self.js("register")[1]["changed"], True)
        self.assertEqual(self.js("validate")[0], 0)

    def test_the_whole_sequence_ends_with_a_filter_that_selects_the_new_rules_test(self):
        for argv in (("new", "probe_rule", "--after", "alpha"), ("register", "--check"), ("validate", "probe_rule")):
            self.assertEqual(self.cli(*argv)[0], 0, argv)
        t = self.js("tests", "probe_rule")[1]["tests"]
        self.assertEqual(len(t["matches"]), 1, "the cargo filter would run no test")
        names = [f"motive::candidates::rules::{r}::tests::registered_in_the_generated_index" for r in ("alpha", "beta", "probe_rule")]
        self.assertEqual(rules.src.filter_matches(t["cargo_filter"], names), t["matches"])


if __name__ == "__main__":
    unittest.main()
