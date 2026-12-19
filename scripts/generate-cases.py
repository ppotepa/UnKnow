#!/usr/bin/env python3
"""Generate dialogue cases whose answers are known before any run, and check a trace against them.

    generate-cases.py generate --seed N --count M --out FILE
    generate-cases.py check CASES TRACE

`generate` writes M JSON lines, one case each; the same seed and count give the same bytes. A case:

    set       "generated"; `check` refuses a file whose records say anything else (the sealed set stays apart)
    id        s<seed>-<index>, with "p" added for a variant
    pair      the id of the case a variant varies, else null
    relation  null, "same" (a please or a final mark added), "swap" (the two people exchange places)
              or "converse" (buy and sell, borrow and lend)
    setup     the serve commands that set the lab, for turn-trace.py --setup: the world seed, the profile,
              the start clock and the listener cast as keeper
    line      the input
    dims      the value of each dimension of the case
    expected  the oracle: what must hold of the reading, built from how the line was made, never from a run

The dimensions are event (with the other party), form, goods, surface, depth, time, length and pair. The event
and the form cycle with the index and the seed; the rest is drawn from random.Random(seed * 1000003 + index).

`check CASES TRACE` takes the trace turn-trace.py writes for the lines, run in the order of CASES; each line is
matched by its input. It prints one row for each broken assertion (case, assertion, expected, actual), then a
count of broken rows for each dimension value. Exit status: 0 every assertion held, 1 an assertion broke or a
record is missing or refused by the engine, 2 bad use or a refused file.

Not stated, because /why does not show it: the scope field (only the operators Says, AsksWhether and If.*
show it), the kind of an open role (indefinite, anaphor, unknown, missing), may_act (the reader's can_act is not
printed), the count and the possessor of a thing, the roles of owe and pay (no view in languages/en/families.txt)
and the day of a time word when the reading gives no day on the event. Standard library only.
"""

import argparse
import collections
import copy
import importlib.util
import json
import random
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SET = "generated"
WORLD_SEED = 1  # the lab's world seed, as the dialogue controls use it

# Events: the MCL view of each (languages/en/families.txt). `prep` joins the other party, `role` is the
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
    # No view in families.txt: the roles are not projectable, so only the form and the state are asserted.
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


# ----------------------------------------------------------------------------- check

def load_mcl():
    """trace-compare.py beside this file, for its MCL reader (parse_mcl, McLError)."""
    spec = importlib.util.spec_from_file_location("trace_compare", HERE / "trace-compare.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read_cases(path):
    cases = []
    for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not raw.strip():
            continue
        try:
            record = json.loads(raw)
        except ValueError as problem:
            raise Refused(f"{path}: line {number} is not JSON: {problem}")
        if record.get("set") != SET:
            raise Refused(f"{path}: line {number} says set {record.get('set')!r}, not {SET!r}; refused")
        cases.append(record)
    return cases


def read_trace(path):
    """The turn records (keyed by input in order) and the engine's error texts."""
    turns, engine = [], []
    for raw in path.read_text(encoding="utf-8").splitlines():
        if not raw.strip():
            continue
        record = json.loads(raw)
        if "error" in record:
            engine.append(record["error"])
        elif "turn" in record:
            turns.append(record)
    return turns, engine


def read_turns(why, tc):
    """The verdict and the moves of the turn as /why shows it: `verdict: move // move`, each move MCL."""
    text = why.get("turns")
    if not text or text == "none":
        raise ValueError("the turns field is absent")
    verdict, sep, body_text = text.partition(": ")
    if not sep:
        raise ValueError("the turns field has no verdict")
    if not body_text:
        return verdict, []
    return verdict, [tc.parse_mcl(part) for part in body_text.split(" // ")]


def view_of(message, ref):
    node = message["nodes"][ref]
    if node["kind"] != "En":
        return dict(kind="event", value="event", concept=None, count=None, quals=[])
    entity = node["entity"]
    if "simple" in entity:
        value = entity["simple"]
        if value not in ("speaker", "addressee", "unknown", "asked"):
            value = "named"  # an id: a name, a person or a number of a person
        return dict(kind="simple", value=value, concept=None, count=None, quals=[])
    return dict(kind="desc", value="D:" + entity["concept"], concept=entity["concept"],
                count=entity["count"], quals=entity["quals"])


def label(view):
    return None if view is None else view["value"]


def events_of(moves):
    found = []
    for move_index, message in enumerate(moves):
        for node in message["nodes"]:
            if node["kind"] == "Ev":
                roles = {role: view_of(message, ref) for role, ref in node["roles"]}
                found.append(dict(move=move_index, concept=node["concept"], roles=roles, attrs=node["attrs"]))
    return found


def ops_of(message):
    return {node["op"] for node in message["nodes"] if node["kind"] == "Op"}


def fits(want, view):
    if want == "any":
        return view is not None
    if view is None:
        return False
    if want in ("speaker", "addressee", "asked", "unknown"):
        return view["kind"] == "simple" and view["value"] == want
    if want == "named":
        return view["kind"] == "simple" and view["value"] == "named" or (
            view["kind"] == "desc" and view["concept"] not in GOODS_CONCEPTS)
    if want == "description":
        return view["kind"] == "desc" and view["count"] is None and not view["quals"]
    return view["kind"] == "desc" and view["concept"] == want


def check_event(want, events):
    found = [e for e in events if e["concept"] == want["concept"]]
    if not found:
        seen = ", ".join(sorted({e["concept"] for e in events})) or "none"
        return [(f"event {want['concept']} present", want["concept"], seen)]
    best = None
    for e in found:
        missed = [(role, value) for role, value in want["roles"].items() if not fits(value, e["roles"].get(role))]
        if best is None or len(missed) < len(best[1]):
            best = (e, missed)
    rows = []
    for role, value in best[1]:
        rows.append((f"event {want['concept']} role {role}", value, label(best[0]["roles"].get(role)) or "absent"))
    return rows


def check_moves(want_moves, moves):
    if len(moves) != len(want_moves):
        return [("moves", str(len(want_moves)), str(len(moves)))]
    rows = []
    for index, (want, message) in enumerate(zip(want_moves, moves)):
        if want["act"] is not None and message["act"] != want["act"]:
            rows.append((f"move {index} act", want["act"], message["act"]))
        ops = ops_of(message)
        for op in want["ops"]:
            if op not in ops:
                rows.append((f"move {index} operator {op}", op, ",".join(sorted(ops)) or "none"))
        if want["scope"] == "Direct":
            wrong = sorted(ops & SCOPE_OPS)
            if wrong:
                rows.append((f"move {index} scope Direct", "no Says, AsksWhether or If", ",".join(wrong)))
    return rows


def check_time(want, events):
    days = []
    for e in events:
        for attr in e["attrs"]:
            match = re.search(r"@(-?\d+)$", attr) if attr.startswith("t:") else None
            if match:
                days.append(int(match[1]))
    if want.get("before_start"):
        early = [d for d in days if d >= 0]
        return [("time before the world began", "no day at or after 0", ",".join(map(str, early)))] if early else []
    if not days or want["day"] in days:
        return []  # no day shown on the event: not stated, not broken
    return [("time day", str(want["day"]), ",".join(map(str, sorted(set(days)))))]


def check_state(why):
    rows = []
    for field in ("deeds", "change", "obligations"):
        value = why.get(field)
        if value not in (None, "none", "unobserved"):
            rows.append((f"no {field} after a line that may not act", "none", str(value)))
    return rows


def check_case(case, record, tc):
    """Rows (assertion, expected, actual) that broke for one case, and the reading they were checked on."""
    exp = case["expected"]
    why = record.get("why")
    if not why:
        return [("why", "/why read", "not read")], None
    try:
        verdict, moves = read_turns(why, tc)
    except ValueError as problem:
        return [("turns", "the turns field as MCL", str(problem))], None
    events = events_of(moves)
    read = dict(verdict=verdict, events=events)
    rows = []
    if exp["overflow"]:
        # A reader that cuts the line short says so; one that reads it whole must show every event.
        if verdict == "same" and len(events) < (exp.get("event_count") or 0):
            rows.append(("events of the whole line (typed overflow)", str(exp.get("event_count")), str(len(events))))
    elif verdict not in exp["verdict"]:
        rows.append(("verdict", "|".join(exp["verdict"]), verdict))
    if exp["moves"] is not None:
        rows.extend(check_moves(exp["moves"], moves))
    for want in exp["events"] or []:
        rows.extend(check_event(want, events))
    if exp["neg"] and not any("neg" in e["attrs"] for e in events):
        rows.append(("negation", "neg on the event", "none"))
    if exp["time"]:
        rows.extend(check_time(exp["time"], events))
    if exp["state"]:
        rows.extend(check_state(why))
    return rows, read


def other_key(roles):
    return next((key for key in roles if key not in ("agent", "theme", "amount")), None)


def check_pair(case, base_expected, base_read, var_read):
    relation = case["relation"]
    if relation == "same":
        same = base_read["verdict"] == var_read["verdict"] and sorted(
            (e["concept"], sorted((r, label(v)) for r, v in e["roles"].items())) for e in base_read["events"]) == sorted(
            (e["concept"], sorted((r, label(v)) for r, v in e["roles"].items())) for e in var_read["events"])
        return [] if same else [("pair same reading", base_read["verdict"], var_read["verdict"])]
    if not base_read["events"] or not var_read["events"]:
        return [("pair both readings have an event", "yes", "no")]
    b, v = base_read["events"][0], var_read["events"][0]
    b_other = other_key(base_expected["events"][0]["roles"])
    v_other = other_key(case["expected"]["events"][0]["roles"])
    rows = []
    if label(b["roles"].get("agent")) != label(v["roles"].get(v_other)):
        rows.append((f"pair {relation}: agent of the base is the other of the variant",
                     label(b["roles"].get("agent")), label(v["roles"].get(v_other))))
    if label(b["roles"].get(b_other)) != label(v["roles"].get("agent")):
        rows.append((f"pair {relation}: other of the base is the agent of the variant",
                     label(b["roles"].get(b_other)), label(v["roles"].get("agent"))))
    if label(b["roles"].get("theme")) != label(v["roles"].get("theme")):
        rows.append((f"pair {relation}: theme", label(b["roles"].get("theme")), label(v["roles"].get("theme"))))
    return rows


def check(cases_path, trace_path):
    cases = read_cases(cases_path)
    tc = load_mcl()
    turns, engine = read_trace(trace_path)
    queues = collections.defaultdict(collections.deque)
    for record in turns:
        queues[record.get("input")].append(record)
    by_id = {case["id"]: case for case in cases}
    reads = {}
    broken = []
    assertions = 0
    for case in cases:
        queue = queues.get(case["line"])
        if not queue:
            broken.append((case, "trace record", "a trace record for this line", "none"))
            continue
        record = queue.popleft()
        if record.get("errors"):
            broken.append((case, "accepted", "the line is not refused", "; ".join(record["errors"])))
            continue
        assertions += 3 + len(case["expected"]["events"] or []) + len(case["expected"]["moves"] or [])
        try:
            rows, read = check_case(case, record, tc)
        except (KeyError, IndexError, TypeError) as problem:
            rows, read = [("reading", "the turn as MCL", repr(problem))], None
        for row in rows:
            broken.append((case,) + row)
        if read is not None:
            reads[case["id"]] = read
    for case in cases:
        if case["pair"] is None or case["pair"] not in reads or case["id"] not in reads:
            continue
        base = by_id.get(case["pair"])
        if base is None:
            continue
        assertions += 1
        for row in check_pair(case, base["expected"], reads[base["id"]], reads[case["id"]]):
            broken.append((case,) + row)
    for message in engine:
        broken.append((None, "engine", "the engine ran to the end", message))

    for case, assertion, expected, actual in broken:
        cid = case["id"] if case else "-"
        print(f"{cid}\t{assertion}\t{expected}\t{actual}")
    counts = collections.Counter()
    for case, _, _, _ in broken:
        if case is None:
            continue
        for key in ("event", "who", "form", "goods", "surface", "depth", "time", "length", "pair"):
            counts[(key, str(case["dims"].get(key)))] += 1
    print(f"cases {len(cases)}, assertions {assertions}, broken {len(broken)}")
    for (key, value), n in sorted(counts.items()):
        print(f"  {key} {value}: {n}")
    return 1 if broken else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Generate cases with known answers, and check a trace against them.")
    commands = parser.add_subparsers(dest="command", required=True)
    gen = commands.add_parser("generate", help="write cases as JSON lines")
    gen.add_argument("--seed", type=int, required=True)
    gen.add_argument("--count", type=int, required=True, help="records to write (variants count)")
    gen.add_argument("--out", type=Path, required=True)
    chk = commands.add_parser("check", help="check a turn-trace.py output against a cases file")
    chk.add_argument("cases", type=Path)
    chk.add_argument("trace", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "generate":
            if args.seed < 0 or args.count < 1:
                parser.error("--seed must be 0 or more and --count 1 or more")
            records = generate(args.seed, args.count)
            with args.out.open("w", encoding="utf-8", newline="\n") as handle:
                for record in records:
                    handle.write(json.dumps(record, sort_keys=True, ensure_ascii=False) + "\n")
            return 0
        sys.stdout.reconfigure(encoding="utf-8")
        return check(args.cases, args.trace)
    except Refused as problem:
        print(f"refused: {problem}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
