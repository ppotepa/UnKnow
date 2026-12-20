"""The commands of scripts/rules.py: each returns a plain dict (JSON-ready); only `new` and `register` write."""
import os
import re

from . import core, sources as src, templates
from .core import (CONTRACT, CONTRACT_VERSION, FAMILY, TMP_PREFIX, RuleError, SimulatedCrash, analyze, atomic_write,
                   NotUtf8, builtin_then, id_problem, order_rules, parse_manifest, read_text, render_index)

EXTENSION_REL = "crates/town/src/motive/extension.rs"
CANDIDATES_REL = "crates/town/src/motive/candidates.rs"
RANK_REL = "crates/town/src/motive/rank.rs"

RUST_SIGNATURES = [
    "pub(crate) const RULE_CONTRACT: u32 = 3;",
    "pub(crate) struct RuleView<'a> { pub who: PersonId, pub place: Option<PlaceId>, pub near: &'a [Neighbour], pub working: bool, "
    "pub variants: bool, pub prefix: &'a [Prior], pub observations: &'a [Belief], pub evidence: &'a [Belief] }",
    "pub(crate) struct Neighbour { pub who: PersonId, pub gap: i32 }",
    "pub(crate) struct Belief { pub key: StateKey, pub value: Option<i32>, pub held_at: GameTime }",
    "pub(crate) struct Prior { pub id: u16, pub kind: CandKind, pub target: SpeechTarget, pub motive: Motive, "
    "pub evidence: Option<StateKey>, pub expected_cost: u8, pub urgency: u8, pub relevance: u8, pub alt_of: Option<u16> }",
    "pub(crate) struct Emitter<'a> { out: &'a mut Vec<Candidate> /* private fields */ }",
    "impl Emitter<'_> { pub(crate) fn emit(&mut self, c: Candidate) -> Option<u16> "
    "/* the id: its position, via try_append(); None at the cap of the list, never a wrapped id */ }",
    "pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);",
    "pub(crate) struct Rule { pub id: &'static str, pub enabled: bool, pub source: RuleSource }",
    "pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>) -> u32; /* candidates refused at the cap */",
]
PRIVACY = [
    "A rule reads one immutable projection: no Life, no Sim, no Ctx and no &mut of any kind are reachable from the view.",
    "The view holds only what the resident itself observes or believes (its workplace stock, the states the built-in candidates cite), "
    "its neighbours and a summary of the built-in prefix (no wording, no plan, no intent); nothing of the world the resident has not observed.",
    "`prefix` is a summary of what the eight built-in sources emitted; a rule cannot clear, reorder or edit it.",
    "The only way to add a candidate is Emitter::emit (its list is private), so ids are positions, append() is never skipped, "
    "and a full list refuses (None) before the position becomes an id.",
    "Core crates stay deterministic: no floats, no hash-map iteration order, no clock, threads, files or network in a rule.",
    "A rule words nothing and decides nothing: ranking (rank.rs) and the outcome stay with the engine.",
]


def check_rule_path(layout, rid):
    final = (layout.rules_dir / rid).resolve()
    if layout.rules_dir.resolve() not in final.parents:
        raise RuleError(f"`{rid}` escapes {layout.rel(layout.rules_dir)}")
    return layout.rules_dir / rid


def add_rule(layout, rid, after=(), dry_run=False, crash_after_dir=False):
    """`new`: builds the rule in `rules/.tmp-ID`, renames it into place, then writes the index (also by rename)."""
    a = analyze(layout)
    if a.all_problems:
        raise RuleError("tree is not clean, fix it first (`check`):\n  " + "\n  ".join(a.all_problems))
    msg = id_problem(rid, a.builtins)
    if msg:
        raise RuleError(f"id `{rid}`: {msg}")
    if rid.casefold() in {r.casefold() for r in a.rules}:
        raise RuleError(f"id `{rid}` is already used")
    final = check_rule_path(layout, rid)
    if final.exists() or (layout.rules_dir / (TMP_PREFIX + rid)).exists():
        raise RuleError(f"{layout.rel(final)} already exists")
    manifest = templates.manifest(rid, after)
    rule, errs = parse_manifest(manifest, rid)
    if errs:
        raise RuleError("; ".join(errs))
    rules = dict(a.rules)
    rules[rid] = rule
    order, problems = order_rules(rules, a.builtins)
    if problems:
        raise RuleError("; ".join(problems))
    index = render_index(rules, order)
    if index.count(b"\n") > core.MAX_INDEX_LINES:
        raise RuleError(f"index would pass {core.MAX_INDEX_LINES} lines: split the family first")
    files = {"manifest.txt": manifest, "mod.rs": templates.mod_rs(rid), "tests.rs": templates.tests_rs(rid)}
    plan = {"ok": True, "id": rid, "contract": CONTRACT_VERSION, "directory": layout.rel(final), "files": sorted(files),
            "index": layout.rel(layout.index), "index_lines": index.count(b"\n"), "order": builtin_then(a.builtins, order),
            "writes": not dry_run}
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


def sync(layout):
    """`register`: renders the index; True when it was written."""
    a = analyze(layout)
    if a.problems:
        raise RuleError("cannot register:\n  " + "\n  ".join(a.problems))
    for entry in layout.rules_dir.iterdir():
        if entry.is_dir() and entry.name.startswith(TMP_PREFIX):
            raise RuleError(f"leftover temporary directory {entry.name}: remove it by hand after looking at it")
    if layout.index.is_file() and layout.index.read_bytes().replace(b"\r\n", b"\n") == a.expected:
        return False
    atomic_write(layout.index, a.expected)
    return True


def register(layout, check_only=False):
    """`register [--check]`; with --check nothing is written and a stale index is the failure."""
    if not check_only:
        changed = sync(layout)
        return {"ok": True, "changed": changed, "contract": CONTRACT_VERSION, "index": layout.rel(layout.index)}
    a = analyze(layout)
    if a.problems:
        raise RuleError("cannot check the index:\n  " + "\n  ".join(a.problems))
    stale = a.index + a.contract
    return {"ok": not stale, "changed": False, "contract": CONTRACT_VERSION, "index": layout.rel(layout.index), "problems": stale}


def tests_info(layout, rid, kind):
    """Where the tests of `rid` are and the cargo filter that selects them; only files that exist are claimed as such."""
    if kind == "builtin":
        path, module, rel = layout.registry, src.REGISTRY_MODULE, src.REGISTRY_REL
        flt = module
    else:
        path = layout.rules_dir / rid / "tests.rs"
        module, rel = f"motive::candidates::rules::{rid}::tests", layout.rel(path)
        flt = f"motive::candidates::rules::{rid}::"  # the closing `::` keeps `alpha` from selecting the tests of `alpha2`
    exists = path.is_file()
    text, not_utf8 = "", False
    if exists:
        try:
            text = read_text(path)
        except NotUtf8:
            not_utf8 = True  # claimed as existing, with no readable test: the selection is empty
    names = src.test_names(text)
    matched = src.filter_matches(flt, [f"{module}::{n}" for n in names])
    info = {"file": rel, "exists": exists, "planned": kind == "new", "functions": names, "cargo_filter": flt,
            "matches": matched, "command": f"cargo test -p town {flt}"}
    if kind == "builtin":
        info["named_in_test_file"] = exists and f'"{rid}"' in text
    if not exists:
        info["note"] = "the file does not exist yet" if kind == "new" else "the file is missing from this checkout"
    elif not_utf8:
        info["note"] = f"{rel}: not valid UTF-8, its tests cannot be read"
    return info


def kind_of(layout, a, rid):
    kind = "builtin" if rid in a.builtins else "rule" if rid in a.rules or (layout.rules_dir / rid).is_dir() else "new"
    if kind == "new":
        msg = id_problem(rid, a.builtins)
        if msg:
            raise RuleError(f"id `{rid}`: {msg}")
    return kind


def tests_command(layout, rid):
    a = analyze(layout)
    kind = kind_of(layout, a, rid)
    info = tests_info(layout, rid, kind)
    ok = info["exists"] and bool(info["matches"]) or kind == "new"
    if not ok and info["exists"] and "UTF-8" not in info.get("note", ""):
        info["note"] = f"{info['file']} has no test function: cargo would run no test"
    return {"ok": ok, "id": rid, "kind": kind, "tests": info, "evidence": "source-text"}


def find_cycles(graph):
    """Cycles of {node: [nodes it runs after]} as closed paths [a, b, a], each once, smallest node first."""
    found, state = set(), {}

    def visit(n, path):
        state[n] = 1
        path.append(n)
        for m in graph[n]:
            if m not in graph:
                continue
            if state.get(m) == 1:
                cyc = path[path.index(m):]
                k = cyc.index(min(cyc))
                found.add(tuple(cyc[k:] + cyc[:k]))
            elif m not in state:
                visit(m, path)
        path.pop()
        state[n] = 2

    for n in sorted(graph):
        if n not in state:
            visit(n, [])
    return [list(c) + [c[0]] for c in sorted(found)]


def deps_info(layout, rid):
    a = analyze(layout)
    kind = kind_of(layout, a, rid)
    if kind == "new":
        raise RuleError(f"unknown id `{rid}`: no built-in source or rule has it")
    graph = {r: list(rule.after) for r, rule in a.rules.items()}
    run_order = builtin_then(a.builtins, a.order)
    pos = {name: n for n, name in enumerate(run_order, 1)}

    def closure(start, edges):
        seen, todo = set(), list(start)
        while todo:
            n = todo.pop()
            if n not in seen:
                seen.add(n)
                todo.extend(edges.get(n, []))
        seen.discard(rid)
        return sorted(seen, key=lambda x: (pos.get(x, 10 ** 6), x))

    users = {n: [r for r, deps in graph.items() if n in deps] for n in list(a.builtins) + list(graph)}
    if kind == "builtin":
        predecessors = a.builtins[:a.builtins.index(rid)]
    else:
        predecessors = closure(graph.get(rid, []), graph)
    cycles = find_cycles(graph)
    mine = [p for p in a.all_problems if p.startswith(f"{rid}:") or p.startswith(f"{rid}/")]
    return {"ok": not mine and not any(rid in c for c in cycles), "id": rid, "kind": kind, "position": pos.get(rid),
            "enabled": True if kind == "builtin" else (a.rules[rid].enabled if rid in a.rules else None),
            "after": graph.get(rid, []), "runs_after_every_builtin": kind == "rule", "predecessors": predecessors,
            "dependents": closure(users.get(rid, []), users), "run_order": run_order, "cycles": cycles, "problems": mine,
            "evidence": "source-text"}


def cargo_commands(rid=None):
    rule_filter = f"motive::candidates::rules::{rid}::" if rid else "motive::candidates::rules"
    return [f"cargo test -p town {src.REGISTRY_MODULE}", f"cargo test -p town {rule_filter}", "cargo clippy -p town --tests"]


def validate_info(layout, rid=None):
    """Manifest, ids, index freshness, wiring and contract version, grouped; the cargo commands are for K and are not run."""
    a = analyze(layout)
    if rid is not None:
        kind_of(layout, a, rid)
    ids = [p for p in a.problems if "const ID" in p or p.startswith("directory ")]
    groups = {"manifests": [p for p in a.problems if p not in ids], "ids": ids, "index": a.index, "wiring": a.wiring,
              "contract": a.contract}
    if rid is not None:
        mine = re.compile(rf"(^|[^a-z0-9_]){re.escape(rid)}([^a-z0-9_]|$)")
        for key in ("manifests", "ids"):
            groups[key] = [p for p in groups[key] if mine.search(p)]
    problems = [p for g in groups.values() for p in g]
    return {"ok": not problems, "id": rid, "problems": problems, "checks": {k: not v for k, v in groups.items()}, "by_check": groups,
            "contract_version": CONTRACT_VERSION, "id_authority": src.ID_AUTHORITY, "cargo_for_k": cargo_commands(rid),
            "runs_cargo": False, "evidence": "source-text", **a.profiles}


def contract_info(layout):
    r = layout.rel
    return {
        "ok": True, "contract": CONTRACT, "version": CONTRACT_VERSION, "rust_signatures": RUST_SIGNATURES,
        "files": {"extension": EXTENSION_REL, "candidates": CANDIDATES_REL, "ranking": RANK_REL, "index": r(layout.index),
                  "registry_tests": src.REGISTRY_REL},
        "ranking_anchor": f"{RANK_REL} (scores_order, chosen): candidate ids are positions; a rule never ranks",
        "generated": {"rule_module": "rules/<id>/mod.rs: `pub(super) const ID: &str = \"<id>\";` and "
                                     "`pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>)`",
                      "index": f"rules/index.rs: `use super::Rule;`, `CONTRACT: u32 = {CONTRACT_VERSION}`, `RULES: [Rule; N]` with `id: \"<id>\"`, "
                               "`MODULE_IDS: [&str; N] = [<mod>::ID, ...]`, one `mod <id>;` per rule",
                      "never_edit_by_hand": True},
        "privacy": PRIVACY, "id_authority": src.ID_AUTHORITY,
        "retired_versions": {str(version): why for version, why in core.RETIRED.items()},
        "limits": "rules.py reads source text only (comments ignored, no Rust parser); the compiler and the Rust tests are the proof",
    }


def context(layout, rid):
    """One bundle for an agent: the contract, the files to create or edit, tests, deps and validation commands."""
    a = analyze(layout)
    kind = kind_of(layout, a, rid)
    directory = layout.rel(layout.rules_dir / rid)
    own = [f"{directory}/{f}" for f in ("manifest.txt", "mod.rs", "tests.rs")] if kind != "builtin" else []
    try:
        cand = read_text(layout.candidates)
    except NotUtf8:  # analyze() refuses this file first; the guard holds on its own too
        raise RuleError(f"{layout.rel(layout.candidates)}: not valid UTF-8") from None
    symbol = src.builtin_symbols(cand).get(rid) if kind == "builtin" else None
    out = {
        "ok": not a.all_problems, "contract": CONTRACT, "version": CONTRACT_VERSION, "supported_versions": [CONTRACT_VERSION],
        "family": FAMILY, "id": rid, "kind": kind, "planned": kind == "new", "example": templates.mod_rs(rid),
        "allowed_directory": directory if kind != "builtin" else None, "allowed_files": own,
        "files": {"create": own if kind == "new" else [], "edit": own if kind == "rule" else [],
                  "read": [EXTENSION_REL, CANDIDATES_REL, RANK_REL]},
        "never_edit": [layout.rel(layout.index), layout.rel(layout.candidates)],
        "contract_v3": contract_info(layout), "tests": tests_info(layout, rid, kind),
        "deps": deps_info(layout, rid) if kind != "new" else {"planned": True, "after": [], "note": "pass --after to `new`"},
        "validation": {"python": [f"python -I -B scripts/rules.py validate {rid}", "python -I -B scripts/rules.py register --check"],
                       "register": "python -I -B scripts/rules.py register", "cargo_for_k": cargo_commands(rid)},
        "producer": "a `source` fn (fn(&RuleView<'_>, &mut Emitter<'_>)) that emits Candidates with Emitter::emit",
        "consumer": "Life::candidates runs the sources, then run_rules; rank.rs ranks them for resident_turn; ids are positions",
        "id_authority": src.ID_AUTHORITY, "problems": a.all_problems,
    }
    if kind == "builtin":
        out["implementation"] = {"file": layout.rel(layout.candidates), "table": "SOURCES", "symbol": symbol,
                                 "line": src.line_of(cand, symbol) if symbol else None}
    out.update(a.profiles)
    return out
