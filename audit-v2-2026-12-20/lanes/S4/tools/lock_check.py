"""LOCK CHECKS for lanes/S2/heldout. WRITTEN, NOT RUN. Reads text files only, writes under lanes/S4/logs/. Standard library only.
Run (when the lead allows, it needs no build): python -I lock_check.py --heldout <dir> --known <known.tsv> --out <dir>
Implements steps 1-3, 5 (structure of the check; class tests need a concept tree file, see TODO) and 6-7 of manifest/heldout-lock-procedure.md."""
import argparse, csv, hashlib, json, re, sys
from collections import Counter, defaultdict
from pathlib import Path

SIX = ["success after clarification", "justified refusal", "interruption and return", "role correction", "source conflict", "change of state during negotiation"]
SIX_ALIAS = {"state change during negotiation": "change of state during negotiation"}   # audit text 12.4 wording vs S2 file; same scenario
FAMILIES_DOC = ["Exchange", "Transfer", "Conflict", "Movement", "Perception", "Handling", "Production", "Care"]
FAMILIES_EXTRA = ["Speech", "Owing"]


def norm(s):
    return " ".join(re.sub(r"[^a-z0-9 ]+", " ", s.lower()).split())


def rows(p):
    return list(csv.DictReader(Path(p).open(encoding="utf-8-sig", newline=""), delimiter="\t"))


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--heldout", type=Path, required=True)
    a.add_argument("--known", type=Path, required=True)
    a.add_argument("--out", type=Path, required=True)
    o = a.parse_args()
    o.out.mkdir(parents=True, exist_ok=True)
    rep = {"hashes": {p.name: sha(p) for p in sorted(o.heldout.glob("*.tsv"))}, "errors": [], "warn": [], "info": {}}
    inp = rows(o.heldout / "inputs.tsv")
    conv = rows(o.heldout / "conversations.tsv")
    ids = [r["id"] for r in inp]
    if len(set(ids)) != len(ids):
        rep["errors"].append("duplicate ids")
    cell = Counter((r["family"], r["operation"]) for r in inp)
    rep["info"]["rows"] = len(inp)
    rep["info"]["variants"] = dict(Counter(r["variant"] for r in inp))
    rep["info"]["families"] = dict(Counter(r["family"] for r in inp))
    rep["info"]["min_cell_family_operation"] = min(cell.values())
    if min(cell.values()) < 5:
        rep["errors"].append("a family x operation cell has fewer than 5 sentences")
    for r in inp:
        if not r["expected_meaning"].strip():
            rep["errors"].append("empty expected meaning " + r["id"])
        if r["expected_meaning"].count("(") != r["expected_meaning"].count(")"):
            rep["errors"].append("unbalanced brackets " + r["id"])
    for r in conv: r["scenario"] = SIX_ALIAS.get(r["scenario"], r["scenario"])
    pairs = Counter((r["family"], r["scenario"]) for r in conv)
    if len(conv) != 60 or any(v != 1 for v in pairs.values()) or {s for _, s in pairs} != set(SIX):
        rep["errors"].append("conversations are not exactly 10 families x the six scenarios")
    for r in conv:
        if int(r["turns_min"]) > int(r["turns_max"]):
            rep["errors"].append("turns range " + r["conversation_id"])
    known = {norm(r.get("sentence") or list(r.values())[0]) for r in rows(o.known)}
    seen = defaultdict(list)
    for r in inp:
        n = norm(r["sentence"])
        seen[n].append(r["id"])
        if n in known:
            rep["errors"].append("equals a known sentence: " + r["id"])
    for n, v in seen.items():
        if len(v) > 1:
            rep["errors"].append("duplicate sentence: " + ",".join(v))
    pl = re.compile(r"\b(?:I have|has) (?:the |some )?(eggs|loaves|apples|nails|coins|boards|oats|pies)\b[^.]*\.\s.*\bit\b", re.I)
    for r in inp:
        if pl.search(r["sentence"]): rep["errors"].append("pronoun 'it' after a plural noun: " + r["id"])
    thin = {v: c for v, c in Counter(r["variant"] for r in inp).items() if c < 63}
    rep["info"]["thin_variants_vs_63"] = thin
    rep["info"]["extra_families_rows"] = {f: sum(1 for r in inp if r["family"] == f) for f in FAMILIES_EXTRA}
    # step 5 (independent of S2b's fit table): heuristic classes written by S4; a flagged row goes to manual reading, never auto-edited
    FOOD = set("bread pie pies stew soup loaf loaves cake milk eggs egg flour grain wheat fish meat cheese apples apple butter ale beer".split())
    ARTEFACT = set("hinge wall gate cart bench axe saw spade rake plough table chair door roof bridge road".split())
    RAW = set("wool iron stone wood sand clay hide leather nails cloth thread rope".split())
    MAKE_FOOD = {"bake", "bakes", "baked", "baking", "cook", "cooks", "cooked", "brew", "brews", "brewed", "grind", "ground"}
    MAKE_ART = {"build", "builds", "built", "forge", "forges", "forged", "carve", "carves", "carved", "weave", "weaves", "wove", "sew", "sews", "sewed"}
    flagged = []
    for r in inp:
        w = norm(r["sentence"]).split()
        has_f, has_a, has_r = [x for x in w if x in FOOD], [x for x in w if x in ARTEFACT], [x for x in w if x in RAW]
        verbs = set(w)
        if verbs & MAKE_FOOD and (has_a or has_r) and not has_f: flagged.append((r["id"], "food verb with non-food object or material"))
        elif verbs & MAKE_FOOD and has_r: flagged.append((r["id"], "food verb with raw material"))
        elif verbs & MAKE_ART and has_f: flagged.append((r["id"], "artefact verb with food object or material"))
        elif {"owe", "owes", "owed"} & verbs and (has_f or has_a) and "coins" not in w and "coin" not in w: flagged.append((r["id"], "owe with goods and no money"))
        elif {"from", "out"} & verbs and has_f and has_r: flagged.append((r["id"], "food and raw material in one phrase"))
    rep["info"]["material_fit_flagged"] = flagged
    # (older TODO kept for the class tests that need the concept tree) step 5: product / material fit. Needs the concept parent tree as text (pack concept files) and the activity
    # defaults from kit/bindings_review.tsv; until implemented every Production/Handling/Care row is put on the MANUAL list.
    manual = [r["id"] for r in inp if r["family"] in ("Production", "Handling", "Care") or r["variant"] == "real ambiguity"]
    rep["info"]["manual_review_ids"] = manual
    decl = (o.heldout / "AUTHOR-DECLARATION.md").read_text(encoding="utf-8") if (o.heldout / "AUTHOR-DECLARATION.md").exists() else ""
    hw = [r["id"] for r in inp if r["source"] == "handwritten"]
    m = re.search(r"(\d+) handwritten rows", decl)
    rep["info"]["handwritten_rows"] = len(hw); rep["info"]["declared_rows"] = int(m.group(1)) if m else None
    if not m or int(m.group(1)) != len(hw): rep["errors"].append("author declaration covers %s rows, inputs.tsv has %d handwritten rows" % (m.group(1) if m else "no count", len(hw)))
    if sum(1 for r in inp if r["source"] == "handwritten") < 60: rep["errors"].append("fewer than 60 handwritten sentences")
    # expected_roles completeness (added when S2b delivered roles): every row has valid JSON with act, roles, and every required role of its event signature
    LEG = Path("E:/Git/uknown-lingua/docs/mcl-legend.tsv")
    sig = {}
    for ln in LEG.read_text(encoding="utf-8").splitlines()[1:]:
        c = ln.split("\t")
        if len(c) >= 3 and c[1] == "event":
            req = [t for t in re.sub(r"\[[^\]]*\]", "", c[2]).split()]
            sig[c[0]] = req
    ALIAS = {"opponent": "patient", "price": "amount", "companion": "side", "origin": "source", "addressee": "recipient", "owner": "source"}
    miss = []; bad = []; evdiff = []
    for r in inp:
        raw = (r.get("expected_roles") or "").strip()
        if not raw: bad.append(r["id"] + " no expected_roles"); continue
        try: j = json.loads(raw)
        except Exception as e: bad.append(r["id"] + " json: " + str(e)[:40]); continue
        rd = j.get("readings")
        if rd and isinstance(rd, list) and all(isinstance(x.get("roles"), dict) and x["roles"] for x in rd) and j.get("act"):
            j = dict(j); j["roles"] = {k: v for k, v in rd[0]["roles"].items()}
            for x in rd[1:]:
                if set(x["roles"]) - set(j["roles"]) - {"opponent", "side"}: pass
            ev0 = None
        elif not j.get("act") or not isinstance(j.get("roles"), dict) or not j["roles"]: bad.append(r["id"] + " act/roles missing"); continue
        mm0 = re.search(r"Ev (\w+)", r["expected_meaning"])
        if j.get("event") and mm0 and j["event"] != mm0.group(1): evdiff.append("%s roles event %s vs meaning %s" % (r["id"], j["event"], mm0.group(1)))
        ev = j.get("event")
        if not ev:
            mm = re.search(r"Ev (\w+)", r["expected_meaning"]); ev = mm.group(1) if mm else None
        if ev not in sig: miss.append(r["id"] + " event not in legend: " + str(ev)); continue
        have = {ALIAS.get(k, k) for k in j["roles"]}
        for need in sig[ev]:
            if not any(x in have for x in need.split("|")): miss.append("%s %s lacks %s (has %s)" % (r["id"], ev, need, ",".join(sorted(have))))
    rep["info"]["roles_bad"] = bad; rep["info"]["roles_event_differs_from_meaning"] = evdiff; rep["info"]["roles_missing_required"] = miss
    for b in bad: rep["errors"].append("expected_roles: " + b)
    rep["warn"].append("roles missing a required role of the event signature: %d rows (see info.roles_missing_required)" % len(miss))
    # event rule (S4's own, not S2b's): roles event must be a legend event and equal the Ev named in expected_meaning; consequent question type must match the sentence
    evrule = []
    for r in inp:
        try: j = json.loads(r["expected_roles"])
        except Exception: continue
        mm = re.search(r"Ev (\w+)", r["expected_meaning"])
        e = j.get("event")
        if e is None and not j.get("readings"): evrule.append(r["id"] + " no event in roles")
        elif e is not None and (e not in sig or (mm and e != mm.group(1))): evrule.append("%s roles=%s meaning=%s legend=%s" % (r["id"], e, mm.group(1) if mm else None, e in sig))
        if mm and mm.group(1) not in sig and mm.group(1) != "Fight" and mm.group(1) != "Hear": pass
        if "consequent" in r["expected_meaning"]:
            cons = r["expected_meaning"].split("consequent", 1)[1]; sl = r["sentence"].lower()
            if "what would you do" in sl and "AskWh" not in cons: evrule.append(r["id"] + " consequent should be AskWh")
            if re.search(r"would you (tell|know)|would anyone notice", sl) and "AskIf" not in cons: evrule.append(r["id"] + " consequent should be AskIf")
    rep["info"]["event_rule_violations"] = evrule
    for v in evrule: rep["errors"].append("event rule: " + v)
    (o.out / "lock-check.json").write_text(json.dumps(rep, indent=1), encoding="utf-8")
    print(json.dumps({k: rep[k] for k in ("errors", "warn")}, indent=1)[:2000], len(manual), "rows to review by hand;", len(flagged), "material-fit flags")
    return int(bool(rep["errors"]))


if __name__ == "__main__":
    sys.exit(main())
