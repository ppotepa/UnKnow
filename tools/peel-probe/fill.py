#!/usr/bin/env python3
"""Prints the "now" numbers of docs/lingua.md#words-of-talk as Markdown tables, read from the folder that
measure-all.ps1 wrote.

    python fill.py OUT_DIR [--baseline FILE]

The tables come in the order of the document, one row for each row of the document's table, with the "now" value.
After each table a "check:" line says whether the threshold of the document holds for these numbers. The thresholds
are written here as the rules the document states. The matrix baseline (for "no lower than the baseline" and for the
12 cells) is read from FILE, default fixtures/measures/matrix-2026-12-19.txt of the repository.

A missing input is printed as missing, and nothing is guessed. Standard library only.
"""

import argparse
import collections
import os
import re
import sys

DEFAULT_BASELINE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "fixtures", "measures", "matrix-2026-12-19.txt")
GROUPS = ["opening", "greeting", "address", "ending", "again-tag", "middle", "often", "several"]
RESIDENTS = [
    "keeper 10:00", "warm host 08:00", "irritable smith 14:00", "wary farmer 17:00", "stern warden 19:00",
    "hungry cook 12:00",
]
PROFILES = ["dev-talk", "full"]
JUDGED = {"open", "follow", "change", "twice"}
TWELVE_FAMILIES = [
    "exchange", "transfer", "conflict", "movement", "perception", "handling", "production", "care", "time",
    "request", "identity", "state",
]


def read(path):
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8") as f:
        return f.read()


def pct_of(k, n):
    return f"{100.0 * k / n:.1f}%" if n else "-"


def print_table(title, source, headers, rows, checks):
    print(f"## {title}")
    print(f"(from {source})")
    print()
    print("| " + " | ".join(headers) + " |")
    print("|" + "---|" * len(headers))
    for r in rows:
        print("| " + " | ".join(r) + " |")
    print()
    for c in checks:
        print(f"check: {c}")
    print()


def missing_table(title, source):
    print(f"## {title}")
    print(f"(missing: {source}; the step did not run or did not write it)")
    print()


# ---- probe -----------------------------------------------------------------------------------------------------------

PROBE_ROW = re.compile(r"^(opening|greeting|address|ending|again-tag|middle|often|several|total)\s+(\d+)\s+(\S+)\s+(\S+)\s*$", re.M)


def probe_section(out):
    title, source = "Probe: the layer alone (measure.py)", "probe.txt"
    text = read(os.path.join(out, source))
    if text is None:
        return missing_table(title, source)
    rows = {m[1]: (int(m[2]), m[3], m[4]) for m in PROBE_ROW.finditer(text)}
    table = []
    for g in GROUPS + ["total"]:
        if g in rows:
            n, before, after = rows[g]
            table.append([g, f"before {before}, after {after} (variants {n})"])
        else:
            table.append([g, "no row in probe.txt"])
    checks = []
    if "total" in rows:
        after = float(rows["total"][2].rstrip("%"))
        checks.append(f"total after peeling {after:.1f}% is at least 90%: {'holds' if after >= 90.0 else 'FAILS'}")
    else:
        checks.append("no total row: the threshold cannot be checked")
    print_table(title, source, ["row", "now"], table, checks)


# ---- matrix ----------------------------------------------------------------------------------------------------------

SUMMARY = re.compile(
    r"^cells (\d+), pass \(answer \+ unknown\) (\d+) \((\d+)%\): answer (\d+), unknown (\d+), blind (\d+)$", re.M)


def matrix(text):
    """{'whole': dict or None, 'tables': {'family': {key: {pass, answer, unknown, blind, cells}}}, 'cells': {id: (class, line, reply)}}."""
    out = {"whole": None, "tables": {}, "cells": {}}
    m = SUMMARY.search(text)
    if m:
        out["whole"] = {"cells": int(m[1]), "pass": int(m[2]), "answer": int(m[4]), "unknown": int(m[5]), "blind": int(m[6])}
    section = None
    in_cells = False
    for line in text.splitlines():
        if line.startswith("cells: id | class"):
            in_cells, section = True, None
            continue
        if in_cells:
            f = line.split(" | ", 4)
            if len(f) == 5:
                out["cells"][f[0]] = (f[1], f[3], f[4])
            continue
        if line.startswith("by "):
            section = line[3:].strip()
            out["tables"][section] = collections.OrderedDict()
            continue
        if section is not None and line.startswith("|"):
            parts = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(parts) == 6 and all(p.isdigit() for p in parts[1:]):
                a, u, b, p, n = (int(x) for x in parts[1:])
                out["tables"][section][parts[0]] = {"answer": a, "unknown": u, "blind": b, "pass": p, "cells": n}
    return out


def matrix_now(now, baseline):
    title, source = "Matrix: whole and by act and family", "matrix-score.txt"
    w = now["whole"]
    rows, checks = [], []
    if w is None:
        checks.append("no summary line in matrix-score.txt")
    else:
        rows += [
            ["pass (answer + unknown)", f"{w['pass']} of {w['cells']} ({pct_of(w['pass'], w['cells'])})"],
            ["answer", str(w["answer"])],
            ["unknown", str(w["unknown"])],
            ["blind", str(w["blind"])],
        ]
    worse = now.get("worse")
    rows.append(["cells that got worse (--compare)", "not compared" if worse is None else str(worse)])
    if worse is not None:
        checks.append(f"no cell worse than the baseline: {'holds' if worse == 0 else f'FAILS ({worse} cells)'}")
    if w is not None and baseline and baseline["whole"]:
        checks.append(f"whole pass {w['pass']} not below the baseline {baseline['whole']['pass']}: "
                      f"{'holds' if w['pass'] >= baseline['whole']['pass'] else 'FAILS'}")
    print_table(title, source, ["row", "now"], rows, checks)
    for key in ["family", "act"]:
        tab = now["tables"].get(key)
        if not tab:
            print(f"## Matrix by {key}\n(missing: no 'by {key}' table in matrix-score.txt)\n")
            continue
        base = (baseline or {}).get("tables", {}).get(key, {})
        rows = [[k, f"pass {v['pass']} of {v['cells']} (answer {v['answer']}, unknown {v['unknown']}, blind {v['blind']})"]
                for k, v in tab.items()]
        below = [k for k, v in tab.items() if k in base and v["pass"] < base[k]["pass"]]
        if not base:
            chk = ["baseline not read: the 'not below the baseline' check is not made"]
        else:
            chk = [f"no {key} with a pass below the baseline: {'holds' if not below else 'FAILS: ' + ', '.join(below)}"]
        print_table(f"Matrix by {key}", source, ["row", "now"], rows, chk)


def cells12(now, baseline):
    title, source = "Matrix: the 12 cells ask/habit-you", "matrix-score.txt"
    if now is None:
        return missing_table(title, source)
    rows, blind = [], []
    for fam in TWELVE_FAMILIES:
        cid = f"mx-{fam}-ask/habit-you"
        if cid not in now["cells"]:
            rows.append([cid, "no row in matrix-score.txt"])
            continue
        cls, _line, reply = now["cells"][cid]
        rows.append([cid, f"{cls} ({reply})"])
        if cls == "blind":
            blind.append(cid)
    rows.append(["blind among the 12", str(len(blind))])
    feed = [c for c in blind if "feed" in now["cells"][c][1]]
    checks = []
    if len(blind) <= 1 and all(c in feed for c in blind):
        checks.append(f"at most one blind, and it is the feed line: holds ({len(blind)} blind)")
    else:
        checks.append(f"at most one blind, the feed line: FAILS ({len(blind)} blind: {', '.join(blind) or 'none'})")
    if baseline:
        base_blind = [c for c, v in baseline["cells"].items() if c.endswith("ask/habit-you") and v[0] == "blind"]
        checks.append(f"baseline blind among the 12: {len(base_blind)}")
    print_table(title, source, ["cell", "now"], rows, checks)


# ---- who are you -----------------------------------------------------------------------------------------------------

def whoami_report(text):
    """{profile: {'n', 'pass', 'dead'}} from the whoami row of each profile section of organic.report.md."""
    out = {}
    heads = list(re.finditer(r"^### Profile `([^`]+)`", text, re.M))
    for i, h in enumerate(heads):
        end = heads[i + 1].start() if i + 1 < len(heads) else len(text)
        for line in text[h.start():end].splitlines():
            if line.startswith("| whoami |"):
                c = [x.strip() for x in line.strip().strip("|").split("|")]
                out[h[1]] = {"n": c[3], "pass": c[4], "dead": c[5]}
    return out


def whoami_lines(path):
    """{resident index: [judged, pass, silent]} of the whoami lines of one profile, from organic.<profile>.lines.tsv."""
    counts = collections.defaultdict(lambda: [0, 0, 0])
    total = 0
    with open(path, encoding="utf-8") as f:
        header = f.readline().rstrip("\n").split("\t")
        for row in f:
            r = dict(zip(header, row.rstrip("\n").split("\t")))
            if r.get("intent") != "whoami" or r.get("kind") not in JUDGED:
                continue
            total += 1
            k = int(r["resident"])
            counts[k][0] += 1
            counts[k][1] += r["pass"] == "true"
            counts[k][2] += r["answer"] == ""
    return counts, total


def whoami_section(gen_dir):
    title = "Who are you?: the whoami row, and each of the six residents"
    rep_src = os.path.join("generated", "organic.report.md")
    rep = read(os.path.join(gen_dir, "organic.report.md"))
    if rep is None:
        return missing_table(title, rep_src)
    rep_rows = whoami_report(rep)
    rows, checks = [], []
    for p in PROFILES:
        if p in rep_rows:
            r = rep_rows[p]
            rows.append([f"{p}: whoami row", f"judged {r['n']}, pass {r['pass']}, dead {r['dead']}"])
        else:
            rows.append([f"{p}: whoami row", "no whoami row in the report for this profile"])
    for p in PROFILES:
        tsv = os.path.join(gen_dir, f"organic.{p}.lines.tsv")
        if not os.path.isfile(tsv):
            rows.append([f"{p}, resident", f"missing: {os.path.join('generated', f'organic.{p}.lines.tsv')}"])
            continue
        counts, total = whoami_lines(tsv)
        all_ok = True
        for k, label in enumerate(RESIDENTS):
            judged, ok, silent = counts.get(k, [0, 0, 0])
            passed = judged > 0 and ok == judged
            all_ok = all_ok and passed
            rows.append([f"{p}, {label}", f"judged {judged}, pass {ok}, silent {silent}: {'pass' if passed else 'not all pass'}"])
        if p in rep_rows and rep_rows[p]["n"].isdigit():
            asleep = total - int(rep_rows[p]["n"])
            note = ("asleep, skipped by the report; counted above" if asleep >= 0
                    else "INCONSISTENT: the report counts more lines than the file")
            rows.append([f"{p}, lines not in the report", f"{asleep} ({note})"])
        checks.append(f"{p}: every resident passes: {'holds' if all_ok else 'FAILS'}")
    print_table(title, rep_src, ["row", "now"], rows, checks)


# ---- invariance ------------------------------------------------------------------------------------------------------

INV_ROW = re.compile(r"^\| ([a-z-]+) \| (\d+) \| (\d+) \| (\d+)% \|$", re.M)


def invariance_rows(text):
    return collections.OrderedDict((m[1], (int(m[2]), int(m[3]))) for m in INV_ROW.finditer(text))


def invariance_section(out):
    title = "Invariance: peel off and peel on (agreeing of all)"
    src_off = os.path.join("inv-off", "invariance.report.md")
    src_on = os.path.join("inv-on", "invariance.report.md")
    off = read(os.path.join(out, src_off))
    on = read(os.path.join(out, src_on))
    if off is None or on is None:
        missing = [s for s, t in ((src_off, off), (src_on, on)) if t is None]
        return missing_table(title, ", ".join(missing))
    a, b = invariance_rows(off), invariance_rows(on)
    rows = []
    for g in ["whole"] + GROUPS:
        if g in a and g in b:
            rows.append([g, pct_of(*a[g]) + f" ({a[g][0]} of {a[g][1]})", pct_of(*b[g]) + f" ({b[g][0]} of {b[g][1]})"])
        else:
            rows.append([g, "no row", "no row"])
    checks = []
    if "whole" in a and "whole" in b:
        ok_whole = b["whole"][0] / max(b["whole"][1], 1) > a["whole"][0] / max(a["whole"][1], 1)
        checks.append(f"whole: peel on higher than peel off: {'holds' if ok_whole else 'FAILS'}")
    lower = [g for g in GROUPS if g in a and g in b and b[g][0] / max(b[g][1], 1) < a[g][0] / max(a[g][1], 1)]
    checks.append(f"peel on lower than peel off in no group: {'holds' if not lower else 'FAILS: ' + ', '.join(lower)}")
    print("## " + title)
    print(f"(from {src_off} and {src_on})")
    print()
    print("| row | peel off | peel on |")
    print("|---|---|---|")
    for r in rows:
        print(f"| {r[0]} | {r[1]} | {r[2]} |")
    print()
    for c in checks:
        print(f"check: {c}")
    print()


# ---- main ------------------------------------------------------------------------------------------------------------

def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description="Prints the now columns of docs/lingua.md#words-of-talk.")
    ap.add_argument("out", help="the folder measure-all.ps1 wrote")
    ap.add_argument("--baseline", default=DEFAULT_BASELINE, help="the matrix baseline file")
    a = ap.parse_args()
    out = a.out

    probe_section(out)

    score_text = read(os.path.join(out, "matrix-score.txt"))
    now = matrix(score_text) if score_text is not None else None
    if now is not None:
        cmp_text = read(os.path.join(out, "matrix-compare.txt"))
        m = re.search(r"^(\d+) cells got worse", cmp_text, re.M) if cmp_text else None
        now["worse"] = int(m[1]) if m else None
    base_text = read(a.baseline)
    baseline = matrix(base_text) if base_text is not None else None
    if now is not None:
        matrix_now(now, baseline)
        cells12(now, baseline)
    else:
        missing_table("Matrix: whole and by act and family", "matrix-score.txt")
        missing_table("Matrix: the 12 cells ask/habit-you", "matrix-score.txt")
    whoami_section(os.path.join(out, "generated"))
    invariance_section(out)


if __name__ == "__main__":
    main()
