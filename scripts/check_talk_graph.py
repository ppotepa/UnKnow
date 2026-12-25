"""The MCL trace reader of check-talk.py: parses a trace line, matches an `mcl` graph directive against it, and lints the directives. Loaded by check-talk.py from this folder."""

import re


def _directive_parts(value):
    """Word, turn index and pattern of a `#` line, split on any run of blanks; the pattern is kept as it is."""
    return (re.split(r"\s+", value.strip(), 2) + ["", ""])[:3]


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
    # A question is read with the certainty of one who does not know.
    if not re.fullmatch(r"mcl1 AskIf sp:speaker ad:addressee c:(?:Sure|DontKnow) s:None", header):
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
    # The deed wished for may be marked as still to come.
    buy = [field for field in nodes.get(event, []) if field != "t:fut"]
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


# The verdicts on one turn: what a fixture asks of the reply and of its /why trace, and the evidence that is missing.
EFFECTS = ("change", "counterpart", "obligations")
TRACE_CHECKS = ("reader", "delivered_parts", "open_question", "deeds")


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
