# Held-out design generator, S2 Phase 1 (rev. 2). Reads repository data read-only (families.txt,
# mcl-legend.tsv, lexicon.rs) and known-set/known.tsv; writes only under lanes/S2/heldout/.
# Runs no engine and hashes nothing. Run: python -I gen.py
import os, io, re, collections, random

REPO = "E:/Git/uknown-lingua"
HERE = os.path.dirname(os.path.abspath(__file__))
KNOWN = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/known-set/known.tsv"
FAM = REPO + "/languages/en/families.txt"
LEG = REPO + "/docs/mcl-legend.tsv"
LEX = REPO + "/crates/lingua/src/english/lexicon.rs"

def lines(p):
    return io.open(p, encoding="utf-8").read().splitlines()
def key(s):
    return re.sub(r"[^a-z]", "", s.lower())

# ---------- 1. data ----------
fam_roles, views, lemma_view, attaches, fam_src = {}, {}, {}, [], {}
for n, raw in enumerate(lines(FAM), 1):
    s = raw.split("#")[0].strip()
    if not s: continue
    t = s.split()
    if t[0] == "family":
        fam_roles[t[1]] = {x.split(":")[0]: x.split(":")[1] for x in t[2:]}
        fam_src[t[1]] = "families.txt:%d" % n
    elif t[0] == "view":
        views[t[1]] = {"family": t[3], "event": t[5], "map": dict(x.split("=") for x in t[6:]), "src": "families.txt:%d" % n}
    elif t[0] == "sense":
        lemma_view[t[1]] = (t[3], "families.txt:%d" % n)
    elif t[0] == "attach":
        attaches.append((t[1], t[2], t[3], t[4], "families.txt:%d" % n))
legend = {}
for n, raw in enumerate(lines(LEG), 1):
    p = raw.split("\t")
    if len(p) > 2 and p[0] in ("Say", "Tell", "Ask", "Owe", "Pay"):
        legend[p[0]] = n
# Families 9 and 10 are NOT in families.txt (deviation D1): roles typed by hand from the legend signatures.
fam_roles["Speech"] = {"speaker": "person", "listener": "person", "matter": "matter"}
fam_roles["Owing"] = {"debtor": "person", "creditor": "person", "goods": "goods", "amount": "money"}
fam_src["Speech"] = "NOT in families.txt; roles hand-typed from mcl-legend.tsv:%d,%d,%d" % (legend["Say"], legend["Tell"], legend["Ask"])
fam_src["Owing"] = "NOT in families.txt; roles hand-typed from mcl-legend.tsv:%d,%d and frames.rs:154,96" % (legend["Owe"], legend["Pay"])
views.update({
    "Say": {"family": "Speech", "event": "Say", "map": {"agent": "speaker", "topic": "matter", "recipient": "listener"}, "src": "mcl-legend.tsv:%d" % legend["Say"]},
    "Tell": {"family": "Speech", "event": "Tell", "map": {"agent": "speaker", "recipient": "listener", "topic": "matter"}, "src": "mcl-legend.tsv:%d" % legend["Tell"]},
    "Ask": {"family": "Speech", "event": "Ask", "map": {"agent": "speaker", "recipient": "listener", "topic": "matter"}, "src": "mcl-legend.tsv:%d" % legend["Ask"]},
    "Owe": {"family": "Owing", "event": "Owe", "map": {"agent": "debtor", "recipient": "creditor", "theme": "goods", "amount": "amount"}, "src": "mcl-legend.tsv:%d" % legend["Owe"]},
    "Pay": {"family": "Owing", "event": "Pay", "map": {"agent": "debtor", "recipient": "creditor", "amount": "amount"}, "src": "mcl-legend.tsv:%d" % legend["Pay"]},
})
lexicon_words = set(re.findall(r'"([a-z]+)"', io.open(LEX, encoding="utf-8").read()))
# ---------- 2. verb forms and synonyms (hand table; lexicon.rs holds the words) ----------
FORMS = {
    "buy": ("buy", "bought", "bought", "buys"), "purchase": ("purchase", "purchased", "purchased", "purchases"),
    "sell": ("sell", "sold", "sold", "sells"), "give": ("give", "gave", "given", "gives"),
    "lend": ("lend", "lent", "lent", "lends"), "borrow": ("borrow", "borrowed", "borrowed", "borrows"),
    "take": ("take", "took", "taken", "takes"), "steal": ("steal", "stole", "stolen", "steals"),
    "store": ("store", "stored", "stored", "stores"), "put": ("put", "put", "put", "puts"),
    "open": ("open", "opened", "opened", "opens"), "find": ("find", "found", "found", "finds"),
    "lose": ("lose", "lost", "lost", "loses"), "bring": ("bring", "brought", "brought", "brings"),
    "go": ("go", "went", "gone", "goes"), "come": ("come", "came", "come", "comes"),
    "arrive": ("arrive", "arrived", "arrived", "arrives"), "leave": ("leave", "left", "left", "leaves"),
    "see": ("see", "saw", "seen", "sees"), "watch": ("watch", "watched", "watched", "watches"),
    "hear": ("hear", "heard", "heard", "hears"), "listen": ("listen", "listened", "listened", "listens"),
    "meet": ("meet", "met", "met", "meets"), "talk": ("talk", "talked", "talked", "talks"),
    "speak": ("speak", "spoke", "spoken", "speaks"), "quarrel": ("quarrel", "quarrelled", "quarrelled", "quarrels"),
    "argue": ("argue", "argued", "argued", "argues"), "fight": ("fight", "fought", "fought", "fights"),
    "attack": ("attack", "attacked", "attacked", "attacks"), "eat": ("eat", "ate", "eaten", "eats"),
    "sleep": ("sleep", "slept", "slept", "sleeps"), "help": ("help", "helped", "helped", "helps"),
    "make": ("make", "made", "made", "makes"), "build": ("build", "built", "built", "builds"),
    "work": ("work", "worked", "worked", "works"), "bake": ("bake", "baked", "baked", "bakes"),
    "say": ("say", "said", "said", "says"), "tell": ("tell", "told", "told", "tells"),
    "ask": ("ask", "asked", "asked", "asks"), "owe": ("owe", "owed", "owed", "owes"),
    "pay": ("pay", "paid", "paid", "pays"),
}
SYN = {"buy": "purchase", "store": "put", "quarrel": "argue", "hear": "listen", "see": "watch", "talk": "speak"}

# ---------- 3. filler pools (nouns and names are hand-picked; the type is the family role type) ----------
POOLS = {
    "person": ["Ada", "Tom", "John", "the miller", "Mara", "Bran"],
    "goods": ["bread", "flour", "the saw", "wool", "the milk", "the eggs", "the cart", "the ladder"],
    "food": ["bread", "the stew", "the soup", "the pie", "the apples"],
    "made": ["a bench", "a hinge", "a wall", "a cart", "a gate"],
    "being": ["a wolf", "the boar", "the fox"],
    "sound": ["the bell", "the song", "the horn"],
    "matter": ["the price", "the harvest", "the weather", "the tax"],
    "place": ["the shop", "the inn", "the mill", "the forest", "the market", "the harbour"],
    "gate": ["the gate", "the door"],
    "tool": ["the saw"],                       # instrument of a fight or an attack (Fight/Attack attach with goods instrument)
    "stall": ["the shop", "the market", "the inn", "the mill"],   # a trading place (Buy/Sell in place site)
    "money": ["three coins", "five coins", "two coins", "ten coins"],
    "quote": ["hello", "that the mill is closed", "nothing"],
}
PERSON_LABEL = {"Ada": "Ada", "Tom": "Tom", "John": "John", "the miller": "Miller", "Mara": "Mara", "Bran": "Bran"}
def label(txt):
    if txt == "I": return "P"
    if txt == "you": return "N"
    return PERSON_LABEL.get(txt, txt)
SUBJECTS = ["I", "you", "Ada", "Tom", "John", "the miller", "Mara", "Bran"]

# ---------- 4. subcategorisation table: the only frames that generate sentences ----------
# frame: o1 pool, o2 pool (ditransitive), pps = [(preposition, pool)], and where it comes from.
# src "families.txt:N" = an attach line; "hand" = written here because the data lacks it or the family is not in families.txt.
F = lambda o1=None, o2=None, pps=(), src="families.txt": dict(o1=o1, o2=o2, pps=list(pps), src=src)
SUBCAT = {
    "buy": ("Exchange", [F("goods", pps=[("from", "person"), ("for", "money"), ("at", "stall"), ("for", "person")])]),
    "purchase": ("Exchange", [F("goods", pps=[("from", "person"), ("for", "money"), ("at", "stall")])]),
    "sell": ("Exchange", [F("goods", pps=[("to", "person"), ("for", "money"), ("at", "stall")])]),
    "give": ("Transfer", [F("goods", pps=[("to", "person"), ("at", "place")]), F("person", "goods")]),
    "lend": ("Transfer", [F("goods", pps=[("to", "person"), ("at", "place")]), F("person", "goods")]),
    "borrow": ("Transfer", [F("goods", pps=[("from", "person"), ("at", "stall")])]),
    "fight": ("Conflict", [F(pps=[("alongside", "person"), ("against", "being"), ("with", "tool"), ("about", "matter"), ("in", "place")])]),
    "quarrel": ("Conflict", [F(pps=[("with", "person"), ("about", "matter"), ("over", "matter"), ("in", "place")])]),
    "attack": ("Conflict", [F("being", pps=[("with", "tool"), ("in", "place"), ("for", "person")])]),
    "go": ("Movement", [F(pps=[("to", "place"), ("from", "place")])]),
    "come": ("Movement", [F(pps=[("to", "place"), ("from", "place")])]),
    "arrive": ("Movement", [F(pps=[("at", "place"), ("in", "place")])]),
    "leave": ("Movement", [F("place"), F(pps=[("from", "place")])]),
    "see": ("Perception", [F("being"), F("goods"), F("person")]),
    "hear": ("Perception", [F("sound"), F("person")]),
    "meet": ("Perception", [F("person", pps=[("at", "place"), ("in", "place")])]),
    "talk": ("Perception", [F(pps=[("with", "person"), ("about", "matter"), ("at", "place")])]),
    "take": ("Handling", [F("goods", pps=[("from", "person")])]),
    "steal": ("Handling", [F("goods", pps=[("from", "person")])]),
    "store": ("Handling", [F("goods", pps=[("in", "place")])]),
    "put": ("Handling", [F("goods", pps=[("in", "place")])]),
    "open": ("Handling", [F("gate")]),
    "find": ("Handling", [F("goods", pps=[("in", "place"), ("at", "place")])]),
    "lose": ("Handling", [F("goods", pps=[("at", "place"), ("in", "place")])]),
    "bring": ("Handling", [F("goods", pps=[("to", "place")]), F("person", "goods")]),
    "make": ("Production", [F("food", pps=[("from", "goods")]), F("made", pps=[("from", "goods")])]),
    "build": ("Production", [F("made", pps=[("in", "place"), ("at", "place")])]),
    "work": ("Production", [F(pps=[("in", "place"), ("at", "place")])]),
    "bake": ("Production", [F("food", pps=[("from", "goods")])]),
    "eat": ("Care", [F("food")]),
    "sleep": ("Care", [F(pps=[("in", "place"), ("at", "place")])]),
    "help": ("Care", [F("person", pps=[("with", "matter")])]),
    "say": ("Speech", [F("quote", pps=[("to", "person")])]),
    "tell": ("Speech", [F("person", "matter")]),
    "ask": ("Speech", [F("person", pps=[("about", "matter")])]),
    "owe": ("Owing", [F("person", "money"), F("money", pps=[("to", "person")])]),
    "pay": ("Owing", [F("person", "money"), F("money", pps=[("to", "person"), ("for", "goods")])]),
}
# a PP that the table gives but that the family's attach lines do not list is a hand entry; cite it.
POOL_KIND = {"tool": "goods", "stall": "place", "gate": "goods", "matter": "goods", "quote": "goods", "food": "goods", "made": "goods"}
def cite(verb, prep, pool):
    view = lemma_view.get(verb, (None, None))[0]
    kind = POOL_KIND.get(pool, pool)
    for vn, p, k2, role, src in attaches:
        if vn == view and p == prep and k2 == kind:
            return src
    return "hand"
for lem in list(SUBCAT):
    if lem in SYN: pass
# SYN: synonyms share the frames of their base verb (families.txt sense lines).
for base, syn in SYN.items():
    SUBCAT[syn] = SUBCAT[base]
for lem in ["purchase", "put", "argue", "listen", "watch", "speak"]:
    pass
SYN_BACK = {v: k for k, v in SYN.items()}
# Every verb here is a sense in families.txt or the legend (checked below), except those marked hand.
VERB_SRC = {}
for lem in SUBCAT:
    VERB_SRC[lem] = lemma_view[lem][1] if lem in lemma_view else "hand (legend concept, no sense line)"
# Sentence-level hand rules (deviation D4): objects and PPs above are the only ones used.
PREP_ROLE = {"to": "recipient", "from": "source", "at": "place", "in": "place", "with": "side", "about": "topic",
             "for": "beneficiary", "against": "opponent", "alongside": "side", "over": "topic"}

# ---------- 5. candidate sentences (natural by construction) ----------
def past(lem): return FORMS[lem][1]
def base(lem): return FORMS[lem][0]
def third(lem): return FORMS[lem][3]
def part(lem): return FORMS[lem][2]

HYP_TAILS = [("would you know?", "AskIf(Know(N, same event))"),
             ("would you tell me?", "AskIf(Tell(N, same event))"),
             ("would anyone notice?", "AskIf(Notice(Anyone, same event))"),
             ("what would you do?", "AskWh(Do(N, same event))")]
def hyp_index(lem, subj, o1):
    return (len(lem) + len(subj) + (len(o1) if o1 else 0)) % len(HYP_TAILS)

def frame_sentence(lem, frame, subj, o1, o2, pp, op, tense, variant_person=False):
    """sentence text, expected meaning, role list"""
    s_lab = label(subj)
    obj = " ".join(x for x in [o1, o2] if x)
    pp_s = (" %s %s" % (pp[0], pp[1])) if pp else ""
    if op == "question":
        if tense == "past": head = "Did %s %s" % (subj, base(lem))
        elif tense == "future": head = "Will %s %s" % (subj, base(lem))
        else: head = ("Do %s %s" % (subj, base(lem))) if subj in ("I", "you") else ("Does %s %s" % (subj, base(lem)))
        text = head + (" " + obj if obj else "") + pp_s + "?"
    elif op == "negation":
        if tense == "past": aux = "did not"
        elif tense == "future": aux = "will not"
        else: aux = "do not" if subj in ("I", "you") else "does not"
        text = "%s %s %s%s%s." % (subj[0].upper() + subj[1:], aux, base(lem), (" " + obj if obj else ""), pp_s)
    elif op == "relation":
        v = past(lem) if tense == "past" else (base(lem) if subj in ("I", "you") else third(lem))
        text = "%s %s%s%s." % (subj[0].upper() + subj[1:], v, (" " + obj if obj else ""), pp_s)
    elif op == "hypothesis":
        if tense == "perfect":
            vb = "had " + part(lem)
        else:
            vb = base(lem) if subj in ("I", "you") else third(lem)
        tail = HYP_TAILS[hyp_index(lem, subj, o1)][0]
        text = "If %s %s%s%s, %s" % (subj, vb, (" " + obj if obj else ""), pp_s, tail)
    elif op == "repair":
        v = past(lem) if tense == "past" else (base(lem) if subj in ("I", "you") else third(lem))   # consistency fix 2026-12-20
        text = "No, I meant %s %s%s%s." % (subj, v, (" " + obj if obj else ""), pp_s)
    else:
        raise ValueError("op")
    return text

def meaning(lem, frame, subj, o1, o2, pp, op, tense, fam):
    view = lemma_view.get(lem, (None,))[0] or {"say": "Say", "tell": "Tell", "ask": "Ask", "owe": "Owe", "pay": "Pay"}.get(lem)
    ev = views[view]["event"] if view in views else lem.capitalize()
    args = ["agent=%s" % label(subj)]
    if o1 and not (frame["o1"] == "quote"):
        args.append("theme=%s" % label(o1))
    if o2:
        args.append("theme2=%s" % label(o2))
    if pp:
        role = PREP_ROLE.get(pp[0], pp[0])
        if pp[0] == "for":
            role = "price" if pp[1] in POOLS["money"] else ("purpose" if pp[1] in POOLS["goods"] else "beneficiary")
        args.append("%s=%s" % (role, label(pp[1])))
    t = {"past": "Past", "future": "Future", "present": "Now", "perfect": "Past"}[tense]
    core = "%s(Ev %s(%s))" % (t, ev, ", ".join(args))
    if op == "question": return "AskIf(%s)" % core
    if op == "negation": return "Not(%s)" % core
    if op == "hypothesis":
        return "If(Unlikely, %s); consequent %s" % (core, HYP_TAILS[hyp_index(lem, subj, o1)][1])
    if op == "repair": return "Repair(prior reading, %s)" % core
    return core

# R2 product/material fit (deviation D5): a product must be something the activity makes; a material must be
# something the product is made of. Sources: activity defaults (food for bake and make) and the family attach lines
# (Make from goods material; Make with goods tool). Built products (made) have no material in the data.
FIT_PRODUCT = {"bake": ["bread", "the pie"], "make": ["bread", "the stew", "the soup", "the pie", "a bench", "a hinge", "a wall", "a cart", "a gate"]}
FIT_MATERIAL = {"bake": ["flour", "the eggs", "the milk"], "make": ["flour", "the eggs", "the milk"]}
FIT_MADE_MATERIAL = []   # no material for built products in the data: a 'made from' frame is dropped
FIT_REJECT = collections.Counter()
def fit_reason(lem, o1, pp):
    if lem in FIT_PRODUCT and o1 is not None and o1 not in FIT_PRODUCT[lem]:
        return "R2 product: %s cannot be the product of %s" % (o1, lem)
    if pp and pp[0] == "from" and lem in FIT_MATERIAL:
        mats = FIT_MADE_MATERIAL if (o1 in POOLS["made"]) else FIT_MATERIAL[lem]
        if pp[1] not in mats:
            return "R2 material: %s cannot be the material of %s %s" % (pp[1], lem, o1)
    return None

# naturalness: a combination is natural iff some frame of the verb has exactly its pools; everything else is rejected.
ALL_PP = [(p, pool) for p in ["to", "from", "at", "in", "with", "about", "for", "against", "alongside", "over"] for pool in POOLS]
ALL_O1 = [None] + list(POOLS)
rejected_combo_count = 0
accepted = []   # dicts with lem, frame, subj, o1, o2, pp, text pieces
for lem, (fam, frames) in sorted(SUBCAT.items()):
    for fr in frames:
        # pool-level check over ALL pools (naive enumeration), counts rejected combinations
        for a in ALL_O1:
            for b in [None] + list(POOLS):
                for c in [None] + ALL_PP:
                    natural = (a == fr["o1"]) and (b == fr["o2"]) and (c is None or (c[0], c[1]) in [tuple(x) for x in fr["pps"]])
                    if not natural:
                        rejected_combo_count += 1
    # item-level accepted combinations (pool items x PP options), with a subject that is not the object
    for subj in SUBJECTS:
        for fr in frames:
            o1s = [None] if fr["o1"] is None else POOLS[fr["o1"]]
            o2s = [None] if fr["o2"] is None else POOLS[fr["o2"]]
            pps = [None] + [tuple(x) for x in fr["pps"]]
            for o1 in o1s:
                for o2 in o2s:
                    for pp in pps:
                        if pp:
                            pp_item = None
                        # pp filler: each item of the pool, excluding the subject and the object
                        pp_items = [None] if pp is None else [(pp[0], x) for x in POOLS[pp[1]]]
                        for ppi in pp_items:
                            if label(subj) == (label(o1) if o1 else None): continue
                            if o1 and o2 and o1 == o2: continue
                            if ppi and ppi[1] in (subj, o1, o2): continue
                            if ppi and label(ppi[1]) == label(subj): continue
                            if o1 and ppi and ppi[1] == o1: continue
                            why = fit_reason(lem, o1, ppi)
                            if why:
                                FIT_REJECT[(lem, why.split(":")[0])] += 1
                                continue
                            accepted.append(dict(lem=lem, fam=fam, frame=fr, subj=subj, o1=o1, o2=o2, pp=ppi))
print("accepted base combinations", len(accepted), "rejected combinations (pool level)", rejected_combo_count)

# ---------- 6. sentence candidates per op and variant ----------
FAMS = ["Exchange", "Transfer", "Conflict", "Movement", "Perception", "Handling", "Production", "Care", "Speech", "Owing"]
OPS = ["question", "relation", "negation", "hypothesis", "repair"]
VARIANTS = ["person", "argument", "tense", "word order or synonym", "context"]   # 'real ambiguity' is handwritten only (see README)
DEFAULT_TENSE = {"question": "past", "relation": "present", "negation": "past", "hypothesis": "present", "repair": "present"}
ALT_TENSE = {"question": "present", "relation": "past", "negation": "present", "hypothesis": "perfect", "repair": "past"}

DEFAULT_TENSE_FOR = {'question': 'past', 'negation': 'past', 'relation': 'present', 'hypothesis': 'present', 'repair': 'present'}
NUM = {"two": 2, "three": 3, "five": 5, "ten": 10}
# expected roles (mclread.ROLES names; legend signatures in docs/mcl-legend.tsv). Event name per lemma.
EVENT_OF = {"buy": "Buy", "purchase": "Buy", "sell": "Sell", "give": "Give", "lend": "Give", "fight": "Fight",
            "quarrel": "Quarrel", "attack": "Attack", "go": "Go", "come": "Go", "arrive": "Arrive", "leave": "Leave",
            "see": "See", "hear": "Hear", "meet": "Meet", "talk": "Talk", "make": "Make", "build": "Make", "bake": "Make",
            "eat": "Eat", "say": "Say", "tell": "Tell", "ask": "Ask", "owe": "Owe", "pay": "Pay"}
def _cap(l): return l[:1].upper() + l[1:]
def _amount(item):
    return {"filler": item, "unit": "coin", "number": NUM.get(item.split()[0])}
def roles_of(b, op, var, tense, text):
    """expected_roles of a generated row: each slot the generator filled, mapped to the legend role of its event."""
    lem, subj, o1, o2, pp, fr = b["lem"], b["subj"], b["o1"], b["o2"], b["pp"], b["frame"]
    ev = EVENT_OF.get(lem, _cap(lem))
    r = {}
    if lem in ("say", "tell", "ask"):
        r["agent"] = subj
        if fr["o1"] == "person": r["recipient"] = o1
        if o2: r["topic"] = o2
        if o1 and not o2 and fr["o1"] != "person": r["topic"] = o1
    else:
        r["agent"] = subj
        if o2 is not None and fr["o1"] == "person":          # double object: person first
            r["recipient"] = o1
            r["amount" if o2 in POOLS["money"] else "theme"] = (_amount(o2) if o2 in POOLS["money"] else o2)
        elif o1:
            if o1 in POOLS["money"]: r["amount"] = _amount(o1)
            elif fr["o1"] in ("being", "person"): r["patient" if lem not in ("fight", "quarrel") else "patient"] = o1
            elif fr["o1"] == "matter": r["topic"] = o1
            elif fr["o1"] == "place": r["place"] = o1
            else: r["theme"] = o1
    if pp:
        prep, item = pp
        if item in POOLS["money"]:
            r["amount"] = _amount(item)
        elif prep in ("from",):
            r["source"] = item
        elif prep in ("to",):
            r["recipient"] = item if fr["o1"] != "person" or "recipient" in r else item
            if "recipient" in r and r["recipient"] != item and lem in ("buy", "purchase"): r["goal"] = item
        elif prep == "for":
            r["beneficiary"] = item
        elif prep in ("at", "in", "alongside") and item in POOLS["stall"] + POOLS["place"]:
            r["place"] = item
        elif prep == "with":
            r["instrument" if item in POOLS["tool"] else "side"] = item
        elif prep in ("about", "over"):
            r["topic"] = item
        elif prep == "against":
            r["patient"] = item
        elif prep == "from" or prep == "in":
            r["place"] = item
        else:
            r.setdefault("topic", item)
    if lem == "fight" and pp and pp[0] == "with":
        r.pop("side", None); r["side"] = pp[1]
    scope = "hypothetical" if op == "hypothesis" else "plain"
    act = {"question": "AskIf", "negation": "Assert", "relation": "Assert", "hypothesis": "AskIf", "repair": "Correct"}[op]
    out = {"act": act, "event": ev, "polarity": "neg" if op == "negation" else "pos", "tense": tense,
           "scope": scope, "roles": r, "shared_referents": []}
    if op == "hypothesis":
        out["consequent"] = {"act": "AskIf", "about": "the same event"}
    if var == "context" and o1:
        out["shared_referents"] = [[o1, "them" if o1 == "the eggs" else "it"]]
    if text.startswith(("Yesterday, ", "Later, ")):
        out["roles"]["time"] = text.split(",")[0]
    return out

def make_core(b, op, var):
    lem, subj, o1, o2, pp, fr = b["lem"], b["subj"], b["o1"], b["o2"], b["pp"], b["frame"]
    if var == "person" and subj == "I": return None
    if var == "argument" and (o1 is None or o1 == POOLS[fr["o1"]][0]): return None
    tense = ALT_TENSE[op] if var == "tense" else DEFAULT_TENSE[op]
    if var == "tense" and op in ("question", "negation") and tense == "present" and subj in ("I", "you") and False:
        return None
    if var == "word order or synonym":
        if lem in SYN or lem in SYN_BACK:
            use = SYN.get(lem, SYN_BACK.get(lem))
            if use not in FORMS: return None
            alt_lem = use
            text = frame_sentence(alt_lem, fr, subj, o1, o2, pp, op, tense)
            return dict(text=text, alt="same meaning with sense %s instead of %s" % (alt_lem, lem), meaning=meaning(lem, fr, subj, o1, o2, pp, op, tense, b["fam"]))
        if op in ("negation", "relation"):
            text = frame_sentence(lem, fr, subj, o1, o2, pp, op, tense)
            front = "Yesterday, " if tense == "past" else "Later, "
            text = front + (text[0].lower() + text[1:] if text.startswith("The ") else text)
            return dict(text=text, alt="same meaning; adverb fronted", meaning=meaning(lem, fr, subj, o1, o2, pp, op, tense, b["fam"]))
        return None
    if var == "context":
        if not o1 or fr["o1"] != "goods" or o2 or o1 not in POOLS["goods"]: return None
        if o1 == "the saw" and False: return None
        pre = ("I have %s. " % o1) if o1.startswith("the ") else ("I have some %s. " % o1)
        text = frame_sentence(lem, fr, subj, o1, o2, pp, op, tense)
        if o1 not in text: return None
        text = pre + text.replace(o1, "it", 1)
        return dict(text=text, alt="it = the goods in the first sentence", meaning=meaning(lem, fr, subj, o1, o2, pp, op, tense, b["fam"]) + " (it = %s)" % o1)
    text = frame_sentence(lem, fr, subj, o1, o2, pp, op, tense)
    return dict(text=text, alt="none", meaning=meaning(lem, fr, subj, o1, o2, pp, op, tense, b["fam"]))

def make(b, op, var):
    c = make_core(b, op, var)
    if c is None: return None
    tense = ALT_TENSE[op] if var == "tense" else DEFAULT_TENSE[op]
    c["roles"] = roles_of(b, op, var, tense, c["text"])
    return c

known_rows = [l.split("\t") for l in lines(KNOWN)[1:]]
known_keys = {}
for r in known_rows:
    known_keys.setdefault(key(r[0]), (r[0], r[1], r[2]))
used = set()
# handwritten sentences are reserved first, so that no generated row repeats one (deviation: generated rows yield)
_hl = io.open(os.path.join(HERE, "handwritten.tsv"), encoding="utf-8").read().splitlines()[1:]
used |= set(key(l.split("\t")[4]) for l in _hl if l.strip())
rng = random.Random(20261220)
bases = list(accepted)
rng.shuffle(bases)
out_gen = []
known_removed = 0
cell_short = []
TARGET = 6
for fam in FAMS:
    fb = [b for b in bases if b["fam"] == fam]
    for op in OPS:
        got = []
        # pass 1: the rotation of variants is strict (target variant of slot i = VARIANTS[i]); pass 2 fills any gap
        for passno in (1, 2):
          for b in fb:
            if len(got) >= TARGET: break
            if passno == 1:
                var = VARIANTS[len(got) % len(VARIANTS)]
                cand = make(b, op, var)
            else:
                var, cand = None, None
                for v2 in VARIANTS:
                    cand = make(b, op, v2)
                    if cand is not None:
                        var = v2; break
            if cand is None: continue
            k = key(cand["text"])
            if k in known_keys:
                known_removed += 1; continue
            if k in used: continue
            used.add(k)
            got.append((cand, var, b))
        if len(got) < 5:
            cell_short.append((fam, op, len(got)))
        for cand, var, b in got:
            out_gen.append(dict(fam=fam, op=op, var=var, text=cand["text"], meaning=cand["meaning"], alt=cand["alt"], roles=cand.get("roles"),
                                group="%s|%s|%s" % (fam, b["lem"], op), lem=b["lem"], frame=b["frame"]))
print("generated distinct", len(out_gen), "known overlaps removed during selection", known_removed, "short cells", cell_short)
assert len(set(key(g["text"]) for g in out_gen)) == len(out_gen), "duplicate generated sentence"


# ---------- 6b. thin variants widened toward 60 each (deviation D6, phase B) ----------
# real ambiguity (generated): Fight with a person. families.txt lists Fight with goods (instrument) only; a person
# fills side (alongside, for) or opponent (against being). Both readings are written in expected_meaning.
def accepts(role_type, pool):
    return role_type == pool or (role_type == "being" and pool == "person")
att_by_view = collections.defaultdict(list)
for v_, prep_, kind_, role_, src_ in attaches:
    att_by_view[v_].append((prep_, kind_, role_, src_))

def amb_pool():
    out = []
    readings = sorted(set((role, q) for q, kind, role, n in att_by_view["Fight"] if accepts(kind, "person")))  # the readings, cited in alt
    for s_ in SUBJECTS:
        for p_ in POOLS["person"]:
            if label(s_) == label(p_) or s_ == "I" and p_ == "I": continue
            if label(p_) == "P": continue
            for op in ("question", "negation", "relation"):
                t = FORMS["fight"]
                if op == "question":
                    text = "Did %s fight with %s?" % (s_, p_); ms = "AskIf(Past(Ev Fight(agent=%s, side=%s | opponent=%s)))" % (label(s_), label(p_), label(p_))
                elif op == "negation":
                    text = "%s did not fight with %s." % (s_[0].upper() + s_[1:], p_); ms = "Not(Past(Ev Fight(agent=%s, side=%s | opponent=%s)))" % (label(s_), label(p_), label(p_))
                else:
                    text = "%s fought with %s." % (s_[0].upper() + s_[1:], p_); ms = "Past(Ev Fight(agent=%s, side=%s | opponent=%s))" % (label(s_), label(p_), label(p_))
                if s_ == "I" and op == "question": text = text.replace("Did I", "Did I")
                ms = "AMBIGUOUS %s: reading A = side=%s (via alongside/for person side); reading B = opponent=%s (via against being opponent)" % (ms, label(p_), label(p_))
                alt = "either side (families.txt Fight alongside/for person side) or opponent (Fight against being opponent)"
                rd = {"act": "AskIf" if op == "question" else "Assert", "polarity": "neg" if op == "negation" else "pos", "tense": "past",
                      "scope": "plain", "readings": [{"label": "A", "roles": {"agent": s_, "side": p_}},
                                                    {"label": "B", "roles": {"agent": s_, "opponent": p_}}], "shared_referents": []}
                out.append(dict(fam="Conflict", op=op, var="real ambiguity", text=text, meaning=ms, alt=alt, lem="fight", view="Fight", frame=None, group="Conflict|Fight|ambiguity|%s" % op, roles=rd))
    return out

WIDEN = 60
amb = amb_pool()
rng.shuffle(amb)
fb_by = {f: [b for b in bases if b["fam"] == f] for f in FAMS}
cursor = collections.Counter()
added = collections.Counter()
for var in ["context", "word order or synonym"]:
    progress = True
    while added[var] < WIDEN and progress:
        progress = False
        for fam in FAMS:
            for op in OPS:
                if added[var] >= WIDEN: break
                lst = fb_by[fam]
                while cursor[(fam, op, var)] < len(lst):
                    b = lst[cursor[(fam, op, var)]]; cursor[(fam, op, var)] += 1
                    cand = make(b, op, var)
                    if cand is None: continue
                    k = key(cand["text"])
                    if k in known_keys or k in used: continue
                    used.add(k)
                    out_gen.append(dict(fam=fam, op=op, var=var, text=cand["text"], meaning=cand["meaning"], alt=cand["alt"], roles=cand.get("roles"),
                                        group="%s|%s|%s" % (fam, b["lem"], op), lem=b["lem"], frame=b["frame"]))
                    added[var] += 1; progress = True
                    break
for c in amb:
    if added["real ambiguity"] >= WIDEN: break
    k = key(c["text"])
    if k in known_keys or k in used: continue
    used.add(k)
    out_gen.append(dict(fam=c["fam"], op=c["op"], var=c["var"], text=c["text"], meaning=c["meaning"], alt=c["alt"], group=c["group"], lem=c["lem"], frame=None, roles=c["roles"]))
    added["real ambiguity"] += 1
print("phase B added", dict(added), "generated now", len(out_gen))
assert len(set(key(g["text"]) for g in out_gen)) == len(out_gen), "duplicate generated sentence"

# ---------- 7. outputs ----------
import json
HROLES = {}
_hr = os.path.join(HERE, "handwritten_roles.tsv")
if os.path.exists(_hr):
    for _l in io.open(_hr, encoding="utf-8").read().splitlines()[1:]:
        if _l.strip():
            _id, _j = _l.split("\t", 1)
            HROLES[_id] = _j
def write(name, header, rows):
    with io.open(os.path.join(HERE, name), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(header) + "\n")
        for r in rows:
            fh.write("\t".join(str(x).replace("\t", " ").replace("\n", " ") for x in r) + "\n")

HAND = [l.split("\t") for l in lines(os.path.join(HERE, "handwritten.tsv"))[1:] if l.strip()]
hand_keys = [key(h[4]) for h in HAND]
assert len(set(hand_keys)) == len(hand_keys), "duplicate handwritten sentence"
hand_known = [h for h in HAND if key(h[4]) in known_keys]
assert not set(hand_keys) & set(key(g["text"]) for g in out_gen), "handwritten duplicates generated"

def matched(sentence, lem):
    stem = (lem or "")[:4].lower()
    tokens = len(re.findall(r"[A-Za-z']+", sentence))
    best = None
    for i, r in enumerate(known_rows):
        if key(r[0]) == key(sentence): continue
        share = 0 if (stem and stem in r[0].lower()) else 1
        k2 = (share, abs(len(re.findall(r"[A-Za-z']+", r[0])) - tokens), i)
        if best is None or k2 < best[0]: best = (k2, r)
    r = best[1]
    return "%s | %s:%s" % (r[0], r[1], r[2])

rows = []
def r1(g):   # R1 (lock-rejects.md): "the eggs" is plural, so its pronoun is "them"; applied at output only (selection unchanged)
    if "(it = the eggs)" in g["meaning"]:
        g["text"] = g["text"].replace(" it ", " them ").replace(" it?", " them?").replace(" it.", " them.")
        g["meaning"] = g["meaning"].replace("(it = the eggs)", "(them = the eggs)")
        g["alt"] = "them = the eggs in the first sentence"
    return g
for k, g in enumerate((r1(x) for x in out_gen), 1):
    rows.append(("G%03d" % k, g["fam"], g["op"], g["var"], g["group"], g["text"], g["meaning"], g["alt"],
                 ("yes (ambiguity construction D6: both readings listed)" if g["var"] == "real ambiguity" else "yes (rules R1 and R2: subcat.tsv, fit table)"), "generated", matched(g["text"], g["lem"]),
                 json.dumps(g["roles"], ensure_ascii=False, sort_keys=True)))
for h in HAND:
    rows.append((h[0], h[1], h[2], h[3], "hand|%s|%s" % (h[1], h[2]), h[4], h[5], h[6], "yes (author-checked)", "handwritten", matched(h[4], ""),
                 HROLES.get(h[0], "")))
write("inputs.tsv", ["id", "family", "operation", "variant", "group", "sentence", "expected_meaning", "allowed_alternatives", "natural", "source", "matched_known (known sentence | known.tsv file:line)", "expected_roles"], rows)

# subcategorisation table with sources
srows = []
for lem in sorted(SUBCAT):
    fam, frames = SUBCAT[lem]
    for fr in frames:
        pps = "; ".join("%s %s:%s" % (p, pool, cite(lem, p, pool)) for p, pool in fr["pps"])
        srows.append((lem, fam, "o1=%s" % fr["o1"], "o2=%s" % fr["o2"], pps or "-", VERB_SRC[lem]))
write("subcat.tsv", ["verb", "family", "object", "second object", "prepositional complements (preposition pool source)", "verb sense source"], srows)
fam_rows = [(f, fam_src[f], " ".join("%s:%s" % kv for kv in fam_roles[f].items())) for f in FAMS]
write("families.tsv", ["family", "source", "roles (type)"], fam_rows)
agg = collections.Counter(); 
for g in out_gen: agg[(g["fam"], g["op"])] += 1
print("total rows", len(rows), "handwritten", len(HAND), "handwritten also in known", len(hand_known))
for f in FAMS:
    print(f, [agg[(f, o)] for o in OPS])

# item-level naive cross product (every subject, every pool item for o1/o2, every preposition and pool item) vs accepted
ALL_ITEMS = sum(len(v) for v in POOLS.values())
naive_total = 0
for lem, (fam, frames) in SUBCAT.items():
    naive_total += len(frames) * len(SUBJECTS) * (1 + ALL_ITEMS) * (1 + ALL_ITEMS) * (1 + 10 * ALL_ITEMS)
print("item-level naive cross product", naive_total, "accepted base combinations", len(accepted),
      "rejected as unnatural", naive_total - len(accepted))
