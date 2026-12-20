#!/usr/bin/env python3
"""Small CLI for the generated rules of the motive candidate sources (A09).

Run with `python -I scripts/rules.py [--root DIR] COMMAND`; Python 3.10+, standard library only.

  list                       built-in sources, then generated rules in run order
  context ID                 JSON for an agent: contract, version, example, allowed directory, ...
  add motive ID [--after A,B] [--dry-run]
                             create crates/town/src/motive/rules/ID/{manifest.txt,mod.rs,tests.rs}
                             (disabled, but compiled) and regenerate the index
  sync                       regenerate crates/town/src/motive/rules/index.rs
  check                      read-only: every rule valid, index up to date, wiring present

Run order (unambiguous, and the same as A07's): the built-in SOURCES of candidates.rs in their declared
order, then the generated rules, topologically sorted over `after`, ties broken by id in byte order.
Only enabled rules run; a disabled rule is still compiled (so its tests run) and still listed.

Failure safety: `add` builds the rule in `rules/.tmp-ID`, renames it into place, and only then writes the
index (itself through a temporary file and a rename). A crash between the two leaves a complete rule
directory and a stale index, which `check` reports; `sync` repairs it. The index is compared with line
ends normalised, so a checkout with CRLF is not stale.
"""
import argparse
import hashlib
import heapq
import json
import os
import re
import sys
from pathlib import Path

CONTRACT = "motive-source"
SUPPORTED_VERSIONS = (1,)
MAX_INDEX_LINES = 600
FAMILY = "motive"
FAMILY_DIR = Path("crates/town/src/motive")
TMP_PREFIX = ".tmp-"
INDEX_NAME = "index.rs"
KEYS = ("contract", "version", "id", "enabled", "after")
REQUIRED = ("contract", "version", "id", "enabled")
ID_RE = re.compile(r"[a-z][a-z0-9_]{0,31}")
WINDOWS_DEVICES = frozenset(["con", "prn", "aux", "nul", "conin$", "conout$"] + [f"com{i}" for i in range(10)] + [f"lpt{i}" for i in range(10)])
RESERVED = frozenset(
    "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return "
    "self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof "
    "unsized virtual yield gen std core alloc rule rules source sources index tests manifest candidates gather life ctx candidate".split()
)
WIRE_PATH = '#[path = "rules/index.rs"]'
WIRE_USE = "rules::RULES"


class RuleError(Exception):
    """A refusal with a message for the operator."""


class SimulatedCrash(Exception):
    """Raised by tests between the rule directory and the index."""


class Layout:
    def __init__(self, root):
        self.root = Path(root)
        self.family = self.root / FAMILY_DIR
        self.rules_dir = self.family / "rules"
        self.index = self.rules_dir / INDEX_NAME
        self.candidates = self.family / "candidates.rs"

    def rel(self, path):
        return Path(path).relative_to(self.root).as_posix()


def read_text(path):
    return Path(path).read_bytes().replace(b"\r\n", b"\n").decode("utf-8")


def atomic_write(path, data):
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(data)
    os.replace(tmp, path)


def builtin_ids(layout):
    if not layout.candidates.is_file():
        raise RuleError(f"missing {layout.rel(layout.candidates)}")
    block = re.search(r"const\s+SOURCES\b[^=]*=\s*\[(.*?)\]\s*;", read_text(layout.candidates), re.S)
    ids = re.findall(r'\(\s*"([a-z0-9_]+)"\s*,', block.group(1)) if block else []
    if not ids:
        raise RuleError("no SOURCES table found in candidates.rs")
    return ids


def id_problem(rid, builtins):
    """Why `rid` cannot name a rule (a directory and a Rust module), or None."""
    if not rid:
        return "empty id"
    if rid != rid.rstrip(" ."):
        return "trailing dot or space (Windows drops it)"
    if not ID_RE.fullmatch(rid):
        return "must match [a-z][a-z0-9_]{0,31}: lower case, no separators, no '..', no drive or absolute path"
    if rid in WINDOWS_DEVICES:
        return "reserved Windows device name"
    if rid in RESERVED:
        return "reserved name"
    if rid in builtins:
        return "id of a built-in source"
    return None


class Rule:
    def __init__(self, rid, version, enabled, after, digest):
        self.id, self.version, self.enabled, self.after, self.digest = rid, version, enabled, after, digest


def parse_manifest(text, dirname):
    """Returns (Rule or None, problems)."""
    fields, errs = {}, []
    for n, raw in enumerate(text.split("\n"), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, eq, val = line.partition("=")
        key, val = key.strip(), val.strip()
        if not eq:
            errs.append(f"line {n}: expected `key = value`")
        elif key not in KEYS:
            errs.append(f"line {n}: unknown key `{key}`")
        elif key in fields:
            errs.append(f"line {n}: repeated key `{key}`")
        else:
            fields[key] = val
    errs += [f"missing key `{k}`" for k in REQUIRED if k not in fields]
    if errs:
        return None, errs
    if fields["contract"] != CONTRACT:
        errs.append(f"contract `{fields['contract']}` is not `{CONTRACT}`")
    version = None
    if not fields["version"].isdigit():
        errs.append(f"version `{fields['version']}` is not a number")
    else:
        version = int(fields["version"])
        if version not in SUPPORTED_VERSIONS:
            errs.append(f"unsupported version {version} (supported: {', '.join(map(str, SUPPORTED_VERSIONS))})")
    if fields["id"] != dirname:
        errs.append(f"id `{fields['id']}` differs from the directory `{dirname}`")
    if fields["enabled"] not in ("true", "false"):
        errs.append("enabled must be `true` or `false`")
    after = tuple(p.strip() for p in fields.get("after", "").split(",") if p.strip())
    if len(set(after)) != len(after):
        errs.append("repeated dependency in `after`")
    if errs:
        return None, errs
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]
    return Rule(dirname, version, fields["enabled"] == "true", after, digest), []


def load_rules(layout, builtins):
    rules, problems = {}, []
    if not layout.rules_dir.is_dir():
        return rules, [f"missing directory {layout.rel(layout.rules_dir)}"]
    seen = {}
    for entry in sorted(layout.rules_dir.iterdir(), key=lambda p: p.name):
        name = entry.name
        if entry.is_symlink():
            problems.append(f"{name}: symbolic links are not allowed")
        elif name == INDEX_NAME:
            if not entry.is_file():
                problems.append(f"{name}: must be a file")
        elif entry.is_file():
            problems.append(f"stray file {name} (an interrupted write?)")
        elif name.startswith(TMP_PREFIX):
            problems.append(f"leftover temporary directory {name} (an interrupted add); remove it")
        else:
            msg = id_problem(name, builtins)
            if msg:
                problems.append(f"directory {name}: {msg}")
                continue
            if name.casefold() in seen:
                problems.append(f"directory {name} collides with {seen[name.casefold()]} on a case-insensitive path")
            seen[name.casefold()] = name
            missing = [f for f in ("manifest.txt", "mod.rs", "tests.rs") if not (entry / f).is_file()]
            if missing:
                problems.append(f"{name}: missing {', '.join(missing)}")
                continue
            rule, errs = parse_manifest(read_text(entry / "manifest.txt"), name)
            problems += [f"{name}/manifest.txt: {e}" for e in errs]
            if rule:
                if f'const ID: &str = "{name}";' not in read_text(entry / "mod.rs"):
                    problems.append(f'{name}/mod.rs: must declare `const ID: &str = "{name}";`')
                rules[name] = rule
    return rules, problems


def order_rules(rules, builtins):
    """Topological order over `after`, ties by id. Returns (ids, problems)."""
    problems, indeg, users = [], {}, {rid: [] for rid in rules}
    for rid in sorted(rules):
        r, deps = rules[rid], 0
        for dep in r.after:
            if dep in builtins:
                continue
            target = rules.get(dep)
            if target is None:
                problems.append(f"{rid}: unknown dependency `{dep}`")
            else:
                if r.enabled and not target.enabled:
                    problems.append(f"{rid}: enabled rule depends on disabled rule `{dep}`")
                users[dep].append(rid)
                deps += 1
        indeg[rid] = deps
    ready = [rid for rid in rules if indeg[rid] == 0]
    heapq.heapify(ready)
    order = []
    while ready:
        rid = heapq.heappop(ready)
        order.append(rid)
        for user in users[rid]:
            indeg[user] -= 1
            if indeg[user] == 0:
                heapq.heappush(ready, user)
    stuck = sorted(set(rules) - set(order))
    if stuck:
        problems.append(f"dependency cycle among: {', '.join(stuck)}")
    return order, problems


def render_index(rules, order):
    out = [
        "// @generated by scripts/rules.py sync. Do not edit: add rules with `python -I scripts/rules.py add motive ID`.",
        "//! The generated rules of the motive candidate sources, in run order (see `scripts/rules.py`).",
        "//!",
        "//! The built-in `SOURCES` run first and are not listed here. Only enabled rules run; a disabled rule",
        "//! is still compiled, so its tests run.",
        "",
        "use super::Source;",
        "",
        "/// One generated rule.",
        "#[allow(dead_code)]",
        "pub(super) struct Rule {",
        "    pub id: &'static str,",
        "    pub enabled: bool,",
        "    pub source: Source,",
        "}",
        "",
    ]
    for rid in order:
        out += [f'#[path = "{rid}/mod.rs"]', f"mod {rid};"]
    if order:
        out.append("")
    out.append(f"pub(super) const RULES: [Rule; {len(order)}] = [")
    for rid in order:
        r = rules[rid]
        out.append(f"    // manifest v{r.version} sha256:{r.digest}")
        out.append(f"    Rule {{ id: {rid}::ID, enabled: {'true' if r.enabled else 'false'}, source: {rid}::source }},")
    out.append("];")
    return ("\n".join(out) + "\n").encode("utf-8")


class Analysis:
    def __init__(self, layout, builtins, rules, order, expected, problems):
        self.layout, self.builtins, self.rules, self.order = layout, builtins, rules, order
        self.expected, self.problems = expected, problems


def analyze(layout):
    builtins = builtin_ids(layout)
    rules, problems = load_rules(layout, builtins)
    order, more = order_rules(rules, builtins)
    problems += more
    expected = None
    if not problems:
        expected = render_index(rules, order)
        lines = expected.count(b"\n")
        if lines > MAX_INDEX_LINES:
            problems.append(f"index would pass {MAX_INDEX_LINES} lines ({lines}): split the family, keeping the order")
    return Analysis(layout, builtins, rules, order, expected, problems)


def wiring_problems(layout):
    text = read_text(layout.candidates)
    return [f"candidates.rs is not wired: missing `{s}`" for s in (WIRE_PATH, WIRE_USE) if s not in text]


def index_problems(a):
    if a.expected is None:
        return []
    if not a.layout.index.is_file():
        return [f"{a.layout.rel(a.layout.index)} is missing: run `sync`"]
    if a.layout.index.read_bytes().replace(b"\r\n", b"\n") != a.expected:
        return [f"{a.layout.rel(a.layout.index)} is stale: run `sync`"]
    return []


def template_manifest(rid, after):
    return f"contract = {CONTRACT}\nversion = {SUPPORTED_VERSIONS[-1]}\nid = {rid}\nenabled = false\nafter = {', '.join(after)}\n"


def template_mod(rid):
    return (
        f"//! Motive source `{rid}` (created by scripts/rules.py; fill in the body, keep the signature).\n"
        "//!\n"
        "//! Disabled until its manifest says `enabled = true` and `sync` has been run. Append candidates\n"
        "//! with `append`, which gives each its id.\n\n"
        "#[allow(unused_imports)]\n"
        "use crate::motive::candidates::{append, Gather};\n"
        "use crate::motive::{Candidate, Ctx, Life};\n\n"
        f'pub(in crate::motive) const ID: &str = "{rid}";\n\n'
        "pub(in crate::motive) fn source(_life: &mut Life, _g: &Gather, _cx: &mut Ctx, _out: &mut Vec<Candidate>) {}\n\n"
        "#[cfg(test)]\nmod tests;\n"
    )


def template_tests(rid):
    return (
        f"//! Tests of the generated motive source `{rid}`.\n\n"
        "use super::super::RULES;\n\n"
        "#[test]\nfn registered_in_the_generated_index() {\n"
        "    let n = RULES.iter().filter(|r| r.id == super::ID).count();\n"
        "    assert_eq!(n, 1, \"run `python -I scripts/rules.py sync`\");\n"
        "}\n"
    )


def check_rule_path(layout, rid):
    final = (layout.rules_dir / rid).resolve()
    if layout.rules_dir.resolve() not in final.parents:
        raise RuleError(f"`{rid}` escapes {layout.rel(layout.rules_dir)}")
    return layout.rules_dir / rid


def add_rule(layout, rid, after=(), dry_run=False, crash_after_dir=False):
    a = analyze(layout)
    stale = a.problems + wiring_problems(layout) + index_problems(a)
    if stale:
        raise RuleError("tree is not clean, fix it first (`check`):\n  " + "\n  ".join(stale))
    msg = id_problem(rid, a.builtins)
    if msg:
        raise RuleError(f"id `{rid}`: {msg}")
    if rid.casefold() in {r.casefold() for r in a.rules}:
        raise RuleError(f"id `{rid}` is already used")
    final = check_rule_path(layout, rid)
    if final.exists() or (layout.rules_dir / (TMP_PREFIX + rid)).exists():
        raise RuleError(f"{layout.rel(final)} already exists")
    manifest = template_manifest(rid, after)
    rule, errs = parse_manifest(manifest, rid)
    if errs:
        raise RuleError("; ".join(errs))
    rules = dict(a.rules)
    rules[rid] = rule
    order, problems = order_rules(rules, a.builtins)
    if problems:
        raise RuleError("; ".join(problems))
    index = render_index(rules, order)
    if index.count(b"\n") > MAX_INDEX_LINES:
        raise RuleError(f"index would pass {MAX_INDEX_LINES} lines: split the family first")
    files = {"manifest.txt": manifest, "mod.rs": template_mod(rid), "tests.rs": template_tests(rid)}
    plan = {
        "id": rid,
        "directory": layout.rel(final),
        "files": sorted(files),
        "index": layout.rel(layout.index),
        "index_lines": index.count(b"\n"),
        "order": builtin_then(a.builtins, order),
        "writes": not dry_run,
    }
    if dry_run:
        return plan
    tmp = layout.rules_dir / (TMP_PREFIX + rid)
    tmp.mkdir()
    for name, text in files.items():
        (tmp / name).write_bytes(text.encode("utf-8"))
    os.replace(tmp, final)
    if crash_after_dir:
        raise SimulatedCrash(rid)
    atomic_write(layout.index, index)
    return plan


def builtin_then(builtins, order):
    return list(builtins) + list(order)


def sync(layout):
    a = analyze(layout)
    if a.problems:
        raise RuleError("cannot sync:\n  " + "\n  ".join(a.problems))
    for entry in layout.rules_dir.iterdir():
        if entry.is_dir() and entry.name.startswith(TMP_PREFIX):
            raise RuleError(f"leftover temporary directory {entry.name}: remove it by hand after looking at it")
    if layout.index.is_file() and layout.index.read_bytes().replace(b"\r\n", b"\n") == a.expected:
        return False
    atomic_write(layout.index, a.expected)
    return True


def check(layout):
    a = analyze(layout)
    return a.problems + wiring_problems(layout) + index_problems(a), a


def context(layout, rid):
    a = analyze(layout)
    kind = "builtin" if rid in a.builtins else "rule" if rid in a.rules else "new"
    if kind == "new":
        msg = id_problem(rid, a.builtins)
        if msg:
            raise RuleError(f"id `{rid}`: {msg}")
    directory = layout.rel(layout.rules_dir / rid)
    return {
        "contract": CONTRACT,
        "version": SUPPORTED_VERSIONS[-1],
        "supported_versions": list(SUPPORTED_VERSIONS),
        "family": FAMILY,
        "id": rid,
        "kind": kind,
        "example": template_mod(rid),
        "allowed_directory": directory if kind != "builtin" else None,
        "allowed_files": [f"{directory}/{f}" for f in ("manifest.txt", "mod.rs", "tests.rs")] if kind != "builtin" else [],
        "never_edit": [layout.rel(layout.index), layout.rel(layout.candidates)],
        "tests": {"command": f"cargo test -p town motive::candidates::rules::{rid}", "file": f"{directory}/tests.rs"},
        "producer": "a `source` fn (fn(&mut Life, &Gather, &mut Ctx, &mut Vec<Candidate>)) that appends Candidates with candidates::append",
        "consumer": "Life::candidates runs the sources; rank.rs (scores_order, chosen) ranks them for resident_turn; ids are positions",
        "active_profile": {
            "builtin": a.builtins,
            "generated": [{"id": r, "enabled": a.rules[r].enabled, "after": list(a.rules[r].after)} for r in a.order],
            "run_order": builtin_then(a.builtins, [r for r in a.order if a.rules[r].enabled]),
        },
        "problems": a.problems,
    }


def build_parser():
    p = argparse.ArgumentParser(prog="rules.py", description=__doc__.split("\n")[0])
    p.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help="checkout root")
    sub = p.add_subparsers(dest="command", required=True)
    sub.add_parser("list")
    c = sub.add_parser("context")
    c.add_argument("id")
    add = sub.add_parser("add")
    add.add_argument("family", choices=[FAMILY])
    add.add_argument("id")
    add.add_argument("--after", default="", help="comma-separated ids this rule runs after")
    add.add_argument("--dry-run", action="store_true")
    sub.add_parser("sync")
    sub.add_parser("check")
    return p


def main(argv=None, out=None):
    out = out or sys.stdout
    args = build_parser().parse_args(argv)
    layout = Layout(args.root)
    try:
        if args.command == "list":
            a = analyze(layout)
            n = 0
            for b in a.builtins:
                n += 1
                print(f"{n:2} {b} builtin enabled", file=out)
            for r in a.order:
                n += 1
                print(f"{n:2} {r} rule {'enabled' if a.rules[r].enabled else 'disabled'}", file=out)
            for p in a.problems:
                print(f"problem: {p}", file=out)
            return 1 if a.problems else 0
        if args.command == "context":
            print(json.dumps(context(layout, args.id), indent=2, sort_keys=True), file=out)
            return 0
        if args.command == "add":
            after = tuple(s.strip() for s in args.after.split(",") if s.strip())
            print(json.dumps(add_rule(layout, args.id, after, args.dry_run), indent=2, sort_keys=True), file=out)
            return 0
        if args.command == "sync":
            print("index written" if sync(layout) else "index unchanged", file=out)
            return 0
        problems, a = check(layout)
        for p in problems:
            print(f"FAIL: {p}", file=out)
        if problems:
            return 1
        print(f"ok: {len(a.rules)} generated rules, {sum(r.enabled for r in a.rules.values())} enabled", file=out)
        return 0
    except RuleError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
