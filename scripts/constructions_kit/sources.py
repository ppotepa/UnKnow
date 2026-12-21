"""Where the active grammar text of the chart reader lives, and what is known of it without reading the Rust (B03F).

Moved out of scripts/constructions.py unchanged, with `source_digest` (the input digest `context` reports) added so that
`new` and `register` use the very same value. The bundled files are found from the `include_str!` lines that bundle them.
"""
import hashlib
import os
import re
from pathlib import Path

from .grammar import ToolError, read_text

CONSUMERS = (  # (file that includes the grammar text, its constant, role, required)
    ("crates/lingua/src/english/graph/mod.rs", "GRAMMAR", "chart reader (bundled grammar)", True),
    ("crates/lingua/src/english/composition.rs", "SPEC", "question composition grammar (bundled)", False),
)
LAB_FILE, TESTS_ROOT = "crates/lingua/src/english/graph/mod.rs", "crates/lingua"
ENGLISH = "crates/lingua/src/english/"
INLINE_INCLUDES = (
    ("questions.rs", "questions", ("questions.txt",)),
    ("dialogue.rs", "dialogue", ("turns.txt", "turns-2.txt")),
    ("families.rs", None, ("families.txt",)),
    ("entry/overlay.rs", None, ("verbs.txt",)),
)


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
        add_source(consumer, const, role, const, text, match.start(), match.group(1))
    for relative, group, expected in INLINE_INCLUDES:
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
            add_source(consumer, Path(match.group(1)).stem, group or "semantic input",
                       group, text, match.start(), match.group(1))
    return sources, problems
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



def source_digest(sources):
    """The input digest of the bundled sources, as `context` reports it, with the list of what was hashed."""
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
