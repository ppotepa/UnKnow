"""Shared reading of lane result records (COMMON.md 5) and the evidence rules (audit 12.2). Standard library only."""
import hashlib, json, re
from pathlib import Path
STATUSES = ("PASS", "FAIL", "PARTIAL", "UNVERIFIED")
CAUSES = ("engine", "data-gap", "kit-stale", "no-observable", "harness")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
SUPPORT_TABLES = ("A6-sessions.jsonl", "OV-path.jsonl", "G6-isolation.jsonl")
PROVENANCE = ("reproduced", "historical", "inferred", "lane-run, adjudicated", "lane-run only")
EXIT_ONLY = re.compile(r"^\W*(exit|exited|returned|rc|status)?\s*(code|status)?\s*[:=]?\s*0\W*(and nothing else)?\W*$|^(ok|passed|pass|green|success)\W*$", re.I)

def read_jsonl(path):
    out, bad = [], []
    for n, line in enumerate(Path(path).read_text(encoding="utf-8-sig").splitlines(), 1):
        if not line.strip(): continue
        try: out.append((n, json.loads(line)))
        except json.JSONDecodeError as e: bad.append((n, str(e)))
    return out, bad

def load_all(lanes_root):
    recs, bad = [], []
    for f in sorted(Path(lanes_root).glob("*/results/*.jsonl")):
        if f.name in SUPPORT_TABLES: continue   # score/measurement tables that are not records; S4 records of them are in S4/results (lead, 2026-12-20)
        rows, b = read_jsonl(f)
        for n, r in rows: r["_src"] = "%s:%d" % (f.relative_to(lanes_root).as_posix(), n); r["_lane"] = f.parts[-3]; recs.append(r)
        bad += [("%s:%d" % (f.name, n), m) for n, m in b]
    return recs, bad

def problems(r, root=None, check_fs=True):
    """Intake problems of one record: a list of short codes. PASS needs all of them empty (12.2)."""
    p = []
    for k in ("id", "profile", "binary", "status", "reason", "provenance"):
        if k not in r or r[k] in (None, ""): p.append("missing:" + k)
    if "seed" not in r: p.append("missing:seed")
    if r.get("status") not in STATUSES: p.append("bad-status")
    if r.get("binary") and not HEX64.match(str(r["binary"])): p.append("binary-not-sha256")
    if r.get("provenance") and r["provenance"] not in PROVENANCE: p.append("bad-provenance")
    st = r.get("status")
    if st in ("FAIL", "PARTIAL", "UNVERIFIED") and r.get("cause") not in CAUSES: p.append("non-pass-without-cause")
    if st == "PASS" and r.get("cause"): p.append("pass-with-cause")
    if r.get("reason") and EXIT_ONLY.match(str(r["reason"]).strip()): p.append("reason-is-only-an-exit-code")
    if st == "PASS":
        if r.get("provenance") != "reproduced": p.append("pass-not-reproduced")
        if not r.get("trace"): p.append("missing:trace")
        if not r.get("sha256") or not HEX64.match(str(r.get("sha256", ""))): p.append("missing-or-bad:sha256")
        ce = r.get("critical_errors")
        if type(ce) is not int: p.append("critical_errors-not-int")
        elif ce != 0: p.append("critical_errors-nonzero")
        if check_fs and root and r.get("trace") and r.get("sha256"):
            cands = [Path(root) / "lanes" / r["_lane"] / r["trace"], Path(root) / r["trace"]] if r.get("_lane") else [Path(root) / r["trace"]]
            f = next((c for c in cands if c.is_file()), cands[0])   # trace paths are relative to the lane folder (found with S3, 2026-12-20)
            if not f.is_file() or f.stat().st_size == 0: p.append("trace-file-missing-or-empty")
            elif hashlib.sha256(f.read_bytes()).hexdigest() != r["sha256"]: p.append("trace-sha256-mismatch")
    return p
