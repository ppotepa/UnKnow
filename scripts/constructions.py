#!/usr/bin/env python3
"""Checks, drafts, registration and inventory of the English constructions the chart reader compiles (ID B03F).

`python -I -B scripts/constructions.py [--root DIR] COMMAND`, Python 3.11+, standard library only. Output is JSON.
Exit: 0 ok; 1 problem, drift or refusal; 2 tool error. Every answer says "evidence": "source-text".

  context ID                    one construction of the grammar texts, its digests, tests and state          (read-only)
                                ID is `en/GROUP:NAME` (turns.txt and turns-2.txt are group `turns`) or a bare NAME;
                                a bare NAME that several groups have is refused with the qualified IDs
  validate                      the grammar texts and their include paths, the semantic inputs, and two constructions
                                of one group with the same sequence: different meanings are a conflict, the same a note (read-only)
  inventory [--source STEM] [--group meaning|direction]
                                one object per construction: ID, file, line, means tag, recipe (true when it has a
                                `meaning` line), direction, examples, handler_anchors (`path:line` of the arms that dispatch
                                on the means tag, or UNKNOWN); --group adds `groups`: the IDs under each value (read-only)
  ledger --out PATH             the ledger draft, one tab-separated row per construction from inventory; none_class and
                                dialogue_class come from none-rows.tsv and dialogue-tags.tsv beside PATH, when present (writes PATH)
  impact ID                     what refers to one construction: its means tag, recipe, template, prerequisites, rules,
                                and the lines of crates/ and docs/dialogs that name it; UNKNOWN where it cannot tell (read-only)
  audit --missing-proofs [--none-rows PATH]
                                constructions with no example, no recipe, or `means none` not classified in PATH (read-only)
  register --check [--index P]  compare a derived index with the chart grammar (bare IDs)                     (read-only)
  new ID [--requires A,B] [--view TEXT] [--dry-run]
                                write languages/en/drafts/ID.txt and nothing else; --dry-run prints it        (writes)
  register ID                   validate the draft and insert it into the active grammar text, atomically     (writes)

A draft has the syntax of the grammar text, with a header of `# key: value` lines (id, view, requires, source-digest,
accepted, rejected, affected-tests, binding). The runtime never includes a draft: the bundled include of the chart reader
stays the one active source. `register` refuses a draft whose source digest differs from the digest of the grammar it was
written against, a duplicate ID, an unknown or cyclic `requires`, a malformed binding row, a missing path, and a draft with
no example; it never edits anything else, and a second `register` of the same draft changes nothing. K runs it, not agents.
Source checks cannot certify a loaded binary: a grammar given to graph::load at run time (the lab override), a stale build
or a changed compiler are not seen here.
"""
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python -I` leaves the script folder off the path
from constructions_kit import anchors, audit, draft, ledger, relations  # noqa: E402
from constructions_kit.grammar import (GrammarError, ToolError, check_words, construction_digest,  # noqa: E402
                                       has_recipe, parse_grammar, read_text, requires_of, resolve, rule_warnings)
from constructions_kit.sources import (LAB_FILE, affected_tests, discover, grammar_groups, load_groups,  # noqa: E402
                                       primary_of, qualified_id, source_digest, split_qualified)

CONTRACT = "constructions-1"
INVENTORY_CONTRACT = "constructions-2"
CHECKED = [  # as crates/grammar/src/spec.rs reads them, plus include paths, prerequisites (`requires`) and recipe shapes
    "syntax, blocks, templates, names, duplicates, unknown symbols and features, empty sequences, 256 sequences, per text",
    "include paths of every bundled text (inside the root, present); unknown targets and cycles of requires, per group",
    "a group's texts are joined in runtime order and checked as one text (turns.txt, then turns-2.txt)",
    "a construction has `means` or a `meaning` recipe, or both (both is information on the inventory item); the recipe lines have the shape of CONTRACTS C1",
    "one `direction` line at most; a construction name is unique within its group (the same name in two groups is legal)",
]
UNCHECKED = [
    "example sentences (whether they parse is a chart test), level and means values",
    "templates no construction instantiates (the compiler does not resolve them)",
    "recipe names: acts, events, roles, classes and fixed values are not checked against mcl or the legend; direction reasons",
    "semantic inputs families.txt and verbs.txt: their include paths are checked, their text is not parsed",
    "composition labels (checked at run time), lexicon classes and words, the lab override, the built binary",
]


def direction_of(c):
    for text in c["semantics"]:
        key, _, value = text.partition(" ")
        if key == "direction":
            return value.split()[0]
    return None


def find(groups, ident):
    """The constructions an ID names: a qualified ID names one, a bare name every construction of that name."""
    parsed = split_qualified(ident)
    found = []
    for name, group in groups.items():
        for c in group.grammar.constructions:
            if (parsed is None and c["name"] == ident) or parsed == (name, c["name"]):
                found.append((qualified_id(name, c["name"]), group, c))
    return found


def cmd_validate(root):
    sources, problems = discover(root)
    groups = load_groups(sources, problems)
    warnings, count, report = [], {}, []
    for g in groups.values():
        problems += g.problems()
        warnings += [f"en/{g.name}: recursive rules {w}" for w in rule_warnings(g.refs)]
        for c in g.grammar.constructions:
            count[c["path"]] = count.get(c["path"], 0) + 1
    conflicts, notes = relations.same_sequence(groups)
    problems += conflicts
    for s in sources:
        report.append({"path": s["path"], "role": s["role"], "include_line": s["line"], "group": s["group"],
                       "constructions": count.get(s["path"], 0)})
    return {"ok": not problems, "command": "validate", "contract": CONTRACT, "evidence": "source-text",
            "sources": report, "problems": problems, "warnings": warnings, "notes": notes,
            "checked": CHECKED, "unchecked": UNCHECKED}, (1 if problems else 0)


def cmd_impact(root, ident):
    sources, problems = discover(root)
    groups = load_groups(sources, problems)
    problems += [p for g in groups.values() for p in g.problems()]
    found = find(groups, ident)
    head = {"command": "impact", "contract": INVENTORY_CONTRACT, "evidence": "source-text", "requested": ident}
    if not found:
        return {"ok": False, **head, "error": f"unknown construction ID {ident}", "problems": problems}, 1
    if len(found) > 1:
        return {"ok": False, **head, "error": f"construction name {ident} is in {len(found)} grammar groups: use one qualified ID",
                "candidates": [qid for qid, _, _ in found], "problems": problems}, 1
    qid, group, c = found[0]
    return {"ok": not problems, **head, "id": qid, **relations.impact(root, groups, qid, group, c),
            "problems": problems}, (1 if problems else 0)


def cmd_audit(root, none_rows):
    sources, problems = discover(root)
    groups = load_groups(sources, problems)
    problems += [p for g in groups.values() for p in g.problems()]
    rows = None
    if none_rows is not None and Path(none_rows).is_file():
        rows = audit.read_none_rows(Path(none_rows))
    findings, summary, count, unused = audit.missing_proofs(groups, rows)
    notes = []
    if none_rows is None:
        notes.append("means none is not classified: no --none-rows file was given")
    elif rows is None:
        notes.append(f"means none is not classified: {none_rows} does not exist")
    return {"ok": not findings and not problems, "command": "audit", "contract": INVENTORY_CONTRACT, "evidence": "source-text",
            "check": "missing-proofs", "constructions": count, "summary": summary, "findings": findings,
            "none_rows": none_rows, "none_rows_checked": rows is not None, "none_rows_unused": unused,
            "notes": notes, "problems": problems}, (1 if findings or problems else 0)


def cmd_context(root, ident):
    sources, problems = discover(root)
    if not grammar_groups(sources):
        if problems:
            return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident, "problems": problems}, 1
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable")
    groups = load_groups(sources, problems)
    problems += [p for g in groups.values() for p in g.problems()]
    found = find(groups, ident)
    if not found:
        return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident,
                "error": f"unknown construction ID {ident}", "problems": problems}, 1
    if len(found) > 1:
        return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident,
                "error": f"construction name {ident} is in {len(found)} grammar groups: use one qualified ID",
                "candidates": [qid for qid, _, _ in found], "problems": problems}, 1
    qid, group, c = found[0]
    name = c["name"]
    tpl = next((t for t in group.grammar.templates if t["name"] == c["template"]), None) if c["template"] else None
    tpl_path, tpl_line = group.at(tpl["line"]) if tpl else (None, None)
    used_rules, used_classes = check_words(c["seq"].split(), c["seq_line"], group.grammar,
                                           {r["name"] for r in group.grammar.rules})
    digest, info = source_digest(sources)
    lab_line = next((i + 1 for i, ln in enumerate(read_text(root / LAB_FILE).split("\n")) if "pub fn load(" in ln), None)
    examples = c["examples"]
    recipe_lines = [group.at(line)[1] for line in c["semantics_lines"]]
    return {
        "ok": not problems, "command": "context", "contract": CONTRACT, "id": qid, "requested": ident,
        "evidence": "source-text", "sources": info, "input_digest": digest,
        "construction_digest": construction_digest(group.grammar, c),
        "construction": {"name": name, "id": qid, "source": c["path"], "line": c["file_line"], "template": c["template"],
                         "template_source": tpl_path, "template_line": tpl_line, "seq": c["seq"],
                         "seq_line": group.at(c["seq_line"])[1], "means": c["means"], "semantics": c["semantics"],
                         "semantics_lines": recipe_lines, "level": c["level"], "penalty": c["penalty"]},
        "view": {"means": c["means"], "semantics": c["semantics"], "level": c["level"],
                 "note": "declared fields only"},
        "prerequisites": requires_of(c),
        "sample": examples[0] if examples else None,
        "examples": examples,
        "uses": {"rules": sorted(used_rules), "classes": sorted(used_classes)},
        "affected_tests": affected_tests(root, name),
        "state": {"registered": True, "source": c["path"], "requested": None,
                  "draft": draft.draft_path(name) if (root / draft.draft_path(name)).is_file() else None,
                  "note": "a block in the grammar text is enabled for the chart; a draft is never read by the runtime"},
        "lab_override": {"path": LAB_FILE, "line": lab_line, "function": "load",
                         "effect": "from then on the thread reads with the text given to load, not the bundled file",
                         "detected_in_sources": "not checked: run-time callers are not visible to a source check"},
        "problems": problems,
    }, (1 if problems else 0)


def collect(root, sources, problems, source=None):
    """The constructions of the compiled groups (or of one group) as inventory items, with their recipe field and handler
    anchors, and the input digest. Grammar problems are added to `problems`."""
    groups = load_groups(sources, problems)
    problems.extend(p for g in groups.values() for p in g.problems())
    handlers = anchors.Handlers(root)
    items = []
    for name, group in groups.items():
        if source is not None and name != source:
            continue
        for c in group.grammar.constructions:
            items.append({"id": qualified_id(name, c["name"]), "file": c["path"], "line": c["file_line"], "means": c["means"],
                          "recipe": has_recipe(c), "both_means": c["both_means"] is not None, "semantics": c["semantics"],
                          "direction": direction_of(c) or "unverified",
                          "examples": len(c["examples"]), "handler_anchors": handlers.anchors(c["means"])})
    return items, source_digest(sources)[0]


def cmd_inventory(root, source, group_key):
    sources, problems = discover(root)
    present = grammar_groups(sources)
    if source is not None and source not in present:
        return {"ok": False, "command": "inventory", "contract": INVENTORY_CONTRACT, "source": source,
                "problems": [{"kind": "unknown_source", "message": f"no grammar text {source}: {sorted(present)}"}]}, 1
    items, digest = collect(root, sources, problems, source)
    by_key = {}
    if group_key is not None:
        for item in items:
            key = ("recipe" if item["recipe"] else "means") if group_key == "meaning" else item["direction"]
            by_key.setdefault(key, []).append(item["id"])
    return {"ok": not problems, "command": "inventory", "contract": INVENTORY_CONTRACT, "evidence": "source-text",
            "input_digest": digest, "source": source, "group": group_key, "count": len(items),
            "groups": by_key if group_key is not None else None, "constructions": items,
            "problems": problems}, (1 if problems else 0)


def cmd_ledger(root, out_path):
    """Write the ledger draft (one row per construction) to out_path. The rows are written even when the grammar has a
    problem, so that the draft covers every construction; the problems are listed and the exit is 1."""
    sources, problems = discover(root)
    items, _ = collect(root, sources, problems)
    folder = Path(out_path).resolve().parent
    none_rows, dialogue, side = ledger.side_files(folder)
    problems += side
    table = ledger.rows(items, none_rows, dialogue)
    with open(out_path, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(ledger.tsv(table))
    unknown = sum(1 for row in table if row["handler_anchors"] == anchors.UNKNOWN)
    head = {"command": "ledger", "contract": INVENTORY_CONTRACT, "evidence": "source-text", "out": out_path}
    return {"ok": not problems, **head, "written": True, "rows": len(table),
            "recipe_true": sum(1 for row in table if row["recipe"] == "true"),
            "recipe_false": sum(1 for row in table if row["recipe"] == "false"),
            "handler_anchors_found": len(table) - unknown, "handler_anchors_unknown": unknown,
            "none_rows_read": bool(none_rows), "dialogue_tags_read": bool(dialogue), "problems": problems}, (1 if problems else 0)


def cmd_register_check(root, index_path):
    if index_path is None:
        return {"ok": True, "command": "register", "contract": CONTRACT, "evidence": "source-text",
                "status": "no derived index", "drift": []}, 0
    sources, _ = discover(root)
    primary = primary_of(sources)
    if primary is None:
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable")
    g = parse_grammar(read_text(primary["file"]))
    resolve(g)
    try:
        index = json.loads(Path(index_path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise ToolError(f"cannot read index {index_path}: {exc}") from exc
    entries = index.get("constructions", {}) if isinstance(index, dict) else {}
    drift = []
    if not isinstance(index, dict) or index.get("contract") != CONTRACT:
        drift.append({"kind": "contract", "id": None, "message": f"index contract is not {CONTRACT!r}"})
    current = {c["name"]: c for c in g.constructions}
    for ident, c in current.items():
        if ident not in entries:
            drift.append({"kind": "missing_in_index", "id": ident})
        elif entries[ident].get("digest") != construction_digest(g, c):
            drift.append({"kind": "stale", "id": ident, "expected": construction_digest(g, c),
                          "indexed": entries[ident].get("digest")})
    drift += [{"kind": "missing_in_sources", "id": ident} for ident in entries if ident not in current]
    return {"ok": not drift, "command": "register", "mode": "check", "contract": CONTRACT, "evidence": "source-text",
            "index": index_path, "constructions": len(current), "drift": drift}, (1 if drift else 0)


def build_parser():
    parser = argparse.ArgumentParser(prog="constructions.py", description=__doc__.split("\n")[0],
                                     epilog=__doc__.split("\n", 2)[2], formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help="repository root")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("context", help="one construction, read from the grammar texts").add_argument("id")
    sub.add_parser("validate", help="check the grammar texts and their include paths")
    inv = sub.add_parser("inventory", help="one object per construction, as JSON (read-only)")
    inv.add_argument("--source", default=None, help="only the grammar text of this stem (grammar, complex, questions, turns)")
    inv.add_argument("--group", default=None, choices=("meaning", "direction"), help="also list the IDs under each value")
    imp = sub.add_parser("impact", help="what refers to one construction (read-only)")
    imp.add_argument("id")
    led = sub.add_parser("ledger", help="write the ledger draft, one row per construction (writes --out only)")
    led.add_argument("--out", required=True, help="the TSV file to write; none-rows.tsv and dialogue-tags.tsv beside it are read when present")
    aud = sub.add_parser("audit", help="--missing-proofs: constructions without a proof of their meaning (read-only)")
    aud.add_argument("--missing-proofs", action="store_true", required=True, help="no example, no recipe, or means none unclassified")
    aud.add_argument("--none-rows", default=None, help="tab-separated rows classifying the means none constructions")
    new = sub.add_parser("new", help="write the draft languages/en/drafts/ID.txt (nothing else)")
    new.add_argument("id")
    new.add_argument("--requires", default="", help="comma-separated IDs of constructions this one needs")
    new.add_argument("--view", default="none", help="the view (the meaning the construction gives), as text")
    new.add_argument("--dry-run", action="store_true", help="print the draft and write nothing")
    reg = sub.add_parser("register", help="insert a draft into the active text, or (--check) compare an index")
    reg.add_argument("id", nargs="?", default=None, help="the draft to register")
    reg.add_argument("--check", action="store_true", help="only compare a derived index with the sources")
    reg.add_argument("--index", default=None, help="JSON index keyed by ID (with --check)")
    reg.add_argument("--source-digest", default=None, help="the `input_digest` of `context` just read; replaces the draft's")
    return parser


def main(argv=None, out=sys.stdout):
    args = build_parser().parse_args(argv)
    root = Path(args.root).resolve()
    try:
        if args.command == "context":
            result, code = cmd_context(root, args.id)
        elif args.command == "validate":
            result, code = cmd_validate(root)
        elif args.command == "inventory":
            result, code = cmd_inventory(root, args.source, args.group)
        elif args.command == "impact":
            result, code = cmd_impact(root, args.id)
        elif args.command == "audit":
            result, code = cmd_audit(root, args.none_rows)
        elif args.command == "ledger":
            result, code = cmd_ledger(root, args.out)
        elif args.command == "new":
            result, code = draft.cmd_new(root, args.id, args.requires, args.view, args.dry_run)
        elif args.check:
            result, code = cmd_register_check(root, args.index)
        elif args.id is None:
            build_parser().error("register needs the ID of a draft, or --check")
        else:
            result, code = draft.cmd_register(root, args.id, args.source_digest)
    except GrammarError as exc:
        result, code = {"ok": False, "command": args.command, "contract": CONTRACT,
                        "problems": [{"kind": "compile", "source": exc.source, "line": exc.line, "message": exc.message}]}, 1
    except (ToolError, OSError) as exc:
        result, code = {"ok": False, "command": args.command, "contract": CONTRACT, "error": str(exc)}, 2
    result.setdefault("contract", CONTRACT)
    out.write(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main())
