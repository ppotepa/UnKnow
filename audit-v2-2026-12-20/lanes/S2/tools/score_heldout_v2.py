# score-v2 (S2b scorer audit, 2026-12-20). Imports score_heldout (v1) read-only and changes ONLY the equivalence
# rules below. Each rule is applied mechanically to every row; a rule fires only when its condition holds.
#  E1 act: observed Request accepted for expected AskIf when the sentence is a could/can/may/would you|I question ending "?".
#  E2 act: observed Greet accepted for expected Assert when the event is Meet.
#  E3 act: observed AskWh accepted for expected AskIf when the sentence starts "Do you know" + wh-word.
#  E4 role: expected theme accepted as observed patient (object role synonym) when the reading has no theme.
#  E5 role: expected amount accepted when the reading has a theme filled by a number node (Nu).
#  E6 role: expected time accepted when the reading has an Op After node (time expressed by an operator).
# Tense, polarity, event names, filler checks and the absent-t-as-present assumption are unchanged.
import io, json, re, sys, importlib.util, os
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2"
spec = importlib.util.spec_from_file_location("v1", EV + "/tools/score_heldout.py")
v1 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v1)
CUR = {"sentence": ""}
MODAL_Q = re.compile(r"^(could|can|may|would) (you|i)\b.*\?$", re.I)
DO_KNOW = re.compile(r"^do you know (where|what|who|when|how|why)\b", re.I)
RULES_FIRED = []
# WITHDRAWN (S2b, after S4 review 2026-12-20): ENABLED is empty, so v2 == v1 on every row. The rule code below is kept
# for the record only; E1-E6 could turn a wrong act, role or filler into PASS and no counter-examples were shown.
ENABLED = set()
def role_check_v2(er, msg_text, legend):
    if not ENABLED:
        return V1(er, msg_text, legend)
    orig_act = None
    # E1-E3 act equivalences: rewrite the expected act only when the observed act is one of the listed equivalents.
    try:
        msg, errs, warns = v1._mcl.read_one(msg_text, legend)
    except Exception:
        return v1.role_check.__wrapped__(er, msg_text, legend) if hasattr(v1.role_check, "__wrapped__") else V1(er, msg_text, legend)
    s = CUR["sentence"]; obs_act = msg["act"]; exp_act = er["act"]
    ev_name = er.get("event")
    if exp_act == "AskIf" and obs_act == "Request" and MODAL_Q.match(s.strip()):
        er = dict(er, act="Request"); RULES_FIRED.append("E1")
    if exp_act == "Assert" and obs_act == "Greet" and ev_name == "Meet":
        er = dict(er, act="Greet"); RULES_FIRED.append("E2")
    if exp_act == "AskIf" and obs_act == "AskWh" and DO_KNOW.match(s.strip()):
        er = dict(er, act="AskWh"); RULES_FIRED.append("E3")
    nodes = msg["nodes"]; obs_roles = None
    names = {n["name"] for n in nodes.values() if n.get("kind") == "Ev"}
    ev = next((n for n in nodes.values() if n.get("kind") == "Ev" and n["name"] == ev_name), None)
    roles = dict(ev["roles"]) if ev else {}
    new_roles = dict(er["roles"])
    if ev is not None:
        if "theme" in new_roles and "theme" not in roles and "patient" in roles:
            new_roles["patient"] = new_roles.pop("theme"); RULES_FIRED.append("E4")
        if "amount" in new_roles and "amount" not in roles and "theme" in roles:
            th = nodes.get(roles["theme"])
            if th and th.get("kind") == "Nu" or (th and th.get("kind") == "En" and str(th.get("ent", "")).startswith("('C'")):
                new_roles.pop("amount"); RULES_FIRED.append("E5")
        if "time" in new_roles and "time" not in roles and any(n.get("kind") == "Op" and n.get("name") == "After" for n in nodes.values()):
            new_roles.pop("time"); RULES_FIRED.append("E6")
    er2 = dict(er, roles=new_roles)
    return V1(er2, msg_text, legend)
V1 = v1.role_check
def score_row_v2(row, trace_path, concepts):
    CUR["sentence"] = row[5]
    RULES_FIRED.clear()
    res = v1.score_row(row, trace_path, concepts)
    res["rules_fired"] = sorted(set(RULES_FIRED))
    return res
v1.role_check = role_check_v2
def load_rows(path):
    lines = io.open(path, encoding="utf-8").read().splitlines()
    return [l.split("\t") for l in lines[1:] if l.strip()]
if __name__ == "__main__":
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    concepts = v1.legend_concepts()
    v1.load_named_only(EV + "/../../manifest/heldout-lock.json")
    jobs = [("held-out", load_rows(EV + "/heldout/inputs.tsv"), EV + "/observations-raw/heldout/run-full-s1"),
            ("known-matched", load_rows(EV + "/observations-raw/heldout/known-matched-score-input.tsv"), EV + "/observations-raw/heldout/matched-known-full-s1")]
    with io.open(out + "/results.jsonl", "w", encoding="utf-8") as f:
        for name, rows, tdir in jobs:
            for row in rows:
                r = score_row_v2(row, tdir + "/" + row[0] + ".txt", concepts)
                r["set"] = name
                f.write(json.dumps(r, ensure_ascii=False, default=str) + "\n")
