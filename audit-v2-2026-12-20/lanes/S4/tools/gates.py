"""Turns lane results into gate verdicts (audit 9, 12.2, 12.6) under the frozen manifest/criteria.json.
  python -I -B gates.py --evid EVID [--profile full] [--weights report/traffic-weights.json] [--plan extra-plan.json] [--no-fs] [--out report]
Reads EVID/lanes/*/results/*.jsonl and EVID/manifest/criteria.json; writes report/gates.json and report/gates.md.
Rules implemented (criteria.json counting + verdict_rules):
  * a PASS record that breaks an evidence rule (resultlib.problems) is NOT counted as PASS: it becomes UNVERIFIED, cause harness-evidence, listed;
    a gate with any such record cannot be PASS.
  * per profile, a case id over seeds takes its worst status (FAIL > PARTIAL > UNVERIFIED > PASS); seeds are listed.
  * planned = ids of criteria.json cases + t_cases + extra plan ids + every id that has a record; a planned id with no record is UNVERIFIED (no-record).
  * judged_on_engine = PASS + non-PASS with cause engine or data-gap; kit-stale, no-observable, harness are excluded from judged but stay in planned.
  * lower_bound = PASS/planned; second_figure = PASS/(PASS+FAIL-with-engine-or-data-gap).
  * 10% guard: (kit-stale + no-observable + harness + no-record + unclassified) / planned > 0.10 -> the gate is at most PARTIAL.
  * verdict: confirmed violation of a hard condition = FAIL; incomplete without violation = PARTIAL; no data = UNVERIFIED; else PASS.
Gate membership of an id: record field `gate`, else GATE_PREFIX / criteria case lists (an S4 proposal, printed in the report for the lead to confirm)."""
import argparse, json, re, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import resultlib as R

RANK = {"PASS": 0, "UNVERIFIED": 1, "PARTIAL": 2, "FAIL": 3}
KIT_G3 = re.compile(r"^(S\d\d|B\d\d|C\d\d|W\d\d[a-d]?|X\d\d)$")
T_GATE = {"T01": "G3", "T02": "G3", "T03": "G3", "T04": "G3", "T05": "G3", "T06": "G3", "T07": "G3", "T08": "G8", "T09": "G3", "T10": "G3", "T11": "G3",
          "T12": "G3", "T13": "G3", "T14": "G3", "T15": "G3", "T16": "G3", "T17": "G5", "T18": "G5", "T19": "G6", "T20": "G8", "T21": "G8", "T22": "G5",
          "T23": "G4", "T24": "G1"}
PREFIX = [(re.compile(r"^(WINA-\d+|ablation-|limits-|roundtrip-|D\d(-run)?$)"), "NONE"), (re.compile(r"^(interrupt-|neg-theft-)"), "G3"), (re.compile(r"^M\d\d$"), "G8"), (re.compile(r"^(MUT|MPC)-"), "G1"), (re.compile(r"^(H[WAB]\d+|G\d{3})$"), "G3"), (re.compile(r"^(CONV|SESS)-"), "G3"), (re.compile(r"^C[A-Z]{3}\d\d$"), "G3"),
          (re.compile(r"^EXT-"), "G4"), (re.compile(r"^MD-"), "G5"), (re.compile(r"^MIND-"), "G6"), (re.compile(r"^OV-"), "G7"),
          (re.compile(r"^EFF-"), "G8"), (re.compile(r"^MIG-"), "G9"), (re.compile(r"^OP-"), "G2"), (re.compile(r"^T\d\d[a-z]?$"), None), (KIT_G3, "G3")]

HELD = re.compile(r"^(G\d{3}|H[WAB]\d+)$")
DEFECTS = set()
def load_defects(evid):
    f = Path(evid) / "lanes/S2/heldout/expectation-defects.tsv"
    if f.exists():
        for ln in f.read_text(encoding="utf-8").splitlines()[1:]:
            c = ln.split("\t")
            if len(c) > 1 and c[1] == "held-out": DEFECTS.add(c[0])

def gate_of(r):
    if r.get("gate"): return r["gate"]
    i = r["id"]
    m = re.match(r"^(T\d\d)", i)
    if m: return T_GATE.get(m.group(1))
    for rx, g in PREFIX:
        if rx.match(i): return g
    return None

def worst(rs):
    return max(rs, key=lambda r: RANK[r["_status"]])

def classify(r):
    """effective status and cause bucket of one record"""
    s, c = r["_status"], r.get("cause")
    if s == "PASS": return "PASS"
    if r.get("_norecord"): return "no-record"
    if c in ("engine", "data-gap"): return "judged-" + s
    if c in ("kit-stale", "no-observable", "harness"): return "excluded-" + c
    return "unclassified"

def cap(status, limit):
    order = ["PASS", "PARTIAL", "UNVERIFIED", "FAIL"]
    return status if order.index(status) >= order.index(limit) else limit

def pct(n, d): return None if not d else round(100.0 * n / d, 2)

def evaluate(evid, profile, weights, extra_plan, check_fs, criteria=None, ref_binary=None, guard=True):
    evid = Path(evid); load_defects(evid)
    crit = criteria or json.loads((evid / "manifest" / "criteria.json").read_text(encoding="utf-8"))
    recs, badlines = R.load_all(evid / "lanes")
    # S4 adjudication (lead, 2026-12-20): lanes/S4/results/S3-adjudicated.jsonl is a full copy of S3's A3 records with the adjudicated ones overridden; it replaces S3's own file so nothing is counted twice
    if any("S3-adjudicated" in str(r.get("_src", "")) for r in recs):
        recs = [r for r in recs if not str(r.get("_src", "")).replace("\\", "/").startswith("S3/results/A3.jsonl")]
    intake = []
    for r in recs:
        p = R.problems(r, evid, check_fs)
        r["_problems"] = p
        r["_status"] = r.get("status") if r.get("status") in R.STATUSES else "UNVERIFIED"
        if r.get("status") == "PASS" and p:
            r["_status"], r["cause"] = "UNVERIFIED", "harness"; r["_downgraded"] = True
            intake.append((r["_src"], r.get("id"), p))
    planned = {c["id"] for c in crit["cases"]} | {t["id"] for t in crit["t_cases"]} | set(extra_plan)
    by_id = defaultdict(list)
    other_builds = []
    base_of = {}
    def base(i):
        # a sub-trial id (T12a, T01c, W10b-kit, W10b-repo, T13b ...) counts under its planned base id (found with the S3/S2 A3 records, 2026-12-20)
        if i in planned: return i
        for rx in (r"^(T\d\d)[a-z]$", r"^(.+?)-(?:kit|repo)$", r"^([A-Z]\d\d)[a-z]$"):
            m = re.match(rx, i)
            if m and m.group(1) in planned: return m.group(1)
        return i
    for r in recs:
        if r.get("profile") == profile:
            if ref_binary and r.get("binary") != ref_binary and not r.get("counts_for_ref"): other_builds.append((r.get("id"), r.get("binary"))); continue
            b = base(r["id"]); base_of.setdefault(b, set()).add(r["id"]); by_id[b].append(r)
    planned |= set(by_id)
    gates = {g["id"]: dict(g, cases={}) for g in crit["gates"]}
    unassigned = []
    informational = []
    for i in sorted(planned):
        rs = by_id.get(i)
        if rs:
            w = worst(rs); rec = dict(w); rec["id"] = i; rec["_seeds"] = {str(x.get("seed")): x["_status"] for x in rs}
            rec["_seed_n"] = len(rs); rec["_any_downgraded"] = any(x.get("_downgraded") for x in rs)
            rec["_ce"] = sum(x["critical_errors"] for x in rs if type(x.get("critical_errors")) is int)
            rec["_tags"] = sorted({t for x in rs for t in (x.get("critical_tags") or [])}); rec["set"] = rs[0].get("set") or ("heldout" if HELD.match(i) else None); rec["family"] = rs[0].get("family"); rec["expectation_defect"] = any(x.get("expectation_defect") for x in rs) or i in DEFECTS; rec["situation"] = rs[0].get("situation"); rec["causal"] = bool(rs[0].get("causal")); rec["effect_and_return"] = bool(rs[0].get("effect_and_return")); rec["negative_control"] = bool(rs[0].get("negative_control"))
        else:
            rec = {"id": i, "_status": "UNVERIFIED", "_norecord": True, "_seeds": {}, "_ce": 0, "_tags": [], "_seed_n": 0, "_any_downgraded": False}
        g = gate_of(rec) if rs else gate_of({"id": i})
        if g == "NONE": informational.append(i); continue
        if g not in gates: unassigned.append(i); continue
        rec["_class"] = classify(rec)
        gates[g]["cases"][i] = rec
    out = {"profile": profile, "criteria_sha256_note": "criteria.json read as is", "gates": {}, "intake_downgraded": intake, "unreadable_lines": badlines, "unassigned_ids": unassigned, "informational_ids": informational, "other_build_records_not_counted": other_builds, "sub_trials_merged": {k: sorted(v) for k, v in base_of.items() if len(v) > 1 or k not in v}}
    for gid, g in gates.items():
        cs = list(g["cases"].values())
        cnt = Counter(c["_class"] for c in cs)
        planned_n = len(cs); P = cnt["PASS"]
        judged_fail = cnt["judged-FAIL"] + cnt["judged-PARTIAL"] + cnt["judged-UNVERIFIED"]
        judged = P + judged_fail
        excl = sum(v for k, v in cnt.items() if k.startswith("excluded-")) + cnt["no-record"] + cnt["unclassified"]
        causes = Counter((c.get("cause") or ("no-record" if c.get("_norecord") else "none")) for c in cs if c["_class"] != "PASS")
        ce_total = sum(c["_ce"] for c in cs); tags = Counter(t for c in cs for t in c["_tags"])
        fam = defaultdict(lambda: [0, 0])
        for c in cs:
            f = c.get("family")
            if f: fam[f][1] += 1; fam[f][0] += c["_class"] == "PASS"
        famrows = {f: dict(PASS=a, planned=b, rate=pct(a, b)) for f, (a, b) in sorted(fam.items())}
        unweighted = pct(sum(v["PASS"] / v["planned"] for v in famrows.values()), len(famrows)) if famrows else None
        weighted = None
        if famrows and weights: weighted = round(100.0 * sum(weights.get(f, 0) * v["PASS"] / v["planned"] for f, v in famrows.items()) / (sum(weights.get(f, 0) for f in famrows) or 1), 2)
        row = dict(planned=planned_n, PASS=P, judged_on_engine=judged, FAIL_judged=cnt["judged-FAIL"], PARTIAL_judged=cnt["judged-PARTIAL"], UNVERIFIED_judged=cnt["judged-UNVERIFIED"],
                   excluded=dict(kit_stale=cnt["excluded-kit-stale"], no_observable=cnt["excluded-no-observable"], harness=cnt["excluded-harness"], no_record=cnt["no-record"], unclassified=cnt["unclassified"]),
                   lower_bound_pct=pct(P, planned_n), second_figure_pct=pct(P, P + cnt["judged-FAIL"]),
                   causes=dict(causes), critical_errors=ce_total, critical_tags=dict(tags), families=famrows, family_mean_unweighted_pct=unweighted, family_mean_traffic_weighted_pct=weighted if weights else "UNVERIFIED (no weights file)",
                   downgraded_pass_records=sum(1 for c in cs if c.get("_any_downgraded")), excluded_share_pct=pct(excl, planned_n), notes=[])
        # verdict
        st, notes = "PASS", row["notes"]
        if planned_n == 0 or (P + judged_fail + sum(1 for c in cs if not c.get("_norecord"))) == 0 and all(c.get("_norecord") for c in cs): st = "UNVERIFIED"; notes.append("no records")
        else:
            violation = cnt["judged-FAIL"] > 0 or ce_total > 0
            if violation: st = "FAIL"; notes.append("confirmed failing cases: %d, critical errors: %d" % (cnt["judged-FAIL"], ce_total))
            incomplete = (cnt["judged-PARTIAL"] + cnt["judged-UNVERIFIED"] + (excl if guard else 0) + row["downgraded_pass_records"]) > 0
            if incomplete and st == "PASS": st = "PARTIAL"; notes.append("incomplete: %d not judged on the engine or not measured" % (planned_n - P - cnt["judged-FAIL"]))
            if guard and excl / planned_n > 0.10 and st == "PASS": st = "PARTIAL"
            if guard and excl / planned_n > 0.10: notes.append("10%% guard: excluded share %.1f%% > 10%% caps the gate at PARTIAL" % (100.0 * excl / planned_n))
            if row["downgraded_pass_records"]: notes.append("evidence rule failed on %d PASS record(s): gate cannot be PASS" % row["downgraded_pass_records"])
            if tags and gid == "G8": st = "FAIL"
            if gid == "G3":   # numeric rule of criteria.json G3 on the held-out cases (set == heldout): >=95% overall, >=90% in every family
                H = [c for c in cs if c.get("set") == "heldout"]
                if H:
                    hp = sum(c["_class"] == "PASS" for c in H); hf = sum(c["_class"] == "judged-FAIL" for c in H)
                    lb, sec = 100.0 * hp / len(H), (100.0 * hp / (hp + hf) if hp + hf else None)
                    fam_sec = {}
                    for c in H:
                        f = c.get("family")
                        if f:
                            a, b = fam_sec.get(f, (0, 0)); fam_sec[f] = (a + (c["_class"] == "PASS"), b + (c["_class"] in ("PASS", "judged-FAIL")))
                    fam_bad = [f for f, (a, b) in fam_sec.items() if b and 100.0 * a / b < 90]
                    notes.append("G3 held-out: %d cases, lower bound %.1f%%, second figure %s%%, families below 90%%: %s" % (len(H), lb, None if sec is None else round(sec, 1), fam_bad or "none"))
                    base_fail = (sec is not None and sec < 95) or bool(fam_bad) or ce_total > 0
                    st = "FAIL" if base_fail else ("PASS" if lb >= 95 and not row["downgraded_pass_records"] and (not guard or excl / planned_n <= 0.10) else "PARTIAL")
                    hs_alt = sum(1 for c in H if c["_class"] == "excluded-no-observable" and c.get("_status") == "FAIL")
                    if hs_alt: notes.append("G3 held-out ALTERNATIVE second figure counting the %d FAIL/no-observable cases (no reading printed) as judged failures: %.1f%% = %d/%d" % (hs_alt, 100.0 * hp / (hp + hf + hs_alt), hp, hp + hf + hs_alt))
                    Hs = [c for c in H if not c.get("expectation_defect")]
                    if len(Hs) != len(H):
                        sp = sum(c["_class"] == "PASS" for c in Hs); sf = sum(c["_class"] == "judged-FAIL" for c in Hs)
                        notes.append("G3 held-out SECONDARY (post-hoc exclusion of %d rows with expectation defects, S2b expectation-defects.tsv): %d cases, lower bound %.1f%%, second figure %s%%" % (len(H) - len(Hs), len(Hs), 100.0 * sp / len(Hs), None if sp + sf == 0 else round(100.0 * sp / (sp + sf), 1)))
                    notes.append("G3 verdict taken from the held-out numbers; known-new gap and session goals need records with group/kind fields (not evaluated here)")
        # count rules of criteria.json G4, G6, G7 (a rule can only add FAIL or lift to its own result; the generic caps still apply to PASS)
        def settle(rule_status, why):
            nonlocal st
            notes.append(why)
            if rule_status == "FAIL": st = "FAIL"
            elif rule_status == "PARTIAL" and st == "PASS": st = "PARTIAL"
            elif rule_status == "UNVERIFIED" and st == "PASS": st = "UNVERIFIED"
        allmeasured = all(not c.get("_norecord") and not c["_class"].startswith("excluded") and c["_class"] != "unclassified" for c in cs)
        if gid == "G4":
            ext = {c["id"]: c for c in cs if re.fullmatch(r"EXT-\d+", c["id"])}; rev = {c["id"]: c for c in cs if re.fullmatch(r"EXT-\d+-revert", c["id"])}
            ep = sum(c["_class"] == "PASS" for c in ext.values()); rp = sum(c["_class"] == "PASS" for c in rev.values())
            r_ = "PASS" if ep == 6 and rp == 6 else ("FAIL" if any(c["_class"] == "judged-FAIL" for c in list(ext.values()) + list(rev.values())) else ("UNVERIFIED" if not ext and not rev else "PARTIAL"))
            settle(r_, "G4 count rule: extensions PASS %d of 6, controlled reverts PASS %d of 6 (records EXT-n and EXT-n-revert)" % (ep, rp))
        if gid == "G6":
            sit = {c.get("situation") for c in cs if re.match(r"MIND-", c["id"]) and c["_class"] == "PASS" and c.get("situation")}
            leaks = sum(1 for c in cs if "leak" in c["_tags"])
            r_ = "FAIL" if leaks else ("PASS" if len(sit) >= 3 else ("FAIL" if allmeasured and any(re.match(r"MIND-", c["id"]) for c in cs) else ("UNVERIFIED" if not sit and not any(re.match(r"MIND-", c["id"]) for c in cs if not c.get("_norecord")) else "PARTIAL")))
            settle(r_, "G6 count rule: %d distinct situations with confirmed influence (need 3); knowledge leaks %d" % (len(sit), leaks))
        if gid == "G7":
            paths = {c.get("situation") for c in cs if re.match(r"OV-", c["id"]) and c["_class"] == "PASS" and c["causal"] and c.get("situation")}
            ret = any(c["_class"] == "PASS" and c["causal"] and c["effect_and_return"] for c in cs if re.match(r"OV-", c["id"]))
            neg = [c for c in cs if c["negative_control"]]
            negok = bool(neg) and all(c["_class"] == "PASS" for c in neg)
            have = any(re.match(r"OV-", c["id"]) and not c.get("_norecord") for c in cs)
            r_ = "PASS" if len(paths) >= 2 and ret and negok else ("FAIL" if allmeasured and have else ("UNVERIFIED" if not have else "PARTIAL"))
            settle(r_, "G7 count rule: %d distinct causal paths (need 2), one with effect and knowledge return: %s, negative controls kept: %s" % (len(paths), ret, negok if neg else "none recorded"))
        row["status"] = st
        out["gates"][gid] = dict(name=g["name"], pass_condition=g["pass_condition"], **row)
    return out

def markdown(out):
    L = ["# Gates (generated by tools/gates.py; profile %s)" % out["profile"], "",
         "| gate | status | planned | PASS | judged on engine | lower bound % | second figure % | excluded (kit-stale / no-observable / harness / no-record / unclassified) | critical errors |", "|---|---|---|---|---|---|---|---|---|"]
    for gid, g in out["gates"].items():
        e = g["excluded"]
        L.append("| %s %s | **%s** | %d | %d | %d | %s | %s | %d / %d / %d / %d / %d | %d |" % (gid, g["name"], g["status"], g["planned"], g["PASS"], g["judged_on_engine"], g["lower_bound_pct"], g["second_figure_pct"],
                 e["kit_stale"], e["no_observable"], e["harness"], e["no_record"], e["unclassified"], g["critical_errors"]))
    for gid, g in out["gates"].items():
        L += ["", "## %s %s: %s" % (gid, g["name"], g["status"]), "Condition: " + g["pass_condition"]]
        L += ["- " + n for n in g["notes"]]
        L.append("- causes of non-PASS: %s" % json.dumps(g["causes"], sort_keys=True))
        L.append("- judged FAIL %d, PARTIAL %d, UNVERIFIED %d (cause engine or data-gap)" % (g["FAIL_judged"], g["PARTIAL_judged"], g["UNVERIFIED_judged"]))
        if g["families"]:
            L.append("- families (unweighted mean %s%%, traffic-weighted %s): " % (g["family_mean_unweighted_pct"], g["family_mean_traffic_weighted_pct"]) + "; ".join("%s %d/%d" % (f, v["PASS"], v["planned"]) for f, v in g["families"].items()))
    if out["intake_downgraded"]: L += ["", "## PASS records refused (evidence rules)"] + ["- %s %s: %s" % (s, i, ", ".join(p)) for s, i, p in out["intake_downgraded"]]
    if out.get("other_build_records_not_counted"): L += ["", "## records of other binaries (not counted in this table)", ", ".join(sorted({"%s@%s" % (i, (b or "?")[:8]) for i, b in out["other_build_records_not_counted"]}))]
    if out.get("sub_trials_merged"): L += ["", "## sub-trial ids counted under their planned base id", "; ".join("%s <- %s" % (k, ",".join(v)) for k, v in sorted(out["sub_trials_merged"].items()))]
    if out.get("informational_ids"): L += ["", "## informational, no gate (listed, not counted)", ", ".join(out["informational_ids"])]
    if out["unassigned_ids"]: L += ["", "## ids without a gate (gate map to be confirmed by the lead)", ", ".join(out["unassigned_ids"])]
    return "\n".join(L) + "\n"

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--evid", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20"); ap.add_argument("--profile", default="full"); ap.add_argument("--weights"); ap.add_argument("--plan")
    ap.add_argument("--no-fs", action="store_true"); ap.add_argument("--no-guard", action="store_true", help="S4 addition: do not cap a gate by the 10%% excluded share or by excluded cases"); ap.add_argument("--out"); ap.add_argument("--binary", default="0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f", help="count only records of this binary sha256 (builds are never merged); empty = no filter")
    a = ap.parse_args(argv)
    w = json.loads(Path(a.weights).read_text(encoding="utf-8")) if a.weights and Path(a.weights).exists() else None
    extra = json.loads(Path(a.plan).read_text(encoding="utf-8")) if a.plan else []
    out = evaluate(a.evid, a.profile, w, extra, not a.no_fs, ref_binary=a.binary or None, guard=not a.no_guard)
    d = Path(a.out) if a.out else Path(a.evid) / "report"; d.mkdir(parents=True, exist_ok=True)
    (d / "gates.json").write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8"); (d / "gates.md").write_text(markdown(out), encoding="utf-8")
    print({g: v["status"] for g, v in out["gates"].items()})

if __name__ == "__main__":
    main()
