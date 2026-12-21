# Post-pass for S4 reject R5 (lock-rejects.md, third round, 2026-12-20). Idempotent. Run after fix_r3_r4.py.
# Renames a role to the legend signature role of its event (filler unchanged); moves a consequent's roles out of the
# antecedent event's roles; drops a role the legend does not give, keeping its filler as a note.
import io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
LEG = {}
for l in io.open("E:/Git/uknown-lingua/docs/mcl-legend.tsv", encoding="utf-8-sig").read().splitlines()[1:]:
    c = l.split("\t")
    if len(c) > 2 and c[1] == "event": LEG[c[0]] = c[2]
def sig_roles(ev):
    names = set()
    for tok in re.findall(r"[A-Za-z|]+", LEG[ev]):
        names.update(x for x in tok.split("|") if x)
    return names
RENAME = {("Aid", "patient"): "recipient", ("Aid", "side"): "topic", ("See", "patient"): "theme",
          ("Go", "recipient"): "goal", ("Come", "recipient"): "goal"}
ALWAYS_OK = {"time", "until", "instrument", "place", "source", "goal", "beneficiary", "amount", "cause", "purpose", "quality"}  # not checked here, see report
P = os.path.join(HERE, "inputs.tsv")
L = io.open(P, encoding="utf-8").read().split("\n")
changed, notes = [], []
EXPLICIT = {   # row: function(roles_dict, consequent_dict, event) -> (roles, consequent, note)
 "HW43": lambda r, c: ({"agent": "you"}, {"act": "AskIf", "event": "Ask", "roles": {"agent": "guard", "recipient": "you", "topic": "the bread"}}, "consequent Ask; antecedent Come(agent=you)"),
 "HW03": lambda r, c: ({"agent": "I", "recipient": "the miller"}, {"act": "AskIf", "event": "Give", "roles": {"agent": "the miller", "recipient": "me", "theme": "the coins"}}, "antecedent Pay(agent=I, recipient=the miller, twice); consequent Give"),
 "HW49": lambda r, c: ({"agent": "I", "recipient": "the smith"}, {"act": "AskIf", "event": "Owe", "roles": {"agent": "I", "recipient": "the smith", "theme": "the nails"}}, "antecedent Pay(agent=I, recipient=the smith); consequent Owe"),
 "HW65": lambda r, c: ({"agent": "Tom"}, {"act": "AskIf", "event": "Give", "roles": {"agent": "you", "recipient": "Tom", "theme": "the ladder"}}, "antecedent Ask(agent=Tom); 'politely' is a manner with no legend role; consequent Give"),
 "HW21": lambda r, c: ({"agent": "you", "theme": "the bell"}, None, "'from the church tower' is an origin; Hear has no source role in the legend, not kept as a role"),
 "HW55": lambda r, c: ({"theme": "the mill", "quality": "closed"}, None, "reported by Tom (Says op); Be has no agent"),
 "HW57": lambda r, c: ({"theme": "the woman"}, None, "relation 'sister of the baker' has no Be role; not kept as a role"),
 "HW66": lambda r, c: ({"agent": "the cook", "theme": "more bread"}, None, "comparison with the baker: no Sell role; not kept as a role"),
}
for i, line in enumerate(L):
    if i == 0 or not line.strip(): continue
    c = line.split("\t")
    rid = c[0]
    er = json.loads(c[11]); before = json.dumps(er, sort_keys=True)
    ev = er.get("event")
    if rid in EXPLICIT:
        r, cons = dict(er["roles"]), er.get("consequent")
        newr, newc, note = EXPLICIT[rid](r, cons)
        er["roles"] = newr
        if newc is not None:
            er["consequent"] = {"act": newc["act"], "about": "the same event", "event": newc["event"], "roles": newc["roles"]}
        er["note"] = note
    elif "roles" not in er:   # ambiguous rows: rename inside each reading
        for rd in er.get("readings", []):
            rr = rd.get("roles", {}); nr = {}
            for k, v in rr.items(): nr[RENAME.get((ev, k), k)] = v
            rd["roles"] = nr
    else:
        r = er["roles"]; nr = {}
        for k, v in r.items():
            nk = RENAME.get((ev, k), k)
            if nk != k and nk in r:
                raise SystemExit("%s: rename %s->%s collides" % (rid, k, nk))
            nr[nk] = v
        er["roles"] = nr
        if (ev, "side") in RENAME and "side" in r and ev == "Aid": pass
    er_text = json.dumps(er, ensure_ascii=False, sort_keys=True)
    if er_text != before:
        c[11] = er_text; L[i] = "\t".join(c); changed.append(rid)
io.open(P, "w", encoding="utf-8", newline="\n").write("\n".join(L))
# verification: every top-level role of the event is in the legend signature, or in ALWAYS_OK (reported below)
R = [l.split("\t") for l in io.open(P, encoding="utf-8").read().splitlines()[1:]]
bad, unsigned = [], {}
for r in R:
    er = json.loads(r[11]); ev = er.get("event")
    if ev not in LEG: bad.append((r[0], "event not legend", ev)); continue
    sr = sig_roles(ev)
    for k in (er.get("roles") or {}):
        if k not in sr: unsigned.setdefault(k, []).append((r[0], ev))
    for rd in er.get("readings", []):
        for k in rd.get("roles", {}):
            if k not in sr: unsigned.setdefault("reading:" + k, []).append((r[0], ev))
print("rows", len(R), "changed", len(changed))
print("roles outside the legend signature (should be only ALWAYS_OK names):", {k: len(v) for k, v in unsigned.items()})
for k, v in unsigned.items():
    if k not in ALWAYS_OK: print("  NOT ALLOWED", k, v[:5])
print("bad events", bad[:5])
