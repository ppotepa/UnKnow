#!/usr/bin/env python3
"""Extension CLI for the generated motive rules (contract C-RULE v2): one tool an agent can use without other navigation.

Run with `python -I -B scripts/rules.py [--root DIR] COMMAND [--text]`; Python 3.10+, standard library only.
Output is JSON; `--text` prints it for people. A failure is still JSON, `{"ok": false, "problems": [...]}`, exit 1.

  contract                   the v2 contract: Rust signatures, files, ranking anchor, privacy guarantees        (read-only)
  context ID                 one bundle: contract, files to create or edit, tests, deps, validation commands    (read-only)
  new ID [--after A,B] [--dry-run]
                             create motive/rules/ID/{manifest.txt,mod.rs,tests.rs} (disabled, compiled) and the index
                             (`add motive ID` is the same command)                                               (writes)
  register [--check]         render motive/rules/index.rs; --check only reports a stale index                   (writes unless --check; `sync` is the same)
  deps ID                    run order, predecessors, dependents, cycles                                         (read-only)
  tests ID                   existing test file and cargo filter, or the planned ones                            (read-only)
  validate [ID]              manifests, ids, index freshness, wiring, contract version, and the cargo commands for K; runs no cargo
  list, check                the sources in run order; every rule valid, index current, wiring present           (read-only)

Run order: the built-in SOURCES of candidates.rs in their declared order, then the generated rules, topologically sorted
over `after`, ties broken by id in byte order. Only enabled rules run; a disabled rule is still compiled and listed.

Two profiles are kept apart: `requested_profile` (the manifests) and `index_profile` (the generated index.rs); `status` is
current, stale or unknown, and `evidence` is always `source-text`: a statement about files, never about a compiled binary.
The text checks ignore comments but are not a Rust parser; the compiler and the Rust test named in `id_authority` are the proof.

Failure safety: `new` builds the rule in `rules/.tmp-ID`, renames it into place and only then writes the index (through a
temporary file and a rename). A crash between the two leaves a complete rule and a stale index, which `check` reports and
`register` repairs. The index is compared with line ends normalised, so a CRLF checkout is not stale.
"""
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python -I` leaves the script folder off the path
from rules_kit import commands, core, sources as src, templates  # noqa: E402,F401
from rules_kit.commands import (add_rule, context, contract_info, deps_info, register, sync, tests_command,  # noqa: E402,F401
                                validate_info)
from rules_kit.core import (CONTRACT, CONTRACT_VERSION, FAMILY, SUPPORTED_VERSIONS, Layout, RuleError, SimulatedCrash,  # noqa: E402,F401
                            analyze, builtin_ids, check, parse_manifest, render_index)

COMMANDS = {"add": "new", "sync": "register"}


def text_of(value, indent=0):
    """A readable rendering of a JSON-ready value, one key per line."""
    pad = "  " * indent
    if isinstance(value, dict):
        return "\n".join(f"{pad}{k}:" + (" " + str(v) if not isinstance(v, (dict, list)) or not v else "\n" + text_of(v, indent + 1))
                         for k, v in value.items())
    if isinstance(value, list):
        return "\n".join(f"{pad}- " + (str(v) if not isinstance(v, (dict, list)) else "\n" + text_of(v, indent + 1)) for v in value)
    return f"{pad}{value}"


def build_parser():
    p = argparse.ArgumentParser(prog="rules.py", description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 2)[2],
                                formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help="checkout root")
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--text", action="store_true", help="plain text for people instead of JSON")
    sub = p.add_subparsers(dest="command", required=True, metavar="COMMAND")

    def command(name, help, description, aliases=()):
        return sub.add_parser(name, aliases=list(aliases), parents=[common], help=help, description=description,
                              formatter_class=argparse.RawDescriptionHelpFormatter)

    command("contract", "the C-RULE v2 contract (read-only)", "Prints contract version 2: the Rust signatures, the contract files, "
            "the ranking anchor and the privacy guarantees. Reads nothing from the checkout.")
    c = command("context", "one bundle for an agent (read-only)", "One bundle for rule ID (built-in, existing or new): the contract, "
                "the files to create or edit, tests with their cargo filter, deps, both profiles and the validation commands.")
    c.add_argument("id")
    n = command("new", "create a disabled rule and the index (writes)", "Creates crates/town/src/motive/rules/ID/{manifest.txt,mod.rs,"
                "tests.rs} in the v2 shape (disabled, but compiled) and re-renders the index. `add motive ID` is the same command.",
                aliases=["add"])
    n.add_argument("names", nargs="+", metavar="[motive] ID", help="the rule id (an optional leading `motive` is accepted)")
    n.add_argument("--after", default="", help="comma-separated ids (built-in or rule) this rule runs after")
    n.add_argument("--dry-run", action="store_true", help="print the plan, write nothing")
    r = command("register", "render rules/index.rs (writes unless --check)", "Renders the generated index (CONTRACT, RULES, MODULE_IDS). "
                "With --check nothing is written and a stale index is the failure. `sync` is the same command.", aliases=["sync"])
    r.add_argument("--check", action="store_true", help="read-only: fail when the index is stale")
    d = command("deps", "run order, predecessors, cycles (read-only)", "The resolved run order, the predecessors and dependents of ID "
                "and any cycle among the rules.")
    d.add_argument("id")
    t = command("tests", "test file and cargo filter (read-only)", "The test file of ID and the cargo filter that selects its tests; "
                "existing files are verified, a new rule's are marked planned.")
    t.add_argument("id")
    v = command("validate", "all checks, plus the cargo commands for K (read-only)", "Manifests, ids, index freshness, wiring and the "
                "contract version, and the cargo commands for K to run. It runs no cargo.")
    v.add_argument("id", nargs="?")
    command("list", "the sources in run order (read-only)", "The built-in sources, then the generated rules, in run order.")
    command("check", "every rule valid, index current, wiring present (read-only)", "The same analysis as `validate` (manifests, ids, index freshness, wiring, contract version), reported as one list.")
    return p


def dump(obj):
    return json.dumps(obj, indent=2, sort_keys=True)


def rule_id(args):
    names = [x for x in args.names if x != FAMILY or len(args.names) == 1]
    if len(names) != 1:
        raise RuleError("expected `new ID` (or `add motive ID`)")
    return names[0]


def main(argv=None, out=None):
    out = out or sys.stdout
    args = build_parser().parse_args(argv)
    args.command = COMMANDS.get(args.command, args.command)
    layout = Layout(args.root)

    def show(info, ok_key="ok"):
        print(text_of(info) if args.text else dump(info), file=out)
        return 0 if info.get(ok_key, True) else 1

    try:
        if args.command == "list":
            a = analyze(layout)
            rows = [(b, "builtin", True) for b in a.builtins] + [(x, "rule", a.rules[x].enabled) for x in a.order]
            if args.text:
                for n, (rid, kind, on) in enumerate(rows, 1):
                    print(f"{n:2} {rid} {kind} {'enabled' if on else 'disabled'}", file=out)
                for p in a.all_problems:
                    print(f"problem: {p}", file=out)
            else:
                print(dump({"ok": not a.all_problems, "sources": [{"position": n, "id": rid, "kind": kind, "enabled": on}
                                                                   for n, (rid, kind, on) in enumerate(rows, 1)],
                            "problems": a.all_problems, "status": a.profiles["status"], "evidence": "source-text"}), file=out)
            return 1 if a.all_problems else 0
        if args.command == "contract":
            return show(contract_info(layout))
        if args.command == "context":
            return show(context(layout, args.id))
        if args.command == "new":
            after = tuple(s.strip() for s in args.after.split(",") if s.strip())
            return show(add_rule(layout, rule_id(args), after, args.dry_run))
        if args.command == "register":
            info = register(layout, args.check)
            if args.text and not args.check:
                print("index written" if info["changed"] else "index unchanged", file=out)
                return 0
            return show(info)
        if args.command == "deps":
            return show(deps_info(layout, args.id))
        if args.command == "tests":
            return show(tests_command(layout, args.id))
        if args.command == "validate":
            return show(validate_info(layout, args.id))
        problems, a = check(layout)
        if args.text:
            for p in problems:
                print(f"FAIL: {p}", file=out)
            if not problems:
                print(f"ok: {len(a.rules)} generated rules, {sum(x.enabled for x in a.rules.values())} enabled", file=out)
        else:
            print(dump({"ok": not problems, "problems": problems, "rules": len(a.rules), "enabled": sum(x.enabled for x in a.rules.values()),
                        "id_authority": src.ID_AUTHORITY, **a.profiles}), file=out)
        return 1 if problems else 0
    except RuleError as e:
        if args.text:
            print(f"error: {e}", file=sys.stderr)
        else:
            text = str(e)
            print(dump({"ok": False, "problems": text.split("\n  ") if "\n  " in text else [text]}), file=out)
        return 1


if __name__ == "__main__":
    sys.exit(main())
