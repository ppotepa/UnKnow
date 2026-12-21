"""FINAL gate table: python -I -B gate_table_final.py NOGUARD_JSON GUARD_JSON OUT_MD label"""
import json, re, sys
ng = json.load(open(sys.argv[1], encoding="utf-8")); wg = json.load(open(sys.argv[2], encoding="utf-8")); label = sys.argv[4]
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
rs = [json.loads(l) for l in open(EV + "/lanes/S2/results/S2b-heldout.jsonl", encoding="utf-8")]
H = [r for r in rs if r["profile"] == "full" and re.fullmatch(r"G\d{3}|H[WAB]\d+", r["id"])]
P = sum(r["status"] == "PASS" for r in H); Fj = sum(r["status"] == "FAIL" and r.get("cause") in ("engine", "data-gap") for r in H)
C = [r for r in rs if r["profile"] == "full" and re.fullmatch(r"C[A-Z]{3}\d\d", r["id"])]; CP = sum(r["status"] == "PASS" for r in C)
g = ng["gates"]
def n(gid, key): return next((x for x in g[gid]["notes"] if key in x), "")
metric = {
 "G1": "critical mutations detected 2278/2335 = 97.6% (effect keys 1952/1952, probe8 244/244, graph named 73/73, graph unnamed 9/66); need 100%",
 "G2": "full project gate: FAIL (3429 of 3437 tests pass, 8 red, manifest/p0-results.md); deterministic replay: PASS (T24 twice, seeds 4-5, held-out 594/594); client conversation: PARTIAL (S1/S3 client probe runs quit)",
 "G3": "held-out inputs correct (one row per input; the 3 seeds are deterministic replicas): PASS 138/594 = 23.2%% (cluster CI 19.6-26.9, S2b), PASS+PASS-NAMED 160/594 = 26.9%%; second figure PASS/(PASS+judged FAIL) = %s; need >=95%%; sessions reaching the goal %d/%d = %.1f%% (need >=90%%)" % (re.search(r"second figure ([\d.]+)%", n("G3", "G3 held-out:")).group(1) + "%", CP, len(C), 100.0 * CP / max(1, len(C))),
 "G4": "extensions PASS %s of the audit six (1 synonym PASS; 2 profession, 4 attachment, 5 recipe FAIL; 3 sense and 6 world condition PARTIAL); controlled reverts PASS 6/6; need 6/6 and 6/6" % re.search(r"extensions PASS (\d+ of 6)", n("G4", "G4 count rule")).group(1),
 "G5": "declared constructions classified: cells 322/840 = 38.3%, rows with all six stages 0/140 (100% needed); class A share of tested construction types 1/5 = 20% (>=95% needed); critical paths class A 0/4 (all needed); traffic-weighted: class A = 61.8% of the weight of the tested families (Exchange 16.5% A, Production 10.2% C), report only. PARTIAL MAPPING: S1's classes are C and D only (A, B never assigned from reading; D = declared, no confirmed execution)",
 "G6": "distinct situations with confirmed influence on a choice 1/3 (will-net in the headless run); knowledge leaks 0; restoration after save 2/2; isolation cargo tests 12/12 (supporting)",
 "G7": "causal typed-line to collective-decision paths 0/2; lowered-store path exists but its effect is incomplete (goods None, store stays 0); negative controls kept 6/6",
 "G8": "effect cases PASS %d/%d planned" % (g["G8"]["PASS"], g["G8"]["planned"]),
 "G9": "legacy reader on the old route: 357/492 probes = 72.6% (S2a), 7848/9251 campaign turns = 84.8%; need 0; works-after-blocking in a copy not measured (ablation families=legacy: 0 of 95 reader labels changed, 10 replies changed); reachability review not made",
}
blocks = {
 "G1": "the relation oracle accepts 57/66 mutations of elements a spec does not name; a misspelled fixture directive is silently skipped; the `| names` trailer defeats parse_mcl; legal alternatives are rejected (F4, F6, F7, F8): detection is not 100%.",
 "G2": "the full project gate is red on 39e1cff (8 failing tests: pins that lag decisions plus one real defect, the told-theft amount lost); no client conversation was completed and judged.",
 "G3": "held-out correct readings 23.2% against 95%, every one of the 10 families below 90%; the largest classes are wrong act (repair 'Correct' read as Assert), tense, silence and no clarification on ambiguous rows; 24 expectation defects ('Later,') do not change this.",
 "G4": "only extension 1 (synonym) works by data; 2 (resident trade list is code), 4 (attachment row for `on` is dead data, role_of not consulted: analyze.rs:744-809) and 5 (closed Recipe enum) fail; 3 and 6 work only on some routes (Cut is code-held; needs/execution read the Recipe enum).",
 "G5": "READ and REALIZE routes are not classified on any of the 140 activities; of 5 tested construction types only the word synonym is class A; T17, T18, T22 fail and T23 has no record.",
 "G6": "only one situation shown (will-net in the headless run); trust, honesty, Social mask, hunger and say-vs-whisper show no effect on answers; knowledge isolation in the chat lab not observable.",
 "G7": "the typed line never reaches the leader (no code path); the store->leader->task path works but ends without an effect back on the world; no path with knowledge return.",
 "G8": "only 2 of 13 effect cases judged; M-cases lack a lab setter (quotes, queued deeds not settled in headless); T21 queued->rejected unobserved.",
 "G9": "the old route is still the main reader (72.6% of probes, 84.8% of campaign turns); blocking it in a copy was not built and the reachability review was not made.",
}
L = ["# Gate table, FINAL pass (generated by lanes/S4/tools/gate_table_final.py; %s)" % label, "",
     "Profile full. Records: lanes S1, S2 (S2b pooled seeds 1-3 for the held-out set, 60 conversations seed 1), S3 (S4-adjudicated file, OV-path, G6 isolation, A5/A6 via S4 records), S4; binary filter 0a05dc6c plus records flagged counts_for_ref (exam, extension copies, S3 bulk build); intake 0 problems on all four lanes.", "",
     "Column 2 is the audit's own rule (a judged FAIL or critical error = FAIL, incomplete = PARTIAL, no data = UNVERIFIED) and is the primary status. Column 3 adds S4's 10% guard (excluded share above 10% caps a gate at PARTIAL; any excluded case blocks PASS), which the lead has not adopted. Statuses are identical in both columns because every gate has a judged FAIL or no data.", "",
     "| gate | status (audit rule) | with 10% guard | primary metric and denominator | PASS / judged / planned | lower bound % / second figure % | excluded share % | causes of non-PASS | critical errors |", "|---|---|---|---|---|---|---|---|---|"]
for gid, x in g.items():
    L.append("| %s %s | **%s** | %s | %s | %d / %d / %d | %s / %s | %s | %s | %s |" % (gid, x["name"], x["status"], wg["gates"][gid]["status"], metric[gid], x["PASS"], x["judged_on_engine"], x["planned"], x["lower_bound_pct"], x["second_figure_pct"], x["excluded_share_pct"], json.dumps(x["causes"], sort_keys=True), x["critical_errors"]))
L += ["", "## What blocks each gate from PASS (one line each)"] + ["- **%s**: %s" % (k, v) for k, v in blocks.items()]
L += ["", "## Notes from gates.py"] + ["- %s: %s" % (k, "; ".join(x["notes"])) for k, x in g.items() if x["notes"]]
if ng.get("informational_ids"): L += ["", "Informational, no gate: " + ", ".join(ng["informational_ids"])]
if ng.get("other_build_records_not_counted"): L += ["", "Records of other binaries not counted: %d (e9795c0 baselines, limited profile builds)" % len(ng["other_build_records_not_counted"])]
open(sys.argv[3], "w", encoding="utf-8").write("\n".join(L) + "\n")
