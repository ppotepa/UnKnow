# Writes the S2a records (COMMON.md section 5) and the per-case manifest. Reads only the S2 run folders.
import json, hashlib, os
ROOT = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20"
S2 = os.path.join(ROOT, "lanes", "S2")
REF = "0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f"
E97 = "a2241e58a4e6796ea758c8459c2273afd285da2ae5a37dce47c3fd4bd3f2aed4"
crit = json.load(open(os.path.join(ROOT, "manifest/criteria.json"), encoding="utf-8"))
fx = {x["id"]: x for x in json.load(open(os.path.join(S2, "fixtures/cases.json"), encoding="utf-8"))["cases"]}
kit = [x for x in crit["cases"] if x.get("owner_lane") == "S2"]
wina = ["WINA-%d" % i for i in range(1, 7)]
ids = [x["id"] for x in kit] + wina
def sha(p):
    try: return hashlib.sha256(open(p, "rb").read()).hexdigest()
    except OSError: return None
runs = []  # (binary, binary_sha, label, profile, seed, dir)
for s in (1, 2, 3):
    for prof in ("full", "dev-talk"):
        runs.append(("ref", REF, "ref", prof, s, os.path.join(S2, "runs/ref/decisive-full-dev", "%s-s%d" % (prof, s))))
    runs.append(("ref", REF, "ref", "full+limited-vocab", s, os.path.join(S2, "runs/ref/decisive-limited", "full-limited-s%d" % s)))
    runs.append(("e9795c0", E97, "e9795c0", "full", s, os.path.join(S2, "runs/e9795c0/decisive-full", "full-s%d" % s)))
out = []; man = []
for cid in ids:
    f = fx.get(cid)
    stage = (f["stageable"] == "yes") if f else None
    man.append((cid, "kit" if cid in [x["id"] for x in kit] else "wina", "yes" if f else "no-fixture", ("yes" if stage else "no") if f else "NA"))
    for binary, bsha, label, prof, seed, d in runs:
        if binary == "e9795c0" and cid.startswith("WINA"): pass
        trace = os.path.join(d, cid + ".txt")
        tsha = sha(trace)
        if tsha is None:
            status, cause, reason = "UNVERIFIED", "harness", "no trace file was produced for this case"
        elif f and not stage:
            status, cause, reason = "UNVERIFIED", "harness", "the lab cannot stage the setup (fixture stageable=no; objections.md items 9 and 2-3); not an engine result"
        elif prof == "dev-talk":
            status, cause, reason = "UNVERIFIED", "no-observable", "profile dev-talk leaves the organic switches off (profile.rs FULL vs dev-talk; Organic default off, features.rs:10); the turn reader is not exercised"
        elif prof.endswith("limited-vocab"):
            status, cause, reason = "UNVERIFIED", "no-observable", "/switch native-vocab off was accepted and changes some replies, but the reader label does not change; the expected field is not compared by this pass"
        else:
            status, cause, reason = "UNVERIFIED", "harness", "expected_fields comparison not implemented in S2a's adapter; trace saved for S4's adapter"
        rec = {"id": cid, "profile": prof, "seed": seed, "binary": bsha, "binary_label": label, "status": status,
               "cause": cause, "reason": reason, "trace": os.path.relpath(trace, S2).replace("\\", "/") if tsha else None,
               "sha256": tsha, "provenance": "reproduced"}
        out.append(rec)
os.makedirs(os.path.join(S2, "results"), exist_ok=True)
with open(os.path.join(S2, "results", "S2a.jsonl"), "w", encoding="utf-8") as h:
    for r in out: h.write(json.dumps(r, ensure_ascii=False) + "\n")
with open(os.path.join(S2, "manifest.tsv"), "w", encoding="utf-8") as h:
    h.write("case\tkind\tfixture\tstageable\n")
    for m in man: h.write("\t".join(m) + "\n")
from collections import Counter
print("records", len(out), Counter((r["binary_label"], r["status"], r["cause"]) for r in out))
print("manifest rows", len(man), "stageable yes", sum(1 for m in man if m[3] == "yes"), "no", sum(1 for m in man if m[3] == "no"))
