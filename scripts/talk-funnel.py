#!/usr/bin/env python3
"""The measure of talk: plays the talks of docs/dialogs/talks-100 with `/why` and `/row` after every line of the visitor
and writes one row a line (lines.tsv) and the tables by kind, arm, gate, theme, position and length (tables.txt).

    python -I scripts/talk-funnel.py ENGINE [--talks DIR] [--out DIR] [--jobs N] [--reuse]

ENGINE is the headless program of the lab build. A talk is NAME.scene with NAME.chat; NAME is NUMBER-THEME-RESIDENT.
--reuse reads the transcripts already in --out instead of playing the talks again."""
import argparse
import collections
import glob
import io
import os
import re
import subprocess
import tempfile

WHY = ["read", "reader", "verdict", "turns", "families", "unknown", "unread", "kept", "kind", "arm", "gate", "stage.source",
       "stage.construction", "stage.dialogue", "stage.intention", "composition", "open_question", "thread", "listening",
       "focus", "deeds", "chosen", "reply", "choice", "earlier", "limit"]
ROW = {"core": 1, "marks": 2, "row_reader": 3, "row_class": 4, "actpred": 5, "row_family": 6, "row_basis": 7}
KINDS = ["answer", "not-known", "not-followed", "word-not-understood", "acknowledgement", "courtesy", "none", "refusal",
         "question"]


def read(path):
    with io.open(path, encoding="utf-8") as f:
        return f.read()


def write(path, text):
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def play(engine, talks, out, jobs):
    for chat in sorted(glob.glob(os.path.join(talks, "*.chat"))):
        name = os.path.basename(chat)[:-5]
        script = []
        for line in read(chat).splitlines():
            if line in ("/memory", "/mem"):
                continue
            script.append(line)
            if line and not line.startswith("/"):
                script += ["/why", "/row"]
        write(os.path.join(out, name + ".chat"), "\n".join(script) + "\n")
        write(os.path.join(out, name + ".scene"), read(chat[:-5] + ".scene"))
    subprocess.run([engine, "chat", "--batch", out, "--jobs", str(jobs)], check=True, stdout=subprocess.DEVNULL)


def rows_of(path):
    """The lines of the visitor in one transcript."""
    name = os.path.basename(path)[:-4]
    blocks = [(b.split("\n", 1) + [""])[:2] for b in re.split(r"(?m)^> ", read(path))[1:]]
    trade, n, rows = "", 0, []
    for i, (command, body) in enumerate(blocks):
        if command == "/who":
            found = re.search(r"(?m)^\s+\(info\) person: .* trade (.*?) age ", body)
            trade = found.group(1) if found else ""
        if command.startswith("/"):
            continue
        n += 1
        said = [s for s in body.splitlines() if s and not s.startswith("  ") and not s.startswith("error")]
        why, row = {}, []
        if i + 1 < len(blocks) and blocks[i + 1][0] == "/why":
            why = dict(re.findall(r"(?m)^  ([\w.]+): (.*)$", blocks[i + 1][1]))
        if i + 2 < len(blocks) and blocks[i + 2][0] == "/row":
            found = re.search(r"\(info\) (.*)", blocks[i + 2][1])
            row = found.group(1).split("\t") if found else []
        row += [""] * 9
        r = {"talk": name, "n": n, "you": command, "trade": trade,
             "said": " ".join(s.split(": ", 1)[-1] for s in said),
             "speakers": ",".join(sorted({s.split(": ", 1)[0] for s in said if ": " in s}))}
        r.update({column: row[at] for column, at in ROW.items()})
        r.update({key: why.get(key, "") for key in WHY})
        rows.append(r)
    return rows


def theme(talk):
    return re.sub(r"^\d+-", "", talk).rsplit("-", 1)[0]


def words(text):
    n = len(text.split())
    return "1-3" if n <= 3 else "4-6" if n <= 6 else "7-9" if n <= 9 else "10-14" if n <= 14 else "15+"


def by_kind(title, rows, key, order=None):
    """A table of `key` against the kind of the reply, with the share answered."""
    count = collections.defaultdict(collections.Counter)
    for r in rows:
        count[key(r)][r["kind"] or "none"] += 1
    names = order or sorted(count, key=lambda a: (-sum(count[a].values()), str(a)))
    out = ["", "## " + title, "%-34s" % "" + "".join("%7s" % k[:6] for k in KINDS) + "  total answer%"]
    for name in names:
        total = sum(count[name].values())
        if total:
            out.append("%-34s" % str(name)[:33] + "".join("%7d" % count[name][k] for k in KINDS)
                       + "%7d%7d%%" % (total, round(100 * count[name]["answer"] / total)))
    return out


def tables(rows):
    out = ["%d lines" % len(rows)]
    out += by_kind("all", rows, lambda r: "all")
    out += by_kind("arm", rows, lambda r: r["arm"] or "-")
    gates = [dict(r, one=g) for r in rows for g in (r["gate"] or "-").split(",")]
    out += by_kind("gate (a line counts under each it met)", gates, lambda r: r["one"])
    out += by_kind("event families", rows, lambda r: r["families"] if r["families"].startswith("not-asked") else "asked")
    out += by_kind("reader of the row", rows, lambda r: r["row_reader"] or "-")
    out += by_kind("theme", rows, lambda r: theme(r["talk"]))
    out += by_kind("line of the talk (10 and on)", rows, lambda r: min(r["n"], 10), list(range(1, 11)))
    out += by_kind("words in the typed line", rows, lambda r: words(r["you"]), ["1-3", "4-6", "7-9", "10-14", "15+"])
    unnamed = sum(1 for r in rows if r["kind"] == "answer" and r["arm"] in ("", "none", "unnamed", "unobserved"))
    out += ["", "answers with no arm: %d" % unnamed]
    return "\n".join(out) + "\n"


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("engine")
    parser.add_argument("--talks", default=os.path.join(root, "docs", "dialogs", "talks-100"))
    parser.add_argument("--out", help="where the transcripts and tables go; a new temporary folder when not given")
    parser.add_argument("--jobs", type=int, default=6)
    parser.add_argument("--reuse", action="store_true")
    args = parser.parse_args()
    out = args.out or tempfile.mkdtemp(prefix="talk-funnel-")
    os.makedirs(out, exist_ok=True)
    if os.path.samefile(out, args.talks):
        parser.error("--out must not be the folder of the talks")
    if not args.reuse:
        play(args.engine, args.talks, out, args.jobs)
    rows = [r for path in sorted(glob.glob(os.path.join(out, "*.out"))) for r in rows_of(path)]
    if not rows:
        parser.error("no transcript in " + out)
    columns = ["talk", "n", "you", "said", "speakers", "trade"] + list(ROW) + WHY
    write(os.path.join(out, "lines.tsv"), "\t".join(columns) + "\n"
          + "".join("\t".join(str(r[c]).replace("\t", " ") for c in columns) + "\n" for r in rows))
    text = tables(rows)
    write(os.path.join(out, "tables.txt"), text)
    print(text)
    print("written to " + out)


if __name__ == "__main__":
    main()
