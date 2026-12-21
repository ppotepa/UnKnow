# Appends the 2026-12-20 uncertainty, weighting, conversation and seed tables to heldout/final-tables.md (keeps old text).
import io, json, csv, collections, random, math, sys
sys.path.insert(0, "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/tools")
import make_final as M   # recomputes everything with the same seed (deterministic)
lines = ["", "## Added 2026-12-20 (S2b): cluster bootstrap, traffic weighting, conversations, seed stability", "",
 "Cluster = generator template group (family|verb|operation, 192 groups, each inside one family). 2000 resamples, seed 20261220, percentile 95% interval. Pooled over seeds 1-3 (n = 3 x 594 = 1782 per profile). PASS-NAMED is reported separately and is not counted in PASS.", "",
 "| profile | metric | k | n | rate | 95% CI |", "|---|---|---|---|---|---|"]
for prof in ("full", "full-limited"):
    for m in ("PASS", "PASS+PN"):
        k, n, rt, lo, hi = M.res[("pooled", prof, m)]
        lines.append("| %s | %s | %d | %d | %.4f | %.4f-%.4f |" % (prof, m, k, n, rt, lo, hi))
lines += ["", "### Per family (full profile, unweighted; cluster bootstrap within family)", "",
 "| family | n | PASS | rate PASS | 95% CI | PASS+PN rate | 95% CI | traffic weight |", "|---|---|---|---|---|---|---|---|"]
for f in M.FAMS:
    k, n, rt, lo, hi = M.res[(f, "full", "PASS")]
    k2, n2, rt2, lo2, hi2 = M.res[(f, "full", "PASS+PN")]
    lines.append("| %s | %d | %d | %.4f | %.4f-%.4f | %.4f | %.4f-%.4f | %s |" % (f, n, k, rt, lo, hi, rt2, lo2, hi2, ("%.4f" % M.W[f]) if f in M.W else "0 (not in weights)"))
pt, lo, hi = M.wres["PASS"]; pt2, lo2, hi2 = M.wres["PASS+PN"]
lines += ["", "### Traffic-weighted (report/traffic-weights.json, S4)", "",
 "Weights are shares of classified traffic. 58.5% of player lines (5492 of 9386) are unclassified and carry no weight; Conflict has no weight (no keyword in the manifest). The weighted figure therefore describes classified traffic only.", "",
 "| metric | weighted rate | 95% CI | unweighted pooled rate | 95% CI |", "|---|---|---|---|---|",
 "| PASS | %.4f | %.4f-%.4f | %.4f | %.4f-%.4f |" % (pt, lo, hi, M.res[("pooled", "full", "PASS")][2], M.res[("pooled", "full", "PASS")][3], M.res[("pooled", "full", "PASS")][4]),
 "| PASS+PN | %.4f | %.4f-%.4f | %.4f | %.4f-%.4f |" % (pt2, lo2, hi2, M.res[("pooled", "full", "PASS+PN")][2], M.res[("pooled", "full", "PASS+PN")][3], M.res[("pooled", "full", "PASS+PN")][4])]
c = collections.Counter(r["status"] for r in M.conv_recs)
kc = c["PASS"]; nc = sum(c.values()); wl, wh = M.wilson(kc, nc)
lines += ["", "## Conversations (full, seed 1, 60 sessions; PASS = goal reached, allowed ending, no forbidden effect)", "",
 "Per-session fields: heldout/conversations-scored.tsv. Overall PASS %d/%d = %.4f, Wilson 95%% %.4f-%.4f (sessions treated as independent; no cluster bootstrap)." % (kc, nc, kc / nc, wl, wh), "",
 "| family | PASS | sessions | PASS sessions |", "|---|---|---|---|"]
for fam in M.FAMS:
    s = [r for r in M.conv_recs if r["family"] == fam]
    lines.append("| %s | %d | %d | %s |" % (fam, sum(r["status"] == "PASS" for r in s), len(s), ", ".join(r["id"] for r in s if r["status"] == "PASS") or "-"))
lines += ["", "No world-effect key was missing: all 156 turns record deeds, change and obligations. No forbidden effect was observed in any session.", "",
 "## Seed stability (full profile, seeds 1-3, 594 rows)", "",
 "Rows with the same status on seeds 1, 2 and 3: %d of 594. Rows with the same reading (/parse MCL): %d of 594. Rows whose status varies: %d. Per-row table: heldout/seed-stability.tsv. The seed changes the world state, not the parse, for these single-sentence inputs." % (M.same_status, M.same_read, 594 - M.same_status)]
io.open("E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/observations-raw/heldout/final-tables.md".replace("observations-raw/heldout/final-tables.md", "heldout/final-tables.md"), "a", encoding="utf-8").write("\n".join(lines) + "\n")
print("appended", len(lines), "lines")
