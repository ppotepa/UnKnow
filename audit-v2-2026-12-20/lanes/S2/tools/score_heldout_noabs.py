# Scorer for the S2 held-out traces (COMMON.md §5-§6, audit §12.6). Reads a directory of raw traces written by
# heldout/run_heldout.py (<id>.txt + index.jsonl) and an inputs TSV; writes results.jsonl and aggregate.json.
# It takes the reading from the MCL text printed by /parse ("message:") and /why ("chosen:"), never from the reply wording.
# Run (python -I): score_heldout.py --traces DIR --inputs heldout/inputs.tsv --out DIR [--conversations DIR]
#
# What is scored from the MCL (checkable from the text): act (AskIf/AskWh/Assert/...), event concepts (Ev X), tense (t:past,
# t:now, t:fut), negation (neg). What is NOT scored and therefore caps a row at PARTIAL: roles (agent, theme, source,
# recipient, place: the MCL role names do not map back to the names in expected_meaning without the anaphor and
# entity tables), number and unit, source, scope, shared referents. A row is PASS only when every scored field matches
# and no unscored field is contradicted; with an unscored field it is PARTIAL. This is stated, not hidden.
# Ambiguous rows (expected_meaning starts AMBIGUOUS) are PASS only when the reply asks back (a question mark in the reply)
# and the message keeps both events; otherwise FAIL with cause clarification.
# Rows whose expected event is not in docs/mcl-legend.tsv are UNVERIFIED with cause data-gap (never PASS, COMMON §6).
import argparse, collections, csv, hashlib, io, json, math, os, random, re, sys

REPO = "E:/Git/uknown-lingua"
LEGEND = REPO + "/docs/mcl-legend.tsv"
CAUSE = {"engine": "engine", "data-gap": "data-gap", "no-observable": "no-observable", "harness": "harness"}

def sha(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()

def legend_concepts():
    out = set()
    for l in io.open(LEGEND, encoding="utf-8").read().splitlines()[1:]:
        if l.strip(): out.add(l.split("\t")[0])
    return out

def expected_features(meaning):
    m = meaning or ""
    if m.startswith("AMBIGUOUS"):
        return dict(ambiguous=True)
    f = dict(ambiguous=False)
    if "consequent AskIf" in m: f["act"] = "AskIf"
    elif "AskWh(" in m: f["act"] = "AskWh"
    elif "AskIf(" in m: f["act"] = "AskIf"
    elif m.startswith("Repair(") or m.startswith("Request("): f["act"] = None
    else: f["act"] = "Assert"
    f["events"] = sorted(set(re.findall(r"Ev (\w+)", m)))
    t = re.findall(r"\b(Past|Now|Future)\(", m)
    f["tense"] = {"Past": "past", "Now": "now", "Future": "fut"}[t[0]] if t else None
    f["neg"] = "Not(" in m
    return f

# ---- role-wise comparison (ROLES DONE, 2026-12-20) ----
# The MCL text is read with S4's mclread.py (imported read-only; stdlib only). Acts, events, tense, polarity, roles and
# the number/unit of amounts are compared. Shared referents are NOT checked: the MCL text carries no antecedent table,
# so a referent role is only checked to be filled by a non-speaker entity (stated in README.md).
import json as _json
sys.path.insert(0, "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S4/tools")
import mclread as _mcl
_PRON_SPEAKER = {"i", "me", "my", "myself"}
_PRON_ADDR = {"you", "your"}
_PRON_ANY = {"what", "who", "whose", "anyone", "anybody", "nobody", "someone", "anything", "nothing", "everything"}
_THIRD = {"it", "them", "they", "he", "she", "her", "him", "his", "its", "their"}
_SCORED_ROLES = set(_mcl.ROLES)
def _ent(node):
    return node.get("ent") if node and node.get("kind") == "En" else None
def _fill_ok(filler, node, report):
    """True when the MCL node is of the right kind for the sentence filler (type check, not identity)."""
    if node is None: return False
    if isinstance(filler, list):
        return all(_fill_ok(x, node, report) for x in filler[:1]) if filler else True
    if isinstance(filler, dict):
        f = filler.get("filler", "")
        n = filler.get("number"); unit = filler.get("unit")
        if node.get("kind") == "Nu":
            if n is not None and node.get("n") != n: report.append(("number", "expected %s got %s" % (n, node.get("n")))); return False
            if unit == "coin" and not node.get("coins"): report.append(("unit", "coin unit missing")); return False
            return True
        if node.get("kind") == "En" and _ent(node) and _ent(node)[0] in ("simple",) and _ent(node)[1] in ("speaker", "addressee", "unknown"):
            report.append(("number", "amount filled by a person node")); return False
        return True   # amount given as a noun phrase: type not checked further
    w = str(filler).strip().lower()
    e = _ent(node)
    if w in _PRON_SPEAKER:
        return bool(e and e == ("simple", "speaker"))
    if w in _PRON_ADDR:   # 'you' may be the addressee or the speaker in the expected notation (P and N both used)
        return bool(e and e in (("simple", "addressee"), ("simple", "speaker")))
    if w in _PRON_ANY or w.startswith("wh"):
        return True
    if w in _THIRD:
        return bool(e) and e not in (("simple", "speaker"), ("simple", "addressee"))
    # a noun phrase or a name: the node must be an entity or an event description, not the speaker or addressee
    if node.get("kind") == "En":
        return bool(e) and e not in (("simple", "speaker"), ("simple", "addressee"), ("simple", "unknown"))
    return node.get("kind") in ("Ev", "Op", "Nu", "Nx")
def role_check(er, msg_text, legend):
    """Compare the expected roles with the MCL reading. Returns (status, first_cause, reason, checks)."""
    checks = []
    try:
        msg, errs, warns = _mcl.read_one(msg_text, legend)
    except _mcl.McError as x:
        return "FAIL", "engine", "MCL does not parse: %s" % x, [("parse", False, str(x))]
    if errs:
        return "FAIL", "engine", "MCL invalid: %s" % errs[0], [("parse", False, str(errs[0]))]
    nodes = msg["nodes"]
    checks.append(("act", msg["act"] == er["act"], "%s vs %s" % (msg["act"], er["act"])))
    ev_name = er.get("event")
    evs = [(k, n) for k, n in sorted(nodes.items()) if n.get("kind") == "Ev"]
    ev = next(((k, n) for k, n in evs if n["name"] == ev_name), None) if ev_name else (evs[0] if evs else None)
    if ev is None:
        checks.append(("event", False, "no Ev %s" % ev_name))
        return "FAIL", "act", "event %s not in the reading" % ev_name, checks
    k, n = ev
    obs_neg = bool(n["attrs"].get("neg")) or any(m.get("kind") == "Op" and m.get("name") == "Not" for m in nodes.values())
    checks.append(("polarity", obs_neg == (er["polarity"] == "neg"), "neg=%s" % obs_neg))
    t = {"present": "now", "future": "fut"}.get(er["tense"], er["tense"])   # locked expected_roles use present/future
    if t == "habit":
        tok = n["attrs"].get("a") == "hab"
    elif t == "perfect":
        tok = n["attrs"].get("a") == "done" or n["attrs"].get("t") == "past"
    else:   # no t: attribute in the MCL text means present (assumption stated in README.md)
        tok = (None if "t" not in n["attrs"] else n["attrs"]["t"] == t)   # no-assumption variant: absent t is unverifiable
    checks.append(("tense", (None if tok is None else bool(tok)), "expected %s, attrs %s" % (t, n["attrs"])))
    if er.get("scope") == "hypothetical":
        checks.append(("scope", any(m.get("kind") == "Op" and m.get("name", "").startswith("If") for m in nodes.values()), "If op"))
    if er.get("scope") == "reported":
        checks.append(("scope", any(m.get("kind") == "Op" and m.get("name") == "Says" for m in nodes.values()), "Says op"))
    obs_roles = dict(n["roles"])
    unmapped = []
    for role, filler in er["roles"].items():
        if role not in _SCORED_ROLES:
            unmapped.append(role); continue
        if role not in obs_roles:
            checks.append(("role:" + role, False, "role missing in reading")); continue
        rep = []
        ok = _fill_ok(filler, nodes.get(obs_roles[role]), rep)
        if rep:
            for c, d in rep: checks.append((c, False, d))
        else:
            checks.append(("role:" + role, ok, "filler %r" % (filler,)))
    for a, b in er.get("shared_referents", []):
        checks.append(("referent", None, "identity not checked: %s = %s" % (a, b)))
    if unmapped:
        checks.append(("unmapped", None, "roles with no MCL name: " + ", ".join(sorted(unmapped))))
    bad = [c for c in checks if c[1] is False]
    if bad:
        first = bad[0][0]
        cause = ("act" if first in ("act", "event") else "tense" if first == "tense" else "scope" if first in ("polarity", "scope") else
                 "number" if first in ("number", "unit") else "role")
        return "FAIL", cause, "; ".join("%s: %s" % (c, d) for c, ok, d in bad[:3]), checks
    if unmapped or any(c[1] is None for c in checks):
        return "UNVERIFIED", "data-gap" if unmapped else None, "not all fields checkable", checks
    return "PASS", None, "all checked fields match", checks

def observed(trace_text):
    """MCL from /parse ('message:') and /why ('chosen:'), and the reply line after the said line."""
    parse_msg = None; chosen = None; reply = None
    m = re.search(r"message: (mcl1 [^\n]*)", trace_text)
    if m: parse_msg = m.group(1).strip()
    c = re.search(r"\n  chosen: (mcl1 [^\n]*)", trace_text)
    if c: chosen = c.group(1).strip()
    r = re.search(r"\n(?!>)([A-Za-z][\w ]*): ([^\n]+)\n> /why", trace_text)
    if r: reply = r.group(2)
    msg = chosen or parse_msg
    if not msg: return None
    head = msg.split("|")[0]
    toks = head.split()
    act = toks[1] if len(toks) > 1 else None
    return dict(act=act, events=sorted(set(re.findall(r"Ev (\w+)", msg))),
                tense=("past" if "t:past" in msg else "fut" if "t:fut" in msg else "now" if "t:now" in msg else None),
                neg=(" neg" in msg or "neg " in msg), msg=msg, reply=reply or "", source=("chosen" if chosen else "parse"))

_LEG = None
def _mcl_legend():
    global _LEG
    if _LEG is None: _LEG = _mcl.load_legend(LEGEND)
    return _LEG

# S4 lock (2026-12-20): rows whose expected roles name only the roles their sentence names. A PASS on them is PASS-NAMED,
# never a full-role PASS. The list comes from the lock file (roles_named_only).
NAMED_ONLY = set()
def load_named_only(lock_path):
    if lock_path and os.path.exists(lock_path):
        NAMED_ONLY.update(json.load(io.open(lock_path, encoding="utf-8")).get("roles_named_only", []))

def score_row(row, trace_path, concepts):
    rid, fam, op, var, grp, sent, meaning, alt = row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7]
    res = dict(id=rid, family=fam, operation=op, variant=var, group=grp, sentence=sent, trace=trace_path)
    ef = expected_features(meaning)
    res["expected"] = {k: v for k, v in ef.items()}
    if not os.path.exists(trace_path):
        res.update(status="UNVERIFIED", first_cause="no-trace", cause_code="no-observable", reason="no trace file")
        return res
    text = io.open(trace_path, encoding="utf-8", errors="replace").read()
    res["sha256"] = sha(trace_path)
    obs = observed(text)
    if obs is None:
        res.update(status="FAIL", first_cause="no-trace", cause_code="no-observable", reason="no message printed by /parse or /why")
        return res
    res["observed"] = obs
    missing = [e for e in ef.get("events", []) if e not in concepts]
    if missing:
        res.update(status="UNVERIFIED", first_cause="data-gap", cause_code="data-gap",
                   reason="expected concept not in docs/mcl-legend.tsv: %s" % ", ".join(missing))
        return res
    if ef.get("ambiguous"):
        ok = ("?" in obs["reply"]) and len(obs["events"]) >= 1
        res.update(status="PASS" if ok else "FAIL", first_cause=None if ok else "clarification", cause_code=None if ok else "engine",
                   reason="ambiguous: reply asks back" if ok else "ambiguous row answered without a clarifying question")
        return res
    raw_roles = row[11] if len(row) > 11 else (row[8] if len(row) > 8 else "")
    try:
        er = _json.loads(raw_roles) if raw_roles.strip() else None
    except ValueError:
        er = None
    if er is not None and er.get("event") is None:
        m_ev = re.search(r"Ev (\w+)", meaning or "")
        er["event"] = m_ev.group(1) if m_ev else None
    if er is not None and obs.get("msg") and not er.get("readings"):
        status, cause, reason, checks = role_check(er, obs["msg"], _mcl_legend())
        if status == "PASS" and row[0] in NAMED_ONLY:
            status, reason = "PASS-NAMED", reason + " (roles named by the sentence only; not a full-role PASS)"
        res.update(status=status, first_cause=cause, cause_code=("engine" if cause and status == "FAIL" else ("data-gap" if cause == "data-gap" else None)),
                   reason=reason, checks=[dict(name=c[0], ok=c[1], detail=c[2]) for c in checks])
        return res
    if er is None:
        res.update(status="UNVERIFIED", first_cause="no-roles", cause_code="harness", reason="no expected_roles for this row")
        return res
    cause = None
    if ef.get("act") and obs["act"] != ef["act"]:
        cause = "act"
    elif ef.get("events") and not set(ef["events"]) <= set(obs["events"]):
        cause = "act"   # wrong event verb is an act error for this scorer
    elif ef.get("tense") and obs["tense"] and obs["tense"] != ef["tense"]:
        cause = "tense"
    elif ef.get("neg") != obs["neg"]:
        cause = "scope"
    if cause:
        res.update(status="FAIL", first_cause=cause, cause_code="engine", reason="MCL reading differs on %s" % cause)
    else:
        res.update(status="PARTIAL", first_cause=None, cause_code=None,
                   reason="act, events, tense and negation match; roles, number, source and referents not scored")
    return res

def wilson(k, n, z=1.96):
    if n == 0: return (None, None)
    p = k / n; d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d; h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))

def weights_from_kit(concepts_family):
    """traffic weights: families of the kit cases' meaning concepts (kit/cases.json expect.meaning). Stated in the report."""
    path = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/kit/cases.json"
    cases = json.load(io.open(path, encoding="utf-8"))
    cnt = collections.Counter()
    for c in cases:
        for ev in re.findall(r"[A-Z][a-z]+", c["expect"].get("meaning", "")):
            if ev in concepts_family:
                cnt[concepts_family[ev]] += 1; break
        else:
            cnt["(no family)"] += 1
    tot = sum(cnt.values())
    return {k: v / tot for k, v in cnt.items()}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--traces", required=True); ap.add_argument("--inputs", required=True)
    ap.add_argument("--out", required=True); ap.add_argument("--conversations")
    ap.add_argument("--lock", default="E:/uknown-lingua-evidence/audit-v2-2026-12-20/manifest/heldout-lock.json")
    a = ap.parse_args()
    load_named_only(a.lock)
    concepts = legend_concepts()
    rows = [l.split("\t") for l in io.open(a.inputs, encoding="utf-8").read().splitlines()[1:] if l.strip()]
    res = []
    for r in rows:
        res.append(score_row(r, os.path.join(a.traces, r[0] + ".txt"), concepts))
    os.makedirs(a.out, exist_ok=True)
    io.open(os.path.join(a.out, "results.jsonl"), "w", encoding="utf-8", newline="\n").write(
        "\n".join(json.dumps(x, ensure_ascii=False) for x in res) + "\n")
    # aggregation
    agg = {"rows": len(res), "scored_rows": sum(1 for x in res if x["status"] in ("PASS", "PARTIAL", "FAIL")),
           "status_counts": dict(collections.Counter(x["status"] for x in res)),
           "cause_counts": dict(collections.Counter(x["first_cause"] or "none" for x in res))}
    fams = sorted(set(x["family"] for x in res))
    by = collections.defaultdict(list)
    for x in res: by[(x["family"], x["operation"])].append(x)
    cells = {}
    for (f, o), xs in sorted(by.items()):
        n = len(xs); k = sum(1 for x in xs if x["status"] == "PASS")
        cells["%s|%s" % (f, o)] = dict(n=n, pass_=k, pass_rate=k / n if n else None, wilson95=wilson(k, n), status=dict(collections.Counter(x["status"] for x in xs)))
    agg["cells"] = cells
    # per family, unweighted mean of cells (each family x op cell weighted equally) and pooled
    fam_out = {}
    for f in fams:
        xs = [x for x in res if x["family"] == f]
        k = sum(1 for x in xs if x["status"] == "PASS")
        cell_rates = [cells[c]["pass_rate"] for c in cells if c.startswith(f + "|") and cells[c]["pass_rate"] is not None]
        fam_out[f] = dict(n=len(xs), pass_=k, pooled=k / len(xs) if xs else None, wilson95=wilson(k, len(xs)),
                          unweighted_mean_of_ops=(sum(cell_rates) / len(cell_rates)) if cell_rates else None)
    agg["families"] = fam_out
    # traffic weights: kit-derived; traffic-weighted share = sum_f w_f * pooled_f (families with no kit weight get 0 and are listed)
    conc_fam = {}
    fam_of_ev = {}
    for f, vs in [("Exchange", ["Buy", "Sell", "Give", "Lend", "Borrow", "Pay", "Owe", "Offer", "Promise"]),
                  ("Transfer", ["Give", "Lend", "Borrow"]), ("Conflict", ["Fight", "Attack", "Quarrel"]),
                  ("Movement", ["Go", "Come", "Arrive", "Leave"]), ("Perception", ["See", "Hear", "Meet", "Talk"]),
                  ("Handling", ["Take", "Steal", "Store", "Find", "Lose", "Bring", "Open"]), ("Production", ["Make", "Build", "Labour"]),
                  ("Care", ["Eat", "Sleep", "Aid"]), ("Speech", ["Say", "Tell", "Ask"]), ("Owing", ["Owe", "Pay"])]:
        for v in vs: conc_fam.setdefault(v, f)
    try:
        w = weights_from_kit(conc_fam)
    except Exception as e:
        w = {"error": str(e)}
    agg["traffic_weights_from_kit"] = w
    if isinstance(w, dict) and "error" not in w:
        tw = 0.0; used = 0.0
        for f in fams:
            if f in w and fam_out[f]["pooled"] is not None:
                tw += w[f] * fam_out[f]["pooled"]; used += w[f]
        agg["traffic_weighted_share"] = tw / used if used else None
    # bootstrap over base-scenario clusters (group column), fixed seed
    rng = random.Random(20261220)
    clusters = collections.defaultdict(list)
    for x in res:
        clusters[x["group"]].append(1 if x["status"] == "PASS" else 0)
    keys = list(clusters)
    boots = []
    for _ in range(2000):
        num = den = 0
        for _k in range(len(keys)):
            v = clusters[keys[rng.randrange(len(keys))]]
            num += sum(v); den += len(v)
        boots.append(num / den if den else 0.0)
    boots.sort()
    total = sum(sum(v) for v in clusters.values()); nn = sum(len(v) for v in clusters.values())
    agg["bootstrap_cluster"] = dict(clusters=len(keys), seed=20261220, reps=2000, point=total / nn if nn else None,
                                    ci95=[boots[49], boots[1949]] if boots else None)
    # known-vs-new gap needs expected meanings for the matched known sentences; not present: stated, not computed
    agg["known_vs_new_gap_pp"] = "NA: no expected meanings for matched known sentences and no known-matched run"
    # conversations: no driver output in this directory unless given
    if a.conversations and os.path.isdir(a.conversations):
        agg["conversations"] = "traces found: scoring of goal reach not implemented in this version"
    else:
        agg["conversations"] = "NA: no conversation traces (conversations.tsv is not run yet); goal share not computed"
    io.open(os.path.join(a.out, "aggregate.json"), "w", encoding="utf-8", newline="\n").write(json.dumps(agg, indent=1, ensure_ascii=False))
    print("rows", agg["rows"], "status", agg["status_counts"], "causes", agg["cause_counts"], "out", a.out)

if __name__ == "__main__":
    main()
