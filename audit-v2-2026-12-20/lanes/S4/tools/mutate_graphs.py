"""A1 item 4/5: mutation test of the relation oracle (HEAD scripts/check-talk.py: Mcl, graph_matches) with graphs parsed by the
independent reader mclread.py. Runs on the plain copy; fake data only; no engine. python -I -B mutate_graphs.py <copy> <legend> <out.json>
For each baseline (hand-written graph that satisfies one `# mcl` spec of docs/dialogs/exchange-controls.txt) every applicable
mutation of criteria.json MG1-MG15 and positive control MP1-MP4 is applied; the oracle's verdict is recorded.
`constrained` = the mutated element is named by the spec (so the oracle MUST reject); otherwise the mutation is 'unconstrained'
(a legal blind spot of a relation spec, reported, not counted as undetected)."""
import copy, json, re, runpy, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import mclread as M

copy_root, legend_path, out = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
api = runpy.run_path(str(copy_root / "scripts" / "check-talk.py"))
Mcl, graph_matches = api["Mcl"], api["graph_matches"]
LEG = M.load_legend(legend_path)

def ser_ent(e):
    if e[0] == "simple": return e[1]
    if e[0] == "K": return "K " + e[1]
    if e[0] == "C": return "C %d" % e[1]
    _, c, cnt, q, of, given = e
    return "D " + c + ("" if cnt is None else " x%d" % cnt) + "".join(" q:" + x for x in q) + ("" if of is None else " of:n%d" % of) + (" given" if given else "")

def ser_node(n):
    if n["kind"] == "Ev":
        a = n["attrs"]
        s = "Ev " + n["name"]
        s += "".join(" %s:n%d" % (r, c) for r, c in n["roles"])
        for k in ("t", "a", "m"):
            if k in a: s += " %s:%s" % (k, a[k])
        return s + (" neg" if a["neg"] else "")
    if n["kind"] == "Op": return "Op " + " ".join([n["name"]] + ["n%d" % c for c in n["args"]])
    if n["kind"] == "En": return "En " + ser_ent(n["ent"])
    if n["kind"] == "Nu": return "Nu %d%s" % (n["n"], "c" if n["coins"] else "")
    return "Nx %d+%d" % (n["start"], n["len"])

def ser(m, order=None, source=None, act=None):
    ks = order or sorted(m["nodes"])
    head = "mcl1 %s sp:%s ad:%s c:%s s:%s" % (act or m["act"], m["speaker"][1], m["addressee"][1], m["certainty"], source or m["source"])
    return " | ".join([head] + ["n%d %s" % (k, ser_node(m["nodes"][k])) for k in ks])

def P(s): return M.parse(s, LEG)

BASE = {  # name: (spec, graph)
 "x04a": ("chosen AskIf Wants(1=addressee, 2=Buy(agent=addressee, theme=Flour|Thing))",
          "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Flour"),
 "x04b": ("chosen AskIf Wants(1=addressee, 2=Buy(agent=addressee, theme=Thing))",
          "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing"),
 "w10a": ("chosen AskIf ~Sell(agent=addressee)",
          "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En addressee | n2 En D Thing"),
 "w10b": ("chosen * ~Flour", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En addressee | n2 En D Flour"),
 "w10c": ("chosen * ~Bag+x5", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En addressee | n2 En D Bag x5"),
 "x12": ("chosen AskWh ~Near(Shop|Store, Inn)",
         "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Near theme:n1 place:n2 | n1 En D Shop | n2 En D Inn"),
 "x13": ("chosen Assert Say+neg(speaker, topic=Steal-neg)",
         "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 neg | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 | n3 En unknown | n4 En unknown | n5 En unknown"),
 "x14": ("chosen Assert Say-neg(speaker, topic=Steal+neg)",
         "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 neg | n3 En unknown | n4 En unknown | n5 En unknown"),
 "x15": ("chosen AskIf If(Buy(agent=speaker, theme=$goods), Bring|Deliver|Give(agent=addressee, theme=$goods))",
         "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op If.open n1 n2 | n1 Ev Buy agent:n3 theme:n4 | n2 Ev Give agent:n5 theme:n4 | n3 En speaker | n4 En D Bread | n5 En addressee"),
}
SWAP = {"Buy": "Sell", "Sell": "Buy", "Take": "Steal", "Steal": "Take", "Say": "Ask", "Give": "Take", "Near": "Find", "Fight": "Attack"}
OPSW = {"If.open": "And", "And": "If.open", "Wants": "Knows", "Says": "Believes"}
DESC = {"Flour": "Bread", "Thing": "Bread", "Bread": "Grain", "Bag": "Loaf", "Shop": "Inn", "Inn": "Shop"}

def mutations(m, specw):
    """yield (id, label, mutated text, targeted names)"""
    N = m["nodes"]
    evs = [k for k in sorted(N) if N[k]["kind"] == "Ev"]
    for k in evs:
        n = N[k]; nm = n["name"]
        x = copy.deepcopy(m); x["nodes"][k]["attrs"]["neg"] = not n["attrs"]["neg"]
        yield "MG1", "flip neg on %s" % nm, ser(x), {nm}, "neg"
        x = copy.deepcopy(m); x["nodes"][k]["attrs"]["t"] = "past" if n["attrs"].get("t") != "past" else "fut"
        yield "MG6", "tense on %s" % nm, ser(x), {nm}, "tense"
        for i, (r, c) in enumerate(n["roles"]):
            x = copy.deepcopy(m); del x["nodes"][k]["roles"][i]
            yield "MG5", "drop role %s of %s" % (r, nm), ser(x), {nm, r}, "role:" + r
        rl = n["roles"]
        for i in range(len(rl)):
            for j in range(i + 1, len(rl)):
                x = copy.deepcopy(m); a, b = x["nodes"][k]["roles"][i], x["nodes"][k]["roles"][j]
                x["nodes"][k]["roles"][i], x["nodes"][k]["roles"][j] = (a[0], b[1]), (b[0], a[1])
                yield "MG3", "swap %s/%s of %s" % (rl[i][0], rl[j][0], nm), ser(x), {nm, rl[i][0], rl[j][0]}, "swap"
        if nm in SWAP and SWAP[nm] in LEG:
            x = copy.deepcopy(m); x["nodes"][k]["name"] = SWAP[nm]
            yield "MG8", "concept %s->%s" % (nm, SWAP[nm]), ser(x), {nm}, "concept"
    for k in sorted(N):
        n = N[k]
        if n["kind"] == "En" and n["ent"] == ("simple", "speaker"):
            x = copy.deepcopy(m); x["nodes"][k]["ent"] = ("simple", "addressee"); yield "MG4", "speaker->addressee at n%d" % k, ser(x), {"speaker"}, "entity"
        if n["kind"] == "En" and n["ent"] == ("simple", "addressee"):
            x = copy.deepcopy(m); x["nodes"][k]["ent"] = ("simple", "speaker"); yield "MG4", "addressee->speaker at n%d" % k, ser(x), {"addressee"}, "entity"
        if n["kind"] == "En" and n["ent"][0] == "D" and n["ent"][1] in DESC:
            e = n["ent"]; x = copy.deepcopy(m); x["nodes"][k]["ent"] = ("D", DESC[e[1]], e[2], e[3], e[4], e[5])
            yield "MG15", "entity %s->%s" % (e[1], DESC[e[1]]), ser(x), {e[1]}, "entity"
            if e[2]:
                x = copy.deepcopy(m); x["nodes"][k]["ent"] = ("D", e[1], e[2] - 1, e[3], e[4], e[5]); yield "MG9", "count x%d->x%d" % (e[2], e[2] - 1), ser(x), {e[1], "x%d" % e[2]}, "number"
        if n["kind"] == "Op" and n["name"] in OPSW:
            x = copy.deepcopy(m); x["nodes"][k]["name"] = OPSW[n["name"]]; yield "MG12", "operator %s->%s" % (n["name"], OPSW[n["name"]]), ser(x), {n["name"].split(".")[0], n["name"]}, "operator"
    for a in ("Assert", "AskIf", "AskWh", "Promise"):
        if a != m["act"]:
            yield "MG7", "act %s->%s" % (m["act"], a), ser(m, act=a), {m["act"]}, "act"
    yield "MG10", "source None->Rumour", ser(m, source="Rumour"), set(), "header"
    # x15 shared referent: second event gets its own copy of the theme
    if len(evs) >= 2:
        shared = [c for k in evs for r, c in N[k]["roles"] if r == "theme"]
        if len(shared) >= 2 and len(set(shared)) == 1:
            x = copy.deepcopy(m); new = max(x["nodes"]) + 1
            x["nodes"][new] = copy.deepcopy(x["nodes"][shared[0]])
            for k in evs[::-1]:
                for i, (r, c) in enumerate(x["nodes"][k]["roles"]):
                    if r == "theme": x["nodes"][k]["roles"][i] = (r, new); break
                break
            yield "MG11", "break shared referent", ser(x), {"$"}, "shared"
    # MG13/14
    root = N[0]
    rest = {k: v for k, v in N.items() if k != 0}
    x = copy.deepcopy(m); x["nodes"] = {i: v for i, v in enumerate(list(rest.values()))}
    yield "MG13", "delete root node (renumbered)", ser(x), {"root"}, "root"
    if len(N) > 2:
        order = [1, 0] + [k for k in sorted(N) if k > 1]
        yield "MG14", "n0 and n1 swapped as written (numbers kept; first record is now n1)", ser(m, order=order), {"root"}, "rootorder"

def positives(m):
    ids = sorted(m["nodes"]); mp = {k: (k + 5) % len(ids) for k in ids}
    x = copy.deepcopy(m)
    def rn(c): return mp[c]
    nodes = {}
    for k, n in m["nodes"].items():
        n = copy.deepcopy(n)
        if n["kind"] == "Ev": n["roles"] = [(r, rn(c)) for r, c in n["roles"]]
        if n["kind"] == "Op": n["args"] = [rn(c) for c in n["args"]]
        nodes[mp[k]] = n
    # keep n0 as root: renumbering that moves the root is not a pure renumber for this oracle (root = first record)
    if mp[0] != 0:
        # rotate so root stays first as written but gets a different number would break the engine rule n0; so instead renumber 1..N
        mp = {0: 0, **{k: (i % (len(ids) - 1)) + 1 for i, k in zip(range(len(ids) - 1), [k for k in ids if k])}}
        nodes = {}
        for k, n in m["nodes"].items():
            n = copy.deepcopy(n)
            if n["kind"] == "Ev": n["roles"] = [(r, mp[c]) for r, c in n["roles"]]
            if n["kind"] == "Op": n["args"] = [mp[c] for c in n["args"]]
            nodes[mp[k]] = n
    y = dict(m); y["nodes"] = nodes
    yield "MP1", "renumber nodes 1..N consistently (root stays n0), written in new order", ser(y)
    z = copy.deepcopy(m)
    for k, n in z["nodes"].items():
        if n["kind"] == "Ev": n["roles"] = list(reversed(n["roles"]))
    yield "MP2", "reverse the order of roles of every event", ser(z)
    yield "MP3", "write nodes n1.. in reverse order after n0", ser(m, order=[0] + sorted([k for k in m["nodes"] if k], reverse=True))
    w = copy.deepcopy(m)
    for k, n in w["nodes"].items():
        if n["kind"] == "Op" and n["name"] in ("And", "Or"): n["args"] = list(reversed(n["args"]))
    yield "MP4", "reverse And/Or arguments", ser(w)
    q = copy.deepcopy(m); q["nodes"][max(q["nodes"]) + 1] = {"kind": "En", "ent": ("simple", "unknown")}
    yield "MP5", "extra unreferenced entity node (engine: invalid, unreachable)", ser(q)

def constrained(spec, kind, label, targets):
    """Does the spec itself pin the mutated element? (strict: a name alone does not pin its negation, role set or tense)"""
    w = set(re.findall(r"[A-Za-z][A-Za-z.]*", spec))
    if kind == "neg": return any(re.search(re.escape(t) + r"[+-]neg", spec) for t in targets)
    if kind == "role:" + kind[5:] and kind.startswith("role:"):
        r = kind[5:]; return (r in w and re.search(r"\b" + r + r"\s*=", spec) is not None)
    if kind == "swap":
        nm_roles = [t for t in targets if t in ("agent", "theme", "source", "recipient", "place", "topic", "patient", "goal", "instrument")]
        return all(re.search(r"\b" + r + r"\s*=", spec) for r in nm_roles)
    if kind in ("tense", "header", "rootorder"): return False
    if kind == "root": return "~" not in spec
    if kind == "shared": return "$goods" in spec
    if kind == "number": return any(("+x" in spec) and t.startswith("x") for t in targets)
    return bool(targets & w)

rows = []
for name, (spec, text) in BASE.items():
    specw = set(re.findall(r"[A-Za-z][A-Za-z.]*", spec))
    spec_o = Mcl(spec)
    m = P(text)
    errs, warns = M.validate(m)
    base_ok = graph_matches(text, spec_o)
    rows.append(dict(base=name, id="BASE", label="baseline", reader_valid=not errs, oracle_accepts=base_ok))
    for mid, label, mt, targets, kind in mutations(m, specw):
        try:
            mm = P(mt); e2, _ = M.validate(mm); canon_changed = M.canon(mm) != M.canon(m) if not e2 else None; valid = not e2
        except M.McError as ex:
            valid, canon_changed = False, None
        acc = graph_matches(mt, spec_o)
        named = constrained(spec, kind, label, targets)
        rows.append(dict(base=name, id=mid, label=label, text=mt, reader_valid=valid, canon_changed=canon_changed, oracle_accepts=acc, spec_constrains=named))
    for pid, label, mt in positives(m):
        try:
            mm = P(mt); e2, _ = M.validate(mm); valid = not e2; same = (M.canon(mm) == M.canon(m)) if valid else None
        except M.McError:
            valid, same = False, None
        rows.append(dict(base=name, id=pid, label=label, text=mt, reader_valid=valid, canon_same=same, oracle_accepts=graph_matches(mt, spec_o)))
Path(out).write_text(json.dumps(rows, indent=1), encoding="utf-8")
from collections import Counter
c = Counter()
for r in rows:
    if r["id"] == "BASE": c["base_ok" if r["oracle_accepts"] else "BASE_REJECTED"] += 1
    elif r["id"].startswith("MG"):
        k = r["id"]
        if r.get("canon_changed") is False: c["no_change_" + k] += 1; continue
        if r["spec_constrains"]:
            c["constrained_total"] += 1
            if r["oracle_accepts"]: c["MISSED_" + k] += 1; c["constrained_missed"] += 1
            else: c["constrained_detected"] += 1
        else:
            c["unconstrained_total"] += 1; c["unconstrained_accepted"] += r["oracle_accepts"]
    else:
        c["pos_total"] += 1; c["pos_rejected"] += (not r["oracle_accepts"])
print(json.dumps(dict(c), indent=1, sort_keys=True))
