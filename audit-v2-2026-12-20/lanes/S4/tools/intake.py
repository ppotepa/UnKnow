"""Intake check of lane results (before J2): lists, per lane and result file, every record that lacks provenance, reason, trace, sha256 or a binary hash,
or breaks an evidence rule, so the lead can bounce it. python -I -B intake.py --evid EVID [--no-fs] [--out FILE]. Reads only."""
import argparse, sys
from collections import Counter
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import resultlib as R

def main(argv=None):
    ap = argparse.ArgumentParser(); ap.add_argument("--evid", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20"); ap.add_argument("--no-fs", action="store_true"); ap.add_argument("--out")
    a = ap.parse_args(argv)
    evid = Path(a.evid); recs, bad = R.load_all(evid / "lanes")
    lines = ["# Intake check", ""]
    per = {}
    for r in recs:
        p = R.problems(r, evid, not a.no_fs)
        per.setdefault(r["_lane"], []).append((r, p))
    lanes = sorted(set(per) | {x.name for x in (evid / "lanes").iterdir() if x.is_dir()})
    total_bad = 0
    for lane in lanes:
        rows = per.get(lane, [])
        bad_rows = [(r, p) for r, p in rows if p]
        total_bad += len(bad_rows)
        c = Counter(code for _, p in rows for code in p)
        lines.append("## %s: %d records, %d with problems%s" % (lane, len(rows), len(bad_rows), "" if rows else " (no results yet)"))
        if c: lines.append("problem counts: " + ", ".join("%s %d" % kv for kv in sorted(c.items())))
        for r, p in bad_rows[:200]: lines.append("- %s id=%s status=%s: %s" % (r["_src"], r.get("id"), r.get("status"), ", ".join(p)))
        if len(bad_rows) > 200: lines.append("- ... %d more" % (len(bad_rows) - 200))
        lines.append("")
    for src, m in bad: lines.append("unreadable line %s: %s" % (src, m))
    lines.append("TOTAL records with problems: %d of %d" % (total_bad, len(recs)))
    text = "\n".join(lines) + "\n"
    if a.out: Path(a.out).write_text(text, encoding="utf-8")
    print(text[-3000:] if len(text) > 3000 else text)
    return int(total_bad > 0)

if __name__ == "__main__":
    sys.exit(main())
