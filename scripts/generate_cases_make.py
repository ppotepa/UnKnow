"""The generating half of generate-cases.py: the tables of events, goods and forms, and the cases made from them with their oracles. Loaded by generate-cases.py from this folder."""

import copy
import random


SET = "generated"
WORLD_SEED = 1  # the lab's world seed, as the dialogue controls use it

# Events: the MCL view of each (languages/en/semantics/families.ron). `prep` joins the other party, `role` is the
# MCL role that party fills, `swap` and `converse` name the variants that exchange the two people.
EVENTS = [
    dict(key="buy", concept="Buy", base="buy", prep="from", role="source", theme=True, swap=True, converse="sell"),
    dict(key="sell", concept="Sell", base="sell", prep="to", role="recipient", theme=True, swap=True, converse="buy"),
    dict(key="give", concept="Give", base="give", prep="to", role="recipient", theme=True, swap=True, converse=None),
    dict(key="lend", concept="Lend", base="lend", prep="to", role="recipient", theme=True, swap=True, converse="borrow"),
    dict(key="borrow", concept="Borrow", base="borrow", prep="from", role="source", theme=True, swap=True, converse="lend"),
    dict(key="fight", concept="Attack", base="fight", prep="", role="patient", theme=False, swap=True, converse=None),
    dict(key="go", concept="Go", base="go", prep="to", role="goal", theme=False, swap=False, converse=None),
    dict(key="see", concept="See", base="see", prep="", role=None, theme=True, swap=False, converse=None),
    dict(key="make", concept="Make", base="make", prep="", role=None, theme=True, swap=False, converse=None),
    # No view in families.ron: the roles are not projectable, so only the form and the state are asserted.
    dict(key="owe", concept=None, base="owe", prep="to", role="recipient", theme=True, swap=False, converse=None),
    dict(key="pay", concept=None, base="pay", prep="to", role="recipient", theme=True, swap=False, converse=None),
]
EVENT_BY_KEY = {event["key"]: event for event in EVENTS}

# Goods: (kind, words, what the theme must be). "any" and "description" are not a concept.
GOODS = [
    ("named", "bread", "Bread"),
    ("named", "flour", "Flour"),
    ("named", "wood", "Wood"),
    ("named", "grain", "Grain"),
    ("possessive", "my bread", "Bread"),
    ("pronoun", "it", "any"),
    ("something", "something", "description"),
    ("anything", "anything", "description"),
    ("unknown", "zorbit", "unknown"),
    ("count", "two wood", "Wood"),
    ("price", "bread for two coins", "Bread"),
]
GOODS_CONCEPTS = {"Bread", "Flour", "Wood", "Grain"}

# The other party: the listener (you), the named resident (the lab casts residents by trade: the smith), or nobody named.
WHO = ["addressee", "named", "none"]

FORMS = ["statement", "question_yes", "question_wh", "wish", "offer", "denial", "report", "condition",
         "correction", "coordination2", "coordination3"]
LEAD = {
    "statement": "I {b}",
    "question_yes": "Do you {b}",
    "question_wh": "What do you {b}",
    "wish": "I want to {b}",
    "offer": "I offer to {b}",
    "denial": "I do not {b}",
    "condition": "If I {b}, it is good",
    "correction": "No, I am asking if I {b}",
}
# What each form must show (only the parts the construction fixes). `scope` is witnessed by its operators.
SPECS = {
    "statement": dict(act="Assert", scope="Direct", ops=[], may_act=None, state=None, neg=False),
    "question_yes": dict(act="AskIf", scope="Direct", ops=[], may_act=False, state=True, neg=False),
    "question_wh": dict(act="AskWh", scope="Direct", ops=[], may_act=False, state=True, neg=False),
    "wish": dict(act="Assert", scope="Direct", ops=["Wants"], may_act=None, state=None, neg=False),
    "offer": dict(act="Offer", scope="Direct", ops=[], may_act=None, state=None, neg=False),
    "denial": dict(act="Assert", scope="Direct", ops=[], may_act=False, state=True, neg=True),
    "report": dict(act="Assert", scope="Reported", ops=["Says"], may_act=False, state=True, neg=False),
    "condition": dict(act="Assert", scope="Supposed", ops=["If.open"], may_act=False, state=True, neg=False),
    "correction": dict(act=None, scope="Asked", ops=["AsksWhether"], may_act=False, state=True, neg=False),
}
# Coordinated events: one or more moves, the act and the scope not fixed by the construction.
COORD = dict(act=None, scope=None, ops=[], may_act=None, state=None, neg=False)

LENGTHS = ["one", "one", "one", "over"]
DEPTHS = [1, 2, 3, 4, 5]
SURFACES = ["plain", "contraction", "no_apostrophe", "lowercase", "no_final_mark", "extra_comma"]
# Time: (the words, the day the reading must give or "before" for before the world began, the start clock).
# The lab's clock is HH:MM on day 0 only, so a day number is the calendar's absolute index (day 0 is the
# first day of spring, as when.rs reads it) and no other day can be set.
TIMES = [
    ("none", None, "10:00"),
    ("today", 0, "10:00"),
    ("yesterday", "before", "10:00"),
    ("tomorrow", 1, "10:00"),
    ("on day 27", 27, "10:00"),
    ("on day 28", 28, "10:00"),
    ("on day 111", 111, "10:00"),
    ("on day 112", 112, "10:00"),
    ("on day 0", 0, "10:00"),
    ("now", 0, "23:59"),
    ("now", 0, "00:00"),
]
NOT_SHOWN = ["scope field (operators only)", "open role kinds", "may_act (can_act is not printed)"]
SCOPE_OPS = {"Says", "AsksWhether", "If.open", "If.unlikely", "If.counter"}
SCOPE_WORDS = {"Direct", "Asked", "Reported", "Supposed", "Quoted"}


class Refused(Exception):
    """A cases file whose records say another set, or a record that cannot be read."""


# ----------------------------------------------------------------------------- generate

def prefix(count):
    """`count` reports of the smith, nested: "The smith said that the smith said that "."""
    return "".join(("The" if k == 0 else "the") + " smith said that " for k in range(count))


def who_text(event, who):
    if event["key"] == "go":
        return "the mill"
    if event["role"] is None or who == "none":
        return None
    return {"addressee": "you", "named": "the smith"}[who]


def who_class(event, who):
    if event["key"] == "go":
        return "any"
    if event["role"] is None or who == "none":
        return None
    return who


def goods_text(goods, form):
    if goods is None or form == "question_wh":
        return None
    return goods[1]


def goods_expect(goods, form):
    if goods is None:
        return None
    return "asked" if form == "question_wh" else goods[2]


def body(event, words, other):
    """The event itself, without the subject: the verb, the goods, then the other party."""
    parts = [event["base"]]
    if words:
        parts.append(words)
    if other:
        if event["prep"]:
            parts.append(event["prep"])
        parts.append(other)
    return " ".join(parts)


def event_expect(event, subject, who, goods, amount):
    roles = {"agent": subject}
    if event["role"] and who is not None:
        roles[event["role"]] = who
    if goods is not None:
        roles["theme"] = goods
    if amount:
        roles["amount"] = "any"
    return dict(concept=event["concept"], roles=roles)


def apply_surface(line, surface):
    if surface == "contraction":
        return line.replace("I am ", "I'm ").replace("do not ", "don't ")
    if surface == "no_apostrophe":
        return line.replace("I am ", "Im ").replace("do not ", "dont ")
    if surface == "lowercase":
        return line.lower()
    if surface == "no_final_mark":
        return line.rstrip(".?")
    if surface == "extra_comma":
        head, _, rest = line.partition(" ")
        return head + "," + (" " + rest if rest else "")
    return line


def make_case(seed, index):
    """The base case at `index` and its variant when it has one: a list of one or two records."""
    rng = random.Random(seed * 1000003 + index)
    event = EVENTS[(index + seed) % len(EVENTS)]
    form = FORMS[(index + index // len(EVENTS) + seed) % len(FORMS)]
    length = rng.choice(LENGTHS)
    if length == "over":
        form = "over"
    coordinated = form.startswith("coordination") or form == "over"
    single = not coordinated
    who = rng.choice(WHO)
    if form in ("question_yes", "question_wh") and who == "addressee":
        who = "named"  # the listener is the one who does the asked event; the other party is someone else
    goods = rng.choice(GOODS) if event["theme"] else None
    parts = [(event, goods, who)]
    if form == "over":
        parts = parts * 9
    elif coordinated:
        for k in range(1, 2 if form == "coordination2" else 3):
            other = EVENTS[(index + seed + 5 * k) % len(EVENTS)]
            other_goods = rng.choice(GOODS) if other["theme"] else None
            parts.append((other, other_goods, rng.choice(WHO)))
    time_words, time_day, start = rng.choice(TIMES) if single else TIMES[0]
    depth = rng.choice(DEPTHS)
    surface = rng.choice(SURFACES)

    subject = "addressee" if form in ("question_yes", "question_wh") else "speaker"
    wrappers = depth if form == "report" else (depth - 1 if form == "statement" else 0)
    texts = [body(e, goods_text(g, form), who_text(e, w)) for e, g, w in parts]
    if coordinated:
        core = " and ".join("I " + text for text in texts)
    elif wrappers > 0:
        core = prefix(wrappers) + "I " + texts[0]
    else:
        core = LEAD[form].replace("{b}", texts[0])
    if single and time_words != "none":
        core = core + " " + time_words
    final = "?" if form in ("question_yes", "question_wh") else "."
    line = apply_surface(core + final, surface)

    spec = COORD if coordinated else SPECS["report" if wrappers > 0 and form in ("statement", "report") else form]
    events = None
    if form != "over":
        events = []
        for e, g, w in parts:
            if e["concept"] is None:
                continue
            amount = g is not None and g[0] == "price" and e["concept"] in ("Buy", "Sell")
            events.append(event_expect(e, subject if single else "speaker", who_class(e, w), goods_expect(g, form), amount))
        events = events or None
    moves = None
    if single:
        moves = [dict(act=spec["act"], scope=spec["scope"], ops=list(spec["ops"]))]
    unprojectable = any(e["concept"] is None for e, _, _ in parts)
    not_shown = list(NOT_SHOWN)
    if goods is not None and goods[0] == "possessive":
        not_shown.append("possessor of the goods")
    if goods is not None and goods[0] == "count":
        not_shown.append("count of the goods")
    if goods is not None and goods[0] in ("pronoun", "something", "anything", "unknown"):
        not_shown.append("kind of the open role of the goods")
    if unprojectable:
        not_shown.append("roles of an event with no view (owe, pay)")
    if form == "over":
        not_shown.append("reading of an overlong line (typed overflow only)")
    expected = dict(
        verdict=None if form == "over" else (["same"] if single else ["same", "several"]),
        event_count=len(parts) if form == "over" else None,
        moves=moves,
        events=events,
        neg=spec["neg"],
        time=None if time_day is None or not single else
        ({"before_start": True} if time_day == "before" else {"day": time_day}),
        may_act=spec["may_act"],
        state=spec["state"],
        overflow=form == "over",
        unprojectable=unprojectable,
        not_shown=not_shown,
    )
    depth_used = depth if form in ("statement", "report") else 1
    effective_who = "fixed" if event["key"] == "go" else ("none" if event["role"] is None or who == "none" else who)
    dims = dict(event=event["key"], who=effective_who, form=form,
                goods=("asked" if form == "question_wh" else goods[0]) if goods else "n/a",
                surface=surface, depth=depth_used, time=time_words, length=length, pair="none")
    setup = ["/seed %d" % WORLD_SEED, "/profile full", "/time %s" % start, "/cast keeper"]
    base_id = "s%d-%05d" % (seed, index)
    base = dict(set=SET, id=base_id, seed=seed, index=index, pair=None, relation=None, setup=setup,
                line=line, expected=expected, dims=dims)
    out = [base]

    # One variant per base where a sentence of the same form has one: the people exchanged (a statement to
    # you), the converse event (buy and sell), or the same line with please added.
    variant = None
    if single and form == "statement" and wrappers == 0 and time_words == "none" and surface == "plain" and who == "addressee":
        goods_words = goods_text(goods, form)
        if event["converse"] and goods is not None:
            conv = EVENT_BY_KEY[event["converse"]]
            vline = " ".join(part for part in ["You", conv["base"], goods_words, conv["prep"], "me"] if part) + "."
            vexp = dict(verdict=["same"], verdict_not=None, moves=[dict(act="Assert", scope="Direct", ops=[])],
                        events=[event_expect(conv, "addressee", "speaker", goods[2], False)],
                        neg=False, time=None, may_act=None, state=None, overflow=False, unprojectable=False,
                        not_shown=list(NOT_SHOWN))
            variant = ("converse", vline, vexp)
        elif event["swap"]:
            vline = " ".join(part for part in ["You", event["base"], goods_words, event["prep"], "me"] if part) + "."
            vexp = dict(verdict=["same"], verdict_not=None, moves=[dict(act="Assert", scope="Direct", ops=[])],
                        events=[event_expect(event, "addressee", "speaker", goods_expect(goods, form), False)],
                        neg=False, time=None, may_act=None, state=None, overflow=False, unprojectable=False,
                        not_shown=list(NOT_SHOWN))
            variant = ("swap", vline, vexp)
    if variant is None and single:
        core_line = line[:-1] if line[-1] in ".?" else line
        mark = line[-1] if line[-1] in ".?" else "."
        variant = ("same", core_line + ", please" + mark, copy.deepcopy(expected))
    if variant is not None:
        relation, vline, vexp = variant
        vdims = dict(dims, pair=relation, surface="plain" if relation != "same" else surface)
        out.append(dict(set=SET, id=base_id + "p", seed=seed, index=index, pair=base_id, relation=relation,
                        setup=setup, line=vline, expected=vexp, dims=vdims))
    return out


def generate(seed, count):
    records = []
    index = 0
    while len(records) < count:
        records.extend(make_case(seed, index))
        index += 1
    return records[:count]
