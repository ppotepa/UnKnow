# Post-pass for S4 rejects R3 and R4 (lock-rejects.md, 2026-12-20). Idempotent. Run after gen.py and the handwritten fixes.
# R3: expected_roles.event := the first Ev name of expected_meaning (the meaning is the authority). Event names with no
#     legend event (kind=event in docs/mcl-legend.tsv) are mapped by ACTIVITY_MAP and the meaning is rewritten to match.
# R4: the consequent question type follows the sentence: "what would you do" -> AskWh(Do); "would anyone notice" and
#     "would you tell me" -> AskIf.
import io, json, re, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
LEG_PATH = "E:/Git/uknown-lingua/docs/mcl-legend.tsv"
ACTIVITY_MAP = {"Return": "Give"}   # the only meaning event with no legend event (HW08: "Suppose I returned the saw")
leg = set()
for l in io.open(LEG_PATH, encoding="utf-8-sig").read().splitlines()[1:]:
    c = l.split("\t")
    if len(c) > 1 and c[1] == "event": leg.add(c[0])
P = os.path.join(HERE, "inputs.tsv")
L = io.open(P, encoding="utf-8").read().split("\n")
changed = []
for i, line in enumerate(L):
    if i == 0 or not line.strip(): continue
    c = line.split("\t")
    rid, sent, meaning, er_text = c[0], c[5], c[6], c[11]
    er = json.loads(er_text)
    orig = (meaning, er_text)
    # R4
    if rid in ("G022", "G142", "G396", "G403", "G415"):
        meaning = meaning.replace("consequent AskIf(Know(N, same event))", "consequent AskWh(Do(N, same event))") \
                         .replace("consequent AskIf(Tell(N, same event))", "consequent AskWh(Do(N, same event))")
        er["act"] = "AskWh"; er["consequent"] = {"act": "AskWh", "about": "the same event"}
    if rid in ("G364",):
        meaning = meaning.replace("consequent AskWh(Do(N, same event))", "consequent AskIf(Notice(Anyone, same event))")
        er["consequent"] = {"act": "AskIf", "about": "the same event"}
    if rid in ("G371", "G383", "G410"):
        meaning = meaning.replace("consequent AskWh(Do(N, same event))", "consequent AskIf(Tell(N, same event))")
        er["consequent"] = {"act": "AskIf", "about": "the same event"}
    # R3
    evs = re.findall(r"Ev (\w+)", meaning) or [w for w in re.findall(r"\b([A-Z]\w+)\(", meaning) if w in leg]   # Be(...) has no Ev prefix
    if evs:
        m = evs[0]
        if m in ACTIVITY_MAP:
            meaning = meaning.replace("Ev %s(" % m, "Ev %s(" % ACTIVITY_MAP[m])
            m = ACTIVITY_MAP[m]
        if m not in leg: sys.exit("no legend event for %s in %s" % (m, rid))
        er["event"] = m
    er_text = json.dumps(er, ensure_ascii=False, sort_keys=True)
    if (meaning, er_text) != orig:
        c[6] = meaning; c[11] = er_text; L[i] = "\t".join(c); changed.append(rid)
io.open(P, "w", encoding="utf-8", newline="\n").write("\n".join(L))
# verification
R = [l.split("\t") for l in io.open(P, encoding="utf-8").read().splitlines()[1:]]
bad = []
for r in R:
    m = re.findall(r"Ev (\w+)", r[6]) or [w for w in re.findall(r"\b([A-Z]\w+)\(", r[6]) if w in leg]
    er = json.loads(r[11])
    if not m or er.get("event") != m[0] or m[0] not in leg: bad.append((r[0], er.get("event"), m[:1]))
print("rows", len(R), "changed", len(changed), "verify failures", len(bad), bad[:5])
