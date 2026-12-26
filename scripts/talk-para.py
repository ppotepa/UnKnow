#!/usr/bin/env python3
"""One line a talk: every line of a list is said to one resident in a fresh talk, so that the same thing asked in other
words is compared without the talk before it.

    python -I scripts/talk-para.py ENGINE [LIST] [--cast N] [--out DIR] [--jobs N]

ENGINE is the headless program of the lab build. LIST holds `intent<TAB>line` rows (docs/dialogs/talk-lines/para.tsv
when not given; base.tsv beside it holds the plain form of each intent); a row starting with # is skipped."""
import argparse
import io
import os
import re
import subprocess
import tempfile

SCENE = "/town small\n/seed 1\n/lived 60\n/leader neurotic\n/cast %s\n/time 10:00\n"


def write(path, text):
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("engine")
    parser.add_argument("list", nargs="?", default=os.path.join(root, "docs", "dialogs", "talk-lines", "para.tsv"))
    parser.add_argument("--cast", default="0", help="the resident, as /cast takes it")
    parser.add_argument("--out", help="where the transcripts and result.tsv go; a new temporary folder when not given")
    parser.add_argument("--jobs", type=int, default=6)
    args = parser.parse_args()
    with io.open(args.list, encoding="utf-8") as f:
        items = [s.split("\t", 1) for s in f.read().splitlines() if s.strip() and not s.startswith("#")]
    out = args.out or tempfile.mkdtemp(prefix="talk-para-")
    # A folder of its own: the batch plays every script it finds, and those of an earlier run would be played again.
    run = tempfile.mkdtemp(prefix="run-", dir=out) if args.out and os.path.isdir(out) else out
    os.makedirs(run, exist_ok=True)
    for i, (_, line) in enumerate(items):
        write(os.path.join(run, "%03d.scene" % i), SCENE % args.cast)
        write(os.path.join(run, "%03d.chat" % i), line + "\n/why\n/row\n")
    subprocess.run([args.engine, "chat", "--batch", run, "--jobs", str(args.jobs)], check=True, stdout=subprocess.DEVNULL)
    rows = []
    for i, (intent, line) in enumerate(items):
        with io.open(os.path.join(run, "%03d.out" % i), encoding="utf-8") as f:
            blocks = re.split(r"(?m)^> ", f.read())[1:] + ["", "", ""]
        said = " ".join(s.split(": ", 1)[1] for s in blocks[0].split("\n")[1:]
                        if s and not s.startswith(" ") and ": " in s)
        why = dict(re.findall(r"(?m)^  ([\w.]+): (.*)$", blocks[1]))
        found = re.search(r"\(info\) (.*)", blocks[2])
        row = (found.group(1).split("\t") if found else []) + [""] * 9
        rows.append((intent, line, said, why.get("kind", ""), why.get("arm", ""), why.get("gate", ""),
                     why.get("read", "").split(",")[0], row[3], why.get("chosen", "")[:150]))
    write(os.path.join(run, "result.tsv"), "".join("\t".join(r) + "\n" for r in rows))
    for r in rows:
        print("%-9s %-58s > %-46s [%s|%s|%s|%s]" % (r[0], r[1][:58], r[2][:46] or "(silence)", r[3][:12], r[4], r[6], r[7]))
    print("answered %d of %d; written to %s" % (sum(r[3] == "answer" for r in rows), len(rows), run))


if __name__ == "__main__":
    main()
