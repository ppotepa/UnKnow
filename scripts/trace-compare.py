#!/usr/bin/env python3
"""Compare two outputs of turn-trace.py for the same inputs, turn by turn, by meaning.

    trace-compare.py OLD.jsonl NEW.jsonl [--json OUT] [--table]

Turns are paired by position; a turn with another input, or present on one side only, is
MISSING. The chosen meaning and the reply are read as MCL text (crates/lingua/src/mcl/text.rs),
then normalized: node numbers are renumbered in the order of a visit from n0, roles are sorted,
and text that does not parse is kept raw and reported. Each turn gets the worst class that
applies, checked in this order:

  MISSING   the turn is absent on one side, its input differs, or /why was not read on one side
  EFFECT    deeds, change, counterpart, obligations or open_question differ
  ROLE      the same events with the same participants in other roles (chosen or reply)
  MEANING   another act, event, polarity, time, amount, entity or other part of the MCL text
  RECEIPT   the same meaning, but delivered_parts differ (the part ids are not compared)
  FIELD     another /why field differs (named), or errors differ
  WORDING   only the audible text differs
  SAME      nothing differs

All fields are compared before the audible text. A field that is null on one side only is a
difference; null on both sides is equal.

A row names its worst class and, in its detail, whatever else differs in the same turn.

Exit status: 0 when every turn is SAME or WORDING, every state digest agrees and no engine
stopped; 1 otherwise; 2 for bad use or an unreadable file. Standard library only.
"""

import argparse
import json
from pathlib import Path
import re
import sys


CLASSES = ("MISSING", "EFFECT", "ROLE", "MEANING", "RECEIPT", "FIELD", "WORDING", "SAME")
PASSING = ("SAME", "WORDING")
EFFECT_FIELDS = ("deeds", "change", "counterpart", "obligations", "open_question")
MEANING_FIELDS = ("chosen", "reply")
RECEIPT_FIELDS = ("delivered_parts",)
ROLES = ("agent", "patient", "theme", "recipient", "source", "goal", "place", "time", "instrument",
         "cause", "purpose", "amount", "quality", "topic", "until")
OPS = ("Not", "And", "Or", "If.open", "If.unlikely", "If.counter", "Because", "SoThat", "Before",
       "After", "While", "Says", "Believes", "Knows", "Wants", "AsksWhether", "Rel", "Although",
       "Result", "InCase", "AsIf", "Wishes", "Causes")
CERTAINTIES = ("Sure", "Think", "Heard", "Guess", "DontKnow")
SOURCES = ("Saw", "Did", "Inferred", "Rumour", "None")
TENSES = ("past", "now", "fut")
ASPECTS = ("state", "ong", "done", "hab", "doneong")
MODALITIES = ("may", "can", "must", "should", "intend")
ATTRIBUTE_RANK = {"t": 0, "a": 1, "m": 2, "neg": 3}
IDENT = re.compile(r"[A-Za-z][A-Za-z0-9]*")
SIMPLE_ENTITY = re.compile(r"speaker|addressee|unknown|asked|#\d+|name:\d+|[PLT]\d+")
# The "<part id>:<index> " in front of each part of delivered_parts; the text after it starts with mcl1.
PART_START = re.compile(r"(?:^|(?<=[\s;/]))\d+:\d+ (?=mcl1 )")
TABLE = (("class", 8), ("turn", 4), ("input", 24), ("what", 30), ("old", 40), ("new", 40))


class McLError(ValueError):
    """Text that is not MCL. The caller keeps it raw."""


# ----------------------------------------------------------------- MCL text

def attribute_rank(token):
    return ATTRIBUTE_RANK[token.partition(":")[0]]


def parse_ref(word):
    match = re.fullmatch(r"n(\d+)", word)
    if match is None:
        raise McLError(f"a node reference n<k>, not {word!r}")
    return int(match[1])


def parse_entity(words):
    """A simple entity (one word) or a description: D <concept> [x<n>] [q:<concept>]* [of:n<k>] [given]."""
    if not words:
        raise McLError("an entity")
    if words[0] != "D":
        if len(words) != 1 or not SIMPLE_ENTITY.fullmatch(words[0]):
            raise McLError(f"an entity, not {' '.join(words)!r}")
        return {"simple": words[0]}
    if len(words) < 2 or not IDENT.fullmatch(words[1]):
        raise McLError("a concept after D")
    entity = {"concept": words[1], "count": None, "quals": [], "of": None, "given": False}
    for word in words[2:]:
        if word == "given":
            if entity["given"]:
                raise McLError("given once")
            entity["given"] = True
        elif word.startswith("q:"):
            if not IDENT.fullmatch(word[2:]):
                raise McLError(f"a quality, not {word!r}")
            entity["quals"].append(word)
        elif re.fullmatch(r"x\d+", word):
            if entity["count"] is not None:
                raise McLError("x<n> once")
            entity["count"] = word
        elif word.startswith("of:"):
            if entity["of"] is not None:
                raise McLError("of: once")
            entity["of"] = parse_ref(word[3:])
        else:
            raise McLError(f"a description part, not {word!r}")
    return entity


def parse_event(words):
    """Ev <concept> [<role>:n<k>]* [t:<tense>[@day]] [a:<aspect>] [m:<modality>] [neg]."""
    if not words or not IDENT.fullmatch(words[0]):
        raise McLError("a concept after Ev")
    roles = []
    attrs = []
    seen = set()
    for token in words[1:]:
        if token == "neg":
            key, value = "neg", ""
        else:
            key, colon, value = token.partition(":")
            if not colon:
                raise McLError(f"a role or an attribute, not {token!r}")
        if key in ("t", "a", "m", "neg"):
            if key in seen:
                raise McLError(f"{key} once per event")
            seen.add(key)
            if key == "neg":
                if token != "neg":
                    raise McLError("neg takes no value")
                attrs.append("neg")
            elif key == "t":
                tense, at, day = value.partition("@")
                if tense not in TENSES or (at and not re.fullmatch(r"-?\d+", day)):
                    raise McLError(f"a time, not {value!r}")
                attrs.append(f"t:{value}")
            elif key == "a":
                if value not in ASPECTS:
                    raise McLError(f"an aspect, not {value!r}")
                attrs.append(f"a:{value}")
            else:
                if value not in MODALITIES:
                    raise McLError(f"a modality, not {value!r}")
                attrs.append(f"m:{value}")
        elif key in ROLES:
            roles.append((key, parse_ref(value)))
        else:
            raise McLError(f"a role, not {key!r}")
    attrs.sort(key=attribute_rank)
    return {"kind": "Ev", "concept": words[0], "roles": roles, "attrs": attrs}


def parse_op(words):
    if not words:
        raise McLError("an operator name")
    name = words[0]
    if name not in OPS and not (name.startswith("AsksFor.") and name[len("AsksFor."):] in ROLES):
        raise McLError(f"an operator, not {name!r}")
    return {"kind": "Op", "op": name, "args": [parse_ref(word) for word in words[1:]]}


def parse_node(rest):
    kind, space, body = rest.partition(" ")
    words = body.split(" ") if space else []
    if kind == "Ev":
        return parse_event(words)
    if kind == "Op":
        return parse_op(words)
    if kind == "En":
        return {"kind": "En", "entity": parse_entity(words)}
    if kind in ("Nu", "Nx"):
        pattern = r"\d+c?" if kind == "Nu" else r"\d+\+\d+"
        if len(words) != 1 or not re.fullmatch(pattern, words[0]):
            raise McLError(f"a {kind} value")
        return {"kind": kind, "text": words[0]}
    raise McLError(f"a node kind, not {kind!r}")


def node_refs(node):
    """Every node number a node refers to."""
    if node["kind"] == "Ev":
        return [ref for _, ref in node["roles"]]
    if node["kind"] == "Op":
        return list(node["args"])
    if node["kind"] == "En" and node["entity"].get("of") is not None:
        return [node["entity"]["of"]]
    return []


def visit_refs(node):
    """The order in which a visit from a node follows its references: roles by name, then operands in order."""
    if node["kind"] == "Ev":
        return [ref for _, ref in sorted(node["roles"], key=lambda pair: pair[0])]
    return node_refs(node)


def parse_mcl(text):
    """Read one MCL text into a message: header, nodes in number order, names. Raises McLError."""
    segments = text.split(" | ")
    names = []
    if len(segments) > 1 and segments[-1].startswith("names "):
        names = segments.pop()[len("names "):].split(",")
    head = segments[0].split(" ")
    if len(head) != 6 or head[0] != "mcl1":
        raise McLError("a header mcl1 ACT sp: ad: c: s:")
    _, act, sp, ad, certainty, source = head
    if not IDENT.fullmatch(act):
        raise McLError(f"an act, not {act!r}")
    if not sp.startswith("sp:") or not SIMPLE_ENTITY.fullmatch(sp[3:]):
        raise McLError("sp:<entity>")
    if not ad.startswith("ad:") or not SIMPLE_ENTITY.fullmatch(ad[3:]):
        raise McLError("ad:<entity>")
    if not certainty.startswith("c:") or certainty[2:] not in CERTAINTIES:
        raise McLError("c:<certainty>")
    if not source.startswith("s:"):
        raise McLError("s:<source>")
    source_body = source[2:]
    if source_body.startswith("Told(") and source_body.endswith(")"):
        if not SIMPLE_ENTITY.fullmatch(source_body[5:-1]):
            raise McLError("Told(<entity>)")
    elif source_body not in SOURCES:
        raise McLError(f"a source, not {source_body!r}")
    nodes = {}
    for segment in segments[1:]:
        ident, space, rest = segment.partition(" ")
        if not space or not re.fullmatch(r"n\d+", ident):
            raise McLError(f"a node n<k> <kind>, not {segment[:32]!r}")
        number = int(ident[1:])
        if number > 255 or number in nodes:
            raise McLError("node numbers n0, n1, ... each once")
        nodes[number] = parse_node(rest)
    if not nodes or sorted(nodes) != list(range(len(nodes))):
        raise McLError("node numbers n0, n1, ... each once")
    ordered = [nodes[number] for number in range(len(nodes))]
    for node in ordered:
        for ref in node_refs(node):
            if ref >= len(ordered):
                raise McLError(f"a reference to n{ref}, which does not exist")
    return {"act": act, "sp": sp[3:], "ad": ad[3:], "c": certainty[2:], "s": source_body,
            "nodes": ordered, "names": names}


def render_entity(entity, name):
    if "simple" in entity:
        return [entity["simple"]]
    words = ["D", entity["concept"]]
    if entity["count"] is not None:
        words.append(entity["count"])
    words.extend(entity["quals"])
    if entity["of"] is not None:
        words.append("of:" + name(entity["of"]))
    if entity["given"]:
        words.append("given")
    return words


def render_node(node, name):
    kind = node["kind"]
    if kind == "Ev":
        roles = [f"{role}:{name(ref)}" for role, ref in sorted(node["roles"], key=lambda pair: pair[0])]
        return " ".join(["Ev", node["concept"]] + roles + node["attrs"])
    if kind == "Op":
        return " ".join(["Op", node["op"]] + [name(ref) for ref in node["args"]])
    if kind == "En":
        return " ".join(["En"] + render_entity(node["entity"], name))
    return f"{kind} {node['text']}"


def canonical(message):
    """The message as one text with nodes renumbered in visiting order, roles sorted, names kept."""
    nodes = message["nodes"]
    number = {}
    order = []

    def visit(index):
        if index in number:
            return
        number[index] = len(order)
        order.append(index)
        for ref in visit_refs(nodes[index]):
            visit(ref)

    visit(0)
    for index in range(len(nodes)):
        visit(index)

    def name(ref):
        return f"n{number[ref]}"

    head = f"mcl1 {message['act']} sp:{message['sp']} ad:{message['ad']} c:{message['c']} s:{message['s']}"
    parts = [head] + [f"n{new} {render_node(nodes[old], name)}" for new, old in enumerate(order)]
    text = " | ".join(parts)
    if message["names"]:
        text += " | names " + ",".join(message["names"])
    return text


# ------------------------------------------------------ what differs in MCL

def shallow(message, index):
    """A node without its references: the event, operator or entity it names."""
    node = message["nodes"][index]
    if node["kind"] == "Ev":
        return "Ev " + node["concept"]
    if node["kind"] == "Op":
        return "Op " + node["op"]
    if node["kind"] == "En":
        return "En " + " ".join(render_entity(node["entity"], lambda ref: "_"))
    return f"{node['kind']} {node['text']}"


def ev_nodes(message):
    return [node for node in message["nodes"] if node["kind"] == "Ev"]


def ev_bags(message):
    """Each event as its concept, attributes and the set of its participants, whatever their roles."""
    bags = []
    for node in message["nodes"]:
        if node["kind"] == "Ev":
            participants = tuple(sorted(shallow(message, ref) for _, ref in node["roles"]))
            bags.append((node["concept"], tuple(node["attrs"]), participants))
    return sorted(bags)


def ev_roles(message):
    """Each event with its participants in their roles."""
    roles = []
    for node in message["nodes"]:
        if node["kind"] == "Ev":
            pairs = tuple(sorted((role, shallow(message, ref)) for role, ref in node["roles"]))
            roles.append((node["concept"], tuple(node["attrs"]), pairs))
    return sorted(roles)


def en_bags(message):
    return sorted(shallow(message, index) for index, node in enumerate(message["nodes"]) if node["kind"] == "En")


def amounts(message):
    values = [node["text"] for node in message["nodes"] if node["kind"] in ("Nu", "Nx")]
    values += [node["entity"]["count"] for node in message["nodes"]
               if node["kind"] == "En" and node["entity"].get("count")]
    return sorted(values)


def role_exchange(old, new):
    """True when the same events have the same participants, and only their roles or speaker and addressee differ."""
    if canonical(dict(old, sp=old["ad"], ad=old["sp"])) == canonical(new):
        return True
    if ev_bags(old) != ev_bags(new) or en_bags(old) != en_bags(new):
        return False
    return ev_roles(old) != ev_roles(new)


def meaning_changes(old, new):
    changes = []
    if old["act"] != new["act"]:
        changes.append("act")
    if (old["sp"], old["ad"]) != (new["sp"], new["ad"]):
        changes.append("speaker or addressee")
    if (old["c"], old["s"]) != (new["c"], new["s"]):
        changes.append("certainty or source")
    if sorted(node["concept"] for node in ev_nodes(old)) != sorted(node["concept"] for node in ev_nodes(new)):
        changes.append("event")
    if sorted("neg" in node["attrs"] for node in ev_nodes(old)) != sorted("neg" in node["attrs"] for node in ev_nodes(new)):
        changes.append("polarity")
    old_times = sorted(token for node in ev_nodes(old) for token in node["attrs"] if token.startswith("t:"))
    new_times = sorted(token for node in ev_nodes(new) for token in node["attrs"] if token.startswith("t:"))
    if old_times != new_times:
        changes.append("time")
    if amounts(old) != amounts(new):
        changes.append("amount")
    if en_bags(old) != en_bags(new):
        changes.append("entity")
    old_modal = sorted(token for node in ev_nodes(old) for token in node["attrs"] if token[:2] in ("a:", "m:"))
    new_modal = sorted(token for node in ev_nodes(new) for token in node["attrs"] if token[:2] in ("a:", "m:"))
    if old_modal != new_modal:
        changes.append("aspect or modality")
    return changes or ["structure"]


def meaning_status(old_text, new_text):
    """(kind, reason) for one MCL field: kind is same, role or meaning."""
    if old_text == new_text:
        return "same", ""
    if old_text is None or new_text is None:
        return "meaning", "present on one side only"
    parsed = []
    problems = []
    for label, text in (("old", old_text), ("new", new_text)):
        try:
            parsed.append(parse_mcl(text))
        except McLError as problem:
            parsed.append(None)
            problems.append(f"{label} is kept raw, not MCL ({problem})")
    if problems:
        return "meaning", "; ".join(problems)
    old_message, new_message = parsed
    if canonical(old_message) == canonical(new_message):
        return "same", ""
    if role_exchange(old_message, new_message):
        return "role", "participants exchanged between roles"
    return "meaning", ", ".join(meaning_changes(old_message, new_message))


def delivered_parts(text):
    """The parts in order, each as its canonical MCL text; part ids and separators are not compared."""
    if text is None:
        return None
    if text == "none":
        return []
    starts = list(PART_START.finditer(text))
    if not starts or text[:starts[0].start()].strip(" ;/"):
        return [f"raw:{text}"]
    parts = []
    for index, start in enumerate(starts):
        end = starts[index + 1].start() if index + 1 < len(starts) else len(text)
        body = text[start.end():end].strip(" ;/")
        try:
            parts.append(canonical(parse_mcl(body)))
        except McLError:
            parts.append(f"raw:{body}")
    return parts


# ------------------------------------------------------------- comparison

def verdict(cls, fields, detail):
    return {"cls": cls, "fields": list(fields), "detail": detail}


def classify(old, new):
    """The worst class that applies to two turns with the same input, with the fields that show it."""
    if old["why"] is None or new["why"] is None:
        both_refused = old["why"] is None and new["why"] is None and bool(old["errors"]) and bool(new["errors"])
        if not both_refused:
            sides = [label for label, turn in (("OLD", old), ("NEW", new)) if turn["why"] is None]
            return verdict("MISSING", [], "/why not available on " + " and ".join(sides))
    old_why = old["why"] or {}
    new_why = new["why"] or {}
    status = {name: meaning_status(old_why.get(name), new_why.get(name)) for name in MEANING_FIELDS}
    detail = "; ".join(f"{name}: {reason}" for name, (kind, reason) in status.items() if kind != "same")
    other = [name for name in set(old_why) | set(new_why)
             if name not in EFFECT_FIELDS + MEANING_FIELDS + RECEIPT_FIELDS]
    fields = sorted(name for name in other if old_why.get(name) != new_why.get(name))
    if old["errors"] != new["errors"]:
        fields.append("errors")
    # A worse class never hides the rest of what changed in the same turn.
    also = "; ".join(part for part in (detail, "fields: " + ", ".join(fields) if fields else "") if part)
    effect = [name for name in EFFECT_FIELDS if old_why.get(name) != new_why.get(name)]
    if effect:
        return verdict("EFFECT", effect, ", ".join(effect) + (f" (also {also})" if also else ""))
    roles = [name for name in MEANING_FIELDS if status[name][0] == "role"]
    if roles:
        return verdict("ROLE", roles, detail)
    meaning = [name for name in MEANING_FIELDS if status[name][0] == "meaning"]
    if meaning:
        return verdict("MEANING", meaning, detail)
    if delivered_parts(old_why.get("delivered_parts")) != delivered_parts(new_why.get("delivered_parts")):
        return verdict("RECEIPT", list(RECEIPT_FIELDS), ", ".join(RECEIPT_FIELDS) + (f" (also {also})" if also else ""))
    if fields:
        return verdict("FIELD", fields, "")
    if old["audible"] != new["audible"]:
        return verdict("WORDING", ["audible"], "")
    return verdict("SAME", [], "")


def shown(turn, fields):
    """The values of the fields that show a class, for one side of a row."""
    if turn is None:
        return "(missing)"
    if not fields:
        return "present"
    why = turn["why"] or {}
    items = []
    for name in fields:
        if name == "errors":
            items.append("errors=" + ("; ".join(turn["errors"]) or "none"))
        elif name == "audible":
            lines = " / ".join(f"{line['speaker']}: {line['text']}" for line in turn["audible"])
            items.append("audible=" + (lines or "(silence)"))
        else:
            items.append(f"{name}={why.get(name)}")
    return " ; ".join(items)


def make_row(number, text, result, old, new):
    return {
        "turn": number,
        "input": text,
        "class": result["cls"],
        "fields": result["fields"],
        "detail": result["detail"],
        "old": shown(old, result["fields"]),
        "new": shown(new, result["fields"]),
        "old_turn": old,
        "new_turn": new,
    }


def compare_pair(number, old, new):
    if old is None or new is None:
        side = "OLD" if old is None else "NEW"
        text = (new or old)["input"]
        return make_row(number, text, verdict("MISSING", [], f"turn missing on {side}"), old, new)
    if old["input"] != new["input"]:
        detail = f"input differs: new input {new['input']!r}"
        return make_row(number, old["input"], verdict("MISSING", [], detail), old, new)
    return make_row(number, old["input"], classify(old, new), old, new)


def load_records(text, label):
    records = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError as problem:
            raise ValueError(f"{label} line {number}: not JSON ({problem.msg})") from problem
        if not isinstance(record, dict):
            raise ValueError(f"{label} line {number}: not an object")
        records.append(record)
    return records


def split_records(records, label):
    turns, digests, errors = [], [], []
    for record in records:
        if "turn" in record:
            missing = [key for key in ("input", "audible", "errors", "why") if key not in record]
            if missing:
                raise ValueError(f"{label}: a turn without {', '.join(missing)}")
            turns.append(record)
        elif "digest" in record:
            digests.append(record)
        elif "error" in record:
            errors.append(str(record["error"]))
        else:
            raise ValueError(f"{label}: a record that is neither a turn, a digest nor an error")
    return turns, digests, errors


def digest_status(old_digests, new_digests):
    keys = ("tick", "world_hash", "town_hash")
    status = [dict(phase=old.get("digest"), same=all(old.get(key) == new.get(key) for key in keys))
              for old, new in zip(old_digests, new_digests)]
    if len(old_digests) != len(new_digests):
        status.append(dict(phase="(count)", same=False))
    return status


def compare_traces(old_text, new_text):
    """Compare two turn-trace outputs. Pure: no file is read here. Raises ValueError for an unreadable record."""
    old_turns, old_digests, old_errors = split_records(load_records(old_text, "OLD"), "OLD")
    new_turns, new_digests, new_errors = split_records(load_records(new_text, "NEW"), "NEW")
    rows = []
    for position in range(max(len(old_turns), len(new_turns))):
        old = old_turns[position] if position < len(old_turns) else None
        new = new_turns[position] if position < len(new_turns) else None
        rows.append(compare_pair(position + 1, old, new))
    counts = {name: 0 for name in CLASSES}
    for row in rows:
        counts[row["class"]] += 1
    digests = digest_status(old_digests, new_digests)
    # A state that differs with no word of it in a reply is still a difference.
    clean = (bool(rows) and all(row["class"] in PASSING for row in rows) and not old_errors and not new_errors
             and all(digest["same"] for digest in digests))
    return {
        "exit": 0 if clean else 1,
        "turns": [len(old_turns), len(new_turns)],
        "counts": counts,
        "rows": rows,
        "engine_errors": {"old": old_errors, "new": new_errors},
        "digests": digests,
    }


# ----------------------------------------------------------------- output

def severity_order(rows):
    """The turns that are not SAME, the worst class first, then in turn order."""
    changed = [row for row in rows if row["class"] != "SAME"]
    return sorted(changed, key=lambda row: (CLASSES.index(row["class"]), row["turn"]))


def fit(text, width):
    text = str(text)
    return text if len(text) <= width else text[:width - 3] + "..."


def summary_lines(report):
    lines = [
        f"turns: {report['turns'][0]} old, {report['turns'][1]} new",
        "counts: " + " ".join(f"{name} {report['counts'][name]}" for name in CLASSES),
    ]
    for side in ("old", "new"):
        for problem in report["engine_errors"][side]:
            lines.append(f"{side.upper()} engine stopped: {problem}")
    for digest in report["digests"]:
        lines.append(f"digest {digest['phase']}: {'same' if digest['same'] else 'different'}")
    return lines


def format_lines(report):
    lines = summary_lines(report)
    for row in severity_order(report["rows"]):
        what = row["detail"] or ", ".join(row["fields"])
        lines.append(f"{row['class']} turn {row['turn']} {row['input']!r}: {what} | old: {row['old']} | new: {row['new']}")
    return lines


def format_table(report):
    lines = summary_lines(report)
    lines.append(" | ".join(name.ljust(width) for name, width in TABLE))
    for row in severity_order(report["rows"]):
        what = row["detail"] or ", ".join(row["fields"])
        cells = [row["class"], row["turn"], row["input"], what, row["old"], row["new"]]
        lines.append(" | ".join(fit(cell, width).ljust(width) for cell, (_, width) in zip(cells, TABLE)).rstrip())
    return lines


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("old", type=Path, help="the turn-trace output before the change")
    parser.add_argument("new", type=Path, help="the turn-trace output after the change")
    parser.add_argument("--json", type=Path, metavar="OUT", help="also write the whole comparison as JSON")
    parser.add_argument("--table", action="store_true", help="a short table instead of lines")
    args = parser.parse_args(argv)
    try:
        old_text = args.old.read_text(encoding="utf-8")
        new_text = args.new.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as problem:
        print(f"trace-compare: cannot read: {problem}", file=sys.stderr)
        return 2
    try:
        report = compare_traces(old_text, new_text)
    except ValueError as problem:
        print(f"trace-compare: {problem}", file=sys.stderr)
        return 2
    sys.stdout.reconfigure(encoding="utf-8")
    print("\n".join(format_table(report) if args.table else format_lines(report)))
    if args.json:
        try:
            args.json.write_text(json.dumps(report, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
                                 encoding="utf-8")
        except OSError as problem:
            print(f"trace-compare: cannot write: {problem}", file=sys.stderr)
            return 2
    return report["exit"]


if __name__ == "__main__":
    raise SystemExit(main())
