"""The MCL text reader of trace-compare.py: parses a message into nodes, renumbers them from n0 and renders it in a canonical form. Loaded by trace-compare.py from this folder."""

import re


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
