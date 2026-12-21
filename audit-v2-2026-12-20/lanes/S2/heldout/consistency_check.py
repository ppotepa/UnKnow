# Mechanical consistency pass over inputs.tsv (S2b, 2026-12-20). Reports rows that break a rule; does not edit.
import io, json, re, sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
rows = [l.split("\t") for l in io.open(os.path.join(HERE, "inputs.tsv"), encoding="utf-8").read().splitlines()[1:]]
IRREG = set("bought sold gave went came arrived left heard saw met took stole found lost made built ate slept helped told asked said owed paid brought "
            "fought lent borrowed stored put opened ran wrote got began knew spoke wore sat stood hid bit".split())
NEG = re.compile(r"\b(not|never|no|nobody|nothing|anyone|anything|n't)\b", re.I)
def past_surface(s):
    w = re.findall(r"[A-Za-z']+", s)
    return any(x.lower() in IRREG or (x.lower().endswith("ed") and len(x) > 3) for x in w) or bool(re.search(r"\b(did|Did)\b", s))
def future_surface(s): return bool(re.search(r"\b(will|Will|would|Would)\b", s))
problems = []
for r in rows:
    rid, fam, op, var, grp, sent, meaning = r[0], r[1], r[2], r[3], r[4], r[5], r[6]
    er = json.loads(r[11])
    pol, tense = er.get("polarity"), er.get("tense")
    act = er.get("act")
    if op == "question":
        if not sent.rstrip().endswith("?"): problems.append((rid, "question-mark", sent))
        if act not in ("AskIf", "AskWh"): problems.append((rid, "question-act", act))
    if op == "negation":
        if not NEG.search(sent): problems.append((rid, "negation-word", sent))
        if pol != "neg": problems.append((rid, "negation-polarity", pol))
    if op == "hypothesis":
        if not re.search(r"\b(if|If|Suppose|Were|Had|suppose)\b", sent): problems.append((rid, "conditional-form", sent))
    if op == "repair":
        if not (re.match(r"No\b", sent) or "No, I meant" in sent): problems.append((rid, "repair-marker", sent))
    if tense == "fut" and not future_surface(sent): problems.append((rid, "tense-future-surface", sent))
    if tense == "past" and not past_surface(sent) and "yesterday" not in sent.lower() and "monday" not in sent.lower():
        problems.append((rid, "tense-past-surface", sent))
    if tense == "now" and future_surface(sent) and op != "hypothesis": problems.append((rid, "tense-now-but-will", sent))   # 'would' in a hypothesis consequent is mood, not tense
    if pol == "neg" and op != "negation" and not NEG.search(sent): problems.append((rid, "neg-without-word", sent))
    if pol != "neg" and op == "negation": problems.append((rid, "negation-row-pos", sent))
# R3: roles event is a legend event and equals the meaning's event (added 2026-12-20, S4 reject R3)
LEG = set(l.split("\t")[0] for l in io.open("E:/Git/uknown-lingua/docs/mcl-legend.tsv", encoding="utf-8-sig").read().splitlines()[1:] if len(l.split("\t")) > 1 and l.split("\t")[1] == "event")
for r in rows:
    m = re.findall(r"Ev (\w+)", r[6]) or [w for w in re.findall(r"\b([A-Z]\w+)\(", r[6]) if w in LEG]
    er = json.loads(r[11])
    if not m or er.get("event") != m[0]: problems.append((r[0], "event-equals-meaning", "%s vs %s" % (er.get("event"), m[:1])))
    elif m[0] not in LEG: problems.append((r[0], "event-legend", m[0]))
    if r[0] in ("G022", "G142", "G396", "G403", "G415") and "AskWh(Do(N, same event))" not in r[6]: problems.append((r[0], "R4-consequent", r[6][-60:]))
from collections import Counter
print("rows", len(rows), "problems", len(problems))
print(Counter(p[1] for p in problems))
for p in problems: print(p[0], p[1], "|", p[2][:110])
