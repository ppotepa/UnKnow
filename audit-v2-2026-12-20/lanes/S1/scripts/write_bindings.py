# S1 phase 1 helper: writes lanes/S1/matrix/bindings.tsv from matrix_raw.json (HEAD re-derivation) and fixed, evidence-backed class rules.
import json, csv, os
from collections import Counter
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
d = json.load(open(os.path.join(EV, "lanes/S1/scripts/matrix_raw.json"), encoding="utf-8"))
rows = d["rows"]

def outside_reader(hits):
    # production hits outside the English reader (crates/lingua) and the dialogue oracle (app-headless/src/dialogs)
    return [h for h in hits if not h.startswith("crates/lingua/") and not h.startswith("crates/app-headless/src/dialogs/")]

hdr = ["activity","parent_kit","parent_head","frame_kit","frame_head","defaults_kit","defaults_head","legend_kit","legend_in_tsv","events_tsv_signature","views_kit","views_head","source_head","stale_vs_head","READ","REALIZE","QUERY","PLAN","EXECUTE","OBSERVE","evidence"]
def fmt(v):
    if isinstance(v, dict): return json.dumps(v, ensure_ascii=False)
    if isinstance(v, list): return "|".join(v)
    return "" if v is None else str(v)

out = []
for x in rows:
    k, h = x["kit"], x["head"]
    name = k["activity"]
    stale = "; ".join(x["diffs"]) if x["diffs"] else "none"
    legend_tsv = "yes" if h["legend_in_tsv"] else ("no" if k["legend"].strip() else "n/a")
    ev = ["READ/REALIZE: reader and writer routes not driven yet (Phase 2 /parse, /why); UNVERIFIED"]
    query = "UNVERIFIED"
    if h["frame"] == "make":
        query = "C"; ev.append("QUERY C: frames_q.rs:89-110 matches legend names Make/Come/Need; frames_q.rs:206-210 recipe_of by output concept")
    elif h["frame"] == "trade":
        query = "C"; ev.append("QUERY C: frames_q.rs:284-293 TradeNeeds; speech.rs:704 frame(\"trade\") by name")
    hr = outside_reader(x["h_act"])
    execute = plan = observe = "UNVERIFIED"
    if name in ("bake", "mill_grain"):
        execute = plan = "C"
        ev.append("EXECUTE C: Recipe enum hard-coded ledger.rs:31-92; Ledger::make Bake special case ledger.rs:312-314; PLAN C: frames_q.rs:206-210 and methods name Recipe")
    elif name in ("sell", "buy"):
        execute = "C"
        ev.append("EXECUTE C: sale_contract hard-codes buyer/seller/theme/price speech.rs:702-723; Deed::Sell reply.rs:29-44; Ledger::sell ledger.rs:447-496")
    elif name in ("lend", "borrow"):
        execute = "C"
        ev.append("EXECUTE C: Deed::Lend via handle::act(Give) speech.rs:4080-4102 (moves Held only); reply.rs:2777; no contract evaluation outside trade (speech.rs:706)")
    elif name == "pay":
        execute = "D"; ev.append("EXECUTE D: no Deed::Pay (reply.rs:29-44); frame pay predicts consumed by no production code (speech.rs:706 is the only evaluate call)")
    elif name == "owe":
        execute = "D"; ev.append("EXECUTE D: no Deed::Owe; frame owe has no creditor (frames.txt:138-141); predicts consumed by no production code")
    elif name == "steal":
        execute = "D"; ev.append("EXECUTE D: no Deed::Steal (reply.rs:29-44); frame steal predicts transfer, consumed by no production code (speech.rs:706 only)")
    elif not hr:
        execute = "D"; ev.append("EXECUTE D: no quoted production hit for the activity name outside crates/lingua and app-headless dialogs (grep rule)")
    else:
        ev.append(f"EXECUTE UNVERIFIED: {len(hr)} quoted production hits outside reader, first {hr[:2]}; not traced")
    if execute == "D":
        observe = "D"; ev.append("OBSERVE D: nothing executes")
        if plan == "UNVERIFIED" and not hr:
            plan = "D"; ev.append("PLAN D: no quoted production hit for the activity name")
    out.append([name, k["parent"], h["parent"], k["frame"], h["frame"], fmt(k["defaults"]), fmt(h["defaults"]), k["legend"], legend_tsv,
                h["legend_sig"], k["views"], fmt(h["views"]), h["src"], stale, read := "UNVERIFIED", realize := "UNVERIFIED", query, plan, execute, observe, " ; ".join(ev)])

with open(os.path.join(EV, "lanes/S1/matrix/bindings.tsv"), "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f, delimiter="\t", lineterminator="\n")
    w.writerow(hdr)
    w.writerows(out)
for col in ["READ","REALIZE","QUERY","PLAN","EXECUTE","OBSERVE"]:
    i = hdr.index(col)
    print(col, dict(Counter(r[i] for r in out)))
print("rows", len(out))
print("stale rows:", [r[0] for r in out if r[13] != "none"])
