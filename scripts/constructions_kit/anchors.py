"""Handler anchors of a construction (B03F, lingua-graph R3): the source lines that dispatch on its means tag.

A means tag is dispatched by a match arm whose pattern is the tag as a string literal: `"tell" =>`, `| "tell" if`,
`"tell" |`. The search is a static text search of the files that read the tags (the handler files, and every file of
crates/town/src except test files and files under a tests folder). Comment lines, and a literal that is only compared or
returned, are not anchors. A construction with no means tag (a recipe, which crates/lingua/src/english/graph/bind.rs
compiles for every recipe) has none, and a tag with no arm has none: both are `UNKNOWN`.
"""
import os
import re
from pathlib import Path

from .grammar import read_text

UNKNOWN = "UNKNOWN"
HANDLER_FILES = (
    "crates/lingua/src/english/dialogue/meaning.rs",
    "crates/lingua/src/english/questions.rs",
    "crates/lingua/src/english/graph/meaning.rs",
)
HANDLER_DIRS = ("crates/town/src",)
# Files of those folders that match tag words without dispatching on a means tag: the `--organic` flag parser matches
# the words `all` and `none`, which are also means tags.
NOT_DISPATCH = ("crates/town/src/features.rs",)


def is_test_file(relative):
    """A test file: named tests.rs or *_tests.rs, or inside a folder named tests."""
    parts = Path(relative).parts
    return parts[-1] == "tests.rs" or parts[-1].endswith("_tests.rs") or "tests" in parts[:-1]


class Handlers:
    """The lines of the handler files of one checkout, read once; `anchors(tag)` is the arms that dispatch on a tag."""

    def __init__(self, root):
        paths = {root / relative for relative in HANDLER_FILES}
        for relative in HANDLER_DIRS:
            if (root / relative).is_dir():
                paths.update(Path(p) for p in (root / relative).rglob("*.rs"))
        self.lines = []  # (path relative to the root, line number, text)
        for path in sorted(paths):
            if not path.is_file():
                continue
            relative = Path(os.path.relpath(path, root)).as_posix()
            if is_test_file(relative) or relative in NOT_DISPATCH:
                continue
            for number, text in enumerate(read_text(path).split("\n"), 1):
                if not text.lstrip().startswith("//"):
                    self.lines.append((relative, number, text))

    def anchors(self, tag):
        """`path:line` of every arm that names the tag, in file order; ["UNKNOWN"] when there is none or no tag."""
        if not tag:
            return [UNKNOWN]
        arm = re.compile(r'"' + re.escape(tag) + r'"\s*(=>|\||if\b)')
        found = [f"{relative}:{number}" for relative, number, text in self.lines if arm.search(text)]
        return found or [UNKNOWN]
