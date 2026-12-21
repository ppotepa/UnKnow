#!/usr/bin/env python3
"""Count how the Town crate uses the English builder types of lingua::english, member by member.

Packet W6-H5. Types and where they are defined: Say and Np in crates/lingua/src/english/say.rs,
Arg and SpeechPlan in crates/lingua/src/english/mod.rs, Form in crates/lingua/src/english/dialogue.rs.
Members: the variants of an enum, the pub fields of a struct, and the pub fns of the inherent impl
blocks of the type (in its defining file and that file's folder). Scope: every .rs file under
crates/town/src.

A file counts for a type only when it imports the type by its lingua path (lingua::english::say::Say,
lingua::english::Arg, lingua::english::dialogue::Form, or through the module alias) or names that path
in full. chunk.rs and lexicon.rs define other types called Form, and plan.rs another Arg; a file that
imports those is not counted.

Uses counted in a counting file:
  Type::name(...)   a constructor or associated fn, and each method called on its result in the same
                    chain when the name is a pub fn of Type;
  Type::Name        a variant or associated item (a name that is neither is listed as not defined);
  SpeechPlan { .. } a struct literal or pattern: one "(literal)" use, and one use per field it names.
A method called on a variable is "unattributed": it is counted by name when the name is a pub fn of
exactly one of Say, Np and Form. Field access (`.utt`) is not counted here; town_fields.py counts it.

Reuses town_lanes.load_records (the test flag of each file) and town_seams (strip_code, test_spans,
use_statements, parse_use, USE_RE). Read-only on the sources. Writes town-say.tsv, town-say-files.tsv
and town-say-summary.txt to --out; the lane of a file comes from town-lanes.tsv in the same folder.
--detail FILE prints the counts of one file (for the hand check) and writes nothing.
"""
import argparse
import os
import re
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import town_seams as ts  # noqa: E402  (the counter: comments, literals, use items, test spans)
import town_lanes as tl  # noqa: E402  (the file test flags, from load_records)

TYPES = ["Say", "Np", "Arg", "SpeechPlan", "Form"]
DEFINED_IN = {
    "Say": "crates/lingua/src/english/say.rs",
    "Np": "crates/lingua/src/english/say.rs",
    "Arg": "crates/lingua/src/english/mod.rs",
    "SpeechPlan": "crates/lingua/src/english/mod.rs",
    "Form": "crates/lingua/src/english/dialogue.rs",
}
DEFINED_AS = {"Say": "struct", "Np": "enum", "Arg": "enum", "SpeechPlan": "struct", "Form": "enum"}
# The module (after lingua::english) that a file imports each type from; () means lingua::english itself.
MODULE_OF = {"Say": ("say",), "Np": ("say",), "Arg": (), "SpeechPlan": (), "Form": ("dialogue",)}
ENGLISH = ("lingua", "english")
TOWN_PREFIX = "crates/town/src/"
LANES_FILE = "town-lanes.tsv"
UNKNOWN_SIG = "(not a variant, field or pub fn)"
VARIANT_SIG = "(variant)"
LITERAL_SIG = "SpeechPlan { ... }"

PATH_RE = re.compile(r"\s*::\s*(\w+)")
CALL_RE = re.compile(r"\s*\(")
LITERAL_RE = re.compile(r"\s*\{")
METHOD_RE = re.compile(r"\s*(?:\?\s*)*\.\s*(\w+)\s*\(")
UNATTR_RE = re.compile(r"\.\s*(\w+)\s*\(")
FN_RE = re.compile(r"\bpub\s+(?:const\s+)?fn\s+(\w+)")
# A type name right after a return arrow, `impl ... for`, or a struct or enum keyword is not a literal.
ARROW_RE = re.compile(r"(?:->|\bfor|\bimpl|\bstruct|\benum|\btype)\s*[\s&'\w:]*$")
SELF_RE = re.compile(r"\(\s*(?:&\s*)?(?:mut\s+)?self\b")
FN_DECL_RE = re.compile(r"\bfn\s+(\w+)")


def match_close(code, i):
    """Index of the bracket that closes the round, square or curly bracket at code[i]; len(code) if none."""
    o = code[i]
    c = {"(": ")", "[": "]", "{": "}"}[o]
    depth = 0
    for j in range(i, len(code)):
        if code[j] == o:
            depth += 1
        elif code[j] == c:
            depth -= 1
            if depth == 0:
                return j
    return len(code)


def split_top(text):
    """(offset, item) of each comma-separated item at bracket depth 0; blank items are left out."""
    out, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            out.append((start, text[start:i]))
            start = i + 1
    out.append((start, text[start:]))
    return [(s, t) for s, t in out if t.strip()]


def item_name(item):
    """The name that an item of an enum or struct body starts with, after its attributes and visibility."""
    s = item.lstrip()
    while s.startswith("#["):
        s = s[match_close(s, 1) + 1:].lstrip()
    s = re.sub(r"^pub(\s*\([^)]*\))?\s+", "", s)
    m = re.match(r"\w+", s)
    return m.group(0) if m else None


def read_rs(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as fh:
        raw = fh.read()
    return raw, ts.strip_code(raw)


def impl_fns(root, T, rel):
    """(name, signature as written, takes self) of each pub fn of the inherent impl of T in rel and its folder."""
    files = [rel]
    if not rel.endswith("/mod.rs") and os.path.isdir(os.path.join(root, rel[:-3])):
        for dp, _dn, fns in os.walk(os.path.join(root, rel[:-3])):
            for fn in fns:
                if fn.endswith(".rs"):
                    files.append(os.path.relpath(os.path.join(dp, fn), root).replace(os.sep, "/"))
    out = []
    for f in sorted(files):
        raw, code = read_rs(root, f)
        for m in re.finditer(r"\bimpl\s*(?:<[^>]*>\s*)?%s\s*\{" % T, code):
            base = m.end()
            body = code[base:match_close(code, base - 1)]
            for fm in FN_RE.finditer(body):
                before = body[:fm.start()]
                if before.count("{") != before.count("}"):
                    continue  # a fn inside another fn or a block
                start = base + fm.start()
                stops = [x for x in (code.find("{", start), code.find(";", start)) if x >= 0]
                end = min(stops) if stops else len(code)
                sig = " ".join(raw[start:end].split())
                out.append((fm.group(1), sig, bool(SELF_RE.search(sig))))
    return out


def type_body(code, pattern):
    """(offset inside the braces, body text) of the first match of a pattern that ends with an open brace."""
    m = re.search(pattern, code)
    if not m:
        return None, ""
    open_at = m.end() - 1
    return open_at + 1, code[open_at + 1:match_close(code, open_at)]


def definitions(root):
    """Members of each type: the list of (name, kind, signature), the variant, field and fn names."""
    defs = {}
    for T in TYPES:
        rel = DEFINED_IN[T]
        _raw, code = read_rs(root, rel)
        kind = DEFINED_AS[T]
        base, body = type_body(code, r"\bpub\s+%s\s+%s\b[^{;]*\{" % (kind, T))
        if base is None:
            sys.exit(f"no definition of {T} in {rel}")
        members, variants, fields = [], set(), set()
        if T == "SpeechPlan":
            members.append(("(literal)", "literal", LITERAL_SIG))
        for _s, item in split_top(body):
            name = item_name(item)
            if not name:
                continue
            if kind == "enum":
                members.append((name, "variant", VARIANT_SIG))
                variants.add(name)
            else:
                head, _colon, typ = item.partition(":")
                if re.search(r"\bpub\b", head):  # private fields are not visible to Town
                    members.append((name, "field", " ".join(("pub " + name + ":" + typ).split())))
                    fields.add(name)
        fnmap = {}
        for name, sig, selfish in impl_fns(root, T, rel):
            members.append((name, "fn", sig))
            fnmap[name] = (sig, selfish)
        defs[T] = {"members": members, "variants": variants, "fields": fields, "fns": fnmap,
                   "unknown": set()}
    return defs


def print_definitions(defs):
    for T in TYPES:
        d = defs[T]
        print(f"{T} ({DEFINED_AS[T]} in {DEFINED_IN[T]}): {len(d['members'])} members")
        for name, kind, sig in d["members"]:
            print(f"  {kind:8} {name}  {sig if kind != 'variant' else ''}".rstrip())


def unique_owners(defs):
    """name -> (owner type, signature) for each pub fn that exactly one of Say, Np and Form defines."""
    owners = defaultdict(list)
    for T in ("Say", "Np", "Form"):
        for name, (sig, _selfish) in defs[T]["fns"].items():
            owners[name].append((T, sig))
    return {n: v[0] for n, v in owners.items() if len(v) == 1}


def use_entries(code):
    entries = []
    for _m, body, _pub, _top in ts.use_statements(code):
        entries.extend(ts.parse_use(body))
    return entries


def qualifies(T, body_code, entries):
    """True when the file imports T by its lingua path, or names that path in full."""
    mod = ENGLISH + MODULE_OF[T]
    aliases = []
    for segs, alias, glob in entries:
        if glob and segs == mod:
            return True  # a glob of the module: every bare name is ours
        if not glob and segs == mod + (T,):
            return True
        if MODULE_OF[T] and not glob and segs == mod:
            aliases.append(alias or segs[-1])
    for a in aliases:
        if re.search(r"(?<![\w:])%s::%s\b" % (re.escape(a), T), body_code):
            return True
    return re.search(r"\b%s\b" % "::".join(re.escape(s) for s in mod + (T,)), body_code) is not None


def module_parts(rel):
    """Module path of a town file below crates/town/src, e.g. ['speech', 'interpret'] for interpret/mod.rs."""
    parts = rel[len(TOWN_PREFIX):-3].split("/")
    if parts[-1] == "mod":
        return parts[:-1]
    if parts == ["lib"] or parts == ["main"]:
        return []
    return parts


def module_file(parts, known):
    if not parts:
        cands = [TOWN_PREFIX + "lib.rs", TOWN_PREFIX + "main.rs"]
    else:
        base = TOWN_PREFIX + "/".join(parts)
        cands = [base + ".rs", base + "/mod.rs"]
    return next((c for c in cands if c in known), None)


def resolve_module(rel, segs, known):
    """The town file of the module that a use path names, from the file rel (super, self, crate, or a child)."""
    parts = module_parts(rel)
    for s in segs:
        if s == "super":
            parts = parts[:-1]
        elif s == "crate":
            parts = []
        elif s != "self":
            parts = parts + [s]
    return module_file(parts, known)


def provides(rel, T, info, known, seen):
    """True when the file has T in scope from lingua: an import of its own, or a glob or named import of
    a parent or sibling town module (super, self, crate) that provides it."""
    if rel in seen:
        return False
    seen.add(rel)
    _code, body_code, entries = info[rel]
    if qualifies(T, body_code, entries):
        return True
    for segs, _alias, glob in entries:
        if not segs or segs[0] not in ("super", "self", "crate"):
            continue
        if glob:
            target = resolve_module(rel, segs, known)
        elif segs[-1] == T:
            target = resolve_module(rel, segs[:-1], known)
        else:
            continue
        if target and provides(target, T, info, known, seen):
            return True
    return False


def chain_methods(code, pos, fns):
    """(name, offset of the dot) of each method called in the chain from pos, while it is a pub fn of the type."""
    out = []
    while True:
        m = METHOD_RE.match(code, pos)
        if not m or m.group(1) not in fns:
            return out
        out.append((m.group(1), code.index(".", pos)))
        pos = match_close(code, m.end() - 1) + 1


class Tally:
    def __init__(self):
        self.uses = defaultdict(lambda: {"out": 0, "in": 0, "files": set()})  # (type, member) -> counts
        self.by_file = defaultdict(lambda: [0, 0])  # (file, type, member) -> [outside, inside tests]

    def add(self, key, rel, in_test):
        u = self.uses[key]
        u["in" if in_test else "out"] += 1
        u["files"].add(rel)
        self.by_file[(rel,) + key][1 if in_test else 0] += 1


def scan_file(rel, is_test, code, body_code, quals, defs, unique, tally, attributed):
    spans = [] if is_test else ts.test_spans(code)

    def in_test(p):
        return is_test or any(a <= p <= b for a, b in spans)

    for T in TYPES:
        if T not in quals:
            continue
        d = defs[T]
        for m in re.finditer(r"(?<!\w)%s(?!\w)" % T, body_code):
            p, q = m.start(), m.end()
            pm = PATH_RE.match(body_code, q)
            if pm:
                name = pm.group(1)
                cm = CALL_RE.match(body_code, pm.end())
                if name in d["fns"] and cm:
                    tally.add((T, name), rel, in_test(p))
                    close = match_close(body_code, cm.end() - 1)
                    for mname, dot in chain_methods(body_code, close + 1, d["fns"]):
                        attributed.add((rel, dot))
                        tally.add((T, mname), rel, in_test(dot))
                else:
                    if name not in d["variants"] and name not in d["fns"]:
                        d["unknown"].add(name)
                    tally.add((T, name), rel, in_test(p))
            elif T == "SpeechPlan" and LITERAL_RE.match(body_code, q) \
                    and not ARROW_RE.search(body_code[max(0, p - 40):p]):
                open_at = LITERAL_RE.match(body_code, q).end() - 1
                tally.add((T, "(literal)"), rel, in_test(p))
                block = body_code[open_at + 1:match_close(body_code, open_at)]
                for _s, item in split_top(block):
                    fm = re.match(r"\s*(\w+)", item)  # `..base` has no name
                    if fm:
                        if fm.group(1) not in d["fields"]:
                            d["unknown"].add(fm.group(1))
                        tally.add((T, fm.group(1)), rel, in_test(p))
    for m in UNATTR_RE.finditer(body_code):
        name = m.group(1)
        if name in unique and (rel, m.start()) not in attributed:
            tally.add(("unattributed", name), rel, in_test(m.start()))


def read_lanes(out):
    lane_of = {}
    with open(os.path.join(out, LANES_FILE), encoding="utf-8") as fh:
        next(fh)
        for line in fh:
            f = line.rstrip("\n").split("\t")
            if len(f) >= 3:
                lane_of[f[2]] = f"{f[0]}/{f[1]}"
    return lane_of


def write_tsv(path, header, rows):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(header) + "\n")
        for r in rows:
            fh.write("\t".join(str(x) for x in r) + "\n")


def member_rows(defs, tally):
    """Rows (type, member, signature, outside, inside, files) for the TSV, in definition order."""
    rows = []
    for T in TYPES:
        d = defs[T]
        named = [(n, s) for n, _k, s in d["members"]] + [(n, UNKNOWN_SIG) for n in sorted(d["unknown"])]
        for name, sig in named:
            u = tally.uses.get((T, name), {"out": 0, "in": 0, "files": set()})
            rows.append((T, name, sig, u["out"], u["in"], ";".join(sorted(u["files"]))))
    for name in sorted(n for (t, n) in tally.uses if t == "unattributed"):
        u = tally.uses[("unattributed", name)]
        owner, sig = UNIQUE_OWNER[name]
        rows.append(("unattributed", name, sig, u["out"], u["in"], ";".join(sorted(u["files"]))))
    return rows


UNIQUE_OWNER = {}


def summary_text(defs, tally, n_files, lane_of, town_fns):
    L = []
    w = L.append
    used_files = {rel for (rel, _t, _m) in tally.by_file}
    w("TOWN SAY SUMMARY (packet W6-H5). Identifier counts (scripts/langpack/town_say.py), not a type check.")
    w(f"Scope: crates/town/src, {n_files} .rs files; {len(used_files)} with a use of a type or an unattributed method.")
    w("Outside tests: the file's test flag (town_lanes.load_records) or an inline #[cfg(test)] module.")
    w("")
    for T in TYPES:
        d = defs[T]
        w(f"{T} ({DEFINED_AS[T]} in {DEFINED_IN[T]}): {len(d['members'])} defined members; "
          f"{len(d['unknown'])} names used that are not defined")
        w("  member\tattributed, outside tests\tattributed, in tests\tunattributed by name (owner: this type)")
        counts = []
        for n, _k, _s in d["members"] + [(n, "unknown", "") for n in sorted(d["unknown"])]:
            u = tally.uses.get((T, n), {"out": 0, "in": 0})
            ua = tally.uses.get(("unattributed", n), {"out": 0, "in": 0})
            owned = UNIQUE_OWNER.get(n, (None,))[0] == T
            name = n + (" (not defined)" if n in d["unknown"] else "")
            counts.append((name, u["out"], u["in"], (ua["out"] + ua["in"]) if owned else 0))
        used = sorted((c for c in counts if sum(c[1:]) > 0), key=lambda c: (-c[1], -c[2], c[0]))
        for n, o, i, a in used:
            w(f"  {n}\t{o}\t{i}\t{a}")
        never = [c[0] for c in counts if sum(c[1:]) == 0 and "(not defined)" not in c[0]]
        w("  never called (no use of any kind): " + (", ".join(never) if never else "none"))
        w("")
    w("Unattributed method calls (name-only: a pub fn of exactly one of Say, Np, Form):")
    ua = sorted(((tally.uses[k]["out"], tally.uses[k]["in"], k[1]) for k in tally.uses if k[0] == "unattributed"),
                key=lambda x: (-x[0], -x[1], x[2]))
    for o, i, n in ua:
        w(f"  {n} (owner {UNIQUE_OWNER[n][0]})\t{o}\t{i}")
    clash = sorted({n for _o, _i, n in ua if n in town_fns})
    w("Names of unattributed calls that Town also declares as its own fn (a name-only count may include them): "
      + (", ".join(clash) if clash else "none"))
    w("")
    per_file = defaultdict(lambda: defaultdict(int))
    for (rel, T, _m), (o, _i) in tally.by_file.items():
        if T != "unattributed":
            per_file[rel][T] += o
    ranked = sorted(per_file.items(), key=lambda kv: (-sum(kv[1].values()), kv[0]))
    w("The 15 files with the most uses outside tests (five types; lane; per type):")
    for rel, per in ranked[:15]:
        parts = " ".join(f"{T}={per[T]}" for T in TYPES if per[T])
        w(f"  {sum(per.values())}\t{rel}\t{lane_of.get(rel, 'none')}\t{parts}")
    w("")
    ctors = constructors(defs, tally, "Say")
    ctors.sort(key=lambda c: (-c[1], c[0]))
    total = sum(c[1] for c in ctors)
    w(f"Say constructors (pub fns without self): {len(ctors)} defined; uses outside tests of them: {total}.")
    w("  top ten: " + ", ".join(f"{n} {o}" for n, o in ctors[:10]))
    for frac in (0.80, 0.95):
        cum, k = 0, 0
        while total and cum < frac * total and k < len(ctors):
            cum += ctors[k][1]
            k += 1
        w(f"  {int(frac * 100)}% of those uses is covered by the {k} most used constructors ({cum} uses)")
    w("")
    nctors = constructors(defs, tally, "Np")
    nctors.sort(key=lambda c: (-c[1], c[0]))
    w("Np constructors (pub fns without self), top five: " + ", ".join(f"{n} {o}" for n, o in nctors[:5]))
    return "\n".join(L) + "\n"


def constructors(defs, tally, T):
    """(name, uses outside tests) of each pub fn of T that takes no self, as the Town code calls it."""
    out = []
    for n, kind, _s in defs[T]["members"]:
        if kind == "fn" and not defs[T]["fns"][n][1]:
            u = tally.uses.get((T, n))
            out.append((n, u["out"] if u else 0))
    return out


def main():
    ap = argparse.ArgumentParser(description="Town's uses of the English builder types (packet W6-H5).")
    ap.add_argument("--root", default=os.path.normpath(os.path.join(HERE, os.pardir, os.pardir)),
                    help="checkout root (default: the checkout this script is in)")
    ap.add_argument("--out", required=True, help="output folder (the evidence baseline; holds town-lanes.tsv)")
    ap.add_argument("--detail", default=None, help="print the counts of one town file, for the hand check; writes nothing")
    args = ap.parse_args()
    root = os.path.abspath(args.root)

    defs = definitions(root)
    print_definitions(defs)
    UNIQUE_OWNER.update(unique_owners(defs))

    recs = tl.load_records(root)
    test_of = {r["rel"]: r["test"] for r in recs}
    town_rels = sorted(rel for rel in test_of if rel.startswith(TOWN_PREFIX))
    info = {}
    for rel in town_rels:
        _raw, code = read_rs(root, rel)
        body_code = ts.USE_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), code)
        info[rel] = (code, body_code, use_entries(code))
    known = set(town_rels)
    tally = Tally()
    attributed = set()
    for rel in town_rels:
        code, body_code, _entries = info[rel]
        quals = {T for T in TYPES if provides(rel, T, info, known, set())}
        scan_file(rel, test_of[rel], code, body_code, quals, defs, UNIQUE_OWNER, tally, attributed)

    if args.detail:
        print(f"counts of {args.detail} (outside tests, inside tests):")
        for (rel, T, member), (o, i) in sorted(tally.by_file.items()):
            if rel == args.detail:
                print(f"  {T}::{member}\t{o}\t{i}")
        return

    lane_of = read_lanes(args.out)
    os.makedirs(args.out, exist_ok=True)
    write_tsv(os.path.join(args.out, "town-say.tsv"),
              ["type", "member", "signature", "uses outside tests", "uses in tests", "files"],
              member_rows(defs, tally))

    per_file = defaultdict(lambda: defaultdict(lambda: [0, 0]))
    for (rel, T, _m), (o, i) in tally.by_file.items():
        if T != "unattributed":
            per_file[rel][T][0] += o
            per_file[rel][T][1] += i
    file_rows = []
    for rel in sorted(per_file):
        per = per_file[rel]
        file_rows.append([rel, lane_of.get(rel, "none")] + [per[T][0] for T in TYPES])
    write_tsv(os.path.join(args.out, "town-say-files.tsv"), ["file", "lane"] + TYPES, file_rows)
    town_fns = {n for rel in town_rels for n in FN_DECL_RE.findall(info[rel][1])}
    summary = summary_text(defs, tally, len(town_rels), lane_of, town_fns)
    with open(os.path.join(args.out, "town-say-summary.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(summary)
    print(f"wrote {args.out}: {len(member_rows(defs, tally))} member rows, {len(file_rows)} files")


if __name__ == "__main__":
    main()
