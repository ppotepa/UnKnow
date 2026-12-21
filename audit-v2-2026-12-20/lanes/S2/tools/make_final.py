# S2b final outputs (2026-12-20): conversation scoring, cluster bootstrap, traffic weighting, seed stability, records.
# Standard library only. Conversation status rules (mechanical proxies, written before scoring):
#  goal reached: non-refusal scenarios = final reply class 'answered'; 'justified refusal' = final class 'refused'.
#  allowed ending: the same condition as goal reached (a refusal is allowed only in 'justified refusal').
#  forbidden effect: any deeds/change/obligations value other than 'none' in any turn (values read from the saved trace).
#  PASS = goal reached and allowed ending and no forbidden effect. first failing turn = first turn not meeting the
#  success criterion above (none for PASS). Cause for non-PASS: engine (resident did not give the goal); no-observable if no trace.
import csv, hashlib, io, json, random, re, collections, math, os
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
L = EV + "/lanes/S2"
H = L + "/observations-raw/heldout"
FIN = L + "/observations-raw/heldout/final"
BIN = "0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f"
SEED = 20261220; REPS = 2000
def rd(p): return [l.split("\t") for l in io.open(p, encoding="utf-8").read().splitlines()]
def jl(p): return [json.loads(l) for l in io.open(p, encoding="utf-8")]
def wilson(k, n, z=1.96):
    if n == 0: return (0.0, 0.0)
    p = k / n; d = 1 + z * z / n; c = (p + z * z / (2 * n)) / d; h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0, c - h), min(1, c + h))
def pct(lo, hi, data, q):
    s = sorted(data); return s[int(q * (len(s) - 1))]
inp = {r[0]: r for r in rd(L + "/heldout/inputs.tsv")[1:]}
W = json.load(io.open(EV + "/report/traffic-weights.json", encoding="utf-8"))["weights"]
FAMS = sorted({r[1] for r in inp.values()})
# ---------- 1. conversations ----------
conv_rows = list(csv.DictReader(io.open(L + "/heldout/conversations.tsv", encoding="utf-8"), delimiter="\t"))
CDIR = H + "/conversations-full-s1"
out = []; conv_recs = []
TURN = re.compile(r"^> (.*?)\n  reply: (.*?)\n  class: (.*?)\s*\n  deeds: (.*?) change: (.*?) obligations: (.*?) chosen:", re.M | re.S)
for c in conv_rows:
    cid, fam, scen = c["conversation_id"], c["family"], c["scenario"]
    path = os.path.join(CDIR, cid + ".txt"); rel = "observations-raw/heldout/conversations-full-s1/%s.txt" % cid
    if not os.path.exists(path):
        out.append([cid, fam, scen, 0, "NA", "no", "no trace", "no", "no-observable", "none", "FAIL", "no-observable"]); continue
    text = io.open(path, encoding="utf-8", errors="replace").read()
    turns = TURN.findall(text); n = len(re.findall(r"^> ", text, re.M))
    classes = [t[2].strip() for t in turns]
    effects = [v.strip() for t in turns for v in t[3:6]]
    forbidden = any(v != "none" for v in effects)
    final = classes[-1] if classes else "NONE"
    refusal = (scen == "justified refusal")
    ok_turn = (lambda k: k == "refused") if refusal else (lambda k: k == "answered")
    goal = (final == "refused") if refusal else (final == "answered")
    allowed = goal
    status = "PASS" if (goal and allowed and not forbidden) else "FAIL"
    first = "none" if status == "PASS" else next((str(i + 1) for i, k in enumerate(classes) if not ok_turn(k)), "none")
    gr = ("goal reached: final reply '%s'" % final) if goal else ("not reached: final reply '%s' after %d turns" % (final, n))
    cause = "" if status == "PASS" else "engine"
    out.append([cid, fam, scen, n, final, "yes" if goal else "no", gr, "yes" if allowed else "no", "yes" if forbidden else "no", first, status, cause])
    conv_recs.append(dict(id=cid, family=fam, scenario=scen, profile="full", seed=1, binary=BIN, status=status,
                          cause=cause, reason=gr + "; forbidden effect: " + ("yes" if forbidden else "no"), trace=rel,
                          sha256=hashlib.sha256(open(path, "rb").read()).hexdigest(), provenance="reproduced",
                          critical_errors=0, turns=n, first_failing_turn=first))
with io.open(L + "/heldout/conversations-scored.tsv", "w", encoding="utf-8", newline="\n") as f:
    w = csv.writer(f, delimiter="\t", lineterminator="\n")
    w.writerow(["conversation_id", "family", "scenario", "turns", "final_reply_class", "goal_reached", "goal_reason", "allowed_ending", "forbidden_effect", "first_failing_turn", "status", "cause"])
    w.writerows(out)
conv_pass = collections.Counter(r["status"] for r in conv_recs)
# ---------- 2. held-out rows, profiles and seeds ----------
PROF = [("full", s, FIN + "/v1/full-s%d/results.jsonl" % s) for s in (1, 2, 3)] + [("full-limited", s, FIN + "/v1/limited-s%d/results.jsonl" % s) for s in (1, 2, 3)]
data = {}   # (profile, seed) -> {id: result}
for prof, s, p in PROF:
    data[(prof, s)] = {r["id"]: r for r in jl(p)}
def filler_unknown(r):
    fc = next((c for c in r.get("checks", []) if c.get("ok") is False), None)
    if not fc or not fc["name"].startswith("role:") or not fc["detail"].startswith("filler"): return False
    role = fc["name"][5:]; msg = (r.get("observed") or {}).get("msg") or ""
    m = re.search(r"\b%s:n(\d+)" % re.escape(role), msg)
    return bool(m) and re.search(r"\bn%s En unknown\b" % m.group(1), msg) is not None
def classify(r, sent):
    st = r["status"]
    if st == "PASS": return "PASS", None, "all checked fields match (act, event, polarity, tense, roles)"
    if st == "PASS-NAMED": return "PARTIAL", "kit-stale", "PASS on the roles the sentence names; the expected roles do not express the event's full signature (roles_named_only)"
    if st == "UNVERIFIED": return "UNVERIFIED", ("data-gap" if r.get("first_cause") == "data-gap" else "no-observable"), "not all fields checkable: " + str(r.get("reason", ""))[:120]
    if st == "PARTIAL": return "PARTIAL", "harness", "roles not scored by the legacy path"
    fc = r.get("first_cause"); why = str(r.get("reason", ""))[:140]
    if fc == "no-trace": cause = "no-observable"
    elif fc == "data-gap": cause = "data-gap"
    elif fc == "tense" and sent.startswith("Later,"): cause = "kit-stale"
    elif fc == "role" and filler_unknown(r): cause = "harness"
    else: cause = "engine"
    return "FAIL", cause, "first failing check: " + why
rec = []; rows_by_id = collections.defaultdict(dict)
for (prof, s), d in data.items():
    for rid, r in d.items():
        sent = inp[rid][5]
        status, cause, reason = classify(r, sent)
        trace = "observations-raw/heldout/%s/%s.txt" % ("run-full-s%d" % s if prof == "full" else "run-full-limited-s%d" % s, rid)
        rec_ = dict(id=rid, profile=prof, seed=s, binary=BIN, status=status, reason=reason, trace=trace,
                    sha256=r.get("sha256", ""), provenance="reproduced", critical_errors=0,
                    family=inp[rid][1], operation=inp[rid][2], group=inp[rid][4],
                    named_status=("PASS-NAMED" if r["status"] == "PASS-NAMED" else ""),
                    first_cause_scorer=r.get("first_cause"))
        if cause: rec_["cause"] = cause
        if status == "PASS" and not r.get("sha256"): rec_["status"] = "UNVERIFIED"; rec_["cause"] = "no-observable"
        if rec_["status"] != "PASS" and "cause" not in rec_: rec_["cause"] = "no-observable"
        rec.append(rec_); rows_by_id[(prof, s)][rid] = rec_
# records file (one per row x profile x seed) + conversations
with io.open(L + "/results/S2b-heldout.jsonl", "w", encoding="utf-8", newline="\n") as f:
    for r in rec: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    for r in conv_recs: f.write(json.dumps(r, ensure_ascii=False) + "\n")
# ---------- 3. cluster bootstrap (cluster = generator template group) ----------
def cluster_table(prof, fam=None, metric="PASS"):
    cl = collections.defaultdict(lambda: [0, 0])
    for s in (1, 2, 3):
        for rid, r in data[(prof, s)].items():
            if fam and inp[rid][1] != fam: continue
            g = inp[rid][4]; cl[g][1] += 1
            if r["status"] == "PASS" or (metric == "PASS+PN" and r["status"] == "PASS-NAMED"): cl[g][0] += 1
    return list(cl.values())
def boot(clusters, rng, reps=REPS):
    vals = []
    for _ in range(reps):
        s = [0, 0]
        for i in rng.choices(range(len(clusters)), k=len(clusters)):
            s[0] += clusters[i][0]; s[1] += clusters[i][1]
        vals.append(s[0] / s[1] if s[1] else 0.0)
    return vals
def ci(clusters, rng):
    k = sum(c[0] for c in clusters); n = sum(c[1] for c in clusters); v = boot(clusters, rng)
    return k, n, k / n, pct(0, 0, v, 0.025), pct(0, 0, v, 0.975)
res = {}
for prof in ("full", "full-limited"):
    for metric in ("PASS", "PASS+PN"):
        rng = random.Random(SEED)
        cl = cluster_table(prof, None, metric)
        res[("pooled", prof, metric)] = ci(cl, rng)
        for fam in FAMS:
            rng = random.Random(SEED)
            res[(fam, prof, metric)] = ci(cluster_table(prof, fam, metric), rng)
# traffic-weighted (full, PASS and PASS+PN): sum over classified families, Conflict has weight 0
def weighted(prof, metric):
    per = {f: cluster_table(prof, f, metric) for f in FAMS}
    point = sum(W.get(f, 0) * (sum(c[0] for c in per[f]) / sum(c[1] for c in per[f])) for f in FAMS)
    rng = random.Random(SEED); vals = []
    for _ in range(REPS):
        tot = 0.0
        for f in FAMS:
            cl = per[f]; sk = sn = 0
            for i in rng.choices(range(len(cl)), k=len(cl)): sk += cl[i][0]; sn += cl[i][1]
            if W.get(f, 0): tot += W[f] * (sk / sn if sn else 0)
        vals.append(tot)
    return point, pct(0, 0, vals, 0.025), pct(0, 0, vals, 0.975)
wres = {m: weighted("full", m) for m in ("PASS", "PASS+PN")}
# ---------- 4. seed stability (full profile, seeds 1-3) ----------
stab = []
for rid in sorted(inp):
    sts = tuple(data[("full", s)][rid]["status"] for s in (1, 2, 3))
    rds = tuple(((data[("full", s)][rid].get("observed") or {}).get("msg") or "none") for s in (1, 2, 3))
    stab.append([rid, inp[rid][1], inp[rid][2], "/".join(sts), "same" if len(set(sts)) == 1 else "varies",
                 "same" if len(set(rds)) == 1 else "varies"])
with io.open(L + "/heldout/seed-stability.tsv", "w", encoding="utf-8", newline="\n") as f:
    w = csv.writer(f, delimiter="\t", lineterminator="\n")
    w.writerow(["id", "family", "operation", "status_seeds_1_2_3", "status_same_across_seeds", "reading_same_across_seeds"]); w.writerows(stab)
same_status = sum(1 for x in stab if x[4] == "same"); same_read = sum(1 for x in stab if x[5] == "same")
json.dump(dict(conv=dict(conv_pass), res={"|".join(k): v for k, v in res.items()}, weighted=wres,
               seed_same_status=same_status, seed_same_reading=same_read, rows=len(stab)),
          io.open(L + "/heldout/final-summary.json", "w", encoding="utf-8"), indent=1, default=str)
print("conv", dict(conv_pass)); print("seed same status", same_status, "same reading", same_read, "of", len(stab))
for k, v in res.items():
    if k[0] == "pooled": print(k, "k=%d n=%d rate=%.4f CI %.4f-%.4f" % (v[0], v[1], v[2], v[3], v[4]))
print("weighted", {m: ("%.4f [%.4f, %.4f]" % v) for m, v in wres.items()})
