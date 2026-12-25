#!/usr/bin/env python3
"""No number stands for two decisions: every row `| N |` of section 4 of docs/FOUNDATION.md has its own number.

    python -I -B scripts/check_decisions.py [FILE]

Branches that leave main at the same commit number their decisions from the same place, and a merge keeps both
rows without a conflict. Exit 0 when every number is one row, 1 with each duplicate named, 2 when the file or its
section 4 is not found.
"""

from pathlib import Path
import re
import sys

ROW = re.compile(r"^\|\s*(\d+)\s*\|")
SECTION = "## 4."


def duplicates(text: str) -> list[int]:
    """Numbers that stand in more than one row `| N |` of section 4."""
    seen: dict[int, int] = {}
    inside = False
    for line in text.splitlines():
        if line.startswith("## "):
            inside = line.startswith(SECTION)
            continue
        found = ROW.match(line) if inside else None
        if found:
            number = int(found.group(1))
            seen[number] = seen.get(number, 0) + 1
    return sorted(number for number, count in seen.items() if count > 1)


def main(arguments: list[str]) -> int:
    path = Path(arguments[0]) if arguments else Path(__file__).resolve().parent.parent / "docs" / "FOUNDATION.md"
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"check_decisions: {path}: {error}", file=sys.stderr)
        return 2
    if not any(line.startswith(SECTION) for line in text.splitlines()):
        print(f"check_decisions: {path} has no section 4", file=sys.stderr)
        return 2
    twice = duplicates(text)
    for number in twice:
        print(f"decision {number} stands in more than one row of section 4")
    return 1 if twice else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
