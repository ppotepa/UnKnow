"""Relations between the constructions of the grammar texts (B03F, constructions-2 for `impact`).

`same_sequence` is the duplicate check of `validate`: two constructions of one group with the same expanded sequence are a
conflict when their meanings differ (a `means` tag, or the recipe lines), and a note when they are the same. `impact` lists
what refers to one construction: the constructions that share its means tag, its template, its rules or its `requires`,
and the lines of the files under crates/ and docs/dialogs that name its ID or its means tag. A text search cannot tell
every reader (a tag read through a variable, a grammar given at run time), so `impact` says so in its `unknown` list.
"""
import os
import re
from pathlib import Path

from .grammar import check_words, requires_of
from .sources import qualified_id

TEXT_ROOTS = ("crates", "docs/dialogs")  # the static text search of `impact` (relative to the root)
SKIP_DIRS = {"target", ".git"}
MAX_TEXT_BYTES = 2 * 1024 * 1024  # larger files are not searched (generated data, not source)


def sequence_key(c):
    return " ".join(c["seq"].split())


def meaning_key(c):
    return ("means", c["means"]) if c["means"] is not None else ("recipe", tuple(c["semantics"]))


def meaning_text(c):
    return f"means {c['means']}" if c["means"] is not None else "recipe " + "; ".join(c["semantics"])


def where(qid, c):
    return f"{qid} ({c['path']}:{c['file_line']})"


def same_sequence(groups):
    """(problems, notes): the pairs of constructions in one group with the same expanded sequence, in file order."""
    problems, notes = [], []
    for name, group in groups.items():
        by_sequence = {}
        for c in group.grammar.constructions:
            by_sequence.setdefault(sequence_key(c), []).append((qualified_id(name, c["name"]), c))
        for key, items in by_sequence.items():
            for i, (qa, a) in enumerate(items):
                for qb, b in items[i + 1:]:
                    pair = f"{where(qa, a)} and {where(qb, b)} have the sequence {key!r}"
                    if meaning_key(a) == meaning_key(b):
                        notes.append({"kind": "same_meaning", "ids": [qa, qb], "message": f"{pair} with the same meaning"})
                    else:
                        problems.append({"kind": "conflict", "source": b["path"], "line": b["file_line"], "ids": [qa, qb],
                                         "lines": [a["file_line"], b["file_line"]],
                                         "message": f"{pair} but different meanings: {meaning_text(a)} / {meaning_text(b)}"})
    return problems, notes


def rules_used(group, c):
    used, _ = check_words(c["seq"].split(), c["seq_line"], group.grammar, {r["name"] for r in group.grammar.rules})
    return used


def text_hits(root, terms):
    """Lines of the text files under TEXT_ROOTS that contain a term as a whole word; `terms` are (kind, term) pairs."""
    patterns = [(kind, term, re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(term) + r"(?![A-Za-z0-9_-])")) for kind, term in terms]
    hits = []
    for relative in TEXT_ROOTS:
        base = root / relative
        for dirpath, dirnames, filenames in os.walk(base) if base.is_dir() else []:
            dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
            for name in sorted(filenames):
                path = Path(dirpath) / name
                if path.stat().st_size > MAX_TEXT_BYTES:
                    continue
                data = path.read_bytes()
                if b"\0" in data:
                    continue
                shown = Path(os.path.relpath(path, root)).as_posix()
                for number, line in enumerate(data.decode("utf-8", errors="replace").split("\n"), 1):
                    for kind, term, pattern in patterns:
                        if pattern.search(line):
                            hits.append({"kind": kind, "term": term, "path": shown, "line": number, "text": line.strip()[:160]})
    return hits


def impact(root, groups, qid, group, c):
    """What refers to one construction; every list is sorted, every hit has its file and line."""
    others = [(qualified_id(name, x["name"]), g, x) for name, g in groups.items() for x in g.grammar.constructions
              if qualified_id(name, x["name"]) != qid]
    uses = {q: rules_used(g, x) for q, g, x in others}
    here = rules_used(group, c)
    tag, template = c["means"], c["template"]
    refers = {
        "required_by": sorted(q for q, g, x in others if g is group and c["name"] in requires_of(x)),
        "template_instances": sorted(q for q, g, x in others if template is not None and g is group and x["template"] == template),
        "same_means_tag": sorted(q for q, g, x in others if tag is not None and x["means"] == tag),
        "rules": sorted(here),
        "same_rules": sorted(q for q, g, x in others if here & uses[q]),
    }
    terms = [("id", c["name"])] + ([("means", tag)] if tag not in (None, "none") else [])
    hits = text_hits(root, terms)
    unknown = [{"status": "UNKNOWN", "what": "code that reads the means tag or the recipe lines",
                "reason": "a text search finds names, not readers: a tag read through a variable, a generated name or a grammar "
                          "given to graph::load at run time is not seen"}]
    if tag == "none":
        unknown.append({"status": "UNKNOWN", "what": "readers of `means none`",
                        "reason": "`none` names no tag, so its readers cannot be told from every other `none`"})
    if tag is None:
        unknown.append({"status": "UNKNOWN", "what": "readers of the recipe",
                        "reason": "the compiled recipe is bound by the chart reader at run time; its callers are not traced"})
    if not hits:
        unknown.append({"status": "UNKNOWN", "what": f"files naming {c['name']}",
                        "reason": "no hit under " + " or ".join(TEXT_ROOTS) + " is not proof of no reader"})
    return {
        "construction": {"id": qid, "file": c["path"], "line": c["file_line"], "template": template, "means": tag,
                         "recipe": c["semantics"], "seq": sequence_key(c)},
        "refers": refers,
        "text": {"roots": list(TEXT_ROOTS), "terms": [{"kind": k, "term": t} for k, t in terms], "hits": hits},
        "unknown": unknown,
    }
