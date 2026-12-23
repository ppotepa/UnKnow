"""Controls for scripts/check_layers.py on metadata fixtures. Run with python -I scripts/test_check_layers.py."""

import copy
import json
import runpy
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "check_layers.py"
FIXTURES = HERE / "fixtures" / "layers"
layers = runpy.run_path(str(SCRIPT))


def fixture(name):
    return json.loads((FIXTURES / f"{name}.json").read_text(encoding="utf-8"))


def pairs(result, rule=None):
    found = [(v["root"], v["edge"]["from"], v["edge"]["to"]) for v in result["violations"]
             if v["edge"] and (rule is None or v["rule"] == rule)]
    return sorted(found, key=lambda row: tuple(str(part) for part in row))  # a root may be None


def nodes(violation):
    chain = violation["chain"]
    return [chain[0]["from"]] + [edge["to"] for edge in chain]


def add_package(meta, name, deps=(), directory=None):
    where = directory or f"/ws/crates/{name}"
    meta["packages"].append({"name": name, "id": name, "manifest_path": f"{where}/Cargo.toml", "dependencies": []})
    meta["workspace_members"].append(name)
    for dep in deps:
        add_dep(meta, name, dep)


def add_dep(meta, owner, name, kind=None, **extra):
    package = next(p for p in meta["packages"] if p["name"] == owner)
    package["dependencies"].append({"name": name, "kind": kind, "path": f"/ws/crates/{name}", **extra})


class Layers(unittest.TestCase):
    def run_cli(self, *args, stdin=None):
        return subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), *args], capture_output=True, text=True, input=stdin)

    def test_an_accepted_graph_with_the_established_edges_passes(self):
        result = layers["check"](fixture("accepted"))
        self.assertEqual((result["ok"], result["violations"], result["warnings"]), (True, [], []))
        _, edges, _ = layers["read_edges"](fixture("accepted"))
        seen = {(e["from"], e["to"], e["kind"], e["optional"], e["target"]) for e in edges}
        self.assertIn(("know", "lingua", "normal", False, None), seen)  # the established edge is allowed
        self.assertIn(("world", "lingua", "normal", False, None), seen)
        self.assertIn(("town", "genesis", "normal", True, None), seen)  # optional is its own flag, not a kind
        self.assertIn(("town", "genesis", "dev", False, None), seen)
        self.assertIn(("app-game", "platform-win32", "normal", False, "cfg(windows)"), seen)
        self.assertNotIn("serde", {e["to"] for e in edges})  # a registry package is external

    def test_a_renamed_dependency_is_judged_by_what_it_points_at_not_by_its_key(self):
        meta = fixture("renamed")
        _, edges, _ = layers["read_edges"](meta)
        aliases = {(e["from"], e["to"]): e["alias"] for e in edges}
        self.assertEqual(aliases[("lingua", "kernel")], "k")  # a mixed-case path with a trailing slash still resolves
        self.assertEqual(aliases[("lingua", "town")], "kernel")  # the key says kernel, the package is town
        self.assertEqual(aliases[("sim", "world")], "w")
        result = layers["check"](meta)
        self.assertFalse(result["ok"])
        self.assertEqual({v["rule"] for v in result["violations"]}, {"reverse-edge", "direct-not-allowed", "forbidden-reachable"})
        self.assertEqual({v["root"] for v in result["violations"]}, {"lingua"})
        for v in result["violations"]:
            self.assertEqual((v["edge"]["from"], v["edge"]["to"], v["edge"]["alias"]), ("lingua", "town", "kernel"))

    def test_a_transitive_reverse_dependency_is_reported_with_the_full_chain(self):
        result = layers["check"](fixture("transitive"))
        self.assertFalse(result["ok"])
        reach = {v["forbidden"]: v for v in result["violations"] if v["rule"] == "forbidden-reachable"}
        self.assertEqual(sorted(reach), ["platform", "platform-win32", "town"])
        self.assertEqual(nodes(reach["town"]), ["sim", "world", "town"])
        self.assertEqual(nodes(reach["platform-win32"]), ["sim", "world", "town", "platform-win32"])
        self.assertEqual(nodes(reach["platform"]), ["sim", "world", "town", "platform-win32", "platform"])
        self.assertEqual({v["root"] for v in reach.values()}, {"sim"})
        reverse = [v for v in result["violations"] if v["rule"] == "reverse-edge"]
        self.assertEqual([(v["edge"]["from"], v["edge"]["to"], v["root"]) for v in reverse], [("world", "town", "sim")])
        self.assertEqual(nodes(reverse[0]), ["sim", "world", "town"])  # the way from the restricted crate to the bad edge
        self.assertEqual(pairs(result, "direct-not-allowed"), [])  # sim -> world is allowed; the damage is further down
        self.assertEqual([v for v in result["violations"] if v["root"] == "lingua"], [])

    def test_a_target_specific_edge_is_checked_and_keeps_its_condition(self):
        result = layers["check"](fixture("target_specific"))
        windows = [v for v in result["violations"] if v["edge"]["to"] == "platform-win32"]
        self.assertTrue(windows)
        self.assertEqual({(v["edge"]["from"], v["edge"]["target"]) for v in windows}, {("lingua", "cfg(windows)")})
        linux = [v for v in result["violations"] if v["root"] == "sim"]
        self.assertEqual({v["rule"] for v in linux}, {"reverse-edge", "direct-not-allowed", "forbidden-reachable"})
        self.assertTrue(all(v["edge"]["optional"] and v["edge"]["target"] == 'cfg(target_os = "linux")' for v in linux))
        self.assertEqual(pairs(result, "direct-not-allowed"), [("lingua", "lingua", "platform-win32"), ("sim", "sim", "town")])
        self.assertFalse([v for v in result["violations"] if v["edge"]["from"] == "app-game"])  # the adapter may use its platform

    def test_a_dev_only_edge_is_kept_apart_and_never_a_violation(self):
        result = layers["check"](fixture("dev_only"))
        self.assertTrue(result["ok"], result["violations"])
        self.assertEqual([(w["rule"], w["root"], w["edge"]["to"], w["edge"]["kind"]) for w in result["warnings"]],
                         [("dev-edge-to-forbidden", "lingua", "town", "dev")])
        _, edges, _ = layers["read_edges"](fixture("dev_only"))
        self.assertEqual(sorted(e["to"] for e in edges if e["from"] == "lingua" and e["kind"] == "dev"), ["golden", "town"])
        self.assertEqual(sorted(e["to"] for e in edges if e["from"] == "lingua" and e["kind"] == "normal"), ["grammar", "kernel", "worldgraph"])

    def test_a_dev_edge_does_not_make_a_chain_reachable(self):
        meta = fixture("accepted")
        add_dep(meta, "genesis", "town")  # sim reaches genesis only through a dev edge, so town stays out of its reach
        result = layers["check"](meta)
        self.assertEqual([v for v in result["violations"] if v["rule"] == "forbidden-reachable"], [])
        self.assertEqual(pairs(result, "reverse-edge"), [(None, "genesis", "town")])  # still a wrong direction by itself
        self.assertEqual(len(result["violations"]), 1)

    def test_an_unclassified_package_fails_until_it_is_placed(self):
        meta = fixture("accepted")
        add_package(meta, "mystery", ["kernel"])
        result = layers["check"](meta)
        self.assertFalse(result["ok"])
        self.assertEqual([(v["rule"], v["package"]) for v in result["violations"]], [("unclassified", "mystery")])

    def test_a_local_path_outside_the_workspace_is_unclassified(self):
        meta = fixture("accepted")
        next(p for p in meta["packages"] if p["name"] == "know")["dependencies"].append(
            {"name": "outsider", "kind": None, "path": "/elsewhere/outsider"})
        result = layers["check"](meta)
        self.assertEqual([(v["rule"], v["package"]) for v in result["violations"]], [("unclassified", "outsider")])

    def test_a_new_reverse_edge_is_flagged_with_its_chain(self):
        meta = fixture("accepted")
        add_dep(meta, "know", "town")  # know (3) must not depend on town (6)
        add_dep(meta, "kernel", "lingua")  # a leaf may not reach upwards
        result = layers["check"](meta)
        self.assertEqual(pairs(result, "reverse-edge"), [(None, "know", "town"), ("lingua", "kernel", "lingua")])
        self.assertEqual(len(result["violations"]), 2)
        by_edge = {(v["edge"]["from"], v["edge"]["to"]): v for v in result["violations"]}
        self.assertEqual(nodes(by_edge[("know", "town")]), ["know", "town"])  # nothing restricted reaches it: the edge alone
        self.assertEqual(nodes(by_edge[("kernel", "lingua")]), ["lingua", "kernel", "lingua"])  # from the restricted crate

    def test_a_build_edge_is_judged_like_a_normal_one_and_labelled(self):
        meta = fixture("accepted")
        add_dep(meta, "sim", "platform", "build")
        result = layers["check"](meta)
        direct = [v for v in result["violations"] if v["rule"] == "direct-not-allowed"]
        self.assertEqual([(v["root"], v["edge"]["to"], v["edge"]["kind"]) for v in direct], [("sim", "platform", "build")])
        reach = [v for v in result["violations"] if v["rule"] == "forbidden-reachable"]
        self.assertEqual([(v["forbidden"], v["chain"][-1]["kind"]) for v in reach], [("platform", "build")])

    def test_a_cycle_ends_and_is_reported(self):
        meta = fixture("accepted")
        add_dep(meta, "world", "sim")
        result = layers["check"](meta)  # sim -> world -> sim
        self.assertEqual(pairs(result, "reverse-edge"), [("sim", "world", "sim")])

    def test_a_missing_restricted_crate_is_blocked_not_green(self):
        meta = fixture("accepted")
        meta["packages"] = [p for p in meta["packages"] if p["name"] != "sim"]
        meta["workspace_members"].remove("sim")
        with self.assertRaises(layers["Blocked"]):
            layers["check"](meta)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "m.json")
            path.write_text(json.dumps(meta), encoding="utf-8")
            done = self.run_cli("--metadata", str(path))
        self.assertEqual(done.returncode, 2)
        self.assertIn("BLOCKED", done.stderr)

    def test_command_line_exit_codes_and_the_machine_readable_result(self):
        accepted = (FIXTURES / "accepted.json").read_text(encoding="utf-8")
        done = self.run_cli(stdin=accepted)  # standard input, as cargo metadata would pipe it
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("0 violations", done.stdout)
        bad = self.run_cli("--metadata", str(FIXTURES / "transitive.json"))
        self.assertEqual(bad.returncode, 1)
        self.assertIn("VIOLATION forbidden-reachable (from sim): sim -> world[normal] -> town[normal]", bad.stdout)
        as_json = self.run_cli("--metadata", str(FIXTURES / "transitive.json"), "--json", "-")
        self.assertEqual(as_json.returncode, 1)
        document = json.loads(as_json.stdout)
        self.assertFalse(document["ok"])
        self.assertEqual(set(document["violations"][0]["edge"]), {"from", "to", "kind", "optional", "target", "alias"})
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp, "layers.json")
            done = self.run_cli("--metadata", str(FIXTURES / "renamed.json"), "--json", str(out))
            self.assertEqual(done.returncode, 1)
            self.assertEqual(json.loads(out.read_text(encoding="utf-8"))["violations"][0]["edge"]["alias"], "kernel")

    def test_unreadable_or_malformed_metadata_is_exit_2(self):
        with tempfile.TemporaryDirectory() as tmp:
            junk = Path(tmp, "junk.json")
            junk.write_text("not json", encoding="utf-8")
            nopackages = Path(tmp, "empty.json")
            nopackages.write_text("{}", encoding="utf-8")
            for args in (("--metadata", str(junk)), ("--metadata", str(nopackages)), ("--metadata", str(Path(tmp, "absent.json")))):
                done = self.run_cli(*args)
                self.assertEqual(done.returncode, 2, args)
                self.assertIn("BLOCKED", done.stderr)
        self.assertEqual(self.run_cli(stdin="").returncode, 2)

    def test_the_cargo_option_is_blocked_when_cargo_cannot_describe_the_directory(self):
        with tempfile.TemporaryDirectory() as empty:  # no Cargo.toml here: cargo (or its absence) is a tool error, not a green check
            done = self.run_cli("--cargo", empty)
        self.assertEqual(done.returncode, 2)
        self.assertIn("BLOCKED", done.stderr)
        self.assertEqual(self.run_cli("--cargo", ".", "--metadata", str(FIXTURES / "accepted.json")).returncode, 2)  # argparse refuses both

    def test_the_policy_names_the_real_crates_and_the_real_manifests_pass(self):
        crates = HERE.parent / "crates"
        manifests = sorted(crates.glob("*/Cargo.toml"))
        self.assertGreater(len(manifests), 10, "no crates found: the check would be vacuous")
        docs = {m.parent: tomllib.loads(m.read_text(encoding="utf-8")) for m in manifests}
        names = {d["package"]["name"] for d in docs.values()}
        self.assertEqual(sorted(names - set(layers["RANK"])), [], "a crate has no layer in check_layers.py")
        self.assertEqual(sorted(set(layers["RANK"]) - names), ["procedural-characters"], "beside our crates the policy names only the engine in vendor/")
        self.assertTrue(layers["FORBIDDEN"] <= names and set(layers["ALLOWED_DIRECT"]) <= names)
        meta = {"workspace_members": sorted(names), "packages": []}
        for directory, doc in docs.items():
            deps = []

            def collect(table, kind, target=None):
                for key, spec in (table or {}).items():
                    if isinstance(spec, dict) and "path" in spec:
                        deps.append({"name": spec.get("package", key), "rename": key if "package" in spec else None, "kind": kind,
                                     "optional": bool(spec.get("optional")), "target": target,
                                     "path": str((directory / spec["path"]).resolve())})

            collect(doc.get("dependencies"), None)
            collect(doc.get("dev-dependencies"), "dev")
            collect(doc.get("build-dependencies"), "build")
            for target, table in (doc.get("target") or {}).items():
                collect(table.get("dependencies"), None, target)
                collect(table.get("dev-dependencies"), "dev", target)
                collect(table.get("build-dependencies"), "build", target)
            meta["packages"].append({"name": doc["package"]["name"], "id": doc["package"]["name"],
                                     "manifest_path": str(directory / "Cargo.toml"), "dependencies": deps})
        result = layers["check"](meta)
        self.assertTrue(result["ok"], "\n".join(layers["render"](result)))
        self.assertGreater(result["edges"], 30)
        edges = {(e["from"], e["to"]) for e in layers["read_edges"](meta)[1]}
        self.assertIn(("know", "lingua"), edges)  # the established edge is in the real graph and allowed


def steps(violation):
    """The chain of a violation as (from, to, kind, optional, target, alias) rows, to compare whole."""
    return [(e["from"], e["to"], e["kind"], e["optional"], e["target"], e["alias"]) for e in violation["chain"]]


class LayerChains(unittest.TestCase):
    """Chains of the accepted graph with one injected edge: the whole path, kind, condition and alias are asserted."""

    def reach(self, meta, goal):
        found = [v for v in layers["check"](meta)["violations"] if v["rule"] == "forbidden-reachable" and v["forbidden"] == goal]
        self.assertEqual(len(found), 1, f"exactly one chain to {goal} expected")
        return found[0]

    def test_a_renamed_edge_in_the_middle_of_a_chain_keeps_its_alias_in_the_whole_chain(self):
        meta = fixture("accepted")
        add_dep(meta, "world", "town", rename="kernel")  # the key says kernel, the package is town
        violation = self.reach(meta, "town")
        self.assertEqual(steps(violation), [("sim", "world", "normal", False, None, None),
                                            ("world", "town", "normal", False, None, "kernel")])
        self.assertEqual((violation["root"], violation["edge"]["to"]), ("sim", "town"))
        result = layers["check"](meta)
        self.assertEqual(pairs(result, "reverse-edge"), [("sim", "world", "town")])
        text = "\n".join(layers["render"](result))
        self.assertIn("forbidden-reachable (from sim): sim -> world[normal] -> town[normal as kernel]", text)

    def test_a_target_specific_optional_edge_in_a_chain_keeps_its_condition_on_that_link_only(self):
        meta = fixture("accepted")
        add_dep(meta, "world", "platform-win32", optional=True, target="cfg(windows)")
        to_win = self.reach(meta, "platform-win32")
        self.assertEqual(steps(to_win), [("sim", "world", "normal", False, None, None),
                                         ("world", "platform-win32", "normal", True, "cfg(windows)", None)])
        to_platform = self.reach(meta, "platform")
        self.assertEqual([row[:2] for row in steps(to_platform)],
                         [("sim", "world"), ("world", "platform-win32"), ("platform-win32", "platform")])
        self.assertEqual([row[4] for row in steps(to_platform)], [None, "cfg(windows)", None])
        self.assertIn("sim -> world[normal] -> platform-win32[normal? cfg(windows)]",
                      "\n".join(layers["render"](layers["check"](meta))))

    def test_the_same_links_as_dev_edges_are_classified_apart_and_open_no_chain(self):
        meta = fixture("accepted")
        add_dep(meta, "world", "town", "dev", rename="kernel")
        add_dep(meta, "world", "platform-win32", "dev", target="cfg(windows)")
        result = layers["check"](meta)
        self.assertTrue(result["ok"], result["violations"])
        self.assertEqual(result["warnings"], [])  # world is not a restricted crate: nothing to warn about
        dev = {(e["to"], e["alias"], e["target"]) for e in layers["read_edges"](meta)[1] if e["from"] == "world" and e["kind"] == "dev"}
        self.assertEqual(dev, {("golden", None, None), ("town", "kernel", None), ("platform-win32", None, "cfg(windows)")})
        add_dep(meta, "sim", "town", "dev")  # a restricted crate with a dev edge: one warning with its whole chain
        warned = layers["check"](meta)
        self.assertTrue(warned["ok"])
        self.assertEqual([(w["rule"], steps(w)) for w in warned["warnings"]],
                         [("dev-edge-to-forbidden", [("sim", "town", "dev", False, None, None)])])


if __name__ == "__main__":
    unittest.main()
