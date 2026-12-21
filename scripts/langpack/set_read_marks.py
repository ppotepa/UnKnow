"""Set the `read` mark of catalogue rows to "yes" where the engine was checked and reads the sentence right.

Usage: python -I scripts/langpack/set_read_marks.py JUDGEMENT.tsv [--dry-run]

The TSV has the columns id, example, hand, engine, message, judgement (and an optional note). Only rows whose
judgement is `reads-right` and whose hand mark is `no` change. In the catalogue, only the `read: "no"` field of the
row with that id is replaced; every other byte of the file stays as it is. Rows whose `read` has another value are
left alone and listed. The script prints how many rows it changed.
"""

import csv
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CATALOGUE = ROOT / "languages" / "en" / "catalogue"
READ_NO = re.compile(r'read: "no"')


def load_targets(tsv_path):
    with open(tsv_path, encoding="utf-8", newline="") as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    return [r["id"] for r in rows if r["judgement"] == "reads-right" and r["hand"] == "no"]


def main(argv):
    dry_run = "--dry-run" in argv
    args = [a for a in argv if a != "--dry-run"]
    if len(args) != 1:
        print("usage: set_read_marks.py JUDGEMENT.tsv [--dry-run]")
        return 2
    targets = load_targets(args[0])
    remaining = set(targets)
    skipped = []
    changed = 0
    for path in sorted(CATALOGUE.glob("*.ron")):
        with open(path, encoding="utf-8", newline="") as handle:
            lines = handle.readlines()
        touched = False
        for index, line in enumerate(lines):
            match = re.search(r'\(id: "([^"]+)"', line)
            if not match or match.group(1) not in remaining:
                continue
            row_id = match.group(1)
            remaining.discard(row_id)
            if len(READ_NO.findall(line)) != 1:
                skipped.append((row_id, "read is not \"no\""))
                continue
            lines[index] = READ_NO.sub('read: "yes"', line)
            changed += 1
            touched = True
        if touched and not dry_run:
            with open(path, "w", encoding="utf-8", newline="") as handle:
                handle.writelines(lines)
    for row_id in sorted(remaining):
        print(f"not found in the catalogue: {row_id}")
    for row_id, why in skipped:
        print(f"left alone: {row_id} ({why})")
    verb = "would change" if dry_run else "changed"
    print(f"{verb} {changed} rows")
    return 1 if remaining else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
