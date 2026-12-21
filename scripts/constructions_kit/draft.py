"""Drafts of constructions and their registration (ID B03F write half, contract C3).

A draft lives in `languages/en/drafts/ID.txt`: the syntax of the grammar text, with a header of `# key: value` comment lines
(id, view, requires, source-digest, accepted, rejected, affected-tests, binding). The runtime never includes a draft.
`new` writes the draft and nothing else. `register` checks it against the active grammar text and inserts its block at the
end of the text through a temporary file and `os.replace`; it refuses on any problem and then changes nothing, and a second
`register` of the same draft finds the block in place and changes nothing.
"""
import os
import re

from .grammar import (GrammarError, ToolError, block_text, construction_digest, graph_problems, parse_grammar, read_text,
                      requires_of, resolve, split_word, strip_comment, valid_name)
from .sources import discover, inside_root, load_groups, primary_of, qualified_id, source_digest

DRAFTS = "languages/en/drafts"
FAMILIES = "languages/en/families.txt"
HEADER_KEY = re.compile(r"#\s*([a-z][a-z-]*):\s*(.*)$")
PATTERN = re.compile(r"[A-Za-z0-9_+-]+")

# Tests set this to a callable `(temp, target)` run after the temporary file is complete and before the replace.
before_replace = None


class SimulatedCrash(BaseException):
    """Stands for a process killed between the temporary file and the replace: nothing cleans up after it."""


def draft_path(ident):
    return f"{DRAFTS}/{ident}.txt"


def problem(kind, message, **more):
    return {"kind": kind, "message": message, **more}


def active(root):
    """The bundled source, its raw bytes, its text with LF line ends and its parsed form; the grammar must be valid."""
    sources, problems = discover(root)
    primary = primary_of(sources)
    if primary is None:
        raise ToolError("the bundled chart grammar (GRAMMAR) is not readable: " + "; ".join(p["message"] for p in problems))
    raw = primary["file"].read_bytes()
    text = read_text(primary["file"])
    g = parse_grammar(text)
    resolve(g)
    return sources, primary, raw, text, g


def read_draft(text):
    """The header (key to list of values) of the leading comment lines, and the body after them."""
    header, lines, start = {}, text.split("\n"), 0
    for i, raw in enumerate(lines):
        stripped = raw.strip()
        if stripped and not stripped.startswith("#"):
            break
        match = HEADER_KEY.match(stripped)
        if match:
            header.setdefault(match.group(1), []).append(match.group(2).strip())
        start = i + 1
    return header, "\n".join(lines[start:]).strip("\n") + "\n"


def cleaned(lines):
    """The lines without comments and blank lines, as `block_text` gives a block of the active text."""
    return "\n".join(p for p in (strip_comment(line).strip() for line in lines) if p)


def draft_text(ident, digest, requires, view, seq):
    head = [
        f"# draft of the construction {ident}: the runtime never reads it; `constructions.py register {ident}` inserts it",
        f"# id: {ident}",
        f"# view: {view}",
        f"# requires: {', '.join(requires) or 'none'}",
        f"# source-digest: {digest}",
        "# Fill in before registering: `# accepted: LINE` for each line the construction must read (the same lines as",
        "# `example` below), `# rejected: LINE` for lines it must not, `# affected-tests: PATH`, and, as B03A names them,",
        "# `# binding: TEMPLATE VIEW PATTERN`.",
        "",
        f"construction {ident}",
        f"  seq     {seq}",
        "  means   none",
        "  level   A1",
    ]
    if requires:
        head.append(f"  requires {' '.join(requires)}")
    return "\n".join(head) + "\n"


def write_new(target, data, tag):
    """Writes `data` to `target` through a temporary file in the same folder and `os.replace`. Returns the name of a
    leftover temporary file of an earlier, interrupted run that was removed first, if there was one."""
    tmp = target.with_name(f"{target.name}.{tag}.tmp")
    stale = tmp.name if tmp.exists() else None
    if stale:
        tmp.unlink()
    target.parent.mkdir(parents=True, exist_ok=True)
    try:
        with open(tmp, "wb") as handle:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        if before_replace is not None:
            before_replace(tmp, target)
        os.replace(tmp, target)
    except Exception:
        tmp.unlink(missing_ok=True)
        raise
    return stale


def drafts_inside(root):
    folder = root / DRAFTS
    return inside_root(root, folder.resolve() if folder.exists() else folder)


def other_homes(sources, primary, ident):
    """The qualified IDs of the constructions named `ident` in the grammar groups other than the primary text's group."""
    groups = load_groups(sources, [])
    return [qualified_id(name, c["name"]) for name, group in groups.items() if name != primary["group"]
            for c in group.grammar.constructions if c["name"] == ident]


def cmd_new(root, ident, requires_text, view, dry_run):
    out = {"ok": False, "command": "new", "id": ident, "evidence": "source-text", "dry_run": dry_run, "written": False}
    if not valid_name(ident):
        return {**out, "problems": [problem("invalid_id", f"'{ident}' is not a name: letters, digits, '_' and '-' only")]}, 1
    sources, primary, _, _, g = active(root)
    names = {c["name"] for c in g.constructions}
    requires = [r for r in re.split(r"[,\s]+", requires_text) if r]
    problems = []
    if ident in names:
        problems.append(problem("duplicate_id", f"construction {ident} is already in {primary['path']}"))
    problems += [problem("duplicate_id", f"{qid} already has the construction {ident}") for qid in other_homes(sources, primary, ident)]
    for target in requires:
        if target == ident:
            problems.append(problem("prerequisite_cycle", f"{ident} cannot require itself"))
        elif target not in names:
            problems.append(problem("unknown_parent", f"construction {ident} would require unknown construction {target}"))
    target_file = root / draft_path(ident)
    if not drafts_inside(root):
        problems.append(problem("invalid_path", f"{DRAFTS} is outside the root"))
    if not g.classes:
        problems.append(problem("no_class", "the grammar declares no class to start the draft from"))
    if problems:
        return {**out, "problems": problems}, 1
    digest, _ = source_digest(sources)
    text = draft_text(ident, digest, requires, view.replace("\n", " "), "END" if "END" in g.classes else g.classes[0])
    exists = target_file.is_file()
    out |= {"path": draft_path(ident), "draft": text, "exists": exists, "source_digest": digest}
    if exists and target_file.read_bytes().decode("utf-8").replace("\r\n", "\n") != text:
        return {**out, "problems": [problem("draft_exists", f"{draft_path(ident)} exists and differs: it is not overwritten")]}, 1
    if dry_run or exists:
        return {**out, "ok": True, "status": "unchanged" if exists else "dry run", "problems": []}, 0
    write_new(target_file, text.encode("utf-8"), ident)
    return {**out, "ok": True, "written": True, "status": "written", "problems": []}, 0


def binding_problems(root, g, rows):
    """Rows `TEMPLATE VIEW PATTERN` of the header, when there are any: shape, known template and view, no duplicates."""
    problems, seen, notes = [], {}, []
    families = root / FAMILIES
    views = None
    if families.is_file():
        views = {w[1] for w in (ln.split() for ln in read_text(families).split("\n") if ln.startswith("view ")) if len(w) > 1}
    elif rows:
        notes.append(f"views not checked: {FAMILIES} is absent")
    templates = {t["name"] for t in g.templates}
    for n, row in enumerate(rows, 1):
        parts = row.split()
        where = {"row": n, "file": "draft header"}
        if len(parts) != 3 or not PATTERN.fullmatch(parts[2]):
            problems.append(problem("bad_binding", f"binding row {n} is not `TEMPLATE VIEW PATTERN`: {row!r}", **where))
            continue
        template, view, _ = parts
        if template not in templates:
            problems.append(problem("bad_binding", f"binding row {n}: unknown template {template}", **where))
        if views is not None and view not in views:
            problems.append(problem("bad_binding", f"binding row {n}: unknown view {view}", **where))
        if tuple(parts) in seen:
            problems.append(problem("duplicate_binding", f"binding rows {seen[tuple(parts)]} and {n} have the same keys {parts}", **where))
        seen.setdefault(tuple(parts), n)
    return problems, notes


def draft_problems(root, ident, header, body, g):
    """What is wrong with the draft by itself and against the active grammar, before the block is inserted."""
    problems = []
    lines = body.split("\n")[:-1]
    heads = [split_word(strip_comment(ln).strip()) for ln in lines if strip_comment(ln).strip() and ln[:1] not in " \t"]
    first = heads[0][1].split("=")[0].strip() if heads else None
    if [h[0] for h in heads] != ["construction"] or first != ident:
        problems.append(problem("draft_shape", f"a draft holds exactly one `construction {ident}` block and nothing else"))
    if header.get("id") != [ident]:
        problems.append(problem("draft_header", f"header `id` is {header.get('id')}, not [{ident!r}]"))
    if not header.get("source-digest"):
        problems.append(problem("draft_header", "the header has no `source-digest`: write the draft with `new`"))
    for test in header.get("affected-tests", []):
        path = root / test
        if not inside_root(root, path) or not path.is_file():
            problems.append(problem("invalid_path", f"affected test {test!r} is outside the root or missing"))
    rows, notes = binding_problems(root, g, header.get("binding", []))
    return problems + rows, notes


def cmd_register(root, ident, expect_digest=None):
    """Insert the draft of `ident` into the active text. `expect_digest` (from `context`) stands for the digest of the header."""
    out = {"ok": False, "command": "register", "id": ident, "evidence": "source-text", "written": False}
    if not valid_name(ident):
        return {**out, "problems": [problem("invalid_id", f"'{ident}' is not a name")]}, 1
    sources, primary, raw, text, g = active(root)
    path = root / draft_path(ident)
    if not drafts_inside(root) or not path.is_file():
        return {**out, "problems": [problem("no_draft", f"{draft_path(ident)} is missing: write it with `new {ident}`")]}, 1
    header, body = read_draft(read_text(path))
    problems, notes = draft_problems(root, ident, header, body, g)
    problems += [problem("duplicate_id", f"{qid} already has the construction {ident}: nothing is inserted")
                 for qid in other_homes(sources, primary, ident)]
    block = cleaned(body.split("\n"))
    existing = next((c for c in g.constructions if c["name"] == ident), None)
    if existing is not None:
        if block_text(g, existing["start"], existing["end"]) == block:
            return {**out, "ok": True, "status": "already registered", "path": primary["path"], "line": existing["line"],
                    "problems": [], "notes": notes}, 0
        problems.append(problem("duplicate_id", f"construction {ident} is in {primary['path']} at line {existing['line']} "
                                                f"with another block: nothing is replaced"))
    digest, _ = source_digest(sources)
    wanted = expect_digest or (header.get("source-digest") or [None])[0]
    if existing is None and wanted is not None and wanted != digest:
        problems.append(problem("stale_source", f"the grammar changed since the digest {wanted} was taken: it is now {digest}",
                                expected=wanted, current=digest))
    if problems:
        return {**out, "problems": problems, "notes": notes}, 1
    eol = b"\r\n" if b"\r\n" in raw else b"\n"
    shown = body.strip("\n")
    merged = text + ("" if text.endswith("\n") else "\n") + "\n" + shown + "\n"
    try:
        merged_grammar = parse_grammar(merged)
        resolve(merged_grammar)
    except GrammarError as exc:
        return {**out, "problems": [problem("compile", exc.message, merged_line=exc.line, draft=draft_path(ident))],
                "notes": notes}, 1
    problems = graph_problems(merged_grammar)
    new = next((c for c in merged_grammar.constructions if c["name"] == ident), None)
    if new is None or not new["examples"]:
        problems.append(problem("no_example", f"construction {ident} has no `example` line: a draft needs an accepted example"))
    accepted = header.get("accepted")
    if new is not None and accepted and sorted(accepted) != sorted(new["examples"]):
        problems.append(problem("draft_header", "the `accepted` lines of the header and the `example` lines of the block differ"))
    listed = [] if header.get("requires") in (None, ["none"]) else sorted(t for v in header["requires"] for t in re.split(r"[,\s]+", v) if t)
    if new is not None and listed != sorted(requires_of(new)):
        problems.append(problem("draft_header", "the `requires` of the header and of the block differ"))
    if problems:
        return {**out, "problems": problems, "notes": notes}, 1
    head = raw if raw.endswith(b"\n") else raw + eol
    data = head + eol + eol.join(shown.encode("utf-8").split(b"\n")) + eol
    stale = write_new(primary["file"], data, ident)
    return {**out, "ok": True, "written": True, "status": "registered", "path": primary["path"], "line": new["line"],
            "construction_digest": construction_digest(merged_grammar, new),
            "lines_added": data.count(b"\n") - raw.count(b"\n"), "removed_stale_temp": stale,
            "problems": [], "notes": notes}, 0
