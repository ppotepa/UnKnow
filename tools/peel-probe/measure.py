#!/usr/bin/env python3
"""Measures how far the peel carries the paraphrase classes.

Takes the base lines of each class (`peel-probe --bases`), wraps each in the eight groups of talk, reads every variant
with `peel-probe`, and prints the share of variants read in the class of their base line before and after peeling.
Standard library only; no randomness: the same program gives the same table and the same results.tsv.

Usage: python tools/peel-probe/measure.py [--exe PATH] [--out results.tsv]
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GROUPS = ["opening", "greeting", "address", "ending", "again-tag", "middle", "often", "several"]
# The name the probe is given for the vocative (`peel::peel(line, &["Alta"])`).
NAME = "Alta"
OPENINGS = [
    "So ", "So, ", "Well, ", "Oh, ", "And ", "Okay, ", "Right, ", "Tell me, ", "By the way, ", "I mean, ", "Listen, ", "Just curious, ",
    "Can I ask you something, ", "Hmm, ", "Alright, so ",
]
HELLOS = ["Hey, ", "Hello, ", "Hi there, ", "Good morning, "]
ENDINGS = [" then", ", then", " exactly", ", eh", ", huh", ", if I may ask", ", by the way", " anyway", ", if you don't mind me asking", ", tell me"]
QUESTION_WORDS = ["what", "who", "where", "when", "why", "how", "which"]
AUXILIARIES = ["do", "does", "did", "is", "are", "was", "were", "can", "could", "will", "would", "have", "has"]
PRONOUNS = ["i", "you", "he", "she", "it", "we", "they", "me", "him", "her", "us", "them", "this", "that"]


def split_mark(b):
    """The line without its end mark, and the mark ("" when there is none)."""
    t = b.rstrip()
    if t and t[-1] in "?.!":
        return t[:-1], t[-1]
    return t, ""


def lower_first(b):
    """The line with its first letter lower-cased; a line that starts with "I" stays."""
    if re.split(r"[^A-Za-z]", b)[0] == "I":
        return b
    return b[:1].lower() + b[1:]


def with_word(words, at, w, mark):
    return " ".join(words[:at] + [w] + words[at:]) + mark


def forms(b):
    """(group, line) for every form of every group that fits the base line b."""
    nomark, mark = split_mark(b)
    b0 = lower_first(b)
    b0n = lower_first(nomark)
    words = nomark.split()
    low = [w.lower() for w in words]
    out = [("opening", o + b0) for o in OPENINGS]
    out += [("greeting", h + b0) for h in HELLOS]
    out.append(("greeting", f"Hey! {b}"))
    out += [
        ("address", f"{NAME}, {b0}"),
        ("address", f"{nomark}, {NAME}{mark}"),
        ("address", f"{nomark}, friend{mark}"),
        ("address", f"Friend, {b0}"),
        ("address", f"{nomark} mate{mark}"),
    ]
    out += [("ending", f"{nomark}{e}{mark}") for e in ENDINGS]
    out += [("again-tag", f"{nomark} again{mark}"), ("again-tag", f"{nomark}, right{mark}")]
    if len(words) >= 3 and low[0] in QUESTION_WORDS and low[1] in AUXILIARIES and low[2] in PRONOUNS:
        out += [("middle", with_word(words, 3, adv, mark)) for adv in ("actually", "really", "exactly", "just")]
        out.append(("middle", with_word(words, 1, "exactly", mark)))
    i = next((k for k in range(len(low) - 1) if low[k] == "do" and low[k + 1] == "you"), None)
    if i is not None and "how often" not in b.lower():
        out += [("often", with_word(words, i + 2, adv, mark)) for adv in ("usually", "normally", "typically")]
        out += [("often", f"{nomark} every day{mark}"), ("often", f"{nomark} most days{mark}"), ("often", f"Usually, {b0}")]
    out += [
        ("several", f"So, {NAME}, {b0n} then{mark}"),
        ("several", f"Hey friend, {b0n} exactly{mark}"),
        ("several", f"Well, {b0n}, mate{mark}"),
    ]
    return out


def find_exe(given):
    name = "peel-probe.exe" if os.name == "nt" else "peel-probe"
    if given:
        return Path(given)
    roots = [Path(os.environ["CARGO_TARGET_DIR"])] if os.environ.get("CARGO_TARGET_DIR") else []
    roots.append(HERE / "target")
    for root in roots:
        for profile in ("release", "debug"):
            p = root / profile / name
            if p.is_file():
                return p
    sys.exit("no peel-probe program found: build it (see README.md) or give --exe PATH")


def probe(exe, args, text=""):
    done = subprocess.run([str(exe), *args], input=text, capture_output=True, text=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        sys.exit(f"{exe} failed: {done.stderr.strip()}")
    return done.stdout.splitlines()


def read_bases(exe):
    """(class, base line) for each base line of the classes, in the probe's order."""
    bases = []
    for row in probe(exe, ["--bases"]):
        cls, _, line = row.partition("\t")
        bases.append((cls, line))
    if not bases:
        sys.exit("the probe gave no base lines")
    return bases


def pct(x, n):
    return f"{100 * x / n:.1f}%" if n else "-"


def main():
    ap = argparse.ArgumentParser(description="Measures how far the peel carries the paraphrase classes.")
    ap.add_argument("--exe", help="the built peel-probe program (default: target/release, then target/debug)")
    ap.add_argument("--out", default=str(HERE / "results.tsv"), help="where every row is written")
    args = ap.parse_args()
    exe = find_exe(args.exe)
    bases = read_bases(exe)
    variants = [(bi, g, line) for bi, (_, b) in enumerate(bases) for g, line in forms(b)]
    rows = probe(exe, [], "".join(line + "\n" for _, _, line in variants))
    if len(rows) != len(variants):
        sys.exit(f"the probe gave {len(rows)} rows for {len(variants)} lines")
    records = []
    for (bi, g, line), row in zip(variants, rows):
        _, typed, core, after, marks = row.split("\t")
        cls, base = bases[bi]
        records.append(
            {
                "group": g, "cls": cls, "base": base, "line": line, "typed": typed, "core": core, "after": after, "marks": marks,
                "ok_before": typed == cls, "ok_after": after == cls,
            }
        )
    stats = {g: [0, 0, 0] for g in GROUPS + ["total"]}
    for r in records:
        for k in (r["group"], "total"):
            stats[k][0] += 1
            stats[k][1] += r["ok_before"]
            stats[k][2] += r["ok_after"]
    print(f"{len(bases)} base lines, {len(records)} variants, read by {exe}")
    print(f"{'group':<10} {'variants':>8} {'before':>8} {'after':>8}")
    for g in GROUPS + ["total"]:
        n, before, after = stats[g]
        print(f"{g:<10} {n:>8} {pct(before, n):>8} {pct(after, n):>8}")
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        f.write("group\tbase class\tbase\tvariant\ttyped class\tcore\tclass after peel\tmarks\tbefore\tafter\n")
        for r in records:
            cells = [r["group"], r["cls"], r["base"], r["line"], r["typed"], r["core"], r["after"], r["marks"]]
            cells += ["yes" if r["ok_before"] else "no", "yes" if r["ok_after"] else "no"]
            f.write("\t".join(cells) + "\n")
    print(f"rows written to {args.out}")


if __name__ == "__main__":
    main()
