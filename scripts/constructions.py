#!/usr/bin/env python3
"""Checks, drafts and registration of the English constructions the chart reader compiles (ID B03F).

`python -I -B scripts/constructions.py [--root DIR] COMMAND`, Python 3.11+, standard library only. Output is JSON.
Exit: 0 ok; 1 problem, drift or refusal; 2 tool error. Every answer says "evidence": "source-text".

  context ID                    one construction of the active grammar text, its digests, tests and state   (read-only)
  validate                      the active grammar text and its include paths                                (read-only)
  register --check [--index P]  compare a derived index with the sources                                     (read-only)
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
from constructions_kit import draft  # noqa: E402
from constructions_kit.grammar import (GrammarError, ToolError, check_words, construction_digest,  # noqa: E402
                                       graph_problems, parse_grammar, read_text, requires_of, resolve, rule_warnings)
from constructions_kit.sources import (LAB_FILE, affected_tests, discover, primary_of, source_digest)  # noqa: E402

CONTRACT = "constructions-1"
CHECKED = [  # as crates/grammar/src/spec.rs reads them, plus include paths and prerequisites (`requires`)
    "syntax, blocks, templates, names, duplicates, unknown symbols and features, empty sequences, 256 sequences",
    "include paths of the bundled grammar files (inside the root, present); unknown targets and cycles of requires",
]
UNCHECKED = [
    "example sentences (whether they parse is a chart test), level and means values",
    "templates no construction instantiates (the compiler does not resolve them)",
    "composition labels (checked at run time), lexicon classes and words, the lab override, the built binary",
]


def cmd_validate(root):
    sources, problems = discover(root)
    warnings, report = [], []
    for s in sources:
        entry = {"path": s["path"], "role": s["role"], "include_line": s["line"], "constructions": 0}
        report.append(entry)
        if s["file"] is None:
            continue
        try:
            g = parse_grammar(read_text(s["file"]))
            refs = resolve(g)
        except GrammarError as exc:
            problems.append({"kind": "compile", "source": s["path"], "line": exc.line, "message": exc.message})
            continue
        problems += [{**p, "source": s["path"]} for p in graph_problems(g)]
        warnings += [f"{s['path']}: recursive rules {w}" for w in rule_warnings(refs)]
        entry["constructions"] = len(g.constructions)
    return {"ok": not problems, "command": "validate", "contract": CONTRACT, "evidence": "source-text",
            "sources": report, "problems": problems, "warnings": warnings,
            "checked": CHECKED, "unchecked": UNCHECKED}, (1 if problems else 0)


def cmd_context(root, ident):
    sources, problems = discover(root)
    primary = primary_of(sources)
    if primary is None:
        if problems:
            return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident, "problems": problems}, 1
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable")
    g = parse_grammar(read_text(primary["file"]))
    resolve(g)
    problems += [{**p, "source": primary["path"]} for p in graph_problems(g)]
    c = next((x for x in g.constructions if x["name"] == ident), None)
    if c is None:
        return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident,
                "error": f"unknown construction ID {ident}"}, 1
    tpl = next((t for t in g.templates if t["name"] == c["template"]), None) if c["template"] else None
    used_rules, used_classes = check_words(c["seq"].split(), c["seq_line"], g, {r["name"] for r in g.rules})
    digest, info = source_digest(sources)
    lab_line = next((i + 1 for i, ln in enumerate(read_text(root / LAB_FILE).split("\n")) if "pub fn load(" in ln), None)
    examples = c["examples"]
    return {
        "ok": not problems, "command": "context", "contract": CONTRACT, "id": ident, "evidence": "source-text",
        "sources": info, "input_digest": digest, "construction_digest": construction_digest(g, c),
        "construction": {"name": c["name"], "source": primary["path"], "line": c["line"], "template": c["template"],
                         "template_line": tpl["line"] if tpl else None, "seq": c["seq"], "seq_line": c["seq_line"],
                         "means": c["means"], "level": c["level"], "penalty": c["penalty"]},
        "view": {"means": c["means"], "level": c["level"], "note": "declared fields only"},
        "prerequisites": requires_of(c),
        "sample": examples[0] if examples else None,
        "examples": examples,
        "uses": {"rules": sorted(used_rules), "classes": sorted(used_classes)},
        "affected_tests": affected_tests(root, ident),
        "state": {"registered": True, "source": primary["path"], "requested": None,
                  "draft": draft.draft_path(ident) if (root / draft.draft_path(ident)).is_file() else None,
                  "note": "a block in the active text is enabled for the chart; a draft is never read by the runtime"},
        "lab_override": {"path": LAB_FILE, "line": lab_line, "function": "load",
                         "effect": "from then on the thread reads with the text given to load, not the bundled file",
                         "detected_in_sources": "not checked: run-time callers are not visible to a source check"},
        "problems": problems,
    }, (1 if problems else 0)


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
    sub.add_parser("context", help="one construction, read from the active grammar text").add_argument("id")
    sub.add_parser("validate", help="check the active grammar text and its include paths")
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
                        "problems": [{"kind": "compile", "line": exc.line, "message": exc.message}]}, 1
    except (ToolError, OSError) as exc:
        result, code = {"ok": False, "command": args.command, "contract": CONTRACT, "error": str(exc)}, 2
    result.setdefault("contract", CONTRACT)
    out.write(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main())
