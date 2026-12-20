"""The model of scripts/rules.py: layout, manifests, run order, the rendered index (C-RULE v3) and one analysis.

Text level only: every statement is about source files, never about a compiled binary (see `sources.py`).
"""
import hashlib
import heapq
import os
import re
from pathlib import Path

from . import sources as src

MAX_INDEX_LINES = 600
CONTRACT = "motive-source"
CONTRACT_VERSION = 3  # C-RULE v3; written into index.rs as `CONTRACT`
SUPPORTED_VERSIONS = (CONTRACT_VERSION,)
# Retired versions are named, so that a stale manifest or index is refused with a way forward and not just a number.
RETIRED = {
    2: "C-RULE v2 gave a rule `&Life` and `&Sim`; v3 gives it only the read-only projection `RuleView` "
       "(who, place, near, working, variants, prefix, observations, evidence). To migrate: rewrite the rule's `source` to read "
       "those fields (`v.prefix` replaces `v.earlier`; `Emitter::emit` now returns `Option<u16>`), set `version = 3` in "
       "manifest.txt, then ask K to run `python -I -B scripts/rules.py register`",
}
FAMILY = "motive"
FAMILY_DIR = Path("crates/town/src/motive")
TMP_PREFIX = ".tmp-"
INDEX_NAME = "index.rs"
KEYS = ("contract", "version", "id", "enabled", "after")
REQUIRED = ("contract", "version", "id", "enabled")
ID_RE = re.compile(r"[a-z][a-z0-9_]{0,31}")
WINDOWS_DEVICES = frozenset(["con", "prn", "aux", "nul", "conin$", "conout$"] + [f"com{i}" for i in range(10)] + [f"lpt{i}" for i in range(10)])
RESERVED = frozenset(
    "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return "
    "self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof "
    "unsized virtual yield gen std core alloc rule rules source sources index tests manifest candidates gather life ctx candidate".split()
)


class RuleError(Exception):
    """A refusal with a message for the operator."""


class NotUtf8(RuleError):
    """A source file is not valid UTF-8: a refusal with the path, never a traceback."""

    def __init__(self, path):
        super().__init__(f"{path}: not valid UTF-8")
        self.path = path


class SimulatedCrash(Exception):
    """Raised by tests between the rule directory and the index."""


class Layout:
    def __init__(self, root):
        self.root = Path(root)
        self.family = self.root / FAMILY_DIR
        self.rules_dir = self.family / "rules"
        self.index = self.rules_dir / INDEX_NAME
        self.candidates = self.family / "candidates.rs"
        self.registry = self.root / src.REGISTRY_REL

    def rel(self, path):
        return Path(path).relative_to(self.root).as_posix()


def read_text(path):
    """The text of a file with line ends normalised; raises `NotUtf8` (a `RuleError`) when it is not UTF-8."""
    try:
        return Path(path).read_bytes().replace(b"\r\n", b"\n").decode("utf-8")
    except UnicodeDecodeError:
        raise NotUtf8(path) from None


def atomic_write(path, data):
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(data)
    os.replace(tmp, path)


def builtin_ids(layout):
    if not layout.candidates.is_file():
        raise RuleError(f"missing {layout.rel(layout.candidates)}")
    try:
        text = read_text(layout.candidates)
    except NotUtf8:
        raise RuleError(f"{layout.rel(layout.candidates)}: not valid UTF-8") from None
    block = re.search(r"const\s+SOURCES\b[^=]*=\s*\[(.*?)\]\s*;", text, re.S)
    ids = re.findall(r'\(\s*"([a-z0-9_]+)"\s*,', block.group(1)) if block else []
    if not ids:
        raise RuleError("no SOURCES table found in candidates.rs")
    return ids


def id_problem(rid, builtins):
    """Why `rid` cannot name a rule (a directory and a Rust module), or None."""
    if not rid:
        return "empty id"
    if rid != rid.rstrip(" ."):
        return "trailing dot or space (Windows drops it)"
    if not ID_RE.fullmatch(rid):
        return "must match [a-z][a-z0-9_]{0,31}: lower case, no separators, no '..', no drive or absolute path"
    if rid in WINDOWS_DEVICES:
        return "reserved Windows device name"
    if rid in RESERVED:
        return "reserved name"
    if rid in builtins:
        return "id of a built-in source"
    return None


class Rule:
    def __init__(self, rid, version, enabled, after, digest):
        self.id, self.version, self.enabled, self.after, self.digest = rid, version, enabled, after, digest


def parse_manifest(text, dirname):
    """Returns (Rule or None, problems)."""
    fields, errs = {}, []
    for n, raw in enumerate(text.split("\n"), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, eq, val = line.partition("=")
        key, val = key.strip(), val.strip()
        if not eq:
            errs.append(f"line {n}: expected `key = value`")
        elif key not in KEYS:
            errs.append(f"line {n}: unknown key `{key}`")
        elif key in fields:
            errs.append(f"line {n}: repeated key `{key}`")
        else:
            fields[key] = val
    errs += [f"missing key `{k}`" for k in REQUIRED if k not in fields]
    if errs:
        return None, errs
    if fields["contract"] != CONTRACT:
        errs.append(f"contract `{fields['contract']}` is not `{CONTRACT}`")
    version = None
    if not fields["version"].isdigit():
        errs.append(f"version `{fields['version']}` is not a number")
    else:
        version = int(fields["version"])
        if version not in SUPPORTED_VERSIONS:
            errs.append(f"unsupported version {version} (supported: {', '.join(map(str, SUPPORTED_VERSIONS))})"
                    + (f"; {RETIRED[version]}" if version in RETIRED else ""))
    if fields["id"] != dirname:
        errs.append(f"id `{fields['id']}` differs from the directory `{dirname}`")
    if fields["enabled"] not in ("true", "false"):
        errs.append("enabled must be `true` or `false`")
    after = tuple(p.strip() for p in fields.get("after", "").split(",") if p.strip())
    if len(set(after)) != len(after):
        errs.append("repeated dependency in `after`")
    if errs:
        return None, errs
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]
    return Rule(dirname, version, fields["enabled"] == "true", after, digest), []


def load_rules(layout, builtins):
    rules, problems = {}, []
    if not layout.rules_dir.is_dir():
        return rules, [f"missing directory {layout.rel(layout.rules_dir)}"]
    seen = {}
    for entry in sorted(layout.rules_dir.iterdir(), key=lambda p: p.name):
        name = entry.name
        if entry.is_symlink():
            problems.append(f"{name}: symbolic links are not allowed")
        elif name == INDEX_NAME:
            if not entry.is_file():
                problems.append(f"{name}: must be a file")
        elif entry.is_file():
            problems.append(f"stray file {name} (an interrupted write?)")
        elif name.startswith(TMP_PREFIX):
            problems.append(f"leftover temporary directory {name} (an interrupted add); remove it")
        else:
            msg = id_problem(name, builtins)
            if msg:
                problems.append(f"directory {name}: {msg}")
                continue
            if name.casefold() in seen:
                problems.append(f"directory {name} collides with {seen[name.casefold()]} on a case-insensitive path")
            seen[name.casefold()] = name
            missing = [f for f in ("manifest.txt", "mod.rs", "tests.rs") if not (entry / f).is_file()]
            if missing:
                problems.append(f"{name}: missing {', '.join(missing)}")
                continue
            try:
                text = read_text(entry / "manifest.txt")
            except NotUtf8:
                problems.append(f"{name}/manifest.txt: not valid UTF-8")
                continue
            rule, errs = parse_manifest(text, name)
            problems += [f"{name}/manifest.txt: {e}" for e in errs]
            if rule:
                try:
                    ids = src.declared_ids(read_text(entry / "mod.rs"))
                except NotUtf8:
                    problems.append(f"{name}/mod.rs: not valid UTF-8")
                    rules[name] = rule
                    continue
                if ids != [name]:
                    problems.append(f'{name}/mod.rs: must declare exactly one `const ID: &str = "{name}";` outside comments, found {ids or "none"}')
                rules[name] = rule
    return rules, problems


def order_rules(rules, builtins):
    """Topological order over `after`, ties by id. Returns (ids, problems)."""
    problems, indeg, users = [], {}, {rid: [] for rid in rules}
    for rid in sorted(rules):
        r, deps = rules[rid], 0
        for dep in r.after:
            if dep in builtins:
                continue
            target = rules.get(dep)
            if target is None:
                problems.append(f"{rid}: unknown dependency `{dep}`")
            else:
                if r.enabled and not target.enabled:
                    problems.append(f"{rid}: enabled rule depends on disabled rule `{dep}`")
                users[dep].append(rid)
                deps += 1
        indeg[rid] = deps
    ready = [rid for rid in rules if indeg[rid] == 0]
    heapq.heapify(ready)
    order = []
    while ready:
        rid = heapq.heappop(ready)
        order.append(rid)
        for user in users[rid]:
            indeg[user] -= 1
            if indeg[user] == 0:
                heapq.heappush(ready, user)
    stuck = sorted(set(rules) - set(order))
    if stuck:
        # Rules that only wait on a cycle are blocked, not conflicting: the cycle message names the rules on it alone.
        on_cycle = [rid for rid in stuck if _reaches(rid, rules)]
        problems.append(f"dependency cycle among: {', '.join(on_cycle)}")
        problems += [f"{rid}: blocked by a dependency cycle" for rid in stuck if rid not in on_cycle]
    return order, problems


def _reaches(start, rules):
    """True when `start` can reach itself by following `after` edges between the rules."""
    seen, todo = set(), [d for d in rules[start].after if d in rules]
    while todo:
        node = todo.pop()
        if node == start:
            return True
        if node not in seen:
            seen.add(node)
            todo.extend(d for d in rules[node].after if d in rules)
    return False


def render_index(rules, order):
    """The index in the shape of C-RULE v3: CONTRACT, RULES (ids as strings), MODULE_IDS, one `mod` line per rule."""
    n = len(order)
    out = [
        "// @generated by scripts/rules.py register. Do not edit: add rules with `python -I scripts/rules.py new ID`.",
        "//! The generated rules of the motive candidate sources, in run order (see `scripts/rules.py`).",
        "//!",
        "//! The built-in `SOURCES` run first and are not listed here. Only enabled rules run; a disabled rule",
        "//! is still compiled, so its tests run. `CONTRACT` must equal `RULE_CONTRACT` of `extension.rs`.",
        "",
        "use super::Rule;",
        "",
    ]
    for rid in order:
        out += [f'#[path = "{rid}/mod.rs"]', f"mod {rid};"]
    if order:
        out.append("")
    out.append(f"pub(super) const CONTRACT: u32 = {CONTRACT_VERSION};")
    out.append(f"pub(super) const RULES: [Rule; {n}] = [")
    for rid in order:
        out.append(f"    Rule {{ id: \"{rid}\", enabled: {'true' if rules[rid].enabled else 'false'}, source: {rid}::source }},")
    out.append("];")
    out.append(f"pub(super) const MODULE_IDS: [&str; {n}] = [")
    for rid in order:
        out.append(f"    {rid}::ID,")
    out.append("];")
    return ("\n".join(out) + "\n").encode("utf-8")


class Analysis:
    """The one result `check`, `context` and `list` read. `problems` are the rule-level ones (they block `sync`);
    `wiring` and `index` are reported next to them; `all_problems` is what a check says."""

    def __init__(self, layout, builtins, rules, order, expected, problems):
        self.layout, self.builtins, self.rules, self.order = layout, builtins, rules, order
        self.expected, self.problems = expected, problems
        self.wiring, self.index, self.contract, self.profiles = [], [], [], {}

    @property
    def all_problems(self):
        return self.problems + self.wiring + self.index + self.contract


def analyze(layout):
    builtins = builtin_ids(layout)
    rules, problems = load_rules(layout, builtins)
    order, more = order_rules(rules, builtins)
    problems += more
    expected = None
    if not problems:
        expected = render_index(rules, order)
        lines = expected.count(b"\n")
        if lines > MAX_INDEX_LINES:
            problems.append(f"index would pass {MAX_INDEX_LINES} lines ({lines}): split the family, keeping the order")
    a = Analysis(layout, builtins, rules, order, expected, problems)
    a.wiring = wiring_problems(layout)
    a.index = index_problems(a)
    a.contract = contract_problems(a)
    a.profiles = profiles(a)
    return a


def wiring_problems(layout):
    try:
        gaps = src.wiring_gaps(read_text(layout.candidates))
    except NotUtf8:
        return [f"{layout.rel(layout.candidates)}: not valid UTF-8"]
    return [f"candidates.rs is not wired: missing {gap} outside comments" for gap in gaps]


def profiles(a):
    """requested (manifests), index (index.rs text) and their status; always evidence from source text."""
    requested = index = None
    if a.expected is not None:
        requested = {"run_order": builtin_then(a.builtins, [r for r in a.order if a.rules[r].enabled]), "generated": [
            {"id": r, "enabled": a.rules[r].enabled, "after": list(a.rules[r].after)} for r in a.order]}
    if a.layout.index.is_file():
        try:
            parsed = src.parse_index(read_text(a.layout.index))
        except NotUtf8:
            parsed = None  # reported by `contract_problems`; the profile is then unknown
        if parsed is not None:
            index = {"path": a.layout.rel(a.layout.index), "run_order": builtin_then(a.builtins, [i for i, on in parsed if on]),
                     "generated": [{"id": i, "enabled": on} for i, on in parsed]}
    if requested is None or index is None:
        status = "unknown"
    else:
        status = "current" if a.layout.index.read_bytes().replace(b"\r\n", b"\n") == a.expected else "stale"
    return {"requested_profile": requested, "index_profile": index, "status": status, "evidence": "source-text"}


def index_problems(a):
    if a.expected is None:
        return []
    if not a.layout.index.is_file():
        return [f"{a.layout.rel(a.layout.index)} is missing: run `register`"]
    if a.layout.index.read_bytes().replace(b"\r\n", b"\n") != a.expected:
        return [f"{a.layout.rel(a.layout.index)} is stale: run `register`"]
    return []



def contract_problems(a):
    """The index must declare the contract version this tool renders (text of the index only)."""
    if not a.layout.index.is_file():
        return []
    try:
        found = src.index_contract(read_text(a.layout.index))
    except NotUtf8:
        return [f"{a.layout.rel(a.layout.index)}: not valid UTF-8"]
    if found == CONTRACT_VERSION:
        return []
    seen = "no CONTRACT constant" if found is None else f"CONTRACT {found}"
    message = f"{a.layout.rel(a.layout.index)} declares {seen}, contract {CONTRACT_VERSION} is expected: run `register`"
    return [message + (f" (migration: {RETIRED[found]})" if found in RETIRED else "")]


def builtin_then(builtins, order):
    return list(builtins) + list(order)


def check(layout):
    a = analyze(layout)
    return a.all_problems, a
