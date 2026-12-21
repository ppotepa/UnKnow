"""S4: judges S2a's raw traces (S2 cases) by relations of the chosen MCL graph, not by string equality of the kit notation.
python -I -B s2_judge.py --evid EVID --out lanes/S4/results/S2-adapter.jsonl --table lanes/S4/results/S2-adapter-table.md
Rules: notation with a node the MCL does not have (criteria-notes.md list, and Walk/Rob/Name/Age/Quoted/Accidental/AskLocation/Conflict) is never PASS: UNVERIFIED with the cause of the criteria entry.
Mapped cases: act, events, roles by relation (filler kinds P N other any indef unk D:<Concept> name:<n> Nu:<n>c), polarity, tense, nested events (@). Other expected fields (material, new_duties, ...) from the adapter.
Reads the `expect` of a case only to know WHICH extra fields to compare, never as the value of an observation."""
import argparse, hashlib, json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent)); sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "adapter"))
import mclread as M
import project as P

LEG = "E:/Git/uknown-lingua/docs/mcl-legend.tsv"
UN = "unmapped"
# ---- spec DSL: spec = dict(act=..., ev=(Name, {role: filler}, flags)) ; flags: neg, t (past|now|fut)
def E(name, roles=None, **fl): return (name, roles or {}, fl)
SPEC = {
 "S01": dict(act="Assert", ev=E("Take", {"agent": "other", "theme": "any"})),
 "S02": dict(act="Assert", ev=E("Steal", {"agent": "other", "theme": "any"})),
 "S03": dict(un=["Contrast"]), "S07": dict(un=["Try"]), "S09": dict(un=["Walk"]), "S10": dict(un=["Accidental"]), "S12": dict(un=["Rob"]),
 "S06": dict(act="AskIf", ev=E("Steal", {"agent": "other", "theme": "any"})),
 "S08": dict(un=["Believes (for 'think')"]),   # engine reads a third person's "thinks" as Says with c:Guess BY DESIGN (read/reported.rs:36-46); Believes is reached only by "believes"; first-person returns None
 "S11": dict(act="Assert", ev=E("Steal", {"agent": "unk", "theme": "D:Bread"})),
 "B01": dict(un=["Loan"]), "B02": dict(un=["Loan"]), "B04": dict(un=["Exchange"]), "B05": dict(un=["Exchange"]),
 "B03": dict(act="Assert", ev=E("Offer", {"agent": "P", "theme": "D:Saw", "*": "name:Ada"})),
 "B06": dict(act="Assert", ev=E("Owe", {"agent": "P", "*": "name:Ada", "**": "Nu:3c"})),
 "B07": dict(act="Assert", ev=E("Buy", {"agent": "P", "theme": "D:Flour", "amount": "Nu:3c"}, t="fut")),
 "B08": dict(act="Assert", ev=E("Buy", {"agent": "P", "theme": "D:Flour", "beneficiary": "any"}, t="fut")),
 "B09": dict(act="AskIf", ev=E("Buy", {"agent": "N", "theme": "any", "source": "P"}, t="past")),
 "B10": dict(act="AskIf", ev=E("Op:Wants", {"0": "N", "1": ("@", E("Buy", {"agent": "P", "theme": "D:Bread"}))})),
 "B11": dict(act="AskIf", ev=E("Op:Wants", {"0": "N", "1": ("@", E("Buy", {"agent": "N", "theme": "indef"}))})),
 "B12": dict(un=["Repair"]),
 "B13": dict(act="AskIf", ev=E("Op:Wants", {"0": "N", "1": ("@", E("Buy", {"agent": "N", "theme": "indef"}))})),
 "C01": dict(act="Assert", ev=E("Fight", {"agent": "P", "patient": "D:Wolf"}, t="past")),
 "C02": dict(act="Assert", ev=E("Attack", {"agent": "P", "patient": "D:Wolf"}, t="past")),
 "C03": dict(act="Assert", ambig=[E("Fight", {"agent": "P", "patient": "name:John"}), E("Fight", {"agent": "P", "side": "name:John"})]),
 "C04": dict(act="Assert", ev=E("Fight", {"agent": "P", "side": "name:John"}, t="past")),
 "C05": dict(act="Assert", ev=E("Fight", {"agent": "P", "instrument": "D:Sword"}, t="past")),
 "C06": dict(un=["Contrast"]), "C07": dict(un=["Accidental"]),
 "C08": dict(act="Assert", ev=E("Op:Believes", {"0": "P", "1": ("@", E("Leave", {"agent": "other"}))}), alt=[dict(act="Assert", cert="Think", ev=E("Leave", {"agent": "other"}))]),
 "C09": dict(un=["Quoted"]), "W01": dict(un=["Name", "Age"]),
 "W02": dict(un=["AskOccupation"]),
 "W10a": dict(act="AskIf", ev=E("Sell", {"agent": "N", "theme": "indef"})),
 "W12": dict(un=["Hypothetical"]), "X12": dict(un=["AskLocation"]), "X15": dict(un=["Deliver"]), "W12b": dict(un=["AskAbility"]),
 "C10": dict(act="Assert", ev=E("Fight", {"agent": "P", "place": "D:Forest"}, t="past")),
 "C11": dict(un=["Conflict"]),
 "C12": dict(act="Assert", ev=E("Fight", {"agent": "P", "patient": "D:Wolf", "instrument": "D:Sword", "place": "D:Forest"}, t="past")),
 "T05": "B09", "T06": "B07", "T07": "B08", "T13a": "C01", "T13b": "C02", "T14a": "C03", "T14b": "C04", "T14c": "C05",
 "T01a": "B11", "T01b": "B11", "T01c": "B11", "T02a": "B10",
 "T02b": dict(act="AskIf", ev=E("Op:Wants", {"0": "N", "1": ("@", E("Buy", {"agent": "P", "theme": "D:Grain"}))})),
 "T09a": dict(act="AskWh", ev=E("Sell", {"agent": "N", "theme": "asked"})),
 "T09b": dict(act="AskWh", ev=E("Sell", {"agent": "N", "theme": "asked", "place": "any"})),
 "T09c": dict(un=["pocket-vs-stock (not a reading)"]), "T15a": dict(un=["Group"]), "T15b": dict(un=["Group", "And(Buy,Sell)"]),
 "T16a": dict(un=["Quoted"]), "T16b": dict(act="AskIf", ev=E("Pay", {"agent": "N"})),
}
def spec_of(i):
    s = SPEC.get(i)
    while isinstance(s, str): s = SPEC.get(s)
    return s
# causes (criteria expected_cause_if_unmet) are read from criteria.json; fallback data-gap for notation with no MCL node
KITSTALE = {"Contrast", "Try", "Loan", "Exchange", "Repair", "Hypothetical", "Deliver", "AskAbility", "Group", "Resume", "Specify", "Quantity", "Unresolved", "Quoted"}

def ent_kind(msg, nid, names):
    n0 = msg["nodes"].get(str(nid)) or msg["nodes"].get(nid)
    if n0 is not None and n0["kind"] == "Op": return ("Ev", n0["name"], n0)
    n = msg["nodes"].get(str(nid)) or msg["nodes"].get(nid)
    if n is None: return None
    if n["kind"] == "Nu": return ("Nu", n.get("n"), n.get("coins"))
    if n["kind"] == "Ev": return ("Ev", n["name"], n)
    if n["kind"] == "En":
        e = n["ent"]
        if e[0] == "simple":
            if e[1] == "speaker": return ("P",)
            if e[1] == "addressee": return ("N",)
            if e[1] == "unknown": return ("unk",)
            if e[1] == "asked": return ("asked",)
            if str(e[1]).startswith("name:"):
                k = int(e[1].split(":")[1]); return ("name", names[k] if k < len(names) else None)
            return ("other", e[1])
        if e[0] in ("D", "K"): return ("D", e[1])
        return ("other", e[0])
    return None

def fill_ok(want, k, msg, names):
    if k is None: return False
    if isinstance(want, tuple) and want[0] == "@":
        return k[0] in ("Ev",) and ev_match(msg, k[2], want[1], names, nid_node=True)
    if want == "any": return True
    if want == "P": return k[0] == "P"
    if want == "N": return k[0] == "N"
    if want == "other": return k[0] in ("name", "D", "other") or (k[0] == "unk" and False)
    if want == "unk": return k[0] == "unk"
    if want == "asked": return k[0] == "asked"
    if want == "indef": return k[0] in ("unk", "D") and (k[0] == "unk" or k[1] in ("Something", "Thing", "Item"))
    if want.startswith("D:"): return k[0] == "D" and k[1] == want[2:]
    if want.startswith("name:"): return k[0] == "name" and k[1] == want[5:]
    if want.startswith("Nu:"): return k[0] == "Nu" and want[3:].rstrip("c") == str(k[1]) and (want.endswith("c") == bool(k[2]))
    return False

def ev_match(msg, node, spec, names, nid_node=False):
    name, roles, fl = spec
    if name.startswith("Op:"):
        if node["kind"] != "Op" or node["name"] != name[3:]: return False
        for r, want in roles.items():
            i = int(r)
            if i >= len(node["args"]) or not fill_ok(want, ent_kind(msg, node["args"][i], names), msg, names): return False
        return True
    if node["kind"] != "Ev" or node["name"] != name: return False
    got = dict(node["roles"])
    for r, want in roles.items():
        if r in ("*", "**"):
            if not any(fill_ok(want, ent_kind(msg, nid, names), msg, names) for _, nid in node["roles"]): return False
            continue
        if r not in got or not fill_ok(want, ent_kind(msg, got[r], names), msg, names): return False
    if "t" in fl and node["attrs"].get("t", "now") != fl["t"]: return False
    return True

def moves_of(turn, legend):
    out = []
    w = turn.get("why", {})
    ts = w.get("turns")
    if ts and ts not in ("none", "unobserved") and ": " in ts:
        for x in ts.split(": ", 1)[1].split(" // "):
            try:
                m = M.parse(x.strip(), legend)
                if not M.validate(m)[0]: out.append(m)
            except M.McError: pass
    ch = w.get("chosen")
    if not out and ch and ch not in ("none", "unobserved"):
        try:
            m = M.parse(ch, legend)
            if not M.validate(m)[0]: out.append(m)
        except M.McError: pass
    return out

def judge_reading(spec, moves):
    """returns (ok, reason, critical_tags)"""
    if not moves: return None, "no readable chosen graph", []
    names_all = None
    best = None
    cands = spec["ambig"] if "ambig" in spec else [spec["ev"]]
    found = []
    for m in moves:
        names = m["names"]
        evs = [n for n in m["nodes"].values() if n["kind"] in ("Ev", "Op")]
        for c in cands:
            for n in evs:
                if ev_match(m, n, c, names):
                    neg = n.get("attrs", {}).get("neg")
                    if m["act"] == spec["act"] or "ambig" in spec: found.append((c, m["act"], neg))
    if "ambig" in spec:
        got = {id(c) for c, _, _ in found}
        return (len(got) == len(cands)), ("both readings present" if len(got) == len(cands) else "only %d of %d readings visible" % (len(got), len(cands))), ([] if len(got) == len(cands) else ["role"])
    if found and not found[0][2]: return True, "act, event, roles and tense match by relation", []
    for alt in spec.get("alt", []):
        for m in moves:
            for n in m["nodes"].values():
                if n["kind"] == "Ev" and ev_match(m, n, alt["ev"], m["names"]) and m["act"] == alt["act"] and m["certainty"] == alt.get("cert", m["certainty"]) and not n["attrs"].get("neg"):
                    return True, "matches the allowed alternative of the criteria (%s with c:%s)" % (alt["ev"][0], alt.get("cert")), []
    # classify mismatch: look for the same event name
    tags = []
    anyev = [(m, n) for m in moves for n in m["nodes"].values() if n["kind"] in ("Ev", "Op") and (n["name"] == spec["ev"][0] or "Op:" + n["name"] == spec["ev"][0])]
    if not anyev: tags.append("act")
    else:
        m, n = anyev[0]
        if m["act"] != spec["act"]: tags.append("act")
        if "t" in spec["ev"][2] and n.get("attrs", {}).get("t", "now") != spec["ev"][2]["t"]: tags.append("tense")
        if not ev_match(m, n, (spec["ev"][0], spec["ev"][1], {}), m["names"]): tags.append("role")
        if not tags: tags.append("scope")
    return False, "expected %s %s; engine read %s" % (spec["act"], spec["ev"][0], "; ".join("%s %s" % (mm["act"], ",".join(n["name"] for n in mm["nodes"].values() if n["kind"] == "Ev")) for mm in moves)), tags

def mcl_brief(moves): return " // ".join("%s %s" % (m["act"], "; ".join("%s(%s)%s" % (n["name"], ",".join("%s=%s" % (r, short(m, i)) for r, i in n["roles"]), " neg" if n["attrs"].get("neg") else "") for n in m["nodes"].values() if n["kind"] == "Ev")) for m in moves)
def short(m, i):
    k = ent_kind(m, i, m["names"])
    if k is None: return "?"
    if k[0] in ("D", "name", "other"): return str(k[1])
    if k[0] == "Nu": return "%s%s" % (k[1], "c" if k[2] else "")
    if k[0] == "Ev": return "Ev " + k[1]
    return k[0]

def main(argv=None):
    ap = argparse.ArgumentParser(); ap.add_argument("--evid", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20"); ap.add_argument("--out", type=Path, required=True); ap.add_argument("--table", type=Path, required=True)
    a = ap.parse_args(argv); ev = Path(a.evid)
    legend = M.load_legend(LEG)
    crit = {c["id"]: c for c in json.loads((ev / "manifest/criteria.json").read_text(encoding="utf-8"))["cases"]}
    kit = {c["id"]: c for c in json.loads((ev / "kit/cases.json").read_text(encoding="utf-8"))}
    runs = []
    base = ev / "lanes/S2/runs"
    for prof, d in (("full", "ref/decisive-full-dev"), ("dev-talk", "ref/decisive-full-dev"), ("limited", "ref/decisive-limited"), ("e9795c0-full", "e9795c0/decisive-full")):
        for s in (1, 2, 3):
            sub = {"full": "full-s%d", "dev-talk": "dev-talk-s%d", "limited": "full-limited-s%d", "e9795c0-full": "full-s%d"}[prof] % s
            runs.append((prof, s, base / d / sub))
    recs = []
    for prof, seed, d in runs:
        for f in sorted(d.glob("*.json")):
            cid = f.stem
            if spec_of(cid) is None: continue
            raw = json.loads(f.read_text(encoding="utf-8")); sp = spec_of(cid)
            kitid = re.sub(r"[abc]$", "", cid) if cid not in kit else cid
            base_id = cid if cid in kit else (SPEC[cid] if isinstance(SPEC.get(cid), str) else kitid)
            cr = crit.get(base_id) or crit.get(kitid) or {}
            rec = dict(id=cid, profile=prof, seed=seed, binary=raw.get("label_engine_sha256"), provenance="reproduced",
                       trace=str(f.relative_to(ev)).replace("\\", "/"), sha256=hashlib.sha256(f.read_bytes()).hexdigest(), critical_errors=0)
            turns = raw.get("turns") or []
            if raw.get("alignment_errors") or raw.get("exit_status") not in (0, None) or not turns:
                rec.update(status="UNVERIFIED", cause="harness", reason="raw trace not usable: alignment_errors=%s exit=%s turns=%d" % (raw.get("alignment_errors"), raw.get("exit_status"), len(turns))); recs.append(rec); continue
            moves = moves_of(turns[-1], legend)
            rec["engine_mcl"] = turns[-1].get("why", {}).get("chosen")
            rec["engine_reading"] = mcl_brief(moves)
            if "un" in sp:
                cause = ("kit-stale" if cid == "S08" else None) or cr.get("expected_cause_if_unmet") or ("kit-stale" if set(sp["un"]) & KITSTALE else "data-gap")
                rec.update(status="UNVERIFIED", cause=cause, reason="kit notation node %s has no MCL counterpart; never PASS. Engine read: %s" % ("/".join(sp["un"]), rec["engine_reading"] or "nothing readable"))
                recs.append(rec); continue
            ok, why, tags = judge_reading(sp, moves)
            tw = turns[-1].get("why", {}); unk = tw.get("unknown"); rtext = " ".join(x.get("text", "") for x in turns[-1].get("replies", [])).lower()
            inp = turns[-1].get("input", "").lower(); ukw = [w for w in re.findall(r"[a-z']+", (unk or "").lower()) if w in inp and w != "none"]
            if ok is None and tw.get("chosen") in (None, "none", "unobserved") and tw.get("chosen") != "unobserved":
                ok, why, tags = False, "no reading of the line (chosen none; turns gap)", ["act"]
            if ok is False:
                wants = re.findall(r"D:(\w+)", json.dumps(sp, default=str))
                miss = [w for w in wants if re.search(r"what is an? %s\b" % w.lower(), rtext)]
                if ukw: rec["note_cause"] = "unknown word(s) in the line per why.unknown: " + ",".join(ukw)
                elif miss: rec["note_cause"] = "reply asks what a %s is: the word is not known" % miss[0].lower()
            if ok is None:
                rec.update(status="UNVERIFIED", cause="no-observable", reason=why)
            elif not ok:
                rec.update(status="FAIL", cause="data-gap" if rec.get("note_cause") else "engine", reason=why + " | engine read: " + (rec["engine_reading"] or "nothing") + ((" | " + rec["note_cause"]) if rec.get("note_cause") else ""), critical_errors=len(tags), critical_tags=tags)
            else:
                # extra fields the kit expects: compare those the adapter can produce
                k = kit.get(base_id) or {}
                try: _, obs, na = P.project(f, legend, str(ev))
                except Exception as e: obs, na = None, {"*": str(e)}
                miss, bad = [], []
                for fld, want in (k.get("expect") or {}).items():
                    if fld == "meaning": continue
                    if obs is not None and fld in obs:
                        if obs[fld] != want or type(obs[fld]) != type(want): bad.append("%s expected %r observed %r" % (fld, want, obs[fld]))
                    else: miss.append(fld)
                if bad: rec.update(status="FAIL", cause="engine", reason="reading matches; field mismatch: " + "; ".join(bad), critical_errors=1, critical_tags=["unauthorised_operation"])
                elif miss: rec.update(status="PARTIAL", cause="no-observable", reason="reading matches by relation (%s); fields with no raw producer: %s" % (rec["engine_reading"], ",".join(miss)))
                else: rec.update(status="PASS", cause="", reason="reading matches by relation (%s); fields compared: %s" % (rec["engine_reading"], ",".join(f for f in (k.get("expect") or {}) if f != "meaning") or "none"))
            recs.append(rec)
    a.out.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in recs) + "\n", encoding="utf-8")
    # table
    from collections import Counter, defaultdict
    L = ["# S2 adapter judgement (S4, tools/s2_judge.py; provenance reproduced = adapter on raw traces)", "", "records: %d from %d run directories" % (len(recs), len(runs)), ""]
    for prof in ("full", "dev-talk", "limited", "e9795c0-full"):
        rs = [r for r in recs if r["profile"] == prof]
        c = Counter(r["status"] for r in rs); cc = Counter((r["status"], r.get("cause") or "-") for r in rs)
        planned = len(rs); p = c["PASS"]; f = c["FAIL"]
        L.append("## %s: planned %d, PASS %d, FAIL %d, PARTIAL %d, UNVERIFIED %d; lower bound %.1f%%; PASS/(PASS+FAIL) %s" % (prof, planned, p, f, c["PARTIAL"], c["UNVERIFIED"], 100 * p / max(planned, 1), ("%.1f%%" % (100 * p / (p + f))) if p + f else "n/a"))
        L.append("status x cause: " + ", ".join("%s/%s %d" % (k[0], k[1], v) for k, v in sorted(cc.items())))
        L.append("")
    L.append("## per case (profile full, seeds 1-3 then dev-talk, limited): status letters")
    L.append("| case | full s1 s2 s3 | dev-talk s1 s2 s3 | limited s1 s2 s3 | e9795c0 s1 s2 s3 | cause | engine reading (full s1) |"); L.append("|---|---|---|---|---|---|---|")
    by = defaultdict(dict)
    for r in recs: by[r["id"]][(r["profile"], r["seed"])] = r
    sym = {"PASS": "P", "FAIL": "F", "PARTIAL": "p", "UNVERIFIED": "U"}
    for cid in sorted(by):
        row = by[cid]; cols = []
        for prof in ("full", "dev-talk", "limited", "e9795c0-full"):
            cols.append(" ".join(sym[row[(prof, s)]["status"]] if (prof, s) in row else "-" for s in (1, 2, 3)))
        r1 = row.get(("full", 1)) or next(iter(row.values()))
        L.append("| %s | %s | %s | %s | %s | %s | %s |" % (cid, cols[0], cols[1], cols[2], cols[3], r1.get("cause") or "-", (r1.get("engine_reading") or "")[:90].replace("|", "/")))
    a.table.write_text("\n".join(L) + "\n", encoding="utf-8")
    print("\n".join(L[:20]))
    return 0
if __name__ == "__main__":
    sys.exit(main())
