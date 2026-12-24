#!/usr/bin/env python3
"""Asks the people of the game's town everyday lines and says how many replies fit.

    python -I scripts/game_talk.py run --engine PATH --out DIR [--days 0] [--cast Malin] [--jobs 8] [--part all]
    python -I scripts/game_talk.py report DIR [--against DIR]

`run` plays three parts through the lab of the headless build (`chat --serve`, `/town small`), each talk in a process
of its own, several at a time: `lines`, the talks of docs/dialogs/game-lines.txt with one resident; `plain`, seven plain
questions to every resident; `known`, who five of the others are and where they live, asked of every resident. It writes
`DIR/replies.json` and `DIR/report.md`. `--days N` lets the town live N days before the first line.

A reply is graded by docs/dialogs/game-lines.judged.tsv: the line, the reply with names and numbers masked, and one of
fit, empty (honest, but says nothing) and wrong. A reply the table does not hold is listed as not graded and counts as
none of the three; a person grades it and adds the row. The script judges nothing by itself and builds nothing. Exit
code 1 when a floor given with --min-fit or a ceiling given with --max-refused is missed.
"""
import argparse
import collections
import concurrent.futures
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINES = os.path.join(ROOT, "docs", "dialogs", "game-lines.txt")
JUDGED = os.path.join(ROOT, "docs", "dialogs", "game-lines.judged.tsv")
PLAIN = ["Are you married?", "Do you have any children?", "How long have you lived here?", "How old are you?",
         "Where do you live?", "What do you do?", "What do you do for fun?"]
NUMBER = re.compile(r"\b(\d+(:\d\d)?|zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|"
                    r"fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy)(st|nd|rd|th)?\b", re.I)


def shape(text, names):
    """A reply with the names of this town and its numbers masked, so that a grade holds in another town."""
    for name in names:
        text = re.sub(r"\b" + re.escape(name) + r"\b", "N", text)
    return re.sub(r"\bN( N)+\b", "N", NUMBER.sub("#", text)).strip()


def talks():
    out, cur = [], None
    for raw in io.open(LINES, encoding="utf-8"):
        line = raw.strip()
        if line.startswith("## "):
            cur = (line[3:].strip(), [])
            out.append(cur)
        elif line and not line.startswith("#"):
            cur[1].append(line)
    return out


def lab(engine, scene, lines):
    """What was said to each of `lines` in a fresh lab that starts from the scene, and the frames themselves."""
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "town.scene")
        with io.open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(scene) + "\n")
        done = subprocess.run([engine, "chat", "--serve", "--scene", path], input=("\n".join(lines) + "\n").encode("utf-8"),
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    # the banner is the first frame
    frames = done.stdout.decode("utf-8", "replace").replace("\r\n", "\n").split("\ndone")[1:1 + len(lines)]
    if done.returncode != 0 or len(frames) != len(lines):
        raise RuntimeError("the lab gave %d of %d frames (exit %d): %s" % (
            len(frames), len(lines), done.returncode, done.stderr.decode("utf-8", "replace")[-400:]))
    return frames


def play(engine, cast, days, lines):
    """The replies to `lines`, said one after another to one resident after a greeting."""
    frames = lab(engine, ["/town small"] + (["/lived %d" % days] if days else []) + ["/cast " + cast, "/time 12:00"], ["Hello."] + lines)
    # what others say within earshot is no reply
    name = re.search(r"^status\tcast\t(\S+)", frames[0], re.M).group(1)
    return [" ".join(x.split("\t", 2)[2] for x in f.split("\n") if x.startswith("say\t%s\t" % name)) for f in frames[1:]]


def people(engine):
    """The full name of each resident by number: the status after `/cast N` names the one chosen."""
    count = len(re.findall(r"^info\t\d+ [A-Z]", lab(engine, ["/town small"], ["/people"])[0], re.M))
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        shown = list(pool.map(lambda n: lab(engine, ["/town small", "/cast %d" % n], ["/people"])[0], range(count)))
    found = [re.search(r"^status\tcast\t([^,\n]+),", f, re.M) for f in shown]
    if count < 2 or not all(found):
        raise RuntimeError("the lab named %d of %d people" % (sum(1 for m in found if m), count))
    return [m.group(1) for m in found]


def run(a):
    os.makedirs(a.out, exist_ok=True)
    began = time.time()
    folk = people(a.engine)
    jobs = []
    if a.part in ("all", "lines"):
        jobs += [("lines", name, a.cast, lines) for name, lines in talks()]
    if a.part in ("all", "plain"):
        jobs += [("plain", who, str(n), PLAIN) for n, who in enumerate(folk)]
    if a.part in ("all", "known"):
        # five others each, so that a talk stays short of the point where a resident has had enough
        for n, who in enumerate(folk):
            others = [folk[(n + 1 + 3 * k) % len(folk)] for k in range(5)]
            jobs.append(("known", who, str(n), [q % o for o in others for q in ("Who is %s?", "Where does %s live?")]))
    with concurrent.futures.ThreadPoolExecutor(max_workers=a.jobs) as pool:
        played = list(pool.map(lambda j: play(a.engine, j[2], a.days, j[3]), jobs))
    rows = [[part, name, n + 1, line, reply] for (part, name, _, lines), replies in zip(jobs, played)
            for n, (line, reply) in enumerate(zip(lines, replies))]
    data = {"engine": os.path.basename(a.engine), "days": a.days, "cast": a.cast, "seconds": round(time.time() - began), "people": folk, "rows": rows}
    with io.open(os.path.join(a.out, "replies.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, ensure_ascii=False, indent=0)
    return data


def grades():
    out = {}
    if os.path.exists(JUDGED):
        for raw in io.open(JUDGED, encoding="utf-8"):
            row = raw.rstrip("\n").split("\t")
            if len(row) == 3 and not raw.startswith("#"):
                if row[2] not in ("fit", "empty", "wrong"):
                    raise SystemExit("game-lines.judged.tsv: unknown grade %r" % row[2])
                out[(row[0], row[1])] = row[2]
    return out


def words_of(data):
    return sorted({w for n in data["people"] for w in n.split()}, key=len, reverse=True)


def grade_rows(data):
    table, names = grades(), words_of(data)
    return [(p, t, n, shape(line, names) if p == "known" else line, reply, table.get((shape(line, names) if p == "known" else line, shape(reply, names)))) for p, t, n, line, reply in data["rows"]]


def report(data, against=None):
    graded, names = grade_rows(data), words_of(data)
    old = {(p, t, n): (r, g) for p, t, n, _, r, g in grade_rows(against)} if against else {}
    out = ["# Talk with the game's town", "", "Engine %s, %d lived days, %s asked the everyday lines, %d s." % (data["engine"], data["days"], data["cast"], data["seconds"]), "",
           "| Part | Lines | Fit | Empty | Wrong | Not graded |" + (" Fit before |" if against else ""), "|---|---|---|---|---|---|" + ("---|" if against else "")]
    counts = {}
    for part in ("lines", "plain", "known"):
        rows = [r for r in graded if r[0] == part]
        if not rows:
            continue
        c = counts[part] = collections.Counter(r[5] or "none" for r in rows)
        before = " %d |" % sum(1 for r in rows if old.get(r[:3], ("", None))[1] == "fit") if against else ""
        out.append("| %s | %d | %d | %d | %d | %d |%s" % (part, len(rows), c["fit"], c["empty"], c["wrong"], c["none"], before))
    loose = collections.Counter((r[3], shape(r[4], names)) for r in graded if r[5] is None)
    if loose:
        out += ["", "## Not graded", ""] + ["- %s -> %s%s" % (q, s or "(silence)", " (%d times)" % n if n > 1 else "") for (q, s), n in sorted(loose.items())]
    out += ["", "## The everyday lines", ""]
    talk = None
    for part, name, n, line, reply, grade in graded:
        if part != "lines":
            continue
        if name != talk:
            talk = name
            out += ["", "**%s**" % name, ""]
        was = old.get((part, name, n))
        changed = " (before: %s)" % was[0] if was and was[0] != reply else ""
        out.append("- %s \"%s\" -> \"%s\"%s" % (grade or "?", line, reply, changed))
    return "\n".join(out) + "\n", counts


def load(folder):
    return json.load(io.open(os.path.join(folder, "replies.json"), encoding="utf-8"))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--engine", required=True)
    r.add_argument("--out", required=True)
    r.add_argument("--days", type=int, default=0, help="days the town lived before the talk; 60 is how the game starts")
    r.add_argument("--cast", default="Malin")
    r.add_argument("--jobs", type=int, default=8)
    r.add_argument("--part", choices=["all", "lines", "plain", "known"], default="all")
    p = sub.add_parser("report")
    p.add_argument("out")
    for s in (r, p):
        s.add_argument("--against")
        s.add_argument("--min-fit", type=int)
        s.add_argument("--max-refused", type=int)
    a = ap.parse_args()
    data = run(a) if a.cmd == "run" else load(a.out)
    text, counts = report(data, load(a.against) if a.against else None)
    with io.open(os.path.join(a.out, "report.md"), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("\n".join(text.split("\n")[2:10]))
    missed = []
    if a.min_fit is not None and counts.get("lines", {}).get("fit", 0) < a.min_fit:
        missed.append("fewer than %d everyday lines fit" % a.min_fit)
    if a.max_refused is not None and counts.get("plain", {}).get("wrong", 0) > a.max_refused:
        missed.append("more than %d plain questions got no plain answer" % a.max_refused)
    if missed:
        print("MISSED: " + "; ".join(missed))
        sys.exit(1)


if __name__ == "__main__":
    main()
