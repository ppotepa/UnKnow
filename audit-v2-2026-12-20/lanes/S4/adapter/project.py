"""S4 adapter (§12.1): raw traces of the lanes -> flat observations for kit/check.py. Python standard library only; run with python -I.

  python -I project.py --raw DIR [DIR ...] --legend docs/mcl-legend.tsv --out observations.json [--na na.json] [--root EVID]

Rules: it never reads cases.json or any `expect`; it never branches on a case id (an observation takes its id from the trace's own `kit`
field); one projection function per STRUCTURE TYPE (reading, deed trace, visitor ledger delta, counterpart delta, obligations); a field
that the trace cannot supply is left out and listed in the NA sidecar with its reason (never filled with a default or a guess).
See SCHEMA.md for the raw trace schema and the fixed conventions of the kit notation. NOT YET RUN on real traces (none exist before REF READY)."""
import argparse, json, re, sys, hashlib
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import mclread as M

ABSENT = ("", "unobserved", "unknown")

def why_value(turn, key):
    v = turn.get("why", {}).get(key)
    if v is None or v.strip().casefold() in ABSENT:
        return None
    if key in turn.get("why_duplicate_keys", []):
        return None
    return v

# ---- structure 1: utterance reading (the chosen MCL of the last player turn) -------------------------------------------------
LABEL = {"speaker": "P", "addressee": "N", "unknown": "Indefinite", "asked": "Asked"}

def label(msg, k, seen=()):
    n = msg["nodes"][k]
    if n["kind"] == "En":
        e = n["ent"]
        if e[0] == "simple":
            if e[1].startswith("name:"):
                i = int(e[1][5:]); return msg["names"][i] if i < len(msg["names"]) else e[1]
            return LABEL.get(e[1], e[1])
        if e[0] == "D":
            base = "Indefinite" if e[1] == "Thing" else e[1]
            return base
        if e[0] == "K":
            return e[1]
        return "Canon%d" % e[1]
    if n["kind"] == "Nu":
        return "%d%s" % (n["n"], "coin" if n["coins"] else "")
    if n["kind"] == "Nx":
        return "Unread"
    if k in seen:
        return "$%d" % k
    return event(msg, k, seen + (k,))

ROLE_KIT = {"agent": None, "theme": None, "patient": "Target", "recipient": "Recipient", "source": "Source", "goal": "Goal", "place": "Place",
            "time": "Time", "instrument": "Instrument", "cause": "Cause", "purpose": "Purpose", "amount": "Amount", "quality": "Quality",
            "topic": "Topic", "until": "Until", "beneficiary": "Beneficiary", "side": "Side"}

def event(msg, k, seen=()):
    n = msg["nodes"][k]
    if n["kind"] == "Op":
        return "%s(%s)" % (n["name"].split(".")[0], ",".join(label(msg, c, seen) for c in n["args"]))
    if n["kind"] != "Ev":
        return label(msg, k, seen)
    roles = dict(n["roles"])
    args = [label(msg, roles[r], seen) for r in ("agent", "theme") if r in roles]
    args += ["%s=%s" % (ROLE_KIT[r], label(msg, c, seen)) for r, c in n["roles"] if r not in ("agent", "theme")]
    s = "%s(%s)" % (n["name"], ",".join(args))
    t = n["attrs"].get("t")
    if t == "past": s = "Past(%s)" % s
    elif t == "fut": s = "Future(%s)" % s
    if n["attrs"]["neg"]: s = "Not(%s)" % s
    return s

def reading(turn, legend, na, ident):
    out = {}
    text = why_value(turn, "chosen")
    if text is None or text == "none":
        na["meaning"] = "no chosen graph in /why (key missing, none or unobserved)"; return out
    try:
        msg = M.parse(text, legend)
    except M.McError as e:
        na["meaning"] = "chosen graph unreadable by mclread: %s" % e; return out
    errs, _ = M.validate(msg)
    if errs:
        na["meaning"] = "chosen graph invalid: %s" % errs[0]; return out
    def say(m):
        b = event(m, 0)
        return b if m["act"] in ("Assert", "Report") else "%s(%s)" % (m["act"], b)
    out["meaning"] = say(msg)
    # `chosen` holds only the LAST move of a multi-move line (T24 finding, logs/t24-driver-1.log); the moves are in `turns`.
    ts_ = why_value(turn, "turns")
    if ts_ and ": " in ts_ and " // " in ts_:
        try:
            ms = [M.parse(x.strip(), legend) for x in ts_.split(": ", 1)[1].split(" // ")]
            if all(not M.validate(m)[0] for m in ms):
                out["meaning"] = "Seq(%s)" % ",".join(say(m) for m in ms)
        except M.McError:
            na["meaning_moves"] = "turns graph unreadable; meaning is the last move only"
    ev = [n for n in msg["nodes"].values() if n["kind"] == "Ev"]
    def role_label(concepts, role):
        for n in ev:
            if n["name"] in concepts:
                d = dict(n["roles"])
                if role in d: return label(msg, d[role])
        return None
    for field, concepts, role in (("buyer", ("Buy",), "agent"), ("seller", ("Buy",), "source"), ("victim", ("Steal",), "source"),
                                  ("theme", ("Buy", "Sell", "Take", "Steal", "Give", "Bring", "Find", "Lend", "Borrow"), "theme")):
        v = role_label(concepts, role)
        if v is None and field == "seller": v = role_label(("Sell",), "agent")
        if v is not None: out[field] = v
        else: na[field] = "no event with that role in the chosen graph"
    out["price_specified"] = any(n["kind"] == "Nu" and n["coins"] for n in msg["nodes"].values())
    out["search_inferred"] = msg["source"] == "Inferred"
    out["knowledge_inferred"] = msg["source"] == "Inferred"
    th = role_label(("Buy", "Sell", "Take", "Give", "Bring"), "theme")
    out["inherited_bread"] = bool(th == "Bread" and "bread" not in turn.get("input", "").casefold())
    ts = why_value(turn, "turns")
    if ts is not None and ts != "none":
        out["moves_covered"] = len([p for p in ts.split(" // ") if p.strip()])
    return out

# ---- structure 2: deed trace ----------------------------------------------------------------------------------------------------
def deeds(turns, na):
    parts = []
    for t in turns:
        v = why_value(t, "deeds")
        if v is None:
            na["material"] = "deeds missing or unobserved at turn %s" % t.get("turn"); return {}
        if v != "none":
            parts += [p.strip().split(" ", 2) for p in v.split(" | ")]
    applied = [p for p in parts if p[0] == "applied"]
    kinds = ("sell", "gift", "lend")
    return {"material": len([p for p in applied if len(p) > 1 and p[1] in kinds]),
            "binding_offer": any(p[0] in ("queued", "applied") and len(p) > 1 and p[1] in kinds + ("promise",) for p in parts),
            "applied": bool(applied)}

# ---- structure 3/4: ledger deltas (visitor, counterpart) ------------------------------------------------------------------
def entries(turns, key):
    items = []
    for t in turns:
        v = why_value(t, key)
        if v is None: return None
        if v != "none": items += [x.strip() for x in v.split(", ")]
    return items

def visitor(turns, na):
    items = entries(turns, "change")
    if items is None:
        na["inventory_change"] = "change missing or unobserved"; return {}
    coins = sum(int(m.group(1)) for x in items for m in [re.fullmatch(r"coins ([+-]\d+)", x)] if m)
    goods = [(m.group(1), m.group(2), int(m.group(3))) for x in items for m in [re.fullmatch(r"(owned|held) (\S+) ([+-]\d+)", x)] if m]
    return {"inventory_change": bool(items), "buyer_coins_delta": coins, "goods_delta": sum(q for _, _, q in goods),
            "owner_change": any(s == "owned" for s, _, _ in goods), "holder_change": any(s == "held" for s, _, _ in goods),
            "completed_payment": coins != 0, "completed_transfer": bool(goods)}

def counterpart(turns, na):
    items = entries(turns, "counterpart")
    if items is None:
        na["recipient_account"] = "counterpart missing or unobserved"; return {}
    paid = [x for x in items if re.fullmatch(r"(resident|workplace) coins \+\d+", x)]
    if not paid: return {"recipient_account": "None"}
    return {"recipient_account": "Place" if paid[0].startswith("workplace") else "Person"}

# ---- structure 5: obligations (receipt counters) --------------------------------------------------------------------------------
def duties(turns, na):
    items = entries(turns, "obligations")
    if items is None:
        na["new_duties"] = "obligations missing or unobserved"; return {}
    n = sum(int(m.group(2)) for x in items for m in [re.fullmatch(r"(loan|promise) \+(\d+)", x)] if m)
    return {"new_duties": n}

NO_PRODUCER = ("accusation", "verified_theft", "present_bid", "reason", "feasible", "reservations", "oven", "episodes", "bound_role",
               "occupation", "commercial_reply", "unique_shop", "shared_reference", "private_leak", "invented_conversion",
               "derived_from_sale_stock", "flour", "wood")

def project(raw_path, legend, root):
    d = json.loads(Path(raw_path).read_text(encoding="utf-8"))
    ident = d.get("kit") or d.get("id")
    turns = d.get("turns") or []
    na = {}
    obs = {"id": ident}
    if d.get("alignment_errors") or d.get("exit_status") not in (0, None) or not turns:
        return ident, None, {"*": "raw trace not usable: alignment_errors=%s exit=%s turns=%d" % (d.get("alignment_errors"), d.get("exit_status"), len(turns))}
    obs.update(reading(turns[-1], legend, na, ident))
    for fn in (deeds, visitor, counterpart, duties):
        obs.update(fn(turns, na))
    for f in NO_PRODUCER:
        na.setdefault(f, "no raw field at HEAD (see adapter/GAPS.md)")
    try:
        rel = str(Path(raw_path).resolve().relative_to(Path(root).resolve())).replace("\\", "/")
    except ValueError:
        rel = str(raw_path).replace("\\", "/")
    obs["trace"] = rel
    return ident, obs, na

def envelope(raw_path, d, build, profile):
    """The per-case trace file kit/evidence.py reads (evidence.py:33-45): id, build, profile, steps with six non-empty fields.
    verdict stays UNVERIFIED here: a step becomes PASS only when the results writer has judged it. `before` is the state digest line the lane
    recorded before the turn (GAPS.md G1: the S2 raw format has none, so it is written as 'unobserved' and the case cannot be PASS)."""
    steps = []
    for t in d.get("turns", []):
        why = t.get("why", {})
        steps.append({"input": t.get("input") or "unobserved",
                      "before": t.get("digest_before") or "unobserved",
                      "after": "change=%s; counterpart=%s; obligations=%s" % (why.get("change", "unobserved"), why.get("counterpart", "unobserved"), why.get("obligations", "unobserved")),
                      "decision": why.get("decision_meaning") or why.get("reply") or "unobserved",
                      "evidence": "%s#turn%s transcript_sha256=%s" % (Path(raw_path).name, t.get("turn"), d.get("transcript_sha256", "unobserved")),
                      "verdict": "UNVERIFIED"})
    return {"id": d.get("kit") or d.get("id"), "build": build, "profile": profile, "steps": steps}

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw", nargs="+", type=Path, required=True)
    ap.add_argument("--legend", required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--na", type=Path)
    ap.add_argument("--envelopes", type=Path, help="write traces/<id>.json envelopes here (evidence.py format)")
    ap.add_argument("--build", default="", help="build label (sha256 of the engine binary) for the envelopes")
    ap.add_argument("--profile", default="")
    ap.add_argument("--root", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20")
    a = ap.parse_args(argv)
    legend = M.load_legend(a.legend)
    files = sorted(f for d in a.raw for f in ([d] if d.is_file() else d.rglob("*.json")))
    observations, nas, seen = [], {}, set()
    for f in files:
        try:
            ident, obs, na = project(f, legend, a.root)
        except (KeyError, ValueError, json.JSONDecodeError) as e:
            print("SKIP", f, repr(e)[:120], file=sys.stderr); continue
        if ident in seen: print("DUPLICATE id", ident, f, file=sys.stderr); continue
        seen.add(ident)
        nas[ident] = na
        if obs is not None:
            if a.envelopes:
                a.envelopes.mkdir(parents=True, exist_ok=True)
                env = envelope(f, json.loads(Path(f).read_text(encoding="utf-8")), a.build or json.loads(Path(f).read_text(encoding="utf-8")).get("label_engine_sha256", ""), a.profile or str(json.loads(Path(f).read_text(encoding="utf-8")).get("profile", "")))
                ef = a.envelopes / (ident + ".json")
                ef.write_text(json.dumps(env, ensure_ascii=False, indent=1), encoding="utf-8")
                obs["trace"] = "traces/" + ident + ".json"
            observations.append(obs)
    a.out.write_text(json.dumps(observations, ensure_ascii=False, indent=1), encoding="utf-8")
    if a.na: a.na.write_text(json.dumps(nas, ensure_ascii=False, indent=1), encoding="utf-8")
    print("traces", len(files), "observations", len(observations), "unusable", len(seen) - len(observations))

if __name__ == "__main__":
    main()
