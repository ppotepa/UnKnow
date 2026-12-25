"""Classify workspace test results against the historical failures in scripts/historical-failures.txt."""

import argparse
import csv
from pathlib import Path
import re


def historical_failures(plan):
    _, marker, table = plan.partition("#### A1. Historical workspace baseline")
    if not marker:
        raise ValueError("the historical baseline is missing")
    rows = re.findall(r"^\| (\S+) (library|binary|integration)(?: (\S+))? \| `([^`]+)` \|$", table, re.M)
    if not rows:
        raise ValueError("the historical baseline has no test rows")
    kinds = {"library": "lib", "binary": "bin", "integration": "test"}
    binaries = {"app-game": "uknown", "app-headless": "uknown-headless"}
    return {
        (package, kinds[kind], target or (binaries[package] if kind == "binary" else package), test)
        for package, kind, target, test in rows
    }


COLUMNS = ["package", "kind", "target", "test", "outcome"]


def observed_outcomes(rows):
    """Outcomes by (package, kind, target, test). An empty record is an error: nothing was observed."""
    results = {}
    for row in rows:
        identity = tuple(row[key] for key in ("package", "kind", "target", "test"))
        outcome = row["outcome"]
        if None in row or not all(identity) or outcome not in ("ok", "FAILED", "ignored"):
            raise ValueError(f"invalid outcome row {row}")
        old = results.setdefault(identity, outcome)
        if old != outcome:
            raise ValueError(f"conflicting outcomes for {identity}")
    if not results:
        raise ValueError("the outcome record names no test: nothing was observed")
    return results


def read_outcomes(path):
    """Read the five-column TSV of one gate run; a missing file, other columns or no rows is a ValueError."""
    try:
        stream = path.open(encoding="utf-8-sig", newline="")
    except OSError as error:
        raise ValueError(f"cannot read the outcome record {path}: {error}") from error
    with stream:
        reader = csv.DictReader(stream, delimiter="\t")
        if reader.fieldnames != COLUMNS:
            raise ValueError(f"the outcome record needs the columns {COLUMNS}, found {reader.fieldnames}")
        return observed_outcomes(reader)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("results", type=Path)
    args = parser.parse_args()
    try:
        baseline = historical_failures(args.plan.read_text(encoding="utf-8-sig"))
        outcomes = read_outcomes(args.results)
    except (OSError, ValueError) as error:
        raise SystemExit(f"compare-gate: {error}")
    failed = {key for key, outcome in outcomes.items() if outcome == "FAILED"}
    passed = {key for key, outcome in outcomes.items() if outcome == "ok"}
    groups = (
        ("still failing", baseline & failed),
        ("now passing", baseline & passed),
        ("unobserved", baseline - failed - passed),
        ("new failures", failed - baseline),
    )
    print(f"Observed {len(outcomes)} named test outcomes")
    for label, keys in groups:
        print(f"{label} ({len(keys)})")
        for package, kind, target, test in sorted(keys):
            print(f"  {package} {kind} {target} {test}")


if __name__ == "__main__":
    main()
