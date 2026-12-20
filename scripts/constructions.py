#!/usr/bin/env python3
"""Read-only checks of the English constructions the chart reader compiles (ID B03F, read-only half).

`python -I -B scripts/constructions.py [--root DIR] context ID | validate | register --check [--index PATH]`
Python 3.11+, standard library only. Output is JSON. Exit: 0 ok; 1 problem or drift; 2 tool error.
`register` without --index reports "no derived index". Source checks cannot certify a loaded binary: a grammar
given to graph::load at run time (the lab override), a stale build or a changed compiler are not seen here.
Every answer says "evidence": "source-text". Writes (`new`, `register` without --check) are not in this version.
"""
import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

CONTRACT = "constructions-1"
MAX_FEATURES, MAX_CLASSES, MAX_SEQUENCES, U32_MAX = 64, 65535, 256, 2**32 - 1
CONSUMERS = (  # (file that includes the grammar text, its constant, role, required)
    ("crates/lingua/src/english/graph/mod.rs", "GRAMMAR", "chart reader (bundled grammar)", True),
    ("crates/lingua/src/english/composition.rs", "SPEC", "question composition grammar (bundled)", False),
)
LAB_FILE, TESTS_ROOT = "crates/lingua/src/english/graph/mod.rs", "crates/lingua"
CHECKED = [  # as crates/grammar/src/spec.rs reads them, plus include paths and prerequisites (`requires`)
    "syntax, blocks, templates, names, duplicates, unknown symbols and features, empty sequences, 256 sequences",
    "include paths of the bundled grammar files (inside the root, present); unknown targets and cycles of requires",
]
UNCHECKED = [
    "example sentences (whether they parse is a chart test), level and means values",
    "templates no construction instantiates (the compiler does not resolve them)",
    "composition labels (checked at run time), lexicon classes and words, the lab override, the built binary",
]


class GrammarError(Exception):
    def __init__(self, line, message):
        super().__init__(message)
        self.line = line
        self.message = message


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


class Fields:
    """Block fields: seq, means, level, penalty (a later one replaces), example (repeated), others in order."""

    def __init__(self):
        self.seq = self.means = self.level = self.penalty = None
        self.examples, self.other = [], []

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
        if fields.means is None:
            raise GrammarError(line, f"construction {name} has no means")
        self.constructions.append({
            "name": name, "line": line, "template": block["template"], "seq": fields.seq[1],
            "seq_line": fields.seq[0], "means": fields.means, "level": fields.level or "",
            "penalty": fields.penalty or 0, "examples": fields.examples, "other": fields.other,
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


def read_text(path):
    try:
        return path.read_bytes().decode("utf-8").replace("\r\n", "\n")
    except (OSError, UnicodeDecodeError) as exc:
        raise ToolError(f"cannot read {path}: {exc}") from exc


def inside_root(root, path):
    try:
        return os.path.normcase(os.path.commonpath([str(root), str(path.resolve())])) == os.path.normcase(str(root))
    except ValueError:
        return False


def discover(root):
    """The bundled grammar files, from the include_str! lines of the files that bundle them."""
    sources, problems = [], []
    for consumer, const, role, required in CONSUMERS:
        cpath = root / consumer
        if not cpath.is_file():
            if required:
                raise ToolError(f"consumer file missing: {consumer}")
            continue
        text = read_text(cpath)
        match = re.search(r'const\s+' + const + r'\s*:\s*&str\s*=\s*include_str!\(\s*"([^"]+)"\s*\)', text)
        if match is None:
            raise ToolError(f"no include_str! of {const} in {consumer}")
        line = text[: match.start()].count("\n") + 1
        target = Path(os.path.normpath(cpath.parent / match.group(1)))
        exists = inside_root(root, target) and target.is_file()
        if not exists:
            problems.append({"kind": "invalid_path", "source": match.group(1), "line": line,
                             "message": f"include of {const} is outside the root or missing: {match.group(1)}"})
        path = Path(os.path.relpath(target, root)).as_posix() if inside_root(root, target) else match.group(1)
        sources.append({"consumer": consumer, "line": line, "const": const, "role": role,
                        "path": path, "file": target if exists else None})
    return sources, problems


def primary_of(sources):
    return next((s for s in sources if s["const"] == "GRAMMAR" and s["file"] is not None), None)


def affected_tests(root, ident):
    pattern = re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(ident) + r"(?![A-Za-z0-9_-])")
    base, found = root / TESTS_ROOT, []
    for dirpath, dirnames, filenames in os.walk(base) if base.is_dir() else []:
        dirnames[:] = sorted(d for d in dirnames if d != "target")
        for name in sorted(filenames):
            path = Path(dirpath) / name
            if name.endswith(".rs") and pattern.search(path.read_text(encoding="utf-8", errors="ignore")):
                found.append(Path(os.path.relpath(path, root)).as_posix())
    return found


def cmd_validate(root):
    sources, problems = discover(root)
    warnings, report = [], []
    for s in sources:
        entry = {"path": s["path"], "role": s["role"], "include_line": s["line"], "constructions": 0}
        report.append(entry)
        if s["file"] is None:
            continue
        try:
            g = parse_grammar(read_text(s["file"]))
            refs = resolve(g)
        except GrammarError as exc:
            problems.append({"kind": "compile", "source": s["path"], "line": exc.line, "message": exc.message})
            continue
        problems += [{**p, "source": s["path"]} for p in graph_problems(g)]
        warnings += [f"{s['path']}: recursive rules {w}" for w in rule_warnings(refs)]
        entry["constructions"] = len(g.constructions)
    return {"ok": not problems, "command": "validate", "contract": CONTRACT, "evidence": "source-text",
            "sources": report, "problems": problems, "warnings": warnings,
            "checked": CHECKED, "unchecked": UNCHECKED}, (1 if problems else 0)


def cmd_context(root, ident):
    sources, problems = discover(root)
    primary = primary_of(sources)
    if primary is None:
        if problems:
            return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident, "problems": problems}, 1
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable")
    g = parse_grammar(read_text(primary["file"]))
    resolve(g)
    problems += [{**p, "source": primary["path"]} for p in graph_problems(g)]
    c = next((x for x in g.constructions if x["name"] == ident), None)
    if c is None:
        return {"ok": False, "command": "context", "contract": CONTRACT, "id": ident,
                "error": f"unknown construction ID {ident}"}, 1
    tpl = next((t for t in g.templates if t["name"] == c["template"]), None) if c["template"] else None
    used_rules, used_classes = check_words(c["seq"].split(), c["seq_line"], g, {r["name"] for r in g.rules})
    info, texts = [], []
    for s in sources:
        if s["file"] is None:
            info.append({"path": s["path"], "role": s["role"], "present": False})
            continue
        data = read_text(s["file"]).encode("utf-8")
        texts.append((s["path"], data))
        info.append({"path": s["path"], "role": s["role"], "present": True, "bytes": len(data), "sha256": sha(data)})
    lab_line = next((i + 1 for i, ln in enumerate(read_text(root / LAB_FILE).split("\n")) if "pub fn load(" in ln), None)
    h = hashlib.sha256()
    for path, data in texts:
        h.update(path.encode("utf-8") + b"\0" + data + b"\0")
    examples = c["examples"]
    return {
        "ok": not problems, "command": "context", "contract": CONTRACT, "id": ident, "evidence": "source-text",
        "sources": info, "input_digest": "sha256:" + h.hexdigest(), "construction_digest": construction_digest(g, c),
        "construction": {"name": c["name"], "source": primary["path"], "line": c["line"], "template": c["template"],
                         "template_line": tpl["line"] if tpl else None, "seq": c["seq"], "seq_line": c["seq_line"],
                         "means": c["means"], "level": c["level"], "penalty": c["penalty"]},
        "view": {"means": c["means"], "level": c["level"], "note": "declared fields only"},
        "prerequisites": requires_of(c),
        "sample": examples[0] if examples else None,
        "examples": examples,
        "uses": {"rules": sorted(used_rules), "classes": sorted(used_classes)},
        "affected_tests": affected_tests(root, ident),
        "state": {"registered": True, "source": primary["path"], "requested": None,
                  "note": "a block in the active text is enabled for the chart; no request record exists in this version"},
        "lab_override": {"path": LAB_FILE, "line": lab_line, "function": "load",
                         "effect": "from then on the thread reads with the text given to load, not the bundled file",
                         "detected_in_sources": "not checked: run-time callers are not visible to a source check"},
        "problems": problems,
    }, (1 if problems else 0)


def cmd_register(root, index_path):
    if index_path is None:
        return {"ok": True, "command": "register", "contract": CONTRACT, "evidence": "source-text",
                "status": "no derived index", "drift": []}, 0
    sources, _ = discover(root)
    primary = primary_of(sources)
    if primary is None:
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable")
    g = parse_grammar(read_text(primary["file"]))
    resolve(g)
    try:
        index = json.loads(Path(index_path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise ToolError(f"cannot read index {index_path}: {exc}") from exc
    entries = index.get("constructions", {}) if isinstance(index, dict) else {}
    drift = []
    if not isinstance(index, dict) or index.get("contract") != CONTRACT:
        drift.append({"kind": "contract", "id": None, "message": f"index contract is not {CONTRACT!r}"})
    current = {c["name"]: c for c in g.constructions}
    for ident, c in current.items():
        if ident not in entries:
            drift.append({"kind": "missing_in_index", "id": ident})
        elif entries[ident].get("digest") != construction_digest(g, c):
            drift.append({"kind": "stale", "id": ident, "expected": construction_digest(g, c),
                          "indexed": entries[ident].get("digest")})
    drift += [{"kind": "missing_in_sources", "id": ident} for ident in entries if ident not in current]
    return {"ok": not drift, "command": "register", "mode": "check", "contract": CONTRACT, "evidence": "source-text",
            "index": index_path, "constructions": len(current), "drift": drift}, (1 if drift else 0)


def build_parser():
    parser = argparse.ArgumentParser(prog="constructions.py", description=__doc__.split("\n")[0],
                                     epilog=__doc__.split("\n", 2)[2], formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help="repository root")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("context", help="one construction, read from the active grammar text").add_argument("id")
    sub.add_parser("validate", help="check the active grammar text and its include paths")
    reg = sub.add_parser("register", help="compare a derived index with the sources (--check only)")
    reg.add_argument("--check", action="store_true", required=True)
    reg.add_argument("--index", default=None, help="JSON index keyed by ID")
    return parser


def main(argv=None, out=sys.stdout):
    args = build_parser().parse_args(argv)
    root = Path(args.root).resolve()
    try:
        if args.command == "context":
            result, code = cmd_context(root, args.id)
        elif args.command == "validate":
            result, code = cmd_validate(root)
        else:
            result, code = cmd_register(root, args.index)
    except GrammarError as exc:
        result, code = {"ok": False, "command": args.command, "contract": CONTRACT,
                        "problems": [{"kind": "compile", "line": exc.line, "message": exc.message}]}, 1
    except (ToolError, OSError) as exc:
        result, code = {"ok": False, "command": args.command, "contract": CONTRACT, "error": str(exc)}, 2
    out.write(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main())
