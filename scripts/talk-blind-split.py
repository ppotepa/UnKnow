#!/usr/bin/env python3
"""Verify disjointness using only opaque manifests."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import unittest

VERSION = "talk-blind-v1"
SCALARS = ("case", "family", "cluster", "seed", "speaker", "listener", "input", "scene")
FIELDS = frozenset((*SCALARS, "partition", "version", "turns"))
DIGEST = re.compile(r"[0-9a-f]{64}")

def valid_digest(value):
    return isinstance(value, str) and DIGEST.fullmatch(value) is not None

def inspect_manifest(rows, partition):
    index = {name: set() for name in (*SCALARS, "turns")}
    total_turns = 0
    for i, row in enumerate(rows, 1):
        if not isinstance(row, dict) or set(row) != FIELDS:
            raise ValueError(f"{partition} row {i}: invalid fields")
        if (row["partition"], row["version"]) != (partition, VERSION):
            raise ValueError(f"{partition} row {i}: invalid partition or version")
        for field in SCALARS:
            value = row[field]
            if not valid_digest(value):
                raise ValueError(f"{partition} row {i}: invalid {field} digest")
            if field in ("case", "input") and value in index[field]:
                raise ValueError(f"{partition} row {i}: duplicate {field}")
            index[field].add(value)
        turns = row["turns"]
        if not isinstance(turns, list) or not turns or not all(map(valid_digest, turns)):
            raise ValueError(f"{partition} row {i}: invalid turn hashes")
        total_turns += len(turns)
        index["turns"].update(turns)
    return index, total_turns

def verify_split(dev, sealed, min_turns=200):
    left, dev_turns = inspect_manifest(dev, "dev")
    right, sealed_turns = inspect_manifest(sealed, "sealed")
    if not dev or not sealed:
        raise ValueError("both manifests require complete cases")
    overlap = {name: len(left[name] & right[name]) for name in left if left[name] & right[name]}
    swapped = (left["speaker"] & right["listener"]) | (left["listener"] & right["speaker"])
    if swapped:
        overlap["participant-role"] = len(swapped)
    if overlap:
        summary = ", ".join(f"{key}={count}" for key, count in sorted(overlap.items()))
        raise ValueError("partitions overlap: " + summary)
    if sealed_turns < min_turns:
        raise ValueError(f"sealed turns {sealed_turns} is below {min_turns}")
    return {"version": VERSION, "dev_cases": len(dev), "dev_turns": dev_turns,
            "sealed_cases": len(sealed), "sealed_turns": sealed_turns,
            "sealed_families": len(right["family"]), "sealed_clusters": len(right["cluster"])}

def load_manifest(path):
    data = path.read_bytes()
    rows = [json.loads(line) for line in data.decode("utf-8").splitlines() if line.strip()]
    return rows, hashlib.sha256(data).hexdigest()

class BlindSplit(unittest.TestCase):
    def row(self, partition, label):
        def hashed(field):
            return hashlib.sha256(f"{field}:{label}".encode()).hexdigest()
        return dict(version=VERSION, partition=partition, turns=[hashed("turn")],
                    **{field: hashed(field) for field in SCALARS})

    def test_blind_split_disjoint(self):
        dev, sealed = self.row("dev", "A"), self.row("sealed", "B")
        self.assertEqual(verify_split([dev], [sealed], 1)["sealed_turns"], 1)
        for field in (*SCALARS, "turns"):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "overlap"):
                verify_split([dev], [dict(sealed, **{field: dev[field]})], 1)
        with self.assertRaisesRegex(ValueError, "overlap"):
            verify_split([dev], [dict(dev, partition="sealed")], 1)
        with self.assertRaisesRegex(ValueError, "participant-role"):
            verify_split([dev], [dict(sealed, listener=dev["speaker"])], 1)
        with self.assertRaisesRegex(ValueError, "duplicate case"):
            verify_split([dev], [sealed, sealed], 1)
        with self.assertRaisesRegex(ValueError, "below"):
            verify_split([dev], [sealed], 2)

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dev", type=Path)
    parser.add_argument("--sealed", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(BlindSplit)
        return int(not unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful())
    if not args.dev or not args.sealed:
        parser.error("--dev and --sealed are required")
    try:
        dev, dev_hash = load_manifest(args.dev)
        sealed, sealed_hash = load_manifest(args.sealed)
        result = verify_split(dev, sealed)
    except (ValueError, OSError) as exc:
        print(str(exc) if isinstance(exc, ValueError) else "could not read both manifests", file=sys.stderr)
        return 2
    print(json.dumps(dict(result, dev_sha256=dev_hash, sealed_sha256=sealed_hash), sort_keys=True))
    return 0

if __name__ == "__main__":
    sys.exit(main())

