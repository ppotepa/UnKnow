#!/usr/bin/env python3
"""Measure the English names of the game crates by kind, file by file, and cut the files into lanes.

Packet B14-W4-H5. Scope: every .rs file under crates/{town,phrase,app-game,app-headless}/src
(crates/talk names no English type and is left out). The sources are read by the counter
scripts/langpack/town_seams.py (its import reading and its counting, imported here); the totals
are checked against the counter's town-seams-static.tsv when --seams is given. Read-only on the
sources. Writes town-kinds.tsv, town-kinds-files.tsv, town-lanes.tsv and town-lanes-summary.txt to --out.

Kinds. The first rule that places a name wins:
  1. engine   the engine and its switches: ENGINE_NAMES, set_*, *_enabled, *_on, frame_only, turn_account;
  2. word     functions and tables that give or take English words: WORD_NAMES;
  3. explicit lists SAY_NAMES, READ_NAMES, MARK_NAMES (the types the packet names, and their kin);
     a name with "listen" in it is read;
  4. by the folder or file where lingua defines the name: english/say*, plan*, speech*, compose*
     (say); english/read*, analyze* (read); english/lexicon*, morph* (word);
  5. mark     an enum defined in english whose body has no string literal (a value type, no English text);
  6. other    everything else, listed in the summary.
A name has one definition: the item at column 0 of english/mod.rs, else the item the `pub use` of
english/mod.rs names, else the first non-test item of the english tree, else of lingua.

Lanes. Batches by module: B16 = town answers/; B17 = town reply, motive, acts, player_facts, turns
folders and the first ceil(half) of the town root files in name order; B18 = town speech folder, the
other town root files, the town folders the packet does not name, and the other three crates.
A test file (counter's flag) is glued to the file it tests: x_tests.rs to x.rs, x/tests.rs to x.rs
or else x/mod.rs. A folder is one unit while its uses outside tests are at most a third of the
batch's; otherwise its sub-folders become units (recursively) and then its own files. Units go by a
greedy fill, largest first to the lightest lane, by uses outside tests (ties: uses in tests, lane number).
"""
import argparse
import os
import posixpath
import re
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import town_seams as ts  # noqa: E402  (the counter: import reading, counting, comments and literals)

SCOPE = ["town", "phrase", "app-game", "app-headless"]
KINDS = ["say", "read", "mark", "engine", "word", "other"]
ENGLISH_DIR = "crates/lingua/src/english/"
LINGUA_DIR = "crates/lingua/src/"
LANES = 5
BATCHES = ("B16", "B17", "B18")

ENGINE_NAMES = {"English", "Engine", "LanguageEngine", "LanguageContext"}
WORD_NAMES = {"phrase", "Phrase", "PHRASES", "say_number", "quality_word"}
SAY_NAMES = {"Say", "Np", "Arg", "SpeechPlan", "Form", "Variation", "plan_of_message"}
READ_NAMES = {"Analysis", "Reading", "Content", "Utterance", "Frame", "Repair", "Cue", "Referent", "heard"}
MARK_NAMES = {"Certainty", "Register", "Time", "Quality", "Tense", "Number", "Daypart"}

# Town folders the packet names; any other town folder goes to B18 and is reported.
B16_FOLDERS = {"answers"}
B17_FOLDERS = {"reply", "motive", "acts", "player_facts", "turns"}
B18_FOLDERS = {"speech"}

ITEM_RE = re.compile(r"(?m)^(?:pub(?:\s*\([^)]*\))?\s+)?(struct|enum|trait|type|fn|const|static|mod|union)\s+(\w+)")


def is_test_path(rel):
    base = posixpath.basename(rel)
    return (base.endswith("tests.rs") or "_tests" in base or base.startswith("tests_")
            or "/tests/" in rel)


def load_lingua(root):
    """Item definitions of lingua (non-test files): name -> [(file, line, keyword, enum_has_literal)]."""
    files = {}
    base = os.path.join(root, "crates", "lingua", "src")
    for dp, _dn, fns in os.walk(base):
        for fn in fns:
            if fn.endswith(".rs"):
                full = os.path.join(dp, fn)
                rel = os.path.relpath(full, root).replace(os.sep, "/")
                with open(full, encoding="utf-8", errors="replace") as fh:
                    files[rel] = fh.read()
    defs = defaultdict(list)
    code_of = {}
    for rel in sorted(files):
        if is_test_path(rel):
            continue
        code = ts.strip_code(files[rel])
        code_of[rel] = code
        for m in ITEM_RE.finditer(code):
            kw, name = m.group(1), m.group(2)
            literal = False
            if kw == "enum":
                start = code.find("{", m.end())
                if start >= 0:
                    depth, j = 0, start
                    while j < len(code):
                        if code[j] == "{":
                            depth += 1
                        elif code[j] == "}":
                            depth -= 1
                            if depth == 0:
                                break
                        j += 1
                    literal = '"' in code[start:j]
            line = code.count("\n", 0, m.start()) + 1
            defs[name].append((rel, line, kw, literal, m.group(0).startswith("pub")))
    return defs, code_of


def reexport_stems(code_of, name):
    """Module files that english/mod.rs takes the name from with a pub use (repo paths, without .rs)."""
    out = []
    for _m, body, is_pub, _top in ts.use_statements(code_of.get(ENGLISH_DIR + "mod.rs", "")):
        if not is_pub:
            continue
        for segs, alias, glob in ts.parse_use(body):
            if glob or not segs or (alias or segs[-1]) != name:
                continue
            path = [s for s in segs[:-1] if s not in ("self", "crate", "super")]
            base = LINGUA_DIR if segs[0] == "crate" else ENGLISH_DIR
            out.append(base + "/".join(path))
    return out


def define(name, defs, code_of):
    """Return (chosen definition or None, files of the other public definitions of the name).

    Public items are preferred to private ones. The chosen one is the item at column 0 of english/mod.rs,
    else the one that a pub use of english/mod.rs names, else the first in the english tree, else the first."""
    cands = defs.get(name, [])
    if not cands:
        return None, []
    pool = [c for c in cands if c[4]] or cands
    chosen = None
    for c in pool:
        if c[0] == ENGLISH_DIR + "mod.rs":
            chosen = c
            break
    if chosen is None:
        for stem in reexport_stems(code_of, name):
            for c in pool:
                if c[0] in (stem + ".rs", stem + "/mod.rs"):
                    chosen = c
                    break
            if chosen:
                break
    if chosen is None:
        eng = sorted(c for c in pool if c[0].startswith(ENGLISH_DIR))
        chosen = eng[0] if eng else sorted(pool)[0]
    if chosen[2] == "mod":
        # A module is defined by its own file (x.rs or x/mod.rs beside the mod line), so its kind follows that file.
        parent = posixpath.dirname(chosen[0])
        for cand in (posixpath.join(parent, name + ".rs"), posixpath.join(parent, name, "mod.rs")):
            if cand in code_of:
                return (cand, 1, "mod", False, True), []
        return chosen, []
    others = sorted({c[0] for c in pool if c[0] != chosen[0]})
    return chosen, others


def path_kind(rel):
    if not rel or not rel.startswith(ENGLISH_DIR):
        return None
    head = rel[len(ENGLISH_DIR):].split("/")[0]
    stem = head[:-3] if head.endswith(".rs") else head
    if stem.startswith(("lexicon", "morph")):
        return "word"
    if stem.startswith(("say", "plan", "speech", "compose")):
        return "say"
    if stem.startswith(("read", "analyze")):
        return "read"
    return None


def kind_of(name, definition):
    """The kind of one English name: the first rule that places it (see the module docstring)."""
    if name in ENGINE_NAMES or name.startswith("set_") or name.endswith(("_enabled", "_on")) \
            or name in ("frame_only", "turn_account"):
        return "engine"
    if name in WORD_NAMES:
        return "word"
    if name in SAY_NAMES:
        return "say"
    if name in READ_NAMES or "listen" in name.lower():
        return "read"
    if name in MARK_NAMES:
        return "mark"
    rel = definition[0] if definition else None
    pk = path_kind(rel)
    if pk:
        return pk
    if definition and definition[2] == "enum" and rel.startswith(ENGLISH_DIR) and not definition[3]:
        return "mark"
    return "other"


def load_records(root):
    """Per file of the counter's walk: crate, rel_src, rel, test flag, lines, keys {(canon, route): (total, in_test)}."""
    with open(os.path.join(root, ts.ENGLISH_MOD), encoding="utf-8") as fh:
        exported, neutral = ts.english_surface(ts.strip_code(fh.read()))
    files = {}
    for c in ts.CRATES:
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
                              "raw": raw, "code": ts.strip_code(raw)}
    reexports_pub, reexports_all = {}, {}
    for rec in files.values():
        for _m, body, is_pub, top in ts.use_statements(rec["code"]):
            if not top:
                continue
            for segs, alias, glob in ts.parse_use(body):
                if glob or segs[:2] != ("lingua", "english") or len(segs) < 3:
                    continue
                key = (rec["crate"], ts.modkey(rec["rel_src"]))
                reexports_all.setdefault(key, {})[alias or segs[-1]] = segs[-1]
                if is_pub:
                    reexports_pub.setdefault(key, {})[alias or segs[-1]] = segs[-1]
    targets = set()
    for rel, rec in files.items():
        targets |= ts.declared_test_targets(rel, rec, set(files))
    for rel, rec in files.items():
        parts = rec["rel_src"].split("/")
        rec["test"] = (posixpath.basename(rel).endswith("tests.rs") or "tests" in parts[:-1]
                       or rel in targets or bool(ts.INNER_TEST_RE.search(rec["code"])))
    recs = []
    for rel in sorted(files):
        rec = files[rel]
        res = ts.analyze(rec, exported, neutral, reexports_pub, reexports_all)
        recs.append({"crate": rec["crate"], "rel_src": rec["rel_src"], "module": rec["rel_src"].split("/")[0],
                     "rel": rel, "test": rec["test"], "lines": len(rec["raw"].splitlines()), "keys": res["keys"]})
    return recs


def batch_of(rec, root_half):
    """The packet's batch of a file in scope (a group takes the batch of its primary file)."""
    parts = rec["rel_src"].split("/")
    if rec["crate"] != "town":
        return "B18"
    if len(parts) == 1:
        return "B17" if parts[0] in root_half else "B18"
    if parts[0] in B16_FOLDERS:
        return "B16"
    if parts[0] in B17_FOLDERS:
        return "B17"
    return "B18"


def primary_map(by_rel, root_half):
    """A test file -> the file it tests, where one exists in the same batch (the glue works within a batch)."""
    out = {}
    for rel in by_rel:
        folder, base = posixpath.split(rel)
        prim = None
        if base.endswith("_tests.rs"):
            cand = posixpath.join(folder, base[: -len("_tests.rs")] + ".rs")
            prim = cand if cand in by_rel else None
        elif base == "tests.rs" and folder:
            parent, own = posixpath.split(folder)
            for cand in (posixpath.join(parent, own + ".rs"), posixpath.join(folder, "mod.rs")):
                if cand in by_rel:
                    prim = cand
                    break
        if prim and prim != rel and batch_of(by_rel[prim], root_half) == batch_of(by_rel[rel], root_half):
            out[rel] = prim
    return out


def folder_key(crate, rel_src):
    """(crate, folder parts...) of a file; a root file of a crate has only (crate,)."""
    return (crate,) + tuple(posixpath.dirname(rel_src).split("/")) if posixpath.dirname(rel_src) else (crate,)


def cut_units(groups, info, total):
    """Units of one batch: lists of group ids, by the folder rule (a folder is one unit up to a third)."""
    def under(g, key):
        return info[g]["key"][: len(key)] == key

    def weight(key):
        return sum(info[g]["outside"] for g in groups if under(g, key))

    def cut(key):
        if key != () and 3 * weight(key) <= total:
            return [[g for g in groups if under(g, key)]]
        out = []
        children = sorted({info[g]["key"][: len(key) + 1] for g in groups
                           if under(g, key) and len(info[g]["key"]) > len(key) + 0 and info[g]["key"] != key})
        for child in children:
            out += cut(child)
        out += [[g] for g in sorted(groups) if info[g]["key"] == key]
        return out

    return cut(())


def main():
    ap = argparse.ArgumentParser(description="Kinds of English names per file, and the lanes (packet B14-W4-H5).")
    ap.add_argument("--root", default=".", help="checkout root")
    ap.add_argument("--out", required=True, help="output folder (the evidence baseline)")
    ap.add_argument("--seams", default=None, help="the counter's output folder, for the cross-check")
    args = ap.parse_args()
    root = os.path.abspath(args.root)

    defs, code_of = load_lingua(root)
    recs = [r for r in load_records(root) if r["crate"] in SCOPE]
    by_rel = {r["rel"]: r for r in recs}

    town_roots = sorted(r["rel_src"] for r in recs if r["crate"] == "town" and "/" not in r["rel_src"])
    half = (len(town_roots) + 1) // 2
    root_half = set(town_roots[:half])

    if args.seams:
        static = {}
        with open(os.path.join(args.seams, "town-seams-static.tsv"), encoding="utf-8") as fh:
            next(fh)
            for line in fh:
                f = line.split("\t")
                static[f[2]] = int(f[5])
        for r in recs:
            mine = sum(t for t, _it in r["keys"].values())
            if mine != static.get(r["rel"], 0):
                sys.exit(f"cross-check failed for {r['rel']}: {mine} against {static.get(r['rel'], 0)}")
        print(f"cross-check ok: {len(static)} files with uses agree with the counter's static table")

    # Kind of every name; uses per name over all routes.
    name_stats = defaultdict(lambda: {"uses": 0, "outside": 0, "files": set()})
    for r in recs:
        for (canon, _route), (t, it) in r["keys"].items():
            s = name_stats[canon]
            s["uses"] += t
            s["outside"] += t - it
            s["files"].add(r["rel"])
    name_kind, name_def = {}, {}
    for canon in name_stats:
        chosen, others = define(canon, defs, code_of)
        name_kind[canon] = (kind_of(canon, chosen), chosen)
        name_def[canon] = others

    # Per file: kinds and uses outside tests (files with at least one use).
    file_rows = []
    for r in sorted(recs, key=lambda x: x["rel"]):
        if not r["keys"]:
            continue
        r["kinds"] = {k: 0 for k in KINDS}
        r["outside"] = r["in_tests"] = 0
        for (canon, _route), (t, it) in r["keys"].items():
            r["kinds"][name_kind[canon][0]] += t
            r["outside"] += t - it
            r["in_tests"] += it
        r["batch"] = batch_of(r, root_half)
        file_rows.append(r)

    # Groups: each file with uses sits in the group of the file it tests (or alone).
    prim = primary_map(by_rel, root_half)

    def group_of(rel):
        while rel in prim:
            rel = prim[rel]
        return rel

    members = defaultdict(list)
    for r in file_rows:
        members[group_of(r["rel"])].append(r)
    info = {}
    for g, mem in members.items():
        p = by_rel[g]
        info[g] = {"batch": batch_of(p, root_half), "key": folder_key(p["crate"], p["rel_src"]),
                   "outside": sum(m["outside"] for m in mem), "in_tests": sum(m["in_tests"] for m in mem)}
        for m in mem:
            if batch_of(m, root_half) != info[g]["batch"]:
                print(f"note: {m['rel']} is glued to {g} and goes with its batch {info[g]['batch']}")

    lanes_rows = []
    batch_info = {}
    for batch in BATCHES:
        groups = [g for g in info if info[g]["batch"] == batch]
        total = sum(info[g]["outside"] for g in groups)
        units = []
        for u in cut_units(groups, info, total):
            o = sum(info[g]["outside"] for g in u)
            i = sum(info[g]["in_tests"] for g in u)
            if o + i > 0:
                units.append((o, i, sorted(u)))
        placed = [g for _o, _i, u in units for g in u]
        if len(placed) != len(set(placed)) or set(placed) != {g for g in groups if info[g]["outside"] + info[g]["in_tests"] > 0}:
            sys.exit(f"{batch}: units do not cover the groups once")
        units.sort(key=lambda x: (-x[0], -x[1], x[2][0]))
        lanes = [{"o": 0, "i": 0, "groups": []} for _ in range(LANES)]
        for o, i, u in units:
            k = min(range(LANES), key=lambda n: (lanes[n]["o"], lanes[n]["i"], n))
            lanes[k]["o"] += o
            lanes[k]["i"] += i
            lanes[k]["groups"] += u
        for k, lane in enumerate(lanes):
            for g in lane["groups"]:
                for m in members[g]:
                    lanes_rows.append((batch, "L%d" % (k + 1), m))
        batch_info[batch] = (lanes, total, sum(info[g]["in_tests"] for g in groups))

    lane_count = defaultdict(int)
    for _b, _l, m in lanes_rows:
        lane_count[m["rel"]] += 1
    if any(lane_count[r["rel"]] != 1 for r in file_rows):
        sys.exit("a file with uses is not in exactly one lane")

    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "town-kinds.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("name\tkind\tdefined in (file)\tuses\tuses outside tests\tfiles\n")
        for canon, s in sorted(name_stats.items(), key=lambda kv: (-kv[1]["uses"], kv[0])):
            kind, d = name_kind[canon]
            where = f"{d[0]}:{d[1]}" if d else "(not defined in lingua)"
            if name_def[canon]:
                where += " (also public in: " + ", ".join(name_def[canon]) + ")"
            fh.write(f"{canon}\t{kind}\t{where}\t{s['uses']}\t{s['outside']}\t{len(s['files'])}\n")

    with open(os.path.join(args.out, "town-kinds-files.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("file\tmodule\tlines\ttest\t" + "\t".join(KINDS) + "\tuses outside tests\tbatch\n")
        for r in file_rows:
            fh.write(f"{r['rel']}\t{r['module']}\t{r['lines']}\t{'yes' if r['test'] else 'no'}\t"
                     + "\t".join(str(r["kinds"][k]) for k in KINDS) + f"\t{r['outside']}\t{r['batch']}\n")

    with open(os.path.join(args.out, "town-lanes.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("batch\tlane\tfile\tuses outside tests\tuses in tests\tmain kind\n")
        for batch, lane, m in sorted(lanes_rows, key=lambda x: (x[0], x[1], x[2]["rel"])):
            main_kind = max(KINDS, key=lambda k: (m["kinds"][k], -KINDS.index(k)))
            fh.write(f"{batch}\t{lane}\t{m['rel']}\t{m['outside']}\t{m['in_tests']}\t{main_kind}\n")

    other_folders = sorted({r["module"] for r in file_rows if r["crate"] == "town" and "/" in r["rel_src"]
                            and r["module"] not in B16_FOLDERS | B17_FOLDERS | B18_FOLDERS})
    other_uses = sum(r["outside"] for r in file_rows if r["crate"] == "town" and r["module"] in other_folders)
    lines = ["TOWN LANES SUMMARY (packet B14-W4-H5). Counts: scripts/langpack/town_seams.py. Cut: scripts/langpack/town_lanes.py.",
             "Scope: crates/town, phrase, app-game, app-headless (src); talk has no uses. Uses outside tests use the counter's test flag.",
             f"Town root files in name order: {len(town_roots)}; the first {half} go to B17, the rest to B18.",
             "Town folders the packet does not name (placed in B18): " + ", ".join(other_folders)
             + f" (uses outside tests {other_uses}).",
             f"Files with uses: {len(file_rows)}; files with no use are left out of the lanes.", ""]
    for batch in BATCHES:
        lanes, total, in_t = batch_info[batch]
        n_files = len([1 for b, _l, _m in lanes_rows if b == batch])
        lines.append(f"{batch}: files {n_files}; uses outside tests {total}; uses in tests {in_t}")
        for k, lane in enumerate(lanes):
            n = sum(len(members[g]) for g in lane["groups"])
            lines.append(f"  L{k + 1}: files {n}, uses outside tests {lane['o']}, uses in tests {lane['i']}")
        outs = [lane["o"] for lane in lanes]
        lo, hi = min(outs), max(outs)
        ratio = f"{hi / lo:.3f}" if lo else "undefined (a lane is empty)"
        lines.append(f"  spread: heaviest {hi} over lightest {lo}: ratio {ratio}, difference {hi - lo}")
        heavy = sorted([m for b, _l, m in lanes_rows if b == batch], key=lambda m: (-m["outside"], m["rel"]))[:10]
        lines.append("  ten heaviest files (uses outside tests, file, kinds):")
        for m in heavy:
            ks = " ".join(f"{k}={m['kinds'][k]}" for k in KINDS if m["kinds"][k])
            lines.append(f"    {m['outside']}\t{m['rel']}\t{ks}")
        lines.append("")
    tot_all = {k: 0 for k in KINDS}
    tot_out = {k: 0 for k in KINDS}
    for canon, s in name_stats.items():
        tot_all[name_kind[canon][0]] += s["uses"]
        tot_out[name_kind[canon][0]] += s["outside"]
    lines.append("Totals by kind over everything in scope (uses; uses outside tests):")
    for k in KINDS:
        lines.append(f"  {k}: {tot_all[k]}; outside tests {tot_out[k]}")
    lines.append(f"  all: {sum(tot_all.values())}; outside tests {sum(tot_out.values())}")
    others = sorted(((s["uses"], canon) for canon, s in name_stats.items() if name_kind[canon][0] == "other"),
                    key=lambda x: (-x[0], x[1]))
    lines.append("")
    lines.append(f"Names of kind other ({len(others)}), with uses:")
    lines.append("  " + ", ".join(f"{n} {u}" for u, n in others))
    with open(os.path.join(args.out, "town-lanes-summary.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    print("\n".join(lines[:5]))
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
