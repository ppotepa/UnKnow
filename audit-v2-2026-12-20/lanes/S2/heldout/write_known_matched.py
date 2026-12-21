# Expected readings for the 131 distinct known-set sentences matched to held-out rows (S2b, 2026-12-20).
# Written from the sentence wording and the legend frame, WITHOUT reading any run output. Same author as the held-out
# rows. Written after the held-out runs were started and before any scoring: the gap is indicative only.
# NOT-SCORED: no world reading in the legend (nonsense, abstract, or a verb with no legend event); excluded from accuracy.
import io, json, os
HERE = os.path.dirname(os.path.abspath(__file__))
def R(**kw): return kw
Y = lambda ev, **roles: dict(event=ev, roles=roles)
NS = "NOT-SCORED"
SPEC = {
"KM001": dict(act="AskIf", pol="pos", tense="past", event="Buy", roles=dict(agent="I", theme="a purchase", source="you", time="yesterday")),
"KM002": dict(act="Assert", pol="pos", tense="now", event="Buy", roles=dict(agent="I", theme="bread")),
"KM003": dict(act="AskIf", pol="pos", tense="past", event="Buy", roles=dict(agent="I", theme="bread", source="you", time="today")),
"KM004": dict(act="AskIf", pol="pos", tense="now", event="Buy", roles=dict(agent="I", theme="some bread")),
"KM005": dict(act="AskIf", pol="pos", tense="past", event="Buy", roles=dict(agent="I", theme="anything", source="you")),
"KM006": dict(act="Assert", pol="pos", tense="now", event="Buy", roles=dict(agent="I", theme="a loaf of bread")),
"KM007": dict(act="Assert", pol="pos", tense="fut", event="Buy", roles=dict(agent="I", theme="bread", time="as soon as the shop is ready")),
"KM008": dict(act="AskIf", pol="pos", tense="past", event="Ask", roles=dict(agent="I", topic="an apple")),
"KM009": dict(act="AskIf", pol="pos", tense="past", event="Give", roles=dict(agent="you", theme="it", recipient="me")),
"KM010": dict(act="AskWh", pol="pos", tense="past", event="Say", roles=dict(agent="you", topic="what")),
"KM011": dict(act="AskIf", pol="pos", tense="perfect", event="Give", roles=dict(agent="I", theme="any wood", recipient="you")),
"KM012": dict(act="Assert", pol="pos", tense="now", event="Borrow", roles=dict(agent="I", theme="your hammer")),
"KM013": dict(act="AskIf", pol="pos", tense="now", event="Give", roles=dict(agent="you", recipient="me", amount="ten coins")),
"KM014": dict(act="AskIf", pol="pos", tense="now", event="Borrow", roles=dict(agent="I", theme="your hammer")),
"KM015": dict(act="AskWh", pol="pos", tense="fut", event="Give", roles=dict(agent="you", recipient="me", amount="how much")),
"KM016": dict(act="AskIf", pol="pos", tense="past", event="Give", roles=dict(agent="you", recipient="me", amount="one coin or ten")),
"KM017": dict(act="AskWh", pol="pos", tense="fut", event="Give", roles=dict(agent="you", recipient="me", amount="how much", theme="it")),
"KM018": dict(act="AskWh", pol="pos", tense="now", event="Give", roles=dict(agent="you", recipient="me", amount="how much", theme="a hide")),
"KM019": dict(act="AskIf", pol="pos", tense="now", event="Give", roles=dict(agent="you", recipient="me", theme="bread")),
"KM022": dict(act="Assert", pol="pos", tense="now", event="Be", roles=dict(theme="the market", place="the square")),
"KM023": dict(act="AskIf", pol="pos", tense="now", event="Be", roles=dict(theme="you", quality="sure")),
"KM024": dict(act="AskWh", pol="pos", tense="past", event="Quarrel", roles=dict(agent="you", topic="what")),
"KM025": dict(act="Assert", pol="pos", tense="now", event="Sell", roles=dict(agent="Jola Marler", theme="apples", place="Market Square")),
"KM026": dict(act="Assert", pol="pos", tense="fut", event="Take", roles=dict(agent="I", theme="the cheaper one")),
"KM027": dict(act="AskWh", pol="pos", tense="now", event="Be", roles=dict(theme="the bread", quality="how much")),
"KM028": dict(act="Assert", pol="pos", tense="now", event="Leave", roles=dict(agent="Esc", source="the trade")),
"KM029": dict(act="Assert", pol="pos", tense="now", event="Leave", roles=dict(agent="the mayor")),
"KM030": dict(act="AskIf", pol="pos", tense="now", event="Be", roles=dict(theme="you", quality="married")),
"KM031": dict(act="Assert", pol="neg", tense="now", event="Go", roles=dict(agent="I", goal="nowhere")),
"KM032": dict(act="AskIf", pol="pos", tense="now", event="Come", roles=dict(agent="you", side="me")),
"KM034": dict(act="AskIf", pol="pos", tense="now", event="Have", roles=dict(agent="you", theme="any gold")),
"KM035": dict(act="Assert", pol="pos", tense="now", event="Leave", roles=dict(agent="they", time="when the wait runs out")),
"KM036": dict(act="AskIf", pol="pos", tense="now", event="Have", roles=dict(agent="you", theme="any bread")),
"KM038": dict(act="AskIf", pol="pos", tense="now", event="Leave", roles=dict(agent="the smith")),
"KM041": dict(act="Assert", pol="pos", tense="fut", event="Pay", roles=dict(agent="I", recipient="you")),
"KM042": dict(act="Assert", pol="neg", tense="fut", event="Come", roles=dict(agent="I")),
"KM043": dict(act="AskIf", pol="pos", tense="fut", event="Go", roles=dict(agent="you", goal="the inn", side="me")),
"KM044": dict(act="Assert", pol="pos", tense="now", event="Come", roles=dict(agent="I", purpose="eat bread")),
"KM045": dict(act="AskWh", pol="neg", tense="now", event="Meet", roles=dict(agent="we", place="the inn", time="tomorrow")),
"KM046": dict(act="AskIf", pol="pos", tense="now", event="Talk", roles=dict(agent="you", topic="my language")),
"KM048": dict(act="AskIf", pol="pos", tense="past", event="See", roles=dict(agent="you", theme="I", time="after we talked")),
"KM049": dict(act="Assert", pol="pos", tense="now", event="Meet", roles=dict(agent="I", patient="you")),
"KM050": dict(act="Assert", pol="pos", tense="now", event="Be", roles=dict(theme="the bread", quality="ready")),
"KM052": dict(act="AskIf", pol="pos", tense="past", event="See", roles=dict(agent="you", theme="what the smith did", time="last night")),
"KM053": dict(act="Assert", pol="pos", tense="now", event="Be", roles=dict(theme="wolves", place="nearby")),
"KM054": dict(act="Assert", pol="pos", tense="now", event="Be", roles=dict(theme="the inn", quality="closed", time="forever")),
"KM056": dict(act="AskIf", pol="pos", tense="past", event="Store", roles=dict(agent="you", theme="a notice")),
"KM057": dict(act="AskWh", pol="pos", tense="now", event="Go", roles=dict(agent="I", goal="the inn", time="how long")),
"KM058": dict(act="Assert", pol="pos", tense="perfect", event="Be", roles=dict(theme="the bridge", quality="closed", time="since the storm")),
"KM060": dict(act="AskWh", pol="pos", tense="now", event="Sell", roles=dict(agent="you", theme="what", place="the store")),
"KM061": dict(act="AskWh", pol="pos", tense="now", event="Find", roles=dict(agent="I", theme="the smith", place="where")),
"KM062": dict(act="AskIf", pol="pos", tense="now", event="Bring", roles=dict(agent="you", theme="wheat", goal="me")),
"KM063": dict(act="Request", pol="pos", tense="now", event="Ask", roles=dict(agent="I", topic="your work")),
"KM064": dict(act="AskIf", pol="pos", tense="now", event="Be", roles=dict(theme="that", place="the well", quality="close")),
"KM065": dict(act="AskWh", pol="pos", tense="now", event="Find", roles=dict(agent="I", theme="them", place="where")),
"KM066": dict(act="AskIf", pol="pos", tense="past", event="Say", roles=dict(agent="I", topic="I would bring it")),
"KM069": dict(act="AskWh", pol="pos", tense="now", event="Say", roles=dict(agent="you", topic="which place is closest")),
"KM070": dict(act="Assert", pol="pos", tense="now", event="Build", roles=dict(agent="we", theme="a road")),
"KM071": dict(act="AskIf", pol="pos", tense="past", event="Build", roles=dict(theme="the bridge", time="last year")),
"KM072": dict(act="AskIf", pol="pos", tense="now", event="Have", roles=dict(agent="you", theme="work", beneficiary="me")),
"KM073": dict(act="AskWh", pol="neg", tense="now", event="Build", roles=dict(agent="we", theme="a road", place="the forest")),
"KM074": dict(act="Assert", pol="pos", tense="fut", event="Build", roles=dict(agent="I", theme="the table")),
"KM075": dict(act="Request", pol="pos", tense="now", event="Build", roles=dict(agent="we", theme="a road", goal="the farm")),
"KM076": dict(act="AskWh", pol="pos", tense="now", event="Find", roles=dict(agent="I", theme="work", place="where")),
"KM077": dict(act="AskIf", pol="pos", tense="now", event="Build", roles=dict(agent="you", theme="a road")),
"KM078": dict(act="AskWh", pol="pos", tense="now", event="Go", roles=dict(agent="you", goal="where", time="when you start work")),
"KM079": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="where you work")),
"KM080": dict(act="Assert", pol="pos", tense="now", event="Build", roles=dict(agent="I", theme="a road")),
"KM082": dict(act="AskIf", pol="pos", tense="now", event="Say", roles=dict(agent="you", topic="that")),
"KM083": dict(act="AskIf", pol="pos", tense="now", event="Bring", roles=dict(agent="you", theme="wheat", goal="me")),
"KM084": dict(act="AskWh", pol="pos", tense="now", event="Sleep", roles=dict(agent="I", place="where", time="tonight")),
"KM085": dict(act="Assert", pol="pos", tense="past", event="Say", roles=dict(agent="they", topic="you could help me")),
"KM086": dict(act="AskIf", pol="pos", tense="now", event="Aid", roles=dict(agent="you", recipient="me")),
"KM087": dict(act="Assert", pol="pos", tense="now", event="Be", roles=dict(theme="that", quality="great")),
"KM088": dict(act="AskIf", pol="pos", tense="now", event="Eat", roles=dict(agent="you")),
"KM089": dict(act="AskIf", pol="pos", tense="perfect", event="Sleep", roles=dict(agent="you")),
"KM090": dict(act="Assert", pol="pos", tense="now", event="Aid", roles=dict(agent="you", recipient="I", topic="something")),
"KM091": dict(act="AskWh", pol="pos", tense="now", event="Aid", roles=dict(agent="who")),
"KM092": dict(act="AskIf", pol="pos", tense="now", event="Eat", roles=dict(agent="I", place="where")),
"KM093": dict(act="AskIf", pol="pos", tense="habit", event="Sleep", roles=dict(agent="you", place="the inn")),
"KM094": dict(act="Assert", pol="neg", tense="now", event="Aid", roles=dict(agent="I")),
"KM095": dict(act="AskIf", pol="pos", tense="now", event="Aid", roles=dict(agent="you", recipient="me")),
"KM096": dict(act="AskIf", pol="pos", tense="now", event="Aid", roles=dict(agent="you", recipient="me")),
"KM097": dict(act="Assert", pol="pos", tense="past", event="Hear", roles=dict(agent="I", theme="that the inn has ten measures of wheat")),
"KM098": dict(act="AskWh", pol="pos", tense="now", event="Eat", roles=dict(agent="I", place="where")),
"KM099": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="where I can sleep")),
"KM100": dict(act="Request", pol="pos", tense="now", event="Tell", roles=dict(agent="addressee", recipient="me", topic="who runs this shop")),
"KM101": dict(act="AskIf", pol="pos", tense="past", event="Ask", roles=dict(agent="I", recipient="the smith", topic="bread")),
"KM102": dict(act="Request", pol="pos", tense="now", event="Tell", roles=dict(agent="addressee", recipient="me", topic="the smith")),
"KM103": dict(act="AskIf", pol="pos", tense="past", event="Ask", roles=dict(agent="I", recipient="you", topic="bread")),
"KM104": dict(act="AskIf", pol="pos", tense="past", event="Ask", roles=dict(agent="I", recipient="you", topic="bread")),
"KM105": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="how to get to the inn")),
"KM106": dict(act="AskIf", pol="pos", tense="now", event="Ask", roles=dict(agent="you", recipient="Hera Jorlley")),
"KM107": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="whether the inn is nearby")),
"KM108": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="how old you are")),
"KM109": dict(act="Assert", pol="pos", tense="now", event="Pay", roles=dict(agent="I", recipient="you")),
"KM110": dict(act="AskWh", pol="pos", tense="now", event="Owe", roles=dict(agent="I", recipient="you", amount="how much")),
"KM111": dict(act="Assert", pol="pos", tense="fut", event="Pay", roles=dict(agent="I", recipient="you", amount="four coins", purpose="bread")),
"KM112": dict(act="AskWh", pol="pos", tense="now", event="Pay", roles=dict(agent="it", amount="how much")),
"KM113": dict(act="AskIf", pol="pos", tense="past", event="Pay", roles=dict(agent="I", purpose="bread")),
"KM114": dict(act="AskIf", pol="pos", tense="now", event="Owe", roles=dict(agent="I", recipient="you", theme="anything")),
"KM115": dict(act="AskIf", pol="pos", tense="past", event="Pay", roles=dict(agent="I", recipient="you")),
"KM117": dict(act="Assert", pol="pos", tense="fut", event="Pay", roles=dict(agent="I")),
"KM118": dict(act="AskWh", pol="pos", tense="now", event="Owe", roles=dict(agent="I", recipient="you", theme="what")),
"KM120": dict(act="AskWh", pol="pos", tense="now", event="Owe", roles=dict(agent="I", recipient="you", theme="what", purpose="the bread")),
"KM121": dict(act="AskWh", pol="pos", tense="now", event="Be", roles=dict(theme="the well", place="where")),
"KM122": dict(act="AskIf", pol="pos", tense="perfect", event="See", roles=dict(agent="you", theme="Bran")),
"KM123": dict(act="AskIf", pol="pos", tense="past", event="See", roles=dict(agent="you", theme="I", time="this morning")),
"KM124": dict(act="Assert", pol="pos", tense="habit", event="Fight", roles=dict(agent="I", patient="the boar", time="every day")),
"KM125": dict(act="AskIf", pol="pos", tense="past", event="Fight", roles=dict(agent="you", patient="anyone")),
"KM126": dict(act="AskIf", pol="pos", tense="fut", event="Fight", roles=dict(agent="you", patient="the wolf")),
"KM127": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="how old you are")),
"KM128": dict(act="AskIf", pol="pos", tense="now", event="Give", roles=dict(agent="you", recipient="I", theme="bread")),
"KM129": dict(act="AskWh", pol="pos", tense="now", event="Be", roles=dict(theme="the inn", place="where")),
"KM130": dict(act="AskIf", pol="pos", tense="now", event="Tell", roles=dict(agent="you", recipient="me", topic="where I can eat and sleep")),
}
NOT_SCORED = {
"KM020": "no world reading (abstract phrase)", "KM021": "no legend verb (frightens)", "KM033": "no world reading",
"KM037": "no world reading", "KM039": "no world reading", "KM040": "abstract statement", "KM047": "warning; no legend event",
"KM051": "inversion with no legend reading", "KM055": "no world reading", "KM059": "close: no legend event",
"KM067": "no world reading", "KM068": "no world reading", "KM081": "know: no legend event",
"KM116": "blow: no legend event", "KM119": "nonsense token", "KM131": "compound; first clause not scored",
}
def meaning(act, pol, tense, event, roles, scope="plain"):
    body = ", ".join("%s=%s" % (k, v) for k, v in roles.items())
    t = {"past": "Past", "now": "Now", "fut": "Future", "perfect": "Perfect", "habit": "Habit"}[tense]
    inner = "%s(Ev %s(%s))" % (t, event, body)
    if pol == "neg": inner = "Not(%s)" % inner
    return "%s(%s)" % (act, inner) if act.startswith("AskWh") or act.startswith("AskIf") else inner
rows = []
ids = ["KM%03d" % i for i in range(1, 132)]
sent = {}
for l in io.open(os.path.join(HERE, "..", "observations-raw", "heldout", "matched-known-full-s1", "index.jsonl"), encoding="utf-8"):
    x = json.loads(l)
    if "id" in x: sent[x["id"]] = x["sentence"]
for i in ids:
    if i in NOT_SCORED:
        rows.append((i, sent[i], NS, json.dumps({"act": "NOT-SCORED", "reason": NOT_SCORED[i]}), "no")); continue
    s = SPEC[i]
    roles = {}
    for k, v in s["roles"].items():
        if k == "amount" and isinstance(v, str):
            n = {"two": 2, "three": 3, "four": 4, "five": 5, "ten": 10}.get(v.split()[0])
            roles[k] = {"filler": v, "unit": "coin" if "coin" in v else None, "number": n}
        else: roles[k] = v
    er = dict(act=s["act"], event=s["event"], polarity="neg" if s["pol"] == "neg" else "pos", tense=s["tense"],
              scope="plain", roles=roles, shared_referents=[])
    rows.append((i, sent[i], meaning(s["act"], s["pol"], s["tense"], s["event"], s["roles"]), json.dumps(er, ensure_ascii=False, sort_keys=True), "yes"))
with io.open(os.path.join(HERE, "known-matched-expected.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.write("id\tsentence\texpected_meaning\texpected_roles\tscored\n")
    for r in rows: f.write("\t".join(r) + "\n")
print("rows", len(rows), "scored", sum(1 for r in rows if r[4] == "yes"), "not-scored", sum(1 for r in rows if r[4] == "no"))
