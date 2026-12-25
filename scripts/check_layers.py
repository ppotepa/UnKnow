#!/usr/bin/env python3
"""The crate dependency direction, checked from `cargo metadata --format-version 1 --no-deps --locked`.

  cargo metadata --format-version 1 --no-deps --locked | check_layers.py
  check_layers.py --metadata FILE [--json FILE|-]
  check_layers.py --cargo ROOT [--json FILE|-]      runs the cargo command above in ROOT itself (what gate.ps1 does)

Edges are read from the dependency tables of the workspace packages. A local dependency is resolved by its `path` to
the workspace package that lives there (so an alias, `town = { path = "../kernel", package = "kernel" }`, or a renamed
key never changes what the edge points at); a dependency without a path is resolved by its package name; one from a
registry is external and not part of this check. Normal, optional (a normal edge that is `optional`), build and dev
edges are kept apart, and a `target` (cfg) condition is carried on the edge but never excuses it.

Policy (the lists below are the only place that names crates; the names are the `name` of crates/*/Cargo.toml):
  layer      every normal, optional or build edge goes to a package of a strictly lower layer (RANK). A lateral or
             upward edge is a `reverse-edge`; the chain from a restricted crate to it is given when there is one. The
             established know -> lingua and world -> lingua edges point downwards, so they are allowed.
  direct     `lingua` may depend only on kernel, grammar and worldgraph, `sim` only on kernel and world.
  reachable  no normal, optional or build chain may lead from lingua or sim to town, app-game, app-headless, platform
             or platform-win32 (`forbidden-reachable`, with the full chain).
  classified every package must have a RANK; an unknown one is `unclassified` and fails until it is placed.
  tongue     the source of `town`, `phrase`, `talk` and `app-game` names no language module: `lingua::english` in code
             (comments and doc lines do not count) is a `names-english` violation. `app-headless` may name it only in
             the files of ENGLISH_ALLOWED_HEADLESS (its composition root, its tools and the chat lab). Read from the
             source folders of the packages in the metadata; skipped when a folder does not exist (a fixture).
Dev edges are exempt from the layer rule (a dev fixture may sit beside its crate); a dev edge from lingua or sim to a
forbidden crate is only a warning.

Exit 0 when the graph is accepted, 1 when there are violations, 2 when the check is blocked: unreadable or malformed
metadata, or a restricted crate that is missing, so that nothing can be said about it. --json writes the machine
readable result (`-` for stdout): {"ok", "violations": [...], "warnings": [...], "packages", "edges"}. Every violation
has a "rule", a "root" (or null), an "edge" and a "chain" of edge objects {"from", "to", "kind", "optional", "target",
"alias"}.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from collections import deque

RANK = {
    "kernel": 0, "grammar": 0, "worldgraph": 0, "platform": 0, "audio": 0, "golden": 0,
    # Our character engine, a submodule in vendor/ with no dependencies (decision 383).
    "procedural-characters": 0,
    # The drawing of the world as solids (decision 466): `solid` has no dependencies, `scenery` builds on it.
    "solid": 0, "scenery": 1,
    # `setting` turns the plan of the world into them; the game calls it for its picture.
    "setting": 3,
    "lingua": 1, "mind": 1, "present": 1, "platform-win32": 1,
    "world": 2, "pane": 2, "lingua-bench": 2,
    # Build and tool side of the language package (decision 313): never linked into the game.
    "lingua-compiler": 0, "lingua-cli": 2,
    "know": 3, "sim": 3, "genesis": 3, "voice": 3, "art": 3,
    "talk": 4, "chronicle": 4, "faces": 4,
    "overmind": 5, "phrase": 5, "app-trace": 5,
    "town": 6,
    "app-game": 7, "app-headless": 7,
}
ALLOWED_DIRECT = {"lingua": {"kernel", "grammar", "worldgraph"}, "sim": {"kernel", "world"}}
# Build-time edges allowed beside those: the compiler of the language package runs in the build script of `lingua`
# and is not linked into it (decision 313).
ALLOWED_BUILD = {"lingua": {"lingua-compiler"}}
FORBIDDEN = {"town", "app-game", "app-headless", "platform", "platform-win32"}
# (from, to) edges accepted although the layers say otherwise; every entry needs a written reason.
# The compiler of the language package tries every rule of forms on its example with the interpreter of `grammar`,
# a crate with no dependency of its own (decision 313, docs/lingua.md 22.22).
# The lexicon of the world makes its regular forms with the same interpreter and the same rules as `lingua`: the
# compiler writes them in the build script of `worldgraph` and is not linked into it (docs/lingua.md 22.22).
EXCEPTIONS = {("lingua-compiler", "grammar"), ("worldgraph", "grammar"), ("worldgraph", "lingua-compiler")}


# Crates whose code may not name `lingua::english`: they read and word through `lingua::bridge::Tongue`, which a
# composition root hands them (`lingua::tongues`).
NO_ENGLISH = ("town", "phrase", "talk", "app-game")
# `app-headless` names the English module only here (paths below its crate folder): the composition root, the tool that
# trains the English chooser, and the chat lab with the headless dialogue play, the pair builder and the runner that
# reports the English counters. A file not listed here that names it is a violation.
ENGLISH_ALLOWED_HEADLESS = ("src/main.rs", "src/runner.rs", "src/pairs.rs", "src/bin/lingua-choose-train.rs",
                            "src/chatlab/", "src/dialogs/play.rs", "src/dialogs/play/lab.rs")
NAMES_ENGLISH = re.compile(r"\blingua\s*::\s*english\b")
BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.S)
LINE_COMMENT = re.compile(r"//[^\n]*")


class Blocked(Exception):
    """The metadata cannot be read or does not allow a verdict: exit 2."""


def norm(path):
    """A path in one spelling: no \\\\?\\ prefix, forward slashes, no trailing slash, lower case."""
    text = str(path).replace("\\", "/")
    if text.startswith("//?/"):
        text = text[4:]
    return text.rstrip("/").lower()


def parent(path):
    return norm(path).rsplit("/", 1)[0]


def kind_of(dep):
    kind = dep.get("kind")
    if kind in (None, "normal"):
        return "normal"
    if kind in ("dev", "build"):
        return kind
    raise Blocked(f"unknown dependency kind {kind!r} on {dep.get('name')!r}")


def edge_json(edge):
    return {"from": edge["from"], "to": edge["to"], "kind": edge["kind"], "optional": edge["optional"],
            "target": edge["target"], "alias": edge["alias"]}


def read_edges(meta):
    """(packages, edges, outside): names of the workspace packages, the resolved edges, and local paths outside it."""
    try:
        packages = meta["packages"]
        members = set(meta["workspace_members"]) if "workspace_members" in meta else None
        listed = [p for p in packages if members is None or p["id"] in members]
        by_dir = {parent(p["manifest_path"]): p["name"] for p in listed}
        names = [p["name"] for p in listed]
        if len(set(names)) != len(names):
            raise Blocked("two workspace packages have the same name")
        edges, outside = [], set()
        for package in listed:
            for dep in package.get("dependencies", []):
                if dep.get("path"):
                    target = by_dir.get(norm(dep["path"]))
                    if target is None:
                        target = dep["name"]
                        outside.add(target)
                elif dep.get("source"):
                    continue  # a registry or git package: external, not a layer of this workspace
                else:
                    target = dep["name"]
                edges.append({"from": package["name"], "to": target, "kind": kind_of(dep),
                              "optional": bool(dep.get("optional")), "target": dep.get("target"),
                              "alias": dep.get("rename")})
    except (KeyError, TypeError, AttributeError) as error:
        raise Blocked(f"the metadata lacks what the check needs: {error!r}") from error
    return names, edges, outside


def shortest_chain(edges_from, start, goal):
    """The shortest list of edges from start to goal over the given adjacency, or None."""
    seen, queue = {start: None}, deque([start])
    while queue:
        node = queue.popleft()
        if node == goal:
            chain = []
            while seen[node] is not None:
                edge = seen[node]
                chain.append(edge)
                node = edge["from"]
            return chain[::-1]
        for edge in edges_from.get(node, []):
            if edge["to"] not in seen:
                seen[edge["to"]] = edge
                queue.append(edge["to"])
    return None


def check(meta):
    """The verdict of a metadata document: a dict with ok, violations, warnings, packages and edges."""
    names, edges, outside = read_edges(meta)
    missing = [root for root in ALLOWED_DIRECT if root not in names]
    if missing:
        raise Blocked(f"restricted crate(s) {', '.join(sorted(missing))} not in the metadata: nothing can be verified")
    violations, warnings = [], []
    live = [e for e in edges if e["kind"] in ("normal", "build")]
    adjacency = {}
    for edge in live:
        adjacency.setdefault(edge["from"], []).append(edge)

    def add(rule, root, edge, chain, **extra):
        violations.append({"rule": rule, "root": root, "edge": edge_json(edge) if edge else None,
                           "chain": [edge_json(e) for e in chain], **extra})

    for name in sorted(set(names) | outside):
        if name not in RANK:
            add("unclassified", None, None, [], package=name)
    for edge in live:
        a, b = RANK.get(edge["from"]), RANK.get(edge["to"])
        if a is None or b is None or (edge["from"], edge["to"]) in EXCEPTIONS:
            continue
        if a <= b:
            roots = [r for r in sorted(ALLOWED_DIRECT) if r == edge["from"] or shortest_chain(adjacency, r, edge["from"])]
            root = roots[0] if roots else None
            lead = [] if root is None or root == edge["from"] else shortest_chain(adjacency, root, edge["from"])
            add("reverse-edge", root, edge, lead + [edge])
    for root, allowed in sorted(ALLOWED_DIRECT.items()):
        for edge in adjacency.get(root, []):
            if edge["to"] not in allowed and not (edge["kind"] == "build" and edge["to"] in ALLOWED_BUILD.get(root, ())):
                add("direct-not-allowed", root, edge, [edge], allowed=sorted(allowed))
        for goal in sorted(FORBIDDEN):
            chain = shortest_chain(adjacency, root, goal) if goal != root else None
            if chain:
                add("forbidden-reachable", root, chain[-1], chain, forbidden=goal)
        for edge in edges:
            if edge["from"] == root and edge["kind"] == "dev" and edge["to"] in FORBIDDEN:
                warnings.append({"rule": "dev-edge-to-forbidden", "root": root, "edge": edge_json(edge), "chain": [edge_json(edge)]})
    for crate, file, line in names_english(meta):
        violations.append({"rule": "names-english", "root": crate, "edge": None, "chain": [], "file": file, "line": line})
    return {"ok": not violations, "violations": violations, "warnings": warnings, "packages": len(names), "edges": len(edges)}


def code_of(text):
    """The text without block and line comments (doc lines included); a `//` inside a string is cut too, which only
    hides a name inside a string literal, never one in code."""
    return LINE_COMMENT.sub("", BLOCK_COMMENT.sub(lambda m: "\n" * m.group(0).count("\n"), text))


def names_english(meta):
    """Violations of the tongue rule: (crate, file, line) for each line of code naming `lingua::english`."""
    found = []
    for package in meta.get("packages", []):
        name = package.get("name")
        if name not in NO_ENGLISH and name != "app-headless":
            continue
        folder = Path(package.get("manifest_path", "")).parent
        if not folder.is_dir():
            continue
        for path in sorted(folder.rglob("*.rs")):
            relative = path.relative_to(folder).as_posix()
            if relative.startswith("target/"):
                continue
            if name == "app-headless" and any(relative == a or (a.endswith("/") and relative.startswith(a)) for a in ENGLISH_ALLOWED_HEADLESS):
                continue
            try:
                text = path.read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
            for number, line in enumerate(code_of(text).splitlines(), 1):
                if NAMES_ENGLISH.search(line):
                    found.append((name, f"{folder.name}/{relative}", number))
    return found


def render(result):
    lines = [f"layers: {result['packages']} packages, {result['edges']} edges, {len(result['violations'])} violations, "
             f"{len(result['warnings'])} warnings"]
    for item in result["violations"] + result["warnings"]:
        label = "VIOLATION" if item in result["violations"] else "warning"
        if item["rule"] == "names-english":
            lines.append(f"  {label} names-english {item['file']}:{item['line']}: `lingua::english` in code; go through the tongue")
            continue
        if item["rule"] == "unclassified":
            lines.append(f"  {label} unclassified package {item['package']}: give it a layer in scripts/check_layers.py")
            continue
        chain = " -> ".join([item["chain"][0]["from"]] + [f"{e['to']}[{e['kind']}{'?' if e['optional'] else ''}"
                            f"{' ' + e['target'] if e['target'] else ''}{' as ' + e['alias'] if e['alias'] else ''}]"
                            for e in item["chain"]]) if item["chain"] else "-"
        lines.append(f"  {label} {item['rule']} (from {item['root']}): {chain}")
    return lines


def cargo_metadata(root):
    command = ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]
    try:
        done = subprocess.run(command, cwd=root, capture_output=True)
    except OSError as error:
        raise Blocked(f"cargo cannot be run in {root}: {error}") from error
    if done.returncode != 0:
        raise Blocked(f"`{' '.join(command)}` failed in {root}: {done.stderr.decode('utf-8', 'replace').strip()[-300:]}")
    return done.stdout


def load(args):
    try:
        if args.cargo:
            data = cargo_metadata(args.cargo)
        elif args.metadata:
            with open(args.metadata, "rb") as stream:
                data = stream.read()
        else:
            data = sys.stdin.buffer.read()
        return json.loads(data.decode("utf-8-sig"))
    except (OSError, ValueError) as error:
        raise Blocked(f"the metadata cannot be read: {error}") from error


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--metadata", help="a saved `cargo metadata` document; stdin when absent")
    parser.add_argument("--cargo", metavar="ROOT", help="run `cargo metadata --no-deps --locked` in ROOT instead of reading a file")
    parser.add_argument("--json", help="write the machine readable result here ('-' for stdout)")
    args = parser.parse_args(argv)
    if args.cargo and args.metadata:
        parser.error("--cargo and --metadata exclude each other")
    try:
        result = check(load(args))
    except Blocked as error:
        print(f"check-layers: BLOCKED: {error}", file=sys.stderr)
        return 2
    if args.json == "-":
        print(json.dumps(result, indent=2, sort_keys=True))
    else:
        for line in render(result):
            print(line)
        if args.json:
            with open(args.json, "w", encoding="utf-8", newline="\n") as stream:
                json.dump(result, stream, indent=2, sort_keys=True)
                stream.write("\n")
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
