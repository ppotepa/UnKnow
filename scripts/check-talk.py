#!/usr/bin/env python3
"""Replay fixed conversations through the real chat lab. See docs/lingua.md 20.13.

Use a new --out directory per run. A clean mechanical check still needs a reading
of replies.txt in context. /parse and /why are read-only diagnostic commands.
--suite exchange replays docs/dialogs/exchange-controls.txt (the exchange questions of
brief section 10), where a scenario may set its own seed and clock time. Its state lines
(hunger, mood, knows, wait, coins, believe, place) are chat-lab commands said before the
line that follows them, and `silence` says that the next line must get no answer.
A `#` line with a misspelled directive word and a turn index is an error, not a comment.
`--lint-attrs` lists the mcl directives that name no polarity or no tense; it changes no verdict.
"""

import argparse
import concurrent.futures
import csv
import difflib
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import time

FIXTURE = Path(__file__).resolve().parents[1] / "docs/dialogs/conversations-50.txt"
COMPLEX = FIXTURE.with_name("complex-50.txt")
EXCHANGE = FIXTURE.with_name("exchange-controls.txt")
EXCHANGE_HEADER = "suite exchange-controls"
EFFECTS = ("change", "counterpart", "obligations")
TRACE_CHECKS = ("reader", "delivered_parts", "open_question", "deeds")
CHECK_KINDS = ("projection", "mcl", "expect", "reject", "speaker", "chosen", "decision", "graph", "composition", "earlier", "basis", *TRACE_CHECKS, *EFFECTS)
STATE_LINES = ("hunger", "mood", "knows", "wait", "coins", "believe", "place")


def _compiled(pattern, case_id, kind, line_number):
    try:
        return re.compile(pattern, re.I)
    except re.error as error:
        raise ValueError(f"line {line_number}: invalid {kind} pattern in {case_id}: {error}") from error


def _state_command(key, value, line_number):
    """The chat-lab command of a state line of the exchange suite, said before the line that follows it."""
    fail = ValueError(f"line {line_number}: invalid {key} line {value!r}")
    if key == "hunger" and re.fullmatch(r"\d{1,3}", value) and int(value) <= 100:
        return f"/hunger {value}"
    if key == "mood":
        pairs = value.split()
        if pairs and all(re.fullmatch(r"(?:anxiety|irritability|suspicion)=\d{1,3}", p) and int(p.partition("=")[2]) <= 100 for p in pairs):
            return "/mood " + " ".join(pairs)
        raise fail
    if key == "knows":
        found = re.fullmatch(r'"([^"]+)"(?: from ([\w-]+))?', value)
        if found:
            return f'/knows "{found[1]}"' + (f" from {found[2]}" if found[2] else "")
        raise fail
    if key == "wait" and re.fullmatch(r"(?:\d+[smhd]|next day)", value):
        return f"/wait {value}"
    if key == "coins" and re.fullmatch(r"\d{1,6}", value) and int(value) <= 100000:
        return f"/coins {value}"
    if key == "believe":
        found = re.fullmatch(r"([A-Za-z]+) (\d{1,5})", value)
        if found and int(found[2]) <= 65535:
            return f"/believe {found[1]} {found[2]}"
        raise fail
    if key == "place" and re.fullmatch(r"[\w-]+", value):
        return f"/place {value}"
    raise fail


def _directive_parts(value):
    """Word, turn index and pattern of a `#` line, split on any run of blanks; the pattern is kept as it is."""
    return (re.split(r"\s+", value.strip(), 2) + ["", ""])[:3]


def cases(text, *, complex_inputs=False, exchange=False):
    """Accept only the scenario subset that maps one to one to chat commands.

    The exchange suite has its own header, may give a seed or a clock time to a scenario,
    takes one to ten turns, and asks for wording only where a turn has an expect line.
    """
    if exchange and complex_inputs:
        raise ValueError("the exchange suite is not a complex-input suite")
    found = {}
    case = None
    headed = not exchange
    silent_next = False
    for line_number, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if exchange and line.startswith("suite"):
            if line != EXCHANGE_HEADER or headed or case is not None:
                raise ValueError(f"line {line_number}: the exchange suite needs the header {EXCHANGE_HEADER!r} once, before its scenarios")
            headed = True
            continue
        if not line or (not exchange and line in ("suite complex-50" if complex_inputs else "suite conversations-50",
                                                   "seed 1", "time 10:00", "profile full")):
            continue
        key, _, value = re.sub(r"^#\s+", "# ", line).partition(" ")
        if key == "scenario" and exchange and not headed:
            raise ValueError(f"line {line_number}: the exchange suite needs the header {EXCHANGE_HEADER!r} first")
        if key == "scenario" and re.fullmatch(r"[a-z]\d\d[a-z]?", value) and value not in found:
            if silent_next:
                raise ValueError(f"line {line_number}: silence needs a line before the next scenario")
            case = found[value] = dict(id=value, lines=[], commands=[], checks={}, distinct=set(), bystanders=[],
                                       seed=None, time=None, steps=[])
        elif key == "#" and value.startswith("distinct "):
            if case is None:
                raise ValueError(f"line {line_number}: distinct directive before a scenario")
            try:
                case["distinct"].update(int(i) for i in value.split()[1:])
            except ValueError as error:
                raise ValueError(f"line {line_number}: invalid distinct turn in {case['id']}") from error
        elif key == "#" and value.startswith("goal "):
            if case is None:
                raise ValueError(f"line {line_number}: goal directive before a scenario")
            case["goal"] = value[5:]
        elif key == "#":
            directive, index, pattern = _directive_parts(value)
            if directive not in CHECK_KINDS:
                # A first word near a check kind followed by a turn index is a misspelled directive: an error.
                near = difflib.get_close_matches(directive, CHECK_KINDS, n=1, cutoff=0.75) if re.fullmatch(r"\d+", index) else []
                if near and near[0] != directive and directive.islower():
                    raise ValueError(f"line {line_number}: unknown directive `{directive}`; did you mean `{near[0]}`?")
                continue
            if case is None:
                raise ValueError(f"line {line_number}: {directive} directive before a scenario")
            if not pattern.strip():
                raise ValueError(f"line {line_number}: {directive} needs a turn index and pattern")
            try:
                i = int(index)
            except ValueError as error:
                raise ValueError(f"line {line_number}: invalid {directive} turn index {index!r}") from error
            if directive in EFFECTS:
                if any(kind == directive for kind, _ in case["checks"].get(i, ())):
                    raise ValueError(f"duplicate {directive} at line {line_number}")
                pattern = re.escape(pattern)
            if directive == "projection" and pattern not in BUY_PROJECTIONS:
                raise ValueError(f"line {line_number}: unknown expected projection {pattern!r}")
            if directive == "mcl":
                try:
                    compiled = Mcl(pattern.strip())
                except ValueError as error:
                    raise ValueError(f"line {line_number}: invalid mcl spec in {case['id']}: {error}") from error
            else:
                compiled = _compiled(pattern, case["id"], directive, line_number)
            case["checks"].setdefault(i, []).append((directive, compiled))
        elif exchange and key in ("seed", "time") and case is not None:
            if case[key] is not None:
                raise ValueError(f"line {line_number}: a second {key} in {case['id']}")
            if key == "seed" and re.fullmatch(r"\d{1,9}", value):
                case[key] = int(value)
            elif key == "time" and re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", value):
                case[key] = value
            else:
                raise ValueError(f"line {line_number}: invalid {key} {value!r}")
        elif key == "resident" and value.startswith("role "):
            case["role"] = value[5:]
        elif key == "bystander" and not complex_inputs and re.fullmatch(r"[\w-]+ at (?:[1-9]|10)", value):
            case["bystanders"].append(value)
        elif key == "silence" and exchange and case is not None and not value:
            if silent_next:
                raise ValueError(f"line {line_number}: silence twice before one line in {case['id']}")
            silent_next = True
        elif key in STATE_LINES and exchange and case is not None:
            case["steps"].append(("state", _state_command(key, value, line_number), None, False))
        elif key in {"say", "whisper", "say-to"} and case is not None and (key == "say" or not complex_inputs):
            name, _, line = value.partition(" ") if key == "say-to" else ("", "", value)
            if not line or line.startswith("/") or (key == "say-to" and not re.fullmatch(r"[\w'-]+", name)):
                raise ValueError(f"line {line_number}: invalid spoken turn")
            if key == "say-to":
                command = f"/to {name} {line}"
            elif key == "whisper":
                command = f"/whisper {line}"
            else:
                command = line
            case["lines"].append(line)
            case["commands"].append(command)
            case["steps"].append(("turn", command, line, silent_next))
            silent_next = False
        else:
            raise ValueError(f"unrecognised or duplicate fixture line {line!r}")
    if silent_next:
        raise ValueError("silence needs a line after it")
    if not headed:
        raise ValueError(f"the exchange suite needs the header {EXCHANGE_HEADER!r}")
    unique = {tuple(c["lines"]) for c in found.values()}
    if exchange:
        # Exchange controls deliberately repeat the same question after changing
        # inventory, hunger, audience or time. Compare the full input scenario.
        scenarios = {(c["seed"], c["time"], c.get("role"), tuple(c["bystanders"]), tuple(c["steps"]))
                     for c in found.values()}
        if not found or len(scenarios) != len(found):
            raise ValueError("the exchange suite needs one or more distinct scenarios")
    elif len(found) != 50 or len(unique) != 50:
        raise ValueError("the suite needs fifty distinct scenarios")
    for c in found.values():
        n = len(c["lines"])
        valid_turns = set(range(1, n + 1))
        check_turns = set(c["checks"])
        expect_turns = {i for i, directives in c["checks"].items()
                        if any(kind == "expect" for kind, _ in directives)}
        if exchange:
            length_ok = 1 <= n <= 10
        else:
            length_ok = n == 1 if complex_inputs else 5 <= n <= 10
        # The other suites expect wording on every turn; here wording is asked for only where it is demanded.
        expects_ok = exchange or expect_turns == valid_turns
        if (not (length_ok and expects_ok and c.get("goal") and c.get("role"))
                or not check_turns <= valid_turns or not c["distinct"] <= valid_turns):
            raise ValueError(f"bad case {c['id']}")
        if c["steps"][-1][0] != "turn":
            raise ValueError(f"bad case {c['id']}: a state line needs a line after it")
        for i in range(1, n + 1):
            directives = c["checks"].setdefault(i, [])
            for effect in EFFECTS:
                if not any(k == effect for k, _ in directives):
                    directives.append((effect, re.compile("none")))
    return found


def setup_lines(case):
    """The scene commands said before the first line: a seed and a clock time when the case gives them."""
    head = []
    if case.get("seed") is not None:
        head.append(f"/seed {case['seed']}")
    if case.get("time"):
        head.append(f"/time {case['time']}")
    return [*head, f"/cast {case['role']}", *(f"/add {who}" for who in case["bystanders"])]


def _mcl_trace(value):
    return bool(value and re.match(r"^mcl\d+\s+\w+(?:\([^)]*\))?\s+sp:", value.strip(), re.I))


BUY_PROJECTIONS = {
    "addressee-wants-to-buy-unspecified": ("addressee", "Thing"),
    "addressee-wants-speaker-to-buy-grain": ("speaker", "Grain"),
}


def buying_desire(message, projection):
    """Follow both the desire holder and the controlled purchase agent."""
    expected_buyer, expected_goods = BUY_PROJECTIONS[projection]
    header, *records = message.split(" | ")
    if header != "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None":
        return False
    nodes = {}
    for record in records:
        words = record.split()
        if not words:
            return False
        identifier, *fields = words
        if not re.fullmatch(r"n[0-9]+", identifier) or identifier in nodes:
            return False
        nodes[identifier] = fields
    root = nodes.get("n0", [])
    if len(root) != 4 or root[:2] != ["Op", "Wants"]:
        return False
    holder, event = root[2:]
    buy = nodes.get(event, [])
    if nodes.get(holder) != ["En", "addressee"] or len(buy) != 4 or buy[:2] != ["Ev", "Buy"]:
        return False
    roles = dict(field.split(":", 1) for field in buy[2:] if ":" in field)
    if roles.keys() != {"agent", "theme"}:
        return False
    buyer, goods = roles["agent"], roles["theme"]
    return (nodes.get(buyer) == ["En", expected_buyer] and nodes.get(goods) == ["En", "D", expected_goods]
            and set(nodes) == {"n0", holder, event, buyer, goods})


_NODE_ID = re.compile(r"n[0-9]+")
_TOKEN = re.compile(r"\s*(\$\w+|[+-][A-Za-z]\w*|\d+|[A-Za-z_][\w|.]*|[(),=~*])")
_MCL_FIELDS = {"chosen": "chosen", "reply": "reply", "earlier": "earlier", "delivered": "delivered_parts"}


def parse_mcl(message):
    """Read one MCL trace into (act, nodes), or None when it is malformed.

    A node is a dict: kind (Ev, Op, En, Nu...), name, flags (bare words such as neg or x2),
    roles (role:value words) and pos (positional node references). Node numbers are only keys.
    """
    header, *records = message.strip().split(" | ")
    if records and records[-1].split()[:1] == ["names"]:
        # The names trailer that spell() writes last: ` | names a,b`. It is not a node record.
        records = records[:-1]
    head = header.split()
    if len(head) < 3 or not re.fullmatch(r"mcl\d+", head[0]) or not records:
        return None
    nodes = {}
    for record in records:
        words = record.split()
        if len(words) < 2 or not _NODE_ID.fullmatch(words[0]) or words[0] in nodes:
            return None
        identifier, kind, *rest = words
        if kind == "En":
            skip = 2 if rest[:1] == ["D"] else 1
            name = rest[skip - 1] if len(rest) >= skip else ""
        else:
            skip = 1
            name = rest[0] if rest else ""
        node = dict(kind=kind, name=name, flags=set(), roles={}, pos=[])
        for word in rest[skip:]:
            if ":" in word:
                key, _, value = word.partition(":")
                node["roles"][key] = value
            elif _NODE_ID.fullmatch(word):
                node["pos"].append(word)
            else:
                node["flags"].add(word)
        nodes[identifier] = node
    return head[1], nodes


class _Term:
    __slots__ = ("names", "var", "flags", "args")

    def __init__(self, names, var, flags, args):
        self.names, self.var, self.flags, self.args = names, var, flags, args


def _parse_term(tokens, i):
    if i >= len(tokens):
        raise ValueError("a term is missing")
    token = tokens[i]
    if token.startswith("$"):
        names, var = frozenset(), token[1:]
    elif re.fullmatch(r"[A-Za-z_][\w|.]*", token):
        names, var = frozenset(token.split("|")), None
    else:
        raise ValueError(f"unexpected {token!r}")
    i += 1
    flags = {}
    while i < len(tokens) and re.fullmatch(r"[+-][A-Za-z]\w*", tokens[i]):
        if flags.setdefault(tokens[i][1:], tokens[i][0] == "+") != (tokens[i][0] == "+"):
            raise ValueError(f"flag {tokens[i][1:]!r} is both demanded and forbidden on {token!r}")
        i += 1
    args = []
    if i < len(tokens) and tokens[i] == "(":
        if var:
            raise ValueError("a variable takes no arguments")
        i += 1
        while True:
            slot = None
            if i + 1 < len(tokens) and tokens[i + 1] == "=":
                slot = int(tokens[i]) if tokens[i].isdigit() else tokens[i]
                if slot == 0 or (isinstance(slot, str) and not re.fullmatch(r"[A-Za-z_]\w*", slot)):
                    raise ValueError(f"bad argument slot {tokens[i]!r}")
                i += 2
            sub, i = _parse_term(tokens, i)
            args.append((slot, sub))
            if i < len(tokens) and tokens[i] == ",":
                i += 1
            elif i < len(tokens) and tokens[i] == ")":
                i += 1
                break
            else:
                raise ValueError("expected ',' or ')'")
    return _Term(names, var, flags, args), i


class Mcl:
    """A relation spec for one graph: `<field> <Act> [~]<term>`.

    field: chosen | reply | earlier | delivered. Act: names joined by | or * for any.
    term: Name[+flag|-flag...][(arg, ...)] or $variable; arg: [role=|N=]term. Name matches an event, an
    operator (If matches If.open) or an entity (speaker, or Bread for `En D Bread`); alternatives with |.
    +neg demands and -neg forbids a flag on that very node. Unlabelled args match any child, each a
    different one; role=term names the role and N=term the Nth positional reference. The root is the
    first node, or any node after ~. $x binds one node, and every use must be the same node.
    Node numbers never matter. Extra roles and nodes are allowed.
    """

    def __init__(self, text):
        tokens = []
        position = 0
        text = text.strip()
        while position < len(text):
            found = _TOKEN.match(text, position)
            if not found:
                raise ValueError(f"cannot read {text[position:]!r}")
            tokens.append(found[1])
            position = found.end()
        if len(tokens) < 3 or tokens[0] not in _MCL_FIELDS:
            raise ValueError("needs a field (chosen, reply, earlier or delivered), an act and a term")
        self.pattern = text
        self.field = tokens[0]
        self.key = _MCL_FIELDS[tokens[0]]
        act = tokens[1]
        if act != "*" and not re.fullmatch(r"[A-Za-z]\w*(?:\|[A-Za-z]\w*)*", act):
            raise ValueError(f"bad act {act!r}")
        self.acts = None if act == "*" else frozenset(act.split("|"))
        i = 2
        self.anywhere = tokens[i] == "~"
        i += self.anywhere
        self.term, end = _parse_term(tokens, i)
        if end != len(tokens):
            raise ValueError(f"unexpected {tokens[end]!r}")


_OPERATORS = frozenset(("Not", "And", "Or", "If", "Because", "SoThat", "Before", "After", "While", "Says", "Believes",
                        "Knows", "Wants", "AsksWhether", "Rel", "Although", "Result", "InCase", "AsIf", "Wishes",
                        "Causes", "AsksFor"))
_ENTITY_WORDS = frozenset(("speaker", "addressee", "unknown", "asked"))


def _event_terms(term, root):
    """The terms of a spec that stand for an event node: a concept name, not an operator or an entity word,
    with arguments or with a flag other than a count (x5), or the root of the spec. Operators are searched inside."""
    concept = bool(term.names) and all(name.partition(".")[0] not in _OPERATORS and name not in _ENTITY_WORDS
                                       for name in term.names)
    events = [term] if concept and (term.args or root or any(not re.fullmatch(r"x\d+", flag) for flag in term.flags)) else []
    for _, sub in term.args:
        events.extend(_event_terms(sub, False))
    return events


def lint_attrs(text):
    """Counts the mcl directives of a fixture text whose spec has an event node: how many name no polarity
    (`+neg` or `-neg` on an event node) and how many name no tense (`t:` in the directive).

    The spec grammar has no tense term today (a message writes tense as `t:past`, and the spec tokens do not
    take `:`), so every directive counts as without tense until the grammar gains one.
    """
    counts = dict(directives=0, no_polarity=0, no_tense=0, without_event=0)
    for raw in text.splitlines():
        key, _, value = re.sub(r"^#\s+", "# ", raw.strip()).partition(" ")
        if key != "#":
            continue
        directive, _, pattern = _directive_parts(value)
        if directive != "mcl":
            continue
        spec = Mcl(pattern.strip())
        events = _event_terms(spec.term, not spec.anywhere)
        if not events:
            counts["without_event"] += 1
            continue
        counts["directives"] += 1
        if not any("neg" in event.flags for event in events):
            counts["no_polarity"] += 1
        if "t:" not in pattern:
            counts["no_tense"] += 1
    return counts


def lint_files():
    """--lint-attrs: one line per suite fixture. It reads the fixtures and changes no verdict."""
    for path in (FIXTURE, COMPLEX, EXCHANGE):
        counts = lint_attrs(path.read_text(encoding="utf-8-sig"))
        print(f"{path.name}: {counts['directives']} mcl directives with an event node, "
              f"{counts['no_polarity']} without polarity, {counts['no_tense']} without tense "
              f"({counts['without_event']} mcl directives with no event node)")
    return 0


def _children(node, nodes):
    seen = []
    for ref in (*node["pos"], *node["roles"].values()):
        if ref in nodes and ref not in seen:
            seen.append(ref)
    return seen


def _match(term, identifier, nodes, env):
    node = nodes.get(identifier)
    if node is None:
        return
    if term.var:
        if env.get(term.var, identifier) != identifier:
            return
        env = {**env, term.var: identifier}
    elif node["kind"] == "Nu" or not (node["name"] in term.names or node["name"].partition(".")[0] in term.names):
        return
    if any((flag in node["flags"]) != wanted for flag, wanted in term.flags.items()):
        return
    yield from _match_args(term.args, 0, node, nodes, env, ())


def _match_args(args, k, node, nodes, env, used):
    if k == len(args):
        yield env
        return
    slot, sub = args[k]
    if slot is None:
        candidates = [c for c in _children(node, nodes) if c not in used]
    elif isinstance(slot, int):
        candidates = node["pos"][slot - 1:slot]
    else:
        candidates = [node["roles"][slot]] if slot in node["roles"] else []
    for child in candidates:
        for found in _match(sub, child, nodes, env):
            yield from _match_args(args, k + 1, node, nodes, found, used + (child,) if slot is None else used)


def graph_matches(message, spec):
    """Whether one MCL trace has the relations of an Mcl spec, whatever its node numbers."""
    parsed = parse_mcl(message) if isinstance(message, str) else None
    if parsed is None:
        return False
    act, nodes = parsed
    if spec.acts is not None and act not in spec.acts:
        return False
    roots = list(nodes) if spec.anywhere else list(nodes)[:1]
    return any(next(_match(spec.term, root, nodes, {}), None) is not None for root in roots)


def graph_messages(value, key):
    """The MCL traces of a trace field; the delivered parts read `N:M mcl1 ...` and may be several."""
    if key != "delivered_parts":
        return [value.strip()]
    return [m.strip(" ;,") for m in re.findall(r"\d+:\d+ (mcl\d+ .+?)(?=[;,]? ?\d+:\d+ mcl\d+ |$)", value.strip())]


def unobserved(case, index, fields, duplicate_fields=()):
    """Identify missing evidence independently of the semantic verdict."""
    required = set()
    for kind, pattern in case["checks"].get(index, ()):
        if kind in TRACE_CHECKS or kind in ("projection", "mcl"):
            required.add("choice_schema")
        if kind in ("composition", "earlier", "graph"):
            if fields.get("choice_schema") == "1":
                required.add("turn_graph" if kind == "graph" else kind)
            else:
                required.add("choice")
        elif kind == "mcl":
            required.add(pattern.key)
        elif kind not in ("expect", "reject", "speaker"):
            required.add({"basis": "stage.source", "decision": "reply", "projection": "chosen"}.get(kind, kind))
    return sorted(key for key in required
                  if key in duplicate_fields or fields.get(key, "").strip().casefold() in ("", "unobserved"))


def check_directives(case, index, words, fields, duplicate_fields=()):
    """Return mechanical failures for this turn's reply and /why trace."""
    failures = []
    for kind, pattern in case["checks"].get(index, ()):
        if kind == "expect":
            if not pattern.search(words):
                failures.append("meaning")
        elif kind == "reject":
            if pattern.search(words):
                failures.append("rejected reply")
        elif kind == "projection":
            if ("chosen" in duplicate_fields or "choice_schema" in duplicate_fields or fields.get("choice_schema") != "1"
                    or not buying_desire(fields.get("chosen", ""), pattern.pattern)):
                failures.append("wrong chosen projection")
        elif kind == "mcl":
            # Relations and variable identity of a graph; node numbers never matter. See Mcl.
            messages = graph_messages(fields.get(pattern.key, ""), pattern.key)
            if (fields.get("choice_schema") != "1" or pattern.key in duplicate_fields or "choice_schema" in duplicate_fields
                    or not messages or not all(_mcl_trace(m) for m in messages)):
                failures.append(f"missing {pattern.field} MCL")
            elif not any(graph_matches(m, pattern) for m in messages):
                failures.append(f"wrong {pattern.field} relation")
        elif kind == "basis":
            # What the reply rests on: the name in stage.source ("basis=held by=arm").
            found = re.match(r"basis=(\w+)", fields.get("stage.source", ""))
            if not found or "stage.source" in duplicate_fields or not pattern.fullmatch(found[1]):
                failures.append("wrong basis")
        elif kind == "speaker":
            if not pattern.fullmatch(fields.get("speaker", "")):
                failures.append("wrong speaker")
        elif kind in EFFECTS:
            if kind in duplicate_fields or not pattern.fullmatch(fields.get(kind, "")):
                failures.append("wrong visitor change" if kind == "change" else f"wrong {kind}")
        elif kind in TRACE_CHECKS:
            value = fields.get(kind, "")
            if fields.get("choice_schema") != "1" or kind in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.search(value):
                failures.append(f"wrong {kind.replace('_', ' ')}")
        elif kind == "graph":
            field = "turn_graph" if fields.get("choice_schema") == "1" else "choice"
            legacy = re.search(r", graph ([\w-]+), anchor ", fields.get("choice", "")) if field == "choice" else None
            name = legacy[1] if legacy else fields.get("turn_graph", "")
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.fullmatch(name):
                failures.append("wrong turn graph")
        elif kind == "composition":
            field = "composition" if fields.get("choice_schema") == "1" else "choice"
            name = fields.get(field, "")
            if field == "choice":
                name = name.partition(",")[0]
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.fullmatch(name):
                failures.append("wrong composition")
        elif kind == "earlier":
            field = "earlier" if fields.get("choice_schema") == "1" else "choice"
            legacy = re.search(r", earlier (mcl\d+ .+?), final ", fields.get("choice", "")) if field == "choice" else None
            first = legacy[1] if legacy else fields.get("earlier", "")
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not _mcl_trace(first) or not pattern.search(first):
                failures.append("wrong earlier question")
        else:
            field = "chosen" if kind == "chosen" else "reply"
            label = "chosen MCL" if kind == "chosen" else "decision MCL"
            value = fields.get(field, "").strip()
            if field in duplicate_fields or not _mcl_trace(value):
                failures.append(f"missing {label}")
            elif not pattern.search(value):
                failures.append(f"wrong {label}")
    return failures


def _trace_fields(why):
    pairs = re.findall(r"^  ([\w.]+): (.*)$", why, flags=re.M)
    fields = {}
    duplicates = set()
    for key, value in pairs:
        if key in fields:
            duplicates.add(key)
        fields[key] = value
    return fields, duplicates


def run(case, engine, out):
    path = out / case["id"]
    setup = setup_lines(case)
    source = "\n".join(setup) + "\n" + "".join(
        f"{cmd}\n" if kind == "state" else f"{cmd}\n/why\n/parse {line}\n" for kind, cmd, line, _ in case["steps"])
    path.with_suffix(".chat").write_text(source, encoding="utf-8")
    result = subprocess.run([engine, "chat", "--script", path.with_suffix(".chat")],
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=300)
    path.with_suffix(".txt").write_bytes(result.stdout)
    if result.stderr:
        path.with_suffix(".err").write_bytes(result.stderr)
    if result.returncode:
        raise RuntimeError(f"{path.name} exited {result.returncode}")
    transcript = result.stdout.decode("utf-8").replace("\r\n", "\n")
    chunks = re.split(r"^> ", transcript, flags=re.M)[1:]
    if [chunk.partition("\n")[0] for chunk in chunks[:len(setup)]] != setup:
        raise ValueError(f"misaligned setup for {path.name}")
    chunks = chunks[len(setup):]
    if len(chunks) != sum(1 if kind == "state" else 3 for kind, *_ in case["steps"]):
        raise ValueError(f"unexpected chat format for {path.name}")
    rows = []
    reports = set()
    position = turn_number = 0
    for kind, command, line, silent in case["steps"]:
        if kind == "state":
            # A state line that the lab refuses makes the script exit 1, which stops the run (see main).
            if chunks[position].partition("\n")[0] != command:
                raise ValueError(f"misaligned state line for {path.name}")
            position += 1
            continue
        turn_number += 1
        i = turn_number
        turn, why, parse = chunks[position:position + 3]
        position += 3
        echo, *reply = turn.splitlines()
        if echo != command or not why.startswith("/why\n") or not parse.startswith("/parse " + line + "\n"):
            raise ValueError(f"misaligned transcript for {path.name}.{i}")
        fields, duplicate_fields = _trace_fields(why)
        # A token called "open" or "turn" has its own class line before
        # the verdict. Read diagnostic fields only in the report below it.
        report = parse[parse.rfind("  (info) construction: "):]
        chart = dict(re.findall(r"^  \(info\) (construction|verdict|message|open slots): (.*)$", report, flags=re.M))
        if not {"construction", "verdict", "message"} <= chart.keys():
            raise ValueError(f"incomplete parse for {path.name}.{i}")
        graphs = " / ".join(re.findall(r"^  \(info\) turn: (.*)$", report, flags=re.M))
        spoken = [r.split(": ", 1) for r in reply if r and not r[0].isspace() and ": " in r]
        words = " / ".join(text for _, text in spoken)
        fields["speaker"] = " / ".join(dict.fromkeys(who for who, _ in spoken))
        issue = ""
        failures = check_directives(case, i, words, fields, duplicate_fields)
        if silent:
            # The line was given so that no answer comes: silence is right, and an answer is the issue.
            issue = "" if not words or "(info) no reply" in turn else "answered where silence was due"
        elif not words or "(info) no reply" in turn:
            issue = "silence"
        elif not failures:
            if re.search(r"quarrelled (?!with\b)[A-Z]|^Do you want the .+\?$|^Which one\?$"
                           r"|Say it another way|Which word\?|I lost you there|What do you mean, ", words):
                issue = "review wording"
            elif re.search(r"lend you (\d+) coins? because I have (\d+) coins?", words, re.I):
                requested, held = map(int, re.findall(r"\d+", words)[:2])
                if held >= requested:
                    issue = "invalid grounds"
        if i in case["distinct"]:
            report = re.sub(r"^(?:(?:well|er|as I said|like I said), )+", "", words, flags=re.I).casefold()
            if report in reports:
                issue = "; ".join(filter(None, (issue, "repeated report")))
            reports.add(report)
        if failures:
            issue = "; ".join(filter(None, (issue, *dict.fromkeys(failures))))
        absent = unobserved(case, i, fields, duplicate_fields)
        if absent:
            issue = "; ".join(filter(None, (issue, "Unobserved " + ", ".join(absent))))
        rows.append(dict(case=case["id"], turn=i, player=line, speaker=fields["speaker"], response=words, issue=issue,
                         evidence="Unobserved" if absent else "Observed",
                         construction=chart.get("construction", "-"), chart=chart.get("verdict", "-"),
                         graphs=graphs, slots=chart.get("open slots", ""), chosen=fields.get("chosen", "-"), choice=fields.get("choice", "-"),
                         reading=fields.get("read", "-"), unknown=fields.get("unknown", "-"),
                         focus=fields.get("focus", "-"), listening=fields.get("listening", "-"), thread=fields.get("thread", "-"),
                         decision=fields.get("reply", "-"), change=fields.get("change", "-"),
                         counterpart=fields.get("counterpart", "-"), obligations=fields.get("obligations", "-"),
                         chart_message=chart.get("message", "-")))
    return case, rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cases", nargs="+", help="scenario IDs, default all fifty")
    parser.add_argument("--complex", action="store_true", help="run the fifty complex inputs in separate sessions")
    parser.add_argument("--suite", choices=["exchange"], help="run the exchange-controls suite instead of the fifty")
    parser.add_argument("--jobs", type=int, default=3)
    parser.add_argument("--lint-attrs", action="store_true",
                        help="list per suite fixture the mcl directives that name no polarity or no tense; runs alone, exit 0")
    args = parser.parse_args()
    if args.lint_attrs:
        if args.engine or args.out or args.cases or args.complex or args.suite:
            parser.error("--lint-attrs runs alone")
        return lint_files()
    if args.engine is None or args.out is None:
        parser.error("--engine and --out are required")
    if args.suite and args.complex:
        parser.error("--suite and --complex are different suites")
    start = time.monotonic()
    exchange = args.suite == "exchange"
    fixture = EXCHANGE if exchange else COMPLEX if args.complex else FIXTURE
    data = fixture.read_bytes()
    suite = cases(data.decode("utf-8-sig"), complex_inputs=args.complex, exchange=exchange)
    chosen = [suite[k] for k in args.cases] if args.cases else list(suite.values())
    if not args.engine.is_file() or args.jobs < 1 or len({c["id"] for c in chosen}) != len(chosen):
        parser.error("check the engine, job count and scenario IDs")
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / fixture.name).write_bytes(data)
    words = "\n".join("|".join((c["id"], c["role"], *c["bystanders"], *c["commands"])) for c in suite.values())
    detail = [f"prompts {hashlib.sha256(words.encode()).hexdigest()}",
              f"engine {hashlib.sha256(args.engine.read_bytes()).hexdigest()}",
              f"fixture {hashlib.sha256(data).hexdigest()}"]
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        results = list(pool.map(lambda c: run(c, args.engine.resolve(), args.out), chosen))
    issues = turns = failed = uncovered = checked = missing = partial = 0
    with (args.out / "replies.txt").open("w", encoding="utf-8") as view, \
         (args.out / "turns.tsv").open("w", encoding="utf-8", newline="") as table:
        writer = csv.DictWriter(table, delimiter="\t", fieldnames=list(results[0][1][0]))
        writer.writeheader()
        for case, rows in results:
            print(f"\n{case['id']} {case['role']} — {case['goal']}", file=view)
            failed += int(any(r["issue"] for r in rows))
            checked += sum(len(directives) for directives in case["checks"].values())
            for r in rows:
                writer.writerow(r)
                turns += 1
                issues += int(bool(r["issue"]))
                uncovered += int(r["construction"] in ("-", "none"))
                missing += int(r["construction"] in ("-", "none") and not r["graphs"])
                partial += int(bool(r["slots"]))
                flag = f" [{r['issue']}]" if r["issue"] else ""
                print(f"{r['turn']} {r['player']} -> {r['response'] or '(silence)'}{flag}", file=view)
    summary = (f"{len(results)} scenarios, {turns} turns, {checked} expectations, {failed} scenarios flagged "
               f"({issues} turns), {uncovered} without a sentence graph, {missing} without either graph "
               f"({partial} with open slots), "
               f"{time.monotonic() - start:.1f} s")
    (args.out / "summary.txt").write_text("\n".join(detail + [summary, "Contextual review required."]) + "\n", encoding="utf-8")
    print(summary)
    return int(bool(issues))


if __name__ == "__main__":
    sys.exit(main())
