"""The text of a construction grammar, read the way `Grammar::compile` reads it (crates/grammar/src/spec.rs).

Moved out of scripts/constructions.py (B03F, write half) so that the tool stays under 600 lines: the reader of the text
(`parse_grammar`), the checks of names and sequences (`resolve`, `check_words`), the graph of prerequisites
(`graph_problems`) and the digests of a construction. It reads the recipe lines of CONTRACTS C1 (`meaning`, `bind`,
`fixed`, `require`, `direction`) as raw text in order. A block may keep `means` beside a `meaning` recipe (the recipe reads the match, `means` the rest).
Nothing here
touches a file except `read_text`.
"""
import hashlib
import re

MAX_FEATURES, MAX_CLASSES, MAX_SEQUENCES, U32_MAX = 64, 65535, 256, 2**32 - 1


class GrammarError(Exception):
    def __init__(self, line, message, source=None):
        super().__init__(message)
        self.line = line
        self.message = message
        self.source = source  # the file of the line, when the text is a group joined from several files


class ToolError(Exception):
    pass


def valid_name(text):
    return bool(text) and all(c.isalnum() or c in "_-" for c in text)


def check_name(name, line):
    if not valid_name(name):
        raise GrammarError(line, f"bad name '{name}'")


def strip_comment(line):
    """A `#` at the start of the line, or after white space outside quotes, starts a comment."""
    in_quote, after_space = False, True
    for i, c in enumerate(line):
        if c == '"':
            in_quote = not in_quote
        elif c == "#" and not in_quote and after_space:
            return line[:i]
        after_space = c in " \t"
    return line


def split_word(text):
    m = re.search(r"\s", text)
    return (text, "") if m is None else (text[: m.start()], text[m.start():].strip())


def alternatives(text, line):
    out = []
    for piece in text.split("|"):
        if not piece.split():
            raise GrammarError(line, "empty alternative")
        out.append(piece.split())
    return out


def parse_call(text, line):
    """`name` or `name<A, B>`: the name and its comma-separated arguments."""
    text = text.strip()
    i = text.find("<")
    if i < 0:
        name, args = text, []
    else:
        if not text[i + 1:].endswith(">"):
            raise GrammarError(line, f"'{text}' lacks '>'")
        inner = text[i + 1:-1]
        args = [a.strip() for a in inner.split(",")] if inner.strip() else []
        name = text[:i].strip()
    check_name(name, line)
    for arg in args:
        check_name(arg, line)
    return name, args


def substitute(text, params, args):
    """Replaces every whole word equal to a parameter by its argument."""
    return re.sub(r"\w+", lambda m: args[params.index(m.group())] if m.group() in params else m.group(), text)


# CONTRACTS C1: the meaning recipe lines of a construction. Their names (acts, events, roles, classes, values) are the
# compiler's and the legend's to check; here only the shape is read, and the lines are kept in order as raw text.
# The R2 forms (crates/lingua/src/english/graph/bind.rs, its module comment) are shapes too: the attributes of an event,
# a view `@PATH:FAMILY:base`, a graph in MCL text (the text is read by the compiler only), `Ref(CLASS)` and `Word(CLASS)`
# in a bind, and `desc CONCEPT [given]` in a fixed role.
CLASS_SHAPE = r"[A-Za-z0-9_-]+(\([A-Za-z0-9_-]+\))?"
RECIPE = {
    "meaning": re.compile(r"[A-Za-z]+\s+(graph\s+\S.*|@\S+|[A-Za-z]+)(\s+(neg|t=\S+|a=\S+|m=\S+))*"),  # ACT EVENT [neg] [attrs]
    "bind": re.compile(r"[a-z]+\s+<-\s+[A-Za-z0-9_.-]+\s*:\s*" + CLASS_SHAPE + r"(\|" + CLASS_SHAPE + r")*(\s+opt)?"),
    "fixed": re.compile(r"[a-z]+\s*=\s*(unknown|speaker|addressee|asked|desc\s+[A-Za-z0-9_-]+(\s+given)?)"),
    # PATH = "word" as C1 says; the live grammar text also has alternatives and `opt`: PATH = "at"|"in" opt
    "require": re.compile(r'[A-Za-z0-9_.-]+\s*=\s*"[^"]*"(\s*\|\s*"[^"]*")*(\s+opt)?'),
    "direction": re.compile(r"(input|output|both|lossy)(\s+\S.*)?"),  # direction WORD [REASON-WORDS]
}


class Fields:
    """Block fields: seq, means, level, penalty (a later one replaces), example (repeated), recipe lines (in order),
    others in order."""

    def __init__(self):
        self.seq = self.means = self.level = self.penalty = None
        self.examples, self.other, self.recipe = [], [], []

    def set(self, line, key, value):
        if key == "seq":
            self.seq = (line, value)
        elif key == "means":
            self.means = value
        elif key == "level":
            self.level = value
        elif key == "penalty":
            if not re.fullmatch(r"\+?[0-9]+", value) or int(value) > U32_MAX:
                raise GrammarError(line, f"penalty {value} is not a number")
            self.penalty = int(value)
        elif key == "example":
            self.examples.append(value)
        elif key in RECIPE:
            if not RECIPE[key].fullmatch(value):
                raise GrammarError(line, f"bad {key} line: '{value}'")
            if key == "direction" and any(k == "direction" for _, k, _ in self.recipe):
                raise GrammarError(line, "direction is given twice")
            self.recipe.append((line, key, value))
        else:
            other = dict(self.other)
            other[key] = value
            self.other = list(other.items())

    def instance(self, params, args):
        new = Fields()
        new.seq = None if self.seq is None else (self.seq[0], substitute(self.seq[1], params, args))
        new.means = None if self.means is None else substitute(self.means, params, args)
        new.level, new.penalty, new.examples = self.level, self.penalty, list(self.examples)
        new.other = [(k, substitute(v, params, args)) for k, v in self.other]
        new.recipe = [(line, key, substitute(value, params, args)) for line, key, value in self.recipe]
        return new


def label_of(rest, line, word):
    if not rest:
        return None
    if rest.startswith(":") and valid_name(rest[1:]):
        return rest[1:]
    raise GrammarError(line, f"bad item '{word}'")


def parse_item(word, line):
    """One item: a class or rule (with features), a literal, or `none`; with its label and quantifier."""
    quant, core = "one", word
    if word.endswith("?"):
        quant, core = "opt", word[:-1]
    elif word.endswith("*"):
        quant, core = "star", word[:-1]
    bad = GrammarError(line, f"bad item '{word}'")
    if core.startswith('"'):
        body = core[1:]
        end = body.find('"')
        if end < 0:
            raise bad
        return {"kind": "lit", "value": body[:end], "feats": [], "quant": quant,
                "label": label_of(body[end + 1:], line, word)}
    cuts = [i for i in (core.find("("), core.find(":")) if i >= 0]
    cut = min(cuts) if cuts else len(core)
    name, rest, feats = core[:cut], core[cut:], []
    if rest.startswith("("):
        close = rest.find(")")
        if close < 0:
            raise bad
        feats = [f.strip() for f in rest[1:close].split(",") if f.strip()]
        rest = rest[close + 1:]
    label = label_of(rest, line, word)
    if not name:
        raise bad
    if name == "none":
        return {"kind": "drop", "value": None, "feats": [], "label": None, "quant": quant}
    return {"kind": "name", "value": name, "feats": feats, "label": label, "quant": quant}


class Grammar:
    """The text as read: declarations, rules, templates and constructions, each with its line range."""

    def __init__(self, lines):
        self.lines = lines
        self.classes, self.features, self.opens = [], [], []
        self.rules, self.templates, self.constructions = [], [], []

    def add_names(self, line, rest, into, limit, what):
        for word in rest.split():
            check_name(word, line)
            if word in into:
                raise GrammarError(line, f"{what} {word} is declared twice")
            if len(into) >= limit:
                raise GrammarError(line, f"more than {limit} {what}s")
            into.append(word)

    def add_rule(self, line, rest):
        if ":=" not in rest:
            raise GrammarError(line, "a rule needs ':='")
        name, body = rest.split(":=", 1)
        name = name.strip()
        check_name(name, line)
        if name == "Line":
            raise GrammarError(line, "Line is the name of the constructions' rule")
        if any(r["name"] == name for r in self.rules):
            raise GrammarError(line, f"rule {name} is declared twice")
        rule = {"name": name, "line": line, "alts": [(line, alt) for alt in alternatives(body, line)]}
        self.rules.append(rule)
        return rule

    def open_template(self, line, rest):
        name, params = parse_call(rest, line)
        if any(t["name"] == name for t in self.templates):
            raise GrammarError(line, f"template {name} is declared twice")
        return {"name": name, "line": line, "params": params, "fields": Fields(), "is_template": True, "start": line}

    def open_construction(self, line, rest):
        name, call = rest.split("=", 1) if "=" in rest else (rest, None)
        name = name.strip()
        check_name(name, line)
        if call is None:
            template, fields = None, Fields()
        else:
            tname, args = parse_call(call, line)
            tpl = next((t for t in self.templates if t["name"] == tname), None)
            if tpl is None:
                raise GrammarError(line, f"unknown template {tname}")
            if len(tpl["params"]) != len(args):
                raise GrammarError(line, f"template {tname} takes {len(tpl['params'])} arguments, not {len(args)}")
            template, fields = tname, tpl["fields"].instance(tpl["params"], args)
        return {"name": name, "line": line, "template": template, "fields": fields, "is_template": False, "start": line}

    def close(self, block, end):
        block["end"] = end
        if block["is_template"]:
            self.templates.append(block)
            return
        name, line, fields = block["name"], block["line"], block["fields"]
        if any(c["name"] == name for c in self.constructions):
            raise GrammarError(line, f"construction {name} is declared twice")
        if fields.seq is None:
            raise GrammarError(line, f"construction {name} has no seq")
        meaning_lines = [line_no for line_no, key, _ in fields.recipe if key == "meaning"]
        if fields.means is None and not meaning_lines:
            raise GrammarError(line, f"construction {name} has no means")
        # A block may keep both: the recipe reads what it matches and `means` reads the rest (lead decision, R3).
        both = meaning_lines[0] if fields.means is not None and meaning_lines else None
        self.constructions.append({
            "name": name, "line": line, "template": block["template"], "seq": fields.seq[1],
            "seq_line": fields.seq[0], "means": fields.means, "both_means": both, "level": fields.level or "",
            "penalty": fields.penalty or 0, "examples": fields.examples, "other": fields.other,
            "semantics": [f"{key} {value}" for _, key, value in fields.recipe],
            "semantics_lines": [line_no for line_no, _, _ in fields.recipe],
            "start": block["start"], "end": end,
        })


def parse_grammar(text):
    """Reads the text the way `Grammar::compile` does (crates/grammar/src/spec.rs); stops at the first error."""
    lines = [raw[:-1] if raw.endswith("\r") else raw for raw in text.split("\n")]
    g = Grammar(lines)
    block, last_rule = None, None
    for index, raw in enumerate(lines):
        line = index + 1
        body = strip_comment(raw).strip()
        if not body:
            continue
        if body.startswith("|"):
            if last_rule is None:
                raise GrammarError(line, "'|' with no rule before it")
            last_rule["alts"].extend((line, alt) for alt in alternatives(body[1:], line))
            continue
        if raw[:1] in (" ", "\t"):
            if block is None:
                raise GrammarError(line, "a field outside a block")
            key, value = split_word(body)
            if not value:
                raise GrammarError(line, f"{key} has no value")
            block["fields"].set(line, key, value)
            continue
        if block is not None:
            g.close(block, line)
            block = None
        last_rule = None
        word, rest = split_word(body)
        if word == "classes":
            g.add_names(line, rest, g.classes, MAX_CLASSES, "class")
        elif word == "features":
            g.add_names(line, rest, g.features, MAX_FEATURES, "feature")
        elif word == "open":
            g.opens.extend((line, w) for w in rest.split())
        elif word == "rule":
            last_rule = g.add_rule(line, rest)
        elif word == "template":
            block = g.open_template(line, rest)
        elif word == "construction":
            block = g.open_construction(line, rest)
        else:
            raise GrammarError(line, f"unknown line '{word}'")
    if block is not None:
        g.close(block, len(lines) + 1)
    return g


def check_words(words, line, g, rule_names):
    """Resolves the items of one alternative or sequence; returns the rules and classes it uses."""
    used_rules, used_classes, live = set(), set(), []
    for word in words:
        item = parse_item(word, line)
        if item["kind"] == "drop":
            continue
        live.append(item)
        if item["kind"] == "lit":
            continue
        name = item["value"]
        if name in rule_names:
            if item["feats"]:
                raise GrammarError(line, f"rule {name} takes no features")
            used_rules.add(name)
        elif name in g.classes:
            used_classes.add(name)
            for feat in item["feats"]:
                if feat not in g.features:
                    raise GrammarError(line, f"unknown feature {feat}")
        else:
            raise GrammarError(line, f"unknown symbol {name}")
    # Optional and repeated items double the sequences; empty only if every item is optional.
    if sum(1 for it in live if it["quant"] != "one") >= 9:
        raise GrammarError(line, f"more than {MAX_SEQUENCES} sequences")
    if not any(it["quant"] == "one" for it in live):
        raise GrammarError(line, "a sequence is empty")
    return used_rules, used_classes


def resolve(g):
    """Checks the names and expansions the compiler checks; returns the rule-to-rule references."""
    rule_names = {r["name"] for r in g.rules}
    for line, name in g.opens:
        if name not in g.classes:
            raise GrammarError(line, f"open class {name} is not declared")
    refs = {}
    for rule in g.rules:
        refs[rule["name"]] = set()
        for line, words in rule["alts"]:
            refs[rule["name"]] |= check_words(words, line, g, rule_names)[0]
    for c in g.constructions:
        check_words(c["seq"].split(), c["seq_line"], g, rule_names)
    return refs


def find_cycles(edges):
    """Cycles found by a depth-first walk, each as the path from a node back to itself."""
    state, stack, cycles = {}, [], []

    def visit(node):
        state[node] = 1
        stack.append(node)
        for nxt in edges.get(node, []):
            if nxt not in edges:
                continue
            if state.get(nxt) == 1:
                cycles.append(stack[stack.index(nxt):] + [nxt])
            elif nxt not in state:
                visit(nxt)
        stack.pop()
        state[node] = 2

    for node in edges:
        if node not in state:
            visit(node)
    return cycles


def requires_of(c):
    return [t for key, value in c["other"] if key == "requires" for t in value.replace(",", " ").split()]


def graph_problems(g):
    """Unknown prerequisites (the `requires` field) and prerequisite cycles."""
    problems, names, edges = [], {c["name"] for c in g.constructions}, {}
    for c in g.constructions:
        edges[c["name"]] = requires_of(c)
        for target in edges[c["name"]]:
            if target not in names:
                problems.append({"kind": "unknown_parent", "line": c["line"], "construction": c["name"],
                                 "message": f"construction {c['name']} requires unknown construction {target}"})
    for cycle in find_cycles(edges):
        problems.append({"kind": "prerequisite_cycle", "line": None, "construction": cycle[0],
                         "message": "prerequisite cycle: " + " -> ".join(cycle)})
    return problems


def rule_warnings(refs):
    """Recursive rules are accepted by the compiler (its tests cover them); they are listed, not refused."""
    return [" -> ".join(cycle) for cycle in find_cycles({k: sorted(v) for k, v in refs.items()})]


def block_text(g, start, end):
    cleaned = (strip_comment(g.lines[n - 1]).strip() for n in range(start, end))
    return "\n".join(part for part in cleaned if part)


def sha(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def construction_digest(g, c):
    """Digest of the construction's block and, if it has one, its template's block (comments ignored)."""
    text = block_text(g, c["start"], c["end"])
    if c["template"] is not None:
        tpl = next(t for t in g.templates if t["name"] == c["template"])
        text += f"\n@template {tpl['name']}\n" + block_text(g, tpl["start"], tpl["end"])
    return sha(text.encode("utf-8"))


def has_recipe(c):
    """Whether a construction states its meaning as a `meaning` recipe line (CONTRACTS C1), not as a `means` tag.
    A block may also keep a `means` tag (see close())."""
    return any(line.split(" ", 1)[0] == "meaning" for line in c["semantics"])


def read_text(path):
    try:
        return path.read_bytes().decode("utf-8").replace("\r\n", "\n")
    except (OSError, UnicodeDecodeError) as exc:
        raise ToolError(f"cannot read {path}: {exc}") from exc
