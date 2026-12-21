#!/usr/bin/env python3
"""Count how the Town crate reads the English types of lingua::english, member by member.

Packet W6-H4. Types: Content, Analysis, Reading, Arg, Utterance, SpeechPlan, as defined in
crates/lingua/src/english/mod.rs (or in a file that it re-exports with pub use; the choice is
town_lanes.define). Members: the fields of a struct, the variants of an enum. Scope: every .rs file
under crates/town/src.

Read-only on the sources. Writes town-fields.tsv, town-fields-files.tsv and town-fields-summary.txt
to --out. The lane of a file comes from town-lanes.tsv in the same folder (joined by file path).
Reuses town_lanes.py (load_lingua, define, load_records: the file test flag) and town_seams.py
(strip_code, use_statements, parse_use, USE_RE, test_spans).

Counting is by identifier pattern, with no type checking. A member use is one of:
  access   `.name` not followed by `(`. A dot access does not say whose field it is, so a field name
           shared by two types is counted for both;
  pattern  `name` at the start of a part of a brace opened after the type name (`Type { name, .. }`,
           `Type { name: x }`); a brace after `impl`, `struct`, `->` and the like is not a pattern;
  variant  `Type::Name`, also when the path goes through another module (`plan::Arg::Name`);
  bare     `Name` in a file that imports the variants with a glob (`use ...::Type::*`) or a list.
Assoc paths `Type::name` that are neither a variant nor a field are reported in the summary only.
A use in a file with the test flag, or inside a #[cfg(test)] module, is "in tests"; the rest are
"outside tests". Two counts per member: all uses outside tests, and those in files that name the type.

organic: it counts identifiers; it decides nothing about meaning.
"""
import argparse
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import town_lanes as tl  # noqa: E402  (definitions of a name, the test flag and the lanes of a file)
import town_seams as ts  # noqa: E402  (comment and literal blanking, use items, test spans)

TYPES = ["Content", "Analysis", "Reading", "Arg", "Utterance", "SpeechPlan"]
HOWS = ["access", "pattern", "variant", "bare"]
ATTR_RE = re.compile(r"#\[[^\]]*\]")
FIELD_DEF_RE = re.compile(r"(?:pub(?:\s*\([^)]*\))?\s+)?(\w+)\s*:")
VARIANT_DEF_RE = re.compile(r"(\w+)")
ACCESS_RE = re.compile(r"\.\s*(\w+)(?!\w)(?!\s*\()")
PATTERN_OFF_RE = re.compile(
    r"(\bimpl\b|\bstruct\b|\benum\b|\btrait\b|\bfor\b|->|\bmod\b|\bunion\b|\bfn\b)[\s<>\w:&'\[\],]*$")
PLAN_OR_MORPH_RE = re.compile(r"\bplan::Arg\b|\bmorph::Analysis\b")


def matching_close(code, open_pos):
    """Offset of the brace that closes the one at open_pos (the code is blanked, so braces are real)."""
    depth = 0
    for j in range(open_pos, len(code)):
        if code[j] == "{":
            depth += 1
        elif code[j] == "}":
            depth -= 1
            if depth == 0:
                return j
    return len(code) - 1


def split_parts(code, start, end):
    """(offset, text) of each part between start and end, split at commas and semicolons outside brackets.
    The text has no leading or trailing blanks; empty parts are left out."""
    raw, depth, cur = [], 0, start
    for j in range(start, end):
        c = code[j]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c in ",;" and depth == 0:
            raw.append((cur, code[cur:j]))
            cur = j + 1
    raw.append((cur, code[cur:end]))
    parts = []
    for off, text in raw:
        stripped = text.lstrip()
        if stripped.strip():
            parts.append((off + len(text) - len(stripped), stripped.rstrip()))
    return parts


def line_offset(code, line):
    off = 0
    for _ in range(line - 1):
        off = code.index("\n", off) + 1
    return off


def find_definition(name, defs, code_of):
    """The struct or enum that english names, with its members (fields or variants), from town_lanes.define."""
    chosen, others = tl.define(name, defs, code_of)
    if chosen is None or chosen[2] not in ("struct", "enum"):
        sys.exit(f"{name}: no struct or enum definition found in lingua")
    rel, line = chosen[0], chosen[1]
    code = code_of[rel]
    m = re.compile(r"\b(struct|enum)\s+%s\b" % name).search(code, line_offset(code, line))
    if m is None:
        sys.exit(f"{name}: definition at {rel}:{line} not found")
    brace = code.index("{", m.end())
    kind = "field" if m.group(1) == "struct" else "variant"
    members = []
    for _pos, text in split_parts(code, brace + 1, matching_close(code, brace)):
        text = ATTR_RE.sub("", text).strip()
        mm = FIELD_DEF_RE.match(text) if kind == "field" else VARIANT_DEF_RE.match(text)
        if mm:
            members.append(mm.group(1))
    return {"name": name, "kind": kind, "file": rel, "line": code.count("\n", 0, m.start()) + 1,
            "members": members, "others": others}


def scan_file(code, test_file, infos):
    """Member uses in one file (code is stripped of comments and literals).

    Returns uses {(type, member): [(offset, how)]}, assoc {type: [(offset, name)]}, the enum types
    glob-imported, the explicit variant imports, whether each type is named, the test spans, and the
    offsets of plan::Arg and morph::Analysis paths."""
    body = ts.USE_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), code)
    spans = [] if test_file else ts.test_spans(code)
    enums = {T for T in TYPES if infos[T]["kind"] == "variant"}
    entries = []
    for _m, b, _pub, _top in ts.use_statements(code):
        entries.extend(ts.parse_use(b))
    glob_types, explicit = set(), defaultdict(set)
    for segs, _alias, glob in entries:
        if not segs:
            continue
        if glob and segs[-1] in enums:
            glob_types.add(segs[-1])
        elif not glob and len(segs) >= 2 and segs[-2] in enums:
            explicit[segs[-2]].add(segs[-1])
    uses, assoc = defaultdict(list), defaultdict(list)
    for m in ACCESS_RE.finditer(body):
        for T in TYPES:
            if infos[T]["kind"] == "field" and m.group(1) in infos[T]["members"]:
                uses[(T, m.group(1))].append((m.start(), "access"))
    for T in TYPES:
        names = set(infos[T]["members"])
        if infos[T]["kind"] == "field":
            for m in re.finditer(r"(?<!\w)%s\s*\{" % T, body):
                if PATTERN_OFF_RE.search(body[max(0, m.start() - 80):m.start()]):
                    continue
                brace = m.end() - 1
                for pos, text in split_parts(body, brace + 1, matching_close(body, brace)):
                    mm = re.match(r"(?:(?:ref|mut)\s+)*(\w+)", text)
                    if mm and mm.group(1) in names:
                        uses[(T, mm.group(1))].append((pos + mm.start(1), "pattern"))
            for m in re.finditer(r"(?<!\w)%s::(\w+)(?!\w)" % T, body):
                assoc[T].append((m.start(), m.group(1)))
        else:
            for m in re.finditer(r"(?<!\w)%s::(\w+)(?!\w)" % T, body):
                if m.group(1) in names:
                    uses[(T, m.group(1))].append((m.start(), "variant"))
                else:
                    assoc[T].append((m.start(), m.group(1)))
            bare = names if T in glob_types else (explicit.get(T, set()) & names)
            for v in sorted(bare):
                for m in re.finditer(r"(?<![\w.:])%s(?!\w)" % v, body):
                    uses[(T, v)].append((m.start(), "bare"))
    named = {T: bool(re.search(r"(?<!\w)%s(?!\w)" % T, code)) for T in TYPES}
    qual = [m.start() for m in PLAN_OR_MORPH_RE.finditer(code)]
    return uses, assoc, glob_types, explicit, named, spans, qual


def read_lanes(out_dir):
    """file -> 'batch/lane' from town-lanes.tsv of the output folder."""
    path = os.path.join(out_dir, "town-lanes.tsv")
    if not os.path.isfile(path):
        sys.exit(f"missing {path}: the lanes are needed for the files table")
    lanes = {}
    with open(path, encoding="utf-8") as fh:
        next(fh)
        for line in fh:
            batch, lane, rel = line.rstrip("\n").split("\t")[:3]
            lanes[rel] = f"{batch}/{lane}"
    return lanes


def write_tsv(path, header, rows):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(header) + "\n")
        for row in rows:
            fh.write("\t".join(str(x) for x in row) + "\n")


def main():
    default_root = os.path.abspath(os.path.join(HERE, "..", ".."))
    ap = argparse.ArgumentParser(description="Town's reading of the English types, member by member (packet W6-H4).")
    ap.add_argument("--root", default=default_root, help="checkout root")
    ap.add_argument("--out", required=True, help="output folder (the evidence baseline, with town-lanes.tsv)")
    args = ap.parse_args()
    root = os.path.abspath(args.root)
    out = os.path.abspath(args.out)

    defs, code_of = tl.load_lingua(root)
    infos = {T: find_definition(T, defs, code_of) for T in TYPES}
    print("Members of the English types (checked list):")
    for T in TYPES:
        i = infos[T]
        print(f"{T} ({i['kind']}, {i['file']}:{i['line']}): " + ", ".join(i["members"]))
        if i["others"]:
            print("  also public in: " + ", ".join(i["others"]))

    lanes = read_lanes(out)
    recs = sorted((r for r in tl.load_records(root) if r["crate"] == "town"), key=lambda r: r["rel"])
    file_res = []
    for r in recs:
        with open(os.path.join(root, r["rel"]), encoding="utf-8", errors="replace") as fh:
            code = ts.strip_code(fh.read())
        uses, assoc, glob_types, explicit, named, spans, qual = scan_file(code, r["test"], infos)
        file_res.append({"rel": r["rel"], "test": r["test"], "uses": uses, "assoc": assoc,
                         "glob": glob_types, "explicit": explicit, "named": named, "spans": spans,
                         "qual": qual})

    def in_test(f, pos):
        return f["test"] or any(a <= pos <= b for a, b in f["spans"])

    member_rows = []
    member_detail = {}
    for T in TYPES:
        how_tot = Counter()
        for m in infos[T]["members"]:
            out_n = inn_n = files_n = named_out = 0
            for f in file_res:
                pl = f["uses"].get((T, m), [])
                if not pl:
                    continue
                o = i = 0
                for pos, how in pl:
                    how_tot[how] += 1
                    if in_test(f, pos):
                        i += 1
                    else:
                        o += 1
                out_n += o
                inn_n += i
                files_n += 1
                if f["named"][T]:
                    named_out += o
            member_rows.append((T, m, infos[T]["kind"] if infos[T]["kind"] == "field" else "variant",
                                out_n, inn_n, files_n, named_out))
            member_detail[(T, m)] = (out_n, inn_n, files_n, named_out)
        member_detail[(T, "_how")] = how_tot

    file_tot = {}
    for f in file_res:
        row = {T: 0 for T in TYPES}
        for (T, _m), pl in f["uses"].items():
            row[T] += sum(1 for pos, _h in pl if not in_test(f, pos))
        file_tot[f["rel"]] = row

    os.makedirs(out, exist_ok=True)
    write_tsv(os.path.join(out, "town-fields.tsv"),
              ["type", "member", "kind", "uses outside tests", "uses in tests", "files",
               "uses outside tests in files naming the type"],
              member_rows)
    write_tsv(os.path.join(out, "town-fields-files.tsv"),
              ["file", "lane"] + TYPES,
              [[f["rel"], lanes.get(f["rel"], "-")] + [file_tot[f["rel"]][T] for T in TYPES]
               for f in file_res])

    lines = ["TOWN FIELDS SUMMARY (packet W6-H4). Scope: every .rs file under crates/town/src.",
             "Counts: scripts/langpack/town_fields.py (identifiers; comments and literals blanked, as town_seams.py).",
             "Definitions and file test flags: town_lanes.py. Lanes: town-lanes.tsv in this folder.",
             "Forms: access = .name not followed by '(' (one access may count for two types sharing the name);",
             "pattern = name at the start of a part of a brace after the type name; variant = Type::Name;",
             "bare = Name in a file that imports the variants by glob or list (Option's None is counted too).",
             "Members are counted, not their fields inside variant braces (Arg::Thing { concept, det, referent }).", ""]
    for T in TYPES:
        i = infos[T]
        lines.append(f"{T}: {i['kind']}s, defined at {i['file']}:{i['line']}"
                     + (f"; also public in: {', '.join(i['others'])}" if i["others"] else "")
                     + f"; {len(i['members'])} {'fields' if i['kind'] == 'field' else 'variants'}")
        lines.append("  member\tuses outside tests\tuses in tests\tfiles\tuses outside tests in files naming the type")
        rows = [(m, *member_detail[(T, m)]) for m in i["members"]]
        for m, o, n, fl, no in sorted(rows, key=lambda r: (-r[1], -r[2], r[0])):
            lines.append(f"  {m}\t{o}\t{n}\t{fl}\t{no}")
        how = member_detail[(T, "_how")]
        assoc_names = Counter(name for f in file_res for _pos, name in f["assoc"].get(T, []))
        lines.append("  by form, all uses: " + ", ".join(f"{h} {how[h]}" for h in HOWS)
                     + f"; files naming {T}: {sum(1 for f in file_res if f['named'][T])}")
        if assoc_names:
            lines.append("  assoc paths (not a member): " + ", ".join(f"{n} {c}" for n, c in
                                                                    sorted(assoc_names.items(), key=lambda kv: (-kv[1], kv[0]))))
        lines.append("")

    ranked = sorted(((sum(row.values()), rel) for rel, row in file_tot.items() if sum(row.values()) > 0),
                    key=lambda x: (-x[0], x[1]))[:10]
    lines.append("Ten files with the most member uses outside tests (all types):")
    for total, rel in ranked:
        per = " ".join(f"{T}={file_tot[rel][T]}" for T in TYPES if file_tot[rel][T])
        lines.append(f"  {total}\t{rel}\t{per}")
    lines.append("")

    lines.append("Members never used in Town (zero uses outside and inside tests; no selector needed):")
    never = [(T, m) for (T, m, _k, o, n, _f, _no) in member_rows if o == 0 and n == 0]
    for T in TYPES:
        names = [m for t, m in never if t == T]
        lines.append(f"  {T}: " + (", ".join(names) if names else "(every member is used)"))
    only_tests = [(T, m) for (T, m, _k, o, n, _f, _no) in member_rows if o == 0 and n > 0]
    lines.append("Members used only in tests: " + (", ".join(f"{T}.{m}" for T, m in only_tests) or "none"))
    lines.append("")

    lines.append("Notes:")
    for T in TYPES:
        if infos[T]["kind"] == "variant":
            g = sum(1 for f in file_res if T in f["glob"])
            e = sum(1 for f in file_res if f["explicit"].get(T))
            lines.append(f"  {T}: files with a glob import of its variants {g}; with a list import {e}")
    q_all = sum(len(f["qual"]) for f in file_res)
    q_out = sum(1 for f in file_res for pos in f["qual"] if not in_test(f, pos))
    lines.append(f"  plan::Arg and morph::Analysis paths in Town (other types of the same name): {q_all}, outside tests {q_out}")
    lines.append(f"  Town files: {len(file_res)}; files with a member use: {sum(1 for r in file_tot.values() if sum(r.values()))}")
    with open(os.path.join(out, "town-fields-summary.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
