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
printed), the count and the possessor of a thing, the roles of owe and pay (no view in languages/en/semantics/families.ron)
and the day of a time word when the reading gives no day on the event. Standard library only.
"""

import argparse
import collections
import importlib.util
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def _sibling(name):
    """Loads a helper module that sits beside this script (`python -I` puts no script folder on the path)."""
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
    return sys.modules[name]


_sibling("generate_cases_make")
from generate_cases_make import (  # noqa: E402
    COORD, DEPTHS, EVENT_BY_KEY, EVENTS, FORMS, GOODS, GOODS_CONCEPTS, LEAD, LENGTHS, NOT_SHOWN, SCOPE_OPS,
    SCOPE_WORDS, SET, SPECS, SURFACES, TIMES, WHO, WORLD_SEED, Refused, apply_surface, body, event_expect,
    generate, goods_expect, goods_text, make_case, prefix, who_class, who_text,
)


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
