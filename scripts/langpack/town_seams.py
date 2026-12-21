#!/usr/bin/env python3
"""Count the English types that the game crates name through lingua::english.

Scope: every .rs file under crates/{town,phrase,talk,app-game,app-headless}/src.
Read-only on the sources; writes town-seams-static.tsv, town-seams-names.tsv and
town-seams-summary.txt to --out.

Method (text based, no Rust parser):
  * comments and the contents of string and char literals are blanked (lengths kept);
  * every use item is parsed as a tree; names reached through lingua::english are
    collected ("english" or "neutral" routes), and names reached through a re-export
    `pub use lingua::english::X` in the same crate are collected as "via-crate";
  * code paths `lingua::english::a::B` (and paths through a module alias of the
    english module) collect the first capitalised segment, else the last segment;
  * a glob import of lingua::english adds every name that english/mod.rs exports,
    minus names the file imports explicitly or defines itself, keeping only those
    that occur;
  * a name is counted as a whole word in the code with the use items blanked. A
    lower-case name (module or function) counts only where it is followed by `(` or
    `::` and is not a method call, because a local variable such as `plan` would
    otherwise match;
  * uses inside `#[cfg(test)] mod name { ... }` blocks are counted apart. A file is a
    test file when its name ends in tests.rs, when it sits under a tests folder, when a
    `#[cfg(test)] mod` declaration of its parent includes it, or when it has `#![cfg(test)]`.
"""
import argparse
import os
import posixpath
import re
import sys
from collections import defaultdict

CRATES = ["town", "phrase", "talk", "app-game", "app-headless"]
ENGLISH_MOD = "crates/lingua/src/english/mod.rs"
USE_RE = re.compile(r"(?m)^[ \t]*(?:pub(?:\s*\([^)]*\))?\s+)?use\s[^;]*;")
TOKEN_RE = re.compile(r"::|[{},*;]|[A-Za-z_][A-Za-z0-9_]*")
RAW_START_RE = re.compile(r'(?:br|r)(#*)"')
TEST_MOD_RE = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+\w+\s*\{")
DECL_TEST_RE = re.compile(r"#\[cfg\(test\)\]\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(\w+)\s*;")
INNER_TEST_RE = re.compile(r"(?m)^\s*#!\[cfg\(test\)\]")
DEFINED_RE = re.compile(r"\b(?:struct|enum|trait|type|fn|const|static|mod|union)\s+(\w+)")
PATH_ATTR_RE = re.compile(r'path\s*=\s*"([^"]+)"')
ENGLISH_ITEM_RE = re.compile(r"(?m)^(?:#\[[^\n]*\]\s*)*pub\s+(?:mod|struct|enum|trait|fn|const|static|type)\s+(\w+)")


def strip_code(raw):
    """Same-length copy of raw with comments and literal contents blanked to spaces."""
    out = list(raw)
    n = len(raw)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    i = 0
    while i < n:
        c = raw[i]
        nxt = raw[i + 1] if i + 1 < n else ""
        if c == "/" and nxt == "/":
            j = raw.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif c == "/" and nxt == "*":
            depth, j = 0, i
            while j < n:
                if raw.startswith("/*", j):
                    depth += 1
                    j += 2
                elif raw.startswith("*/", j):
                    depth -= 1
                    j += 2
                    if depth == 0:
                        break
                else:
                    j += 1
            blank(i, j)
            i = j
        elif c in "rb" and not (i > 0 and (raw[i - 1].isalnum() or raw[i - 1] == "_")) and RAW_START_RE.match(raw, i):
            m = RAW_START_RE.match(raw, i)
            close = '"' + m.group(1)
            end = raw.find(close, m.end())
            end = n if end < 0 else end
            blank(m.end(), end)
            i = min(n, end + len(close))
        elif c == '"':
            j = i + 1
            while j < n and raw[j] != '"':
                j += 2 if raw[j] == "\\" else 1
            blank(i + 1, min(j, n))
            i = j + 1
        elif c == "'":
            if nxt == "\\":
                j = raw.find("'", i + 3)
                if 0 < j - i <= 12:
                    blank(i + 1, j)
                    i = j + 1
                else:
                    i += 1
            elif i + 2 < n and raw[i + 2] == "'":
                blank(i + 1, i + 2)
                i += 3
            else:
                i += 1
        else:
            i += 1
    return "".join(out)


def use_statements(code):
    """Yield (match, body, is_pub, is_top) for every use item; is_top: at column 0 (module level)."""
    for m in USE_RE.finditer(code):
        text = m.group(0).strip()
        yield m, text[text.index("use") + 3:-1], text.startswith("pub"), m.group(0)[:1] not in (" ", "\t")


def parse_use(body):
    """Entries (segments, alias, is_glob) of one use tree."""
    toks = TOKEN_RE.findall(body)
    pos = [0]

    def peek():
        return toks[pos[0]] if pos[0] < len(toks) else None

    def tree(prefix):
        t = peek()
        if t == "::":
            pos[0] += 1
            return tree(prefix)
        if t == "{":
            pos[0] += 1
            out = []
            while peek() not in ("}", None):
                out += tree(prefix)
                if peek() == ",":
                    pos[0] += 1
            pos[0] += 1
            return out
        if t == "*":
            pos[0] += 1
            return [(tuple(prefix), None, True)]
        if t is None:
            return []
        pos[0] += 1
        if not (t[0].isalpha() or t[0] == "_"):
            return []
        segs = list(prefix) if t == "self" and peek() != "::" else prefix + [t]
        if peek() == "::":
            pos[0] += 1
            return tree(segs)
        alias = None
        if peek() == "as":
            pos[0] += 1
            alias = peek()
            pos[0] += 1
        return [(tuple(segs), alias, False)]

    return tree([])


def english_surface(code):
    """Names that lingua::english exports, and those that are pure re-exports of neutral modules."""
    exported, neutral = set(ENGLISH_ITEM_RE.findall(code)), set()
    for _m, body, is_pub, _top in use_statements(code):
        if not is_pub:
            continue
        for segs, alias, glob in parse_use(body):
            if glob or not segs:
                continue
            exported.add(alias or segs[-1])
            if segs[0] == "crate":
                neutral.add(alias or segs[-1])
    return exported, neutral


def modkey(rel_src):
    """Module path of a file under src: () for lib.rs, main.rs and the crate root."""
    parts = rel_src.split("/")
    last = parts[-1]
    if last in ("lib.rs", "main.rs", "mod.rs"):
        return tuple(parts[:-1])
    return tuple(parts[:-1]) + (last[:-3],)


def declared_test_targets(rel, rec, known):
    """Files that a `#[cfg(test)] mod name;` declaration of this file pulls in."""
    out = set()
    folder = posixpath.dirname(rel)
    stem = posixpath.basename(rel)[:-3]
    for m in DECL_TEST_RE.finditer(rec["code"]):
        pm = PATH_ATTR_RE.search(rec["raw"][m.start(1):m.end(1)])
        if pm:
            cands = [posixpath.normpath(posixpath.join(folder, pm.group(1)))]
        else:
            base = folder if stem in ("mod", "lib", "main") else posixpath.join(folder, stem)
            name = m.group(2)
            cands = [posixpath.join(base, name + ".rs"), posixpath.join(base, name, "mod.rs")]
        out.update(c for c in cands if c in known)
    return out


def occurrences(code, name):
    """Offsets of the name as a whole word. A lower-case name counts only as a call or a path
    head (not a method, not a local); a word after `Type::` is a variant or associated item of
    that type, not the english name, and is left out."""
    if name[0].islower():
        pat = r"(?<![\w.])%s(?!\w)(?=\s*(?:\(|::))" % re.escape(name)
    else:
        pat = r"(?<!\w)%s(?!\w)" % re.escape(name)
    out = []
    for m in re.finditer(pat, code):
        before = re.search(r"(\w+)::\s*$", code[max(0, m.start() - 80):m.start()])
        if not (before and before.group(1)[0].isupper()):
            out.append(m.start())
    return out


def test_spans(code):
    spans = []
    for m in TEST_MOD_RE.finditer(code):
        start, depth, j = m.end() - 1, 0, m.end() - 1
        while j < len(code):
            if code[j] == "{":
                depth += 1
            elif code[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        spans.append((start, j))
    return spans


def resolve(crate, rel_src, segs):
    """A crate-internal use path as (kind, module path + item): kind "pub" for crate:: paths
    (only pub re-exports are visible), "all" for self:: and super:: (private imports of an
    ancestor are visible to its descendants). None for any other path."""
    if not segs:
        return None
    if segs[0] == "crate":
        kind, base, rest = "pub", (), list(segs[1:])
    elif segs[0] in ("self", "super"):
        kind, base, rest = "all", modkey(rel_src), list(segs)
        while rest and rest[0] in ("self", "super"):
            if rest[0] == "super":
                base = base[:-1]
            rest = rest[1:]
    else:
        return None
    return kind, tuple(base) + tuple(rest)


def analyze(rec, exported, neutral, reexports_pub, reexports_all):
    """Collect and count the english names of one file."""
    code = rec["code"]
    entries = []
    for _m, body, _pub, _top in use_statements(code):
        entries.extend(parse_use(body))
    body_code = USE_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), code)

    bindings, modalias, globs, via_glob = {}, set(), False, False
    via_globs = {}
    for segs, alias, glob in entries:
        if segs[:2] == ("lingua", "english"):
            if glob:
                globs = True
            elif len(segs) == 2:
                modalias.add(alias or "english")
            else:
                canon = segs[-1]
                bindings.setdefault(alias or canon, (canon, "neutral" if canon in neutral else "english"))
            continue
        hit = resolve(rec["crate"], rec["rel_src"], segs)
        if hit is None:
            continue
        kind, path = hit
        tables = reexports_pub if kind == "pub" else reexports_all
        if glob:
            via_glob = True
            for name, canon in tables.get((rec["crate"], path), {}).items():
                via_globs.setdefault(name, canon)
        elif path:
            table = tables.get((rec["crate"], path[:-1]), {})
            if path[-1] in table:
                bindings.setdefault(alias or path[-1], (table[path[-1]], "via-crate"))

    path_only = {}  # name reached only by code paths -> offsets of those path occurrences

    def add_path(m):
        segs = [(mm.group(1), m.start(1) + mm.start(1)) for mm in re.finditer(r"::(\w+)", m.group(1))]
        if not segs:
            return
        name, off = next(((s, o) for s, o in segs if s[0].isupper()), segs[-1])
        if name not in bindings:
            bindings[name] = (name, "neutral" if name in neutral else "english")
            path_only[name] = [off]
        elif name in path_only:
            path_only[name].append(off)

    for m in re.finditer(r"\blingua::english((?:::\w+)*)", body_code):
        add_path(m)
    for alias in modalias:
        for m in re.finditer(r"(?<!\w)%s((?:::\w+)+)" % re.escape(alias), body_code):
            add_path(m)

    glob_only = set()
    defined = set(DEFINED_RE.findall(body_code))
    for name, canon in sorted(via_globs.items()):
        if name not in bindings and name not in defined:
            bindings[name] = (canon, "via-crate")
            glob_only.add(name)
    if globs:
        for name in sorted(exported - set(bindings) - defined):
            bindings[name] = (name, "neutral" if name in neutral else "english")
            glob_only.add(name)
    for name in list(path_only):
        if name in via_globs or (globs and name in exported):
            del path_only[name]  # a glob also brings it: count every whole-word use

    spans = [] if rec["test"] else test_spans(code)
    keys, positions, glob_hits = {}, [], set()
    for local, (canon, route) in bindings.items():
        pos = path_only[local] if local in path_only else occurrences(body_code, local)
        if local in glob_only and not pos:
            continue
        if local in glob_only:
            glob_hits.add(canon)
        in_test = sum(1 for p in pos if any(a <= p <= b for a, b in spans)) if not rec["test"] else len(pos)
        t_tot, t_it = keys.get((canon, route), (0, 0))
        keys[(canon, route)] = (t_tot + len(pos), t_it + in_test)
        positions.extend((p, local, canon, route) for p in pos)
    return {"keys": keys, "glob": globs, "via_glob": via_glob, "glob_hits": glob_hits, "positions": positions}


def main():
    ap = argparse.ArgumentParser(description="Count lingua::english names in the game crates (packet B14-H5).")
    ap.add_argument("--root", default=".", help="checkout root")
    ap.add_argument("--out", required=True, help="output folder")
    ap.add_argument("--explain", default=None, help="repo-relative file: list every counted occurrence")
    args = ap.parse_args()
    root = os.path.abspath(args.root)
    with open(os.path.join(root, ENGLISH_MOD), encoding="utf-8") as fh:
        exported, neutral = english_surface(strip_code(fh.read()))
    if not exported:
        sys.exit("no exports found in " + ENGLISH_MOD)

    files = {}
    for c in CRATES:
        base = os.path.join(root, "crates", c, "src")
        for dp, dn, fns in os.walk(base):
            dn.sort()
            for fn in sorted(fns):
                if not fn.endswith(".rs"):
                    continue
                full = os.path.join(dp, fn)
                with open(full, encoding="utf-8", errors="replace") as fh:
                    raw = fh.read()
                rel = os.path.relpath(full, root).replace(os.sep, "/")
                files[rel] = {"crate": c, "rel_src": os.path.relpath(full, base).replace(os.sep, "/"),
                              "raw": raw, "code": strip_code(raw)}

    # english names imported at module level, per module: pub ones (for crate:: paths) and all
    # (for self:: and super:: paths, where private imports of an ancestor are visible)
    reexports_pub, reexports_all = {}, {}
    for rec in files.values():
        for _m, body, is_pub, top in use_statements(rec["code"]):
            if not top:
                continue
            for segs, alias, glob in parse_use(body):
                if glob or segs[:2] != ("lingua", "english") or len(segs) < 3:
                    continue
                key = (rec["crate"], modkey(rec["rel_src"]))
                reexports_all.setdefault(key, {})[alias or segs[-1]] = segs[-1]
                if is_pub:
                    reexports_pub.setdefault(key, {})[alias or segs[-1]] = segs[-1]

    targets = set()
    for rel, rec in files.items():
        targets |= declared_test_targets(rel, rec, set(files))
    for rel, rec in files.items():
        parts = rec["rel_src"].split("/")
        rec["test"] = (posixpath.basename(rel).endswith("tests.rs") or "tests" in parts[:-1]
                       or rel in targets or bool(INNER_TEST_RE.search(rec["code"])))

    recs = []
    for rel in sorted(files):
        rec = files[rel]
        res = analyze(rec, exported, neutral, reexports_pub, reexports_all)
        parts = rec["rel_src"].split("/")
        recs.append({"crate": rec["crate"], "module": parts[0], "rel": rel, "test": rec["test"],
                     "lines": len(rec["raw"].splitlines()), **res, "raw": rec["raw"], "code": rec["code"]})

    if args.explain:
        for r in recs:
            if r["rel"] == args.explain.replace(os.sep, "/"):
                for p, local, canon, route in sorted(r["positions"]):
                    line_no = r["code"].count("\n", 0, p) + 1
                    text = r["raw"].splitlines()[line_no - 1].strip()
                    print(f"{line_no}\t{local}\t{canon}\t{route}\t{text[:110]}")
        return

    static_rows, name_rows = [], defaultdict(lambda: [0, 0, 0])
    per_crate = defaultdict(lambda: [0, 0, 0, 0, 0, 0, 0])  # files, using, uses, outside, neutral, english, eng outside
    per_module = defaultdict(lambda: [0, 0, 0, 0, 0, 0, 0])
    glob_files = []
    for r in recs:
        it_all = tot = neu = eng = out_all = out_eng = 0
        names = defaultdict(int)
        for (canon, route), (t, it) in r["keys"].items():
            it_eff = t if r["test"] else it
            ot = t - it_eff
            names[canon] += t
            name_rows[(canon, route)][0] += 1
            name_rows[(canon, route)][1] += t
            name_rows[(canon, route)][2] += ot
            tot += t
            it_all += it_eff
            out_all += ot
            if canon in neutral:
                neu += t
            else:
                eng += t
                out_eng += ot
        r["eng_outside"] = out_eng
        r["uses"], r["neutral"], r["english"], r["in_test"] = tot, neu, eng, it_all
        r["names"] = names
        for row in (per_crate[r["crate"]], per_module[(r["crate"], r["module"])]):
            row[0] += 1
            row[1] += 1 if r["keys"] else 0
            row[2] += tot
            row[3] += out_all
            row[4] += neu
            row[5] += eng
            row[6] += out_eng
        if r["glob"]:
            glob_files.append((r["rel"], len(r["glob_hits"])))
        if r["keys"]:
            static_rows.append(r)

    static_rows.sort(key=lambda r: (-r["uses"], r["rel"]))
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "town-seams-static.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("crate\tmodule\tfile\tlines\ttest\tuses_total\tuses_in_test_blocks\tuses_neutral\tuses_english\tnames\n")
        for r in static_rows:
            joined = ",".join(f"{k}={v}" for k, v in sorted(r["names"].items(), key=lambda kv: (-kv[1], kv[0])))
            fh.write(f"{r['crate']}\t{r['module']}\t{r['rel']}\t{r['lines']}\t{'yes' if r['test'] else 'no'}\t"
                     f"{r['uses']}\t{r['in_test']}\t{r['neutral']}\t{r['english']}\t{joined}\n")

    name_list = sorted(name_rows.items(), key=lambda kv: (-kv[1][1], kv[0][0], kv[0][1]))
    with open(os.path.join(args.out, "town-seams-names.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("name\tkind\tfiles\tuses\tuses_outside_tests\n")
        for (canon, route), (nf, nu, no) in name_list:
            fh.write(f"{canon}\t{route}\t{nf}\t{nu}\t{no}\n")

    def fmt(label, row):
        return (f"{label}\t{row[0]}\t{row[1]}\t{row[2]}\t{row[3]}\t{row[4]}\t{row[5]}\t{row[6]}")

    head = "label\tfiles_walked\tfiles_using\tuses\tuses_outside_tests\tneutral\tenglish\tenglish_outside_tests"
    lines = ["TOWN SEAMS SUMMARY (packet B14-H5; text-based count, see scripts/langpack/town_seams.py)", "",
             "Totals per crate", head]
    lines += [fmt(c, per_crate[c]) for c in CRATES if c in per_crate]
    total = [sum(per_crate[c][i] for c in CRATES) for i in range(7)]
    lines.append(fmt("ALL", total))
    lines += ["", "Totals per module (crate, first folder under src or root file)", head.replace("label", "crate/module")]
    for key in sorted(per_module):
        lines.append(fmt(f"{key[0]}/{key[1]}", per_module[key]))
    ranked = sorted(recs, key=lambda r: (-r["eng_outside"], r["rel"]))
    lines += ["", "Twenty files with the most English uses outside tests",
              "english_outside_tests\tfile\tcrate\tmodule"]
    for r in ranked[:20]:
        lines.append(f"{r['eng_outside']}\t{r['rel']}\t{r['crate']}\t{r['module']}")
    lines += ["", f"Files importing lingua::english by glob: {len(glob_files)} "
                  f"(of them, {sum(1 for _f, n in glob_files if n)} use at least one name from the glob)"]
    lines += [f"  glob: {f} (names used: {n})" for f, n in sorted(glob_files)]
    via = [r["rel"] for r in recs if r["via_glob"] and r["keys"]]
    lines.append(f"Files importing a crate or self/super module by glob that brings english names: {len(via)}")
    lines.append(f"Files walked: {len(recs)}; files that name lingua::english: {len(static_rows)}")
    with open(os.path.join(args.out, "town-seams-summary.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    print("\n".join(lines[:12]))
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
