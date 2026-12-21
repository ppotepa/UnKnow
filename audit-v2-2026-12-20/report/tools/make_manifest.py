"""Raw-log manifest of the audit evidence tree (read-only on the tree; writes only report/evidence-manifest.* and report/broken-links.tsv).

Run:  python -I -B report/tools/make_manifest.py [--evid ROOT]
Stdlib only. Skips report/evidence-manifest.* itself and anything under a folder named `ukaudit` (F:\\ukaudit copies).
Files over 50 MB are listed with kind `binary`. The build binaries named in REF-READY.md are hashed on F: and compared
with REF-READY.md and manifest/manifest-static.json (MATCH / MISMATCH printed and written in the `note` column).
Broken links: every lanes/*/results/*.jsonl record whose trace is missing, empty, or whose sha256 does not match.
"""
import argparse, hashlib, json, re, sys
from pathlib import Path

BIG = 50 * 1024 * 1024
HEX64 = re.compile(r"[0-9a-fA-F]{64}")
BUILDS = {  # path on F:, label used in REF-READY.md / manifest-static.json
    "ref_headless": r"F:\Build\uknown-lingua\audit-v2\ref\release\uknown-headless.exe",
    "ref_game_probe": r"F:\Build\uknown-lingua\audit-v2\ref\release\uknown.exe",
    "ref_e9795c0_headless": r"F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\uknown-headless.exe",
    "dbg_headless": r"F:\Build\uknown-lingua\audit-v2\dbg\debug\uknown-headless.exe",
}

def sha256(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def classify(rel):
    """Return (kind, lane) for a relative posix path."""
    parts = rel.split("/")
    lane = parts[1] if parts[0] == "lanes" and len(parts) > 2 else "lead"
    low = rel.lower()
    name = parts[-1]
    ext = name.rsplit(".", 1)[-1].lower() if "." in name else ""
    if "human" in low and ("study" in low or "survey" in low):
        return "human-study", lane
    if parts[0] == "kit":
        return "kit", lane
    if parts[0] == "manifest":
        return "manifest", lane
    if ext == "patch":
        return "patch", lane
    if "/results/" in low and ext == "jsonl":
        return "results", lane
    if "observations" in low or "/sessions/" in low or "/runs/" in low or "/obs/" in low:
        return "trace", lane
    if "/logs/" in low or ext == "log" or parts[0] == "logs":
        return "log", lane
    if ext in ("py", "sh", "ps1", "cmd", "chat") or "/scripts/" in low or "/drivers/" in low or "/tools/" in low:
        return "script", lane
    if ext in ("md",):
        return "doc", lane
    if name.endswith(".bak") or name.endswith(".removed.txt") or name.endswith(".orig.txt"):
        return "backup", lane
    if ext in ("err", "out"):
        return "log", lane
    if ext in ("txt", "tsv", "json", "jsonl", "csv", "lines", "sha256"):
        return "data", lane
    return "other", lane

def walk(root):
    for p in sorted(root.rglob("*")):
        if not p.is_file():
            continue
        rel = p.relative_to(root).as_posix()
        if rel.startswith("report/evidence-manifest."):
            continue
        if "ukaudit" in [x.lower() for x in p.parts]:
            continue
        yield p, rel

def ref_ready_hashes(root):
    """sha256 written next to each build path in REF-READY.md (one line per path)."""
    out = {}
    text = (root / "REF-READY.md").read_text(encoding="utf-8", errors="replace").splitlines()
    for key, path in BUILDS.items():
        for line in text:
            if path in line:
                m = HEX64.search(line.split(path, 1)[1])
                if m:
                    out[key] = m.group(0).lower()
                break
    return out

def manifest_static_hashes(root):
    data = json.loads((root / "manifest" / "manifest-static.json").read_text(encoding="utf-8"))
    out = {}
    def visit(o):
        if isinstance(o, dict):
            if "path" in o and "sha256" in o and isinstance(o["path"], str):
                out[o["path"].lower()] = str(o["sha256"]).lower()
            for v in o.values():
                visit(v)
        elif isinstance(o, list):
            for v in o:
                visit(v)
    visit(data)
    return out

def check_trace(root, lane, rec):
    """Resolve a record's trace the way S4's resultlib does: lane folder first, then evidence root."""
    tr = rec.get("trace")
    if not tr or not isinstance(tr, str):
        return "no-trace-field"
    cands = [root / "lanes" / lane / tr, root / tr] if lane else [root / tr]
    f = next((c for c in cands if c.is_file()), None)
    if f is None:
        return "trace-missing"
    if f.stat().st_size == 0:
        return "trace-empty"
    want = str(rec.get("sha256", "")).lower()
    if HEX64.fullmatch(want or "") and sha256(f) != want:
        return "sha256-mismatch"
    if not HEX64.fullmatch(want or ""):
        return "sha256-missing-or-bad"
    return ""

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--evid", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20")
    a = ap.parse_args(argv)
    root = Path(a.evid)
    rows, broken = [], []
    for p, rel in walk(root):
        size = p.stat().st_size
        kind, lane = classify(rel)
        if size > BIG:
            kind = "binary"
        recs = ""
        if kind == "results" and rel.endswith(".jsonl"):
            recs = sum(1 for line in p.read_text(encoding="utf-8-sig").splitlines() if line.strip())
            lane_name = lane
            for n, line in enumerate(p.read_text(encoding="utf-8-sig").splitlines(), 1):
                if not line.strip():
                    continue
                try:
                    r = json.loads(line)
                except json.JSONDecodeError:
                    broken.append([lane_name, rel, n, "", "", "", "", "unreadable-json"])
                    continue
                problem = check_trace(root, lane_name, r)
                if problem:
                    broken.append([lane_name, rel, n, r.get("id", ""), r.get("profile", ""), r.get("seed", ""), r.get("trace", ""), problem])
        rows.append([rel, size, sha256(p), kind, lane, recs, ""])
    # build binaries named in REF-READY.md
    ready = ref_ready_hashes(root)
    static = manifest_static_hashes(root)
    print("build binaries (recomputed on F: vs REF-READY.md vs manifest-static.json):")
    for key, path in BUILDS.items():
        f = Path(path)
        if not f.is_file():
            rows.append([path, "", "", "binary", "builds", "", "MISSING ON DISK"])
            print("  %-22s MISSING %s" % (key, path))
            continue
        got = sha256(f)
        r_ready = ready.get(key, "NO-ENTRY")
        m_stat = static.get(path.lower(), "NO-ENTRY")
        ok_ready = "NO-ENTRY" if r_ready == "NO-ENTRY" else ("MATCH" if got == r_ready else "MISMATCH")
        ok_static = "MATCH" if got == m_stat else ("NO-ENTRY" if m_stat == "NO-ENTRY" else "MISMATCH")
        note = "REF-READY %s; manifest-static %s" % (ok_ready, ok_static)
        rows.append([path, f.stat().st_size, got, "binary", "builds", "", note])
        print("  %-22s recomputed %s  REF-READY %s  manifest-static %s" % (key, got[:16], ok_ready, ok_static))
    hdr = ["path", "size", "sha256", "kind", "lane", "records", "note"]
    out = root / "report" / "evidence-manifest.tsv"
    with open(out, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(hdr) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    bl = root / "report" / "broken-links.tsv"
    with open(bl, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(["lane", "results_file", "line", "id", "profile", "seed", "trace", "problem"]) + "\n")
        for r in broken:
            f.write("\t".join(str(x) for x in r) + "\n")
    print("manifest rows: %d -> %s" % (len(rows), out))
    print("broken links: %d -> %s" % (len(broken), bl))
    return 0

if __name__ == "__main__":
    sys.exit(main())
