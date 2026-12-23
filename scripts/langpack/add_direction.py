#!/usr/bin/env python3
"""Give constructions with a recipe a `direction`, from the speaking check.

usage: add_direction.py SPEAK_CHECK_TSV [CONSTRUCTIONS_DIR] [--means] [--only FILE] [--input]

The TSV is written by `lingua-bench --speak-check`. Only blocks whose recipe (`meaning: (`) has no `direction` yet are
touched, so the script can run again after a group.

* By default a block gets `direction: Both,` when it has examples and every one has the verdict `same`.
* `--means` also takes blocks whose examples are all `same`, `means` (other words read back as the same message) or
  `open` (nothing named to say), with at least one that is not `open`. This covers rows with a clause meaning and rows
  with open slots: the check says them like any other.
* `--only FILE` limits the run to the names listed in FILE, one a line (a group of rows).
* `--input` instead gives every block still without a direction `direction: Input,` with a comment naming the verdict
  that keeps it from being said.

Prints the names it changed.
"""
import re
import sys
from pathlib import Path

DEFAULT_DIR = Path(__file__).resolve().parents[2] / "languages" / "en" / "constructions"
BLOCK = re.compile(r"(?=Construction\()")
NAME = re.compile(r'name: "([^"]+)"')
HEAD = re.compile(r'head: "(?:[^"\\]|\\.)*",?')

WHY = {
    "no-row": "no row says the message it reads back",
    "unfilled": "an item of the row cannot be filled from the message",
    "other": "said back, it is read as another message",
    "no-message": "an example of it gives no message of its own",
    "open": "its examples point at something nobody has named",
}


def verdicts(tsv_path):
    found = {}
    for line in Path(tsv_path).read_text(encoding="utf-8").splitlines()[1:]:
        cols = line.split("\t")
        if len(cols) >= 3:
            found.setdefault(cols[0], []).append(cols[2])
    return found


def may_be_said(of, means):
    if not of:
        return False
    if not means:
        return all(v == "same" for v in of)
    return all(v in ("same", "means", "open") for v in of) and any(v != "open" for v in of)


def reason(of):
    if not of:
        return "the speaking check has no example of it"
    if may_be_said(of, True):
        return "not yet tried as a speaker: the check says its examples in other words"
    for verdict, why in WHY.items():
        if verdict in of:
            return why
    return "not yet tried as a speaker"


def edit(block, direction, comment):
    """The block with the direction after the head of its recipe, or None when it has no recipe or has a direction."""
    at = block.find("meaning: (")
    if at < 0 or "direction:" in block[at:]:
        return None
    head = HEAD.search(block, at)
    if not head:
        return None
    start = block.rfind("\n", 0, head.start()) + 1
    said = head.group(0).rstrip(",") + ","
    if not block[start : head.start()].strip():
        indent = block[start : head.start()]
        note = f"{indent}// Input: {comment}.\n" if comment else ""
        return block[:start] + note + indent + said + f"\n{indent}direction: {direction}," + block[head.end() :]
    out = block[: head.start()] + said + f" direction: {direction}," + block[head.end() :]
    if comment:
        line = out.rfind("\n", 0, at) + 1
        indent = " " * (len(out[line:]) - len(out[line:].lstrip(" ")))
        out = out[:line] + f"{indent}// Input: {comment}.\n" + out[line:]
    return out


def main(argv):
    flags = {a for a in argv if a in ("--means", "--input")}
    rest = [a for a in argv[1:] if a not in flags]
    only = None
    if "--only" in rest:
        i = rest.index("--only")
        only = set(Path(rest[i + 1]).read_text(encoding="utf-8").split())
        del rest[i : i + 2]
    if len(rest) not in (1, 2):
        raise SystemExit(__doc__)
    folder = Path(rest[1]) if len(rest) == 2 else DEFAULT_DIR
    of = verdicts(rest[0])
    changed = []
    for path in sorted(folder.glob("*.ron")):
        text = path.read_bytes().decode("utf-8")
        crlf = "\r\n" in text
        blocks = BLOCK.split(text.replace("\r\n", "\n"))
        for i, block in enumerate(blocks):
            name = NAME.search(block)
            if not block.startswith("Construction(") or not name:
                continue
            name = name.group(1)
            if only is not None and name not in only:
                continue
            if "--input" in flags:
                new = edit(block, "Input", reason(of.get(name, [])))
            elif may_be_said(of.get(name, []), "--means" in flags):
                new = edit(block, "Both", None)
            else:
                new = None
            if new is not None:
                blocks[i] = new
                changed.append(name)
        out = "".join(blocks)
        if crlf:
            out = out.replace("\n", "\r\n")
        if out != text:
            path.write_bytes(out.encode("utf-8"))
    print("\n".join(changed))
    print(f"{len(changed)} recipes changed", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv)
