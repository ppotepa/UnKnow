"""Builds runs/<sha12>/<profile>/<seed>/ (plan.json, results.json, traces/) from the lanes' result records so that kit/evidence.py can be run on it.
  python -I -B make_run.py --evid EVID --binary-sha256 HEX --profile full --seed 1 [--ext-ids EXT-1,EXT-2,...] [--runs DIR] [--no-fs]
plan.json: {"ids": 60 kit ids + T01..T24 + extension ids, "build": sha256, "profile": ...}. results.json: one row per plan id: id, status, reason,
trace (relative to the run directory), sha256 (of the copied file), critical_errors, cause. A record that is PASS but whose trace is not a valid envelope
(id, build, profile, steps with six non-empty fields; kit/evidence.py:33-45) or fails an intake rule is written as UNVERIFIED with the reason said. Ids with no
record are written UNVERIFIED 'no record'. It never invents a PASS and never edits a lane's file; traces are copied."""
import argparse, hashlib, json, shutil, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import resultlib as R

def envelope_ok(path, ident, build, profile):
    try: t = json.loads(Path(path).read_text(encoding="utf-8-sig"))
    except Exception as e: return "unreadable trace: %s" % str(e)[:60]
    if t.get("id") != ident or t.get("build") != build or t.get("profile") != profile: return "envelope id/build/profile differ"
    if not isinstance(t.get("steps"), list) or not t["steps"]: return "no steps"
    for s in t["steps"]:
        for k in ("input", "before", "after", "decision", "evidence", "verdict"):
            v = s.get(k)
            if not v or str(v).strip().lower() in ("unobserved", "unknown", "-", "none"): return "step field %s empty or unobserved" % k
        if s["verdict"] != "PASS": return "a step verdict is %s" % s["verdict"]
    return None

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--evid", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20"); ap.add_argument("--binary-sha256", required=True); ap.add_argument("--profile", required=True)
    ap.add_argument("--seed", required=True); ap.add_argument("--ext-ids", default=""); ap.add_argument("--runs"); ap.add_argument("--no-fs", action="store_true")
    a = ap.parse_args(argv)
    evid = Path(a.evid); runs = Path(a.runs) if a.runs else evid / "runs"
    cases = json.loads((evid / "kit" / "cases.json").read_text(encoding="utf-8-sig"))
    ids = [c["id"] for c in cases] + ["T%02d" % i for i in range(1, 25)] + [x for x in a.ext_ids.split(",") if x]
    d = runs / a.binary_sha256[:12] / a.profile / str(a.seed)
    if d.exists(): raise SystemExit("refusing to overwrite " + str(d))
    (d / "traces").mkdir(parents=True)
    recs, _ = R.load_all(evid / "lanes")
    mine = {}
    for r in recs:
        if r.get("profile") == a.profile and str(r.get("seed")) == str(a.seed) and r.get("binary") == a.binary_sha256: mine.setdefault(r["id"], []).append(r)
    rows, notes = [], []
    for i in ids:
        rs = mine.get(i)
        if not rs:
            rows.append(dict(id=i, status="UNVERIFIED", reason="no record for this id, profile, seed and binary", cause="harness", critical_errors=0)); continue
        r = rs[-1]
        if len(rs) > 1: notes.append("%s: %d records, last one used (%s)" % (i, len(rs), r["_src"]))
        row = dict(id=i, status=r["status"], reason=r.get("reason") or "no reason given", cause=r.get("cause"), critical_errors=r.get("critical_errors", 0))
        pr = R.problems(r, evid, not a.no_fs)
        if r.get("trace") and Path(evid / r["trace"]).is_file():
            dst = d / "traces" / (i + ".json"); shutil.copyfile(evid / r["trace"], dst)
            row["trace"] = "traces/" + i + ".json"; row["sha256"] = hashlib.sha256(dst.read_bytes()).hexdigest()
        if row["status"] == "PASS":
            why = None
            if pr: why = "intake: " + ", ".join(pr)
            elif "trace" not in row: why = "no trace file"
            else: why = envelope_ok(d / row["trace"], i, a.binary_sha256, a.profile)
            if why:
                row.update(status="UNVERIFIED", cause="harness", reason="PASS refused by make_run: %s (lane said: %s)" % (why, r.get("reason")))
        if row["status"] != "PASS" and not row.get("cause"): row["cause"] = "harness"
        rows.append(row)
    (d / "plan.json").write_text(json.dumps({"ids": ids, "build": a.binary_sha256, "profile": a.profile, "seed": a.seed}, indent=1), encoding="utf-8")
    (d / "results.json").write_text(json.dumps(rows, indent=1, ensure_ascii=False), encoding="utf-8")
    (d / "NOTES.txt").write_text("\n".join(notes) + "\n", encoding="utf-8")
    from collections import Counter
    print(str(d), dict(Counter(r["status"] for r in rows)))

if __name__ == "__main__":
    main()
