"""Where the grammar texts of the chart reader live, and what is known of them without reading the Rust (B03F).

The bundled files are found from the `include_str!` lines of the files that bundle them, and the semantic inputs
read at build time from the string constants of crates/lingua/build.rs. A grammar text has a group: its
file stem, with the part after `-` dropped, so turns.txt and turns-2.txt are the group `turns`. The texts of a group are
joined in runtime order, as dialogue.rs joins them (`TURNS_TEXT.concat()`); every construction keeps its own file and
its own line. The semantic inputs (families.txt, verbs.txt) have no group: they are hashed, not parsed. Every source,
grammar or not, contributes to `source_digest`, the input digest `context`, `new` and `register` report.
"""
import hashlib
import os
import re
from pathlib import Path

from .grammar import GrammarError, ToolError, graph_problems, parse_grammar, read_text, resolve

CONSUMERS = (  # (file that includes a grammar text, its constant, role, required)
    ("crates/lingua/src/english/graph/mod.rs", "GRAMMAR", "chart reader (bundled grammar)", True),
    ("crates/lingua/src/english/composition.rs", "SPEC", "question composition grammar (bundled)", False),
)
INLINE_INCLUDES = (  # (file under english/ that includes texts, the texts it includes in runtime order, role, grammar?)
    ("questions.rs", ("questions.txt",), "question grammar (bundled)", True),
    ("dialogue.rs", ("turns.txt", "turns-2.txt"), "dialogue grammar (bundled; the two texts are one grammar)", True),
    ("families.rs", ("families.txt",), "semantic input (families)", False),
)
BUILD_READS = (  # (file that reads a text by a string constant at build time, its inputs, role, grammar?)
    ("crates/lingua/build.rs", ("verbs.txt",), "semantic input (verbs, read by build.rs)", False),
)
LAB_FILE, TESTS_ROOT = "crates/lingua/src/english/graph/mod.rs", "crates/lingua"
ENGLISH = "crates/lingua/src/english/"


def inside_root(root, path):
    try:
        return os.path.normcase(os.path.commonpath([str(root), str(path.resolve())])) == os.path.normcase(str(root))
    except ValueError:
        return False


def group_of(relative):
    """The group of a grammar text: its file stem up to the first `-` (turns-2.txt is in the group turns)."""
    return Path(relative).stem.split("-")[0]


def qualified_id(group, name):
    return f"en/{group}:{name}"


def split_qualified(ident):
    """(group, name) of a qualified ID `en/GROUP:NAME`, or None for a bare name."""
    if ident.startswith("en/") and ":" in ident:
        group, name = ident[3:].split(":", 1)
        return group, name
    return None


def discover(root):
    """The bundled grammar texts and semantic inputs, from the include_str! lines of the files that bundle them."""
    sources, problems = [], []

    def add_source(consumer, const, role, group, text, offset, relative):
        """One included text: the line of its include, its file if it is inside the root and present, else a problem."""
        target = Path(os.path.normpath((root / consumer).parent / relative))
        line = text[: offset].count("\n") + 1
        exists = inside_root(root, target) and target.is_file()
        if not exists:
            problems.append({"kind": "invalid_path", "source": relative, "line": line,
                             "message": f"include of {const} is outside the root or missing: {relative}"})
        path = Path(os.path.relpath(target, root)).as_posix() if inside_root(root, target) else relative
        sources.append({"consumer": consumer, "line": line, "const": const, "role": role, "group": group,
                        "path": path, "file": target if exists else None})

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
        add_source(consumer, const, role, group_of(match.group(1)), text, match.start(), match.group(1))
    for relative, expected, role, grammar in INLINE_INCLUDES:
        consumer = ENGLISH + relative
        cpath = root / consumer
        if not cpath.is_file():
            continue
        text = read_text(cpath)
        includes = [match for match in re.finditer(r'include_str!\(\s*"([^"]+)"\s*\)', text)
                    if Path(match.group(1)).name in expected]
        if tuple(Path(match.group(1)).name for match in includes) != expected:
            raise ToolError(f"unexpected bundled inputs in {consumer}; expected {', '.join(expected)} in order")
        for match in includes:
            add_source(consumer, Path(match.group(1)).stem, role,
                       group_of(match.group(1)) if grammar else None, text, match.start(), match.group(1))
    for consumer, expected, role, grammar in BUILD_READS:
        cpath = root / consumer
        if not cpath.is_file():
            continue
        text = read_text(cpath)
        reads = [m for m in re.finditer(r'const\s+\w+\s*:\s*&str\s*=\s*"([^"]+)"\s*;', text)
                 if Path(m.group(1)).name in expected]
        if tuple(Path(m.group(1)).name for m in reads) != expected:
            raise ToolError(f"unexpected build-time inputs in {consumer}; expected {', '.join(expected)} in order")
        for m in reads:
            add_source(consumer, Path(m.group(1)).stem, role, None, text, m.start(), m.group(1))
    return sources, problems


def grammar_groups(sources):
    """The grammar texts that are present, as {group: [source, ...]} in runtime order."""
    groups = {}
    for s in sources:
        if s["group"] is not None and s["file"] is not None:
            groups.setdefault(s["group"], []).append(s)
    return groups


class Group:
    """One group as the runtime compiles it: its texts joined in order, parsed and resolved, with each construction's file.

    A GrammarError names the file and the line in that file. `at` maps a line of the joined text back to its file.
    """

    def __init__(self, name, members):
        self.name, self.members = name, members
        self.texts = [read_text(s["file"]) for s in members]
        for s, text in zip(members[:-1], self.texts[:-1]):
            if not text.endswith("\n"):
                raise GrammarError(text.count("\n") + 1, f"{s['path']} does not end with a newline, so it would join "
                                                         f"the next text of {name}", s["path"])
        try:
            self.grammar = parse_grammar("".join(self.texts))
            self.refs = resolve(self.grammar)
        except GrammarError as exc:
            path, line = self.at(exc.line)
            raise GrammarError(line, exc.message, path) from exc
        for c in self.grammar.constructions:
            c["path"], c["file_line"] = self.at(c["line"])

    def at(self, line):
        """The path of the file and the line in that file, of a line of the joined text."""
        offset = 0
        for index, (s, text) in enumerate(zip(self.members, self.texts)):
            count = text.count("\n")
            if line <= offset + count or index == len(self.members) - 1:
                return s["path"], line - offset
            offset += count
        raise ToolError(f"group {self.name} has no text")

    def problems(self):
        """Prerequisite problems, each with the file and the line of its construction."""
        owner = {c["name"]: c for c in self.grammar.constructions}
        out = []
        for p in graph_problems(self.grammar):
            if p["line"] is None:
                path = owner[p["construction"]]["path"] if p["construction"] in owner else self.members[0]["path"]
                out.append({**p, "source": path})
            else:
                path, line = self.at(p["line"])
                out.append({**p, "source": path, "line": line})
        return out


def load_groups(sources, problems):
    """Every grammar group that compiles, by name; a group that does not compile adds a `compile` problem and is left out."""
    groups = {}
    for name, members in grammar_groups(sources).items():
        try:
            groups[name] = Group(name, members)
        except GrammarError as exc:
            problems.append({"kind": "compile", "source": exc.source, "line": exc.line, "message": exc.message})
    return groups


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


def source_digest(sources):
    """The input digest of the bundled sources (grammar texts and semantic inputs), as `context` reports it,
    with the list of what was hashed."""
    h, info = hashlib.sha256(), []
    for s in sources:
        if s["file"] is None:
            info.append({"path": s["path"], "role": s["role"], "present": False})
            continue
        data = read_text(s["file"]).encode("utf-8")
        h.update(s["path"].encode("utf-8") + b"\0" + data + b"\0")
        info.append({"path": s["path"], "role": s["role"], "present": True, "bytes": len(data),
                     "sha256": "sha256:" + hashlib.sha256(data).hexdigest()})
    return "sha256:" + h.hexdigest(), info
