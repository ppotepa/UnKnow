# Corrected denominators (2026-12-20): seeds 1-3 are replicas (594/594 identical), so every figure uses the 594 rows once (seed 1).
import io, json, random, sys, collections
sys.path.insert(0, "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/tools")
import make_final as M
SEED, REPS = 20261220, 2000
def clusters(prof, fam=None, metric="PASS"):
    cl = collections.defaultdict(lambda: [0, 0])
    for rid, r in M.data[(prof, 1)].items():
        if fam and M.inp[rid][1] != fam: continue
        g = M.inp[rid][4]; cl[g][1] += 1
        if r["status"] == "PASS" or (metric == "PASS+PN" and r["status"] == "PASS-NAMED"): cl[g][0] += 1
    return list(cl.values())
def ci(cl):
    rng = random.Random(SEED); vals = []
    for _ in range(REPS):
        k = n = 0
        for i in rng.choices(range(len(cl)), k=len(cl)): k += cl[i][0]; n += cl[i][1]
        vals.append(k / n)
    vals.sort(); k = sum(c[0] for c in cl); n = sum(c[1] for c in cl)
    return k, n, k / n, vals[int(0.025 * (REPS - 1))], vals[int(0.975 * (REPS - 1))]
def weighted(prof, metric):
    per = {f: clusters(prof, f, metric) for f in M.FAMS}
    point = sum(M.W.get(f, 0) * sum(c[0] for c in per[f]) / sum(c[1] for c in per[f]) for f in M.FAMS)
    rng = random.Random(SEED); vals = []
    for _ in range(REPS):
        tot = 0.0
        for f in M.FAMS:
            cl = per[f]; k = n = 0
            for i in rng.choices(range(len(cl)), k=len(cl)): k += cl[i][0]; n += cl[i][1]
            if M.W.get(f, 0): tot += M.W[f] * (k / n if n else 0)
        vals.append(tot)
    vals.sort(); return point, vals[int(0.025 * (REPS - 1))], vals[int(0.975 * (REPS - 1))]
out = ["", "## Corrected denominators (2026-12-20, replaces the x3 pooling above)", "",
 "Seeds 1-3 give identical status and identical reading for all 594 rows, so they are replicas of one deterministic measurement, not three samples. The engine is deterministic for these inputs; that is the reproducibility result. All figures below use the 594 distinct inputs once (seed 1). Clusters = generator template groups (192), 2000 resamples, seed 20261220, percentile 95% interval.", "",
 "| profile | metric | k | n | rate | 95% CI |", "|---|---|---|---|---|---|"]
RES = {}
for prof in ("full", "full-limited"):
    for m in ("PASS", "PASS+PN"):
        k, n, rt, lo, hi = ci(clusters(prof, None, m)); RES[(prof, m)] = (k, n, rt, lo, hi)
        out.append("| %s | %s | %d | %d | %.4f | %.4f-%.4f |" % (prof, "PASS" if m == "PASS" else "PASS + PASS-NAMED", k, n, rt, lo, hi))
out += ["", "Per family, full profile (n = rows in family):", "", "| family | n | PASS | rate | 95% CI | PASS+PN rate | 95% CI | traffic weight |", "|---|---|---|---|---|---|---|---|"]
for f in M.FAMS:
    k, n, rt, lo, hi = ci(clusters("full", f, "PASS")); k2, n2, rt2, lo2, hi2 = ci(clusters("full", f, "PASS+PN"))
    out.append("| %s | %d | %d | %.4f | %.4f-%.4f | %.4f | %.4f-%.4f | %s |" % (f, n, k, rt, lo, hi, rt2, lo2, hi2, ("%.4f" % M.W[f]) if f in M.W else "0 (no weight)"))
out += ["", "Traffic-weighted (report/traffic-weights.json; 58.5% of player lines unclassified and unweighted; Conflict weight 0):", "",
 "| full profile | weighted rate | 95% CI |", "|---|---|---|"]
for m in ("PASS", "PASS+PN"):
    p, lo, hi = weighted("full", m); out.append("| %s | %.4f | %.4f-%.4f |" % (m, p, lo, hi))
out += ["", "Limited profile (full + native-vocab off; approximates a limited listener, not the audit's limited vocabulary): traffic-weighted figure computed the same way:", ""]
for m in ("PASS", "PASS+PN"):
    p, lo, hi = weighted("full-limited", m); out.append("- %s: %.4f (%.4f-%.4f)" % (m, p, lo, hi))
out += ["", "Seed line: seeds 1-3 add no independent information because the engine is deterministic for these inputs (594/594 same status, 594/594 same reading)."]
io.open(M.L + "/heldout/final-tables.md", "a", encoding="utf-8").write("\n".join(out) + "\n")
# label the earlier x3 lines
p = M.L + "/heldout/final-tables.md"; s = io.open(p, encoding="utf-8").read()
old = "Pooled over seeds 1-3 (n = 3 x 594 = 1782 per profile)."
assert s.count(old) == 1
s = s.replace(old, "Pooled over seeds 1-3, replicated x3, not independent (n = 3 x 594 = 1782 per profile; see the corrected denominators below).")
io.open(p, "w", encoding="utf-8").write(s)
print("\n".join(out))
