"""Classify workspace test results against the historical failures in fixtures/gate-baseline.txt."""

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


def observed_outcomes(rows):
    results = {}
    for row in rows:
        identity = tuple(row[key] for key in ("package", "kind", "target", "test"))
        outcome = row["outcome"]
        if not all(identity) or outcome not in ("ok", "FAILED", "ignored"):
            raise ValueError(f"invalid outcome row {row}")
        old = results.setdefault(identity, outcome)
        if old != outcome:
            raise ValueError(f"conflicting outcomes for {identity}")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("results", type=Path)
    args = parser.parse_args()
    baseline = historical_failures(args.plan.read_text(encoding="utf-8-sig"))
    with args.results.open(encoding="utf-8-sig", newline="") as stream:
        outcomes = observed_outcomes(csv.DictReader(stream, delimiter="\t"))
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
