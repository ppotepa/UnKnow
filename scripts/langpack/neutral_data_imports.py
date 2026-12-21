#!/usr/bin/env python3
"""Rewrite the `lingua::english::...` paths of the data names that moved to neutral modules (contract C-B15, batch B15a).

Rewrites `use` statements and full paths (outside `//` lines) in crates/{town,phrase,app-game,app-headless}/src from the
`english` path to the neutral one. A use tree that mixes moved and kept names is split: the kept names stay in a
`use lingua::english::...` line, each neutral module gets its own line. Nothing else is edited. The renamed forms keep their
old local name (`VerbForm as VForm`). Writes `file<TAB>lines changed` rows to the table given by --out.

usage: python -I -B scripts/langpack/neutral_data_imports.py --out <tsv> [--dry]
"""
import difflib
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CRATES = ["town", "phrase", "app-game", "app-headless"]

MAP = {}


def add(old_mod, names, new_mod):
    for n in names:
        MAP[(old_mod, n)] = (new_mod, n)


add("lead", ["Response", "Leaving", "Recall", "Range", "Asked", "Known"], "response")
add("dialogue", ["Form", "Held", "Story", "Detail", "Alias", "Condition", "Route", "Kin", "Work", "Hours", "Residence",
                 "Notice", "Personal", "Payment", "Goods"], "asked")
add("reference", ["Mention", "Kind", "KEEP", "RepairRequest", "BackReference", "Asker"], "mentions")
add("learn", ["Hypothesis", "Known", "Refusal", "Attr"], "learn_kinds")
add("graph::verdict", ["Trouble", "Kind", "Slot"], "verdict")
add("constructions", ["Idiom", "IDIOM_SIZES", "Setting", "Who", "nobody"], "voice")
add("compose", ["Style"], "voice")
add("manner", ["WHOLE", "Speech", "speech"], "voice")
add("", ["Variation", "PHRASES", "Vocative"], "voice")
add("moves", ["fragment"], "voice")
add("", ["rests_on_class"], "acts")
add("peel", ["Kind"], "peel_kinds")
MAP[("morph", "NForm")] = ("voice", "NounForm")
MAP[("morph", "VForm")] = ("voice", "VerbForm")
OLD_NAME = {"NounForm": "NForm", "VerbForm": "VForm"}

USE_RE = re.compile(r"^([ \t]*)((?:pub(?:\([^)]*\))?[ \t]+)?)use[ \t]+lingua::english::([^;]*);", re.M)


def parse_tree(s):
    s = s.strip()
    pos = [0]

    def ws():
        while pos[0] < len(s) and s[pos[0]].isspace():
            pos[0] += 1

    def ident():
        ws()
        m = re.compile(r"[A-Za-z_0-9]+").match(s, pos[0])
        if not m:
            raise ValueError(s)
        pos[0] = m.end()
        return m.group(0)

    def tree(prefix):
        out = []
        ws()
        if s[pos[0]] == "{":
            pos[0] += 1
            while True:
                ws()
                if s[pos[0]] == "}":
                    pos[0] += 1
                    break
                out += tree(prefix)
                ws()
                if s[pos[0]] == ",":
                    pos[0] += 1
            return out
        name = ident()
        ws()
        if s.startswith("::", pos[0]):
            pos[0] += 2
            return tree(prefix + [name])
        alias = None
        if s.startswith("as", pos[0]) and s[pos[0] + 2:pos[0] + 3].isspace():
            pos[0] += 2
            alias = ident()
        if name == "self":
            return [(tuple(prefix), alias, True)]
        return [(tuple(prefix + [name]), alias, False)]

    leaves = tree([])
    ws()
    assert pos[0] == len(s), s
    return leaves


def leaf_text(segs, alias, is_self):
    t = "::".join(segs)
    return t + (f" as {alias}" if alias else "")


def rewrite_use(m):
    indent, vis, body = m.group(1), m.group(2), m.group(3)
    try:
        leaves = parse_tree(body)
    except (ValueError, IndexError, AssertionError):
        return m.group(0)
    keep, moved = [], {}
    for segs, alias, is_self in leaves:
        key = ("::".join(segs[:-1]), segs[-1]) if not is_self else None
        if key and key in MAP:
            mod, new = MAP[key]
            if alias is None and new in OLD_NAME:
                alias = OLD_NAME[new]
            moved.setdefault(mod, []).append(new + (f" as {alias}" if alias else ""))
        else:
            keep.append(leaf_text(segs, alias, is_self))
    if not moved:
        return m.group(0)
    lines = []
    if keep:
        body = keep[0] if len(keep) == 1 else "{" + ", ".join(keep) + "}"
        lines.append(f"{indent}{vis}use lingua::english::{body};")
    for mod in sorted(moved):
        names = moved[mod]
        body = names[0] if len(names) == 1 else "{" + ", ".join(names) + "}"
        lines.append(f"{indent}{vis}use lingua::{mod}::{body};")
    return "\n".join(lines)


def path_regex():
    alts = [re.escape(mod + "::" if mod else "") + re.escape(name)
            for (mod, name), _ in sorted(MAP.items(), key=lambda kv: -len(kv[0][0] + kv[0][1]))]
    return re.compile(r"lingua::english::(" + "|".join(alts) + r")\b(?!::\s*\{)")


PATH_RE = path_regex()


def rewrite_path(m):
    mod, _, name = m.group(1).rpartition("::")
    new_mod, new = MAP[(mod, name)]
    return f"lingua::{new_mod}::{new}"


def rewrite_text(text):
    text = USE_RE.sub(rewrite_use, text)
    out = []
    for line in text.split("\n"):
        out.append(line if line.lstrip().startswith("//") else PATH_RE.sub(rewrite_path, line))
    return "\n".join(out)


def main():
    args = sys.argv[1:]
    dry = "--dry" in args
    out = args[args.index("--out") + 1] if "--out" in args else None
    report = []
    for crate in CRATES:
        base = os.path.join(ROOT, "crates", crate, "src")
        for dp, _, fs in os.walk(base):
            for f in sorted(fs):
                if not f.endswith(".rs"):
                    continue
                p = os.path.join(dp, f)
                old = open(p, encoding="utf-8", newline="").read()
                new = rewrite_text(old)
                if new != old:
                    ol, nl = old.split("\n"), new.split("\n")
                    changed = sum(max(i2 - i1, j2 - j1) for t, i1, i2, j1, j2 in
                                  difflib.SequenceMatcher(None, ol, nl, autojunk=False).get_opcodes() if t != "equal")
                    report.append((os.path.relpath(p, ROOT).replace("\\", "/"), changed))
                    if not dry:
                        open(p, "w", encoding="utf-8", newline="").write(new)
    if out:
        with open(out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("file\tlines_changed\n")
            for p, n in report:
                fh.write(f"{p}\t{n}\n")
    print(f"{len(report)} files, {sum(n for _, n in report)} lines")


if __name__ == "__main__":
    main()
