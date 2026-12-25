#!/usr/bin/env python3
"""Lets a town live without a player and reports what its people did, learnt, said and kept.

    python -I scripts/town_life.py run --engine PATH --out DIR [--seed 1] [--days 60] [--people 16] [--size 44]
    python -I scripts/town_life.py report DIR [DIR ...] [--out FILE]
    python -I scripts/town_life.py judge DIR [DIR ...]
    python -I scripts/town_life.py diary DIR NAME [--day N]

`run` starts the headless build (`uknown-headless`) on the game's town (44 tiles, 16 people, profile full) and
writes its chronicle (`life.log`), its speech records (`life.speech`) and its daily table (`run.out`) into DIR,
then writes `DIR/report.md`. `report` reads such folders again; with several it adds a table that sets the towns
side by side. `diary` prints what one resident did and said, a day or the whole run. Nothing here builds: the
engine is a ready binary. The report counts what the chronicle holds; `judge` holds it against the targets of
docs/overmind.md ("The town that lives") and exits 1 when one is missed.
"""
import argparse
import collections
import io
import os
import re
import statistics
import subprocess
import sys
import time

LINE = re.compile(r"^#(\d+) d(\d+) (\S+) (\S+) (\S+)(?: (.*))?$")
EMIT = re.compile(r'^emit id=(\d+) at=(\d+) speaker=(\S+) target=(\S+) volume=(\S+) place=(\S+) text="(.*)"$')
NUMBER = re.compile(r"\b(\d+|zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty)\b", re.I)
DAY_SECONDS = 86400


def read(path):
    with io.open(path, encoding="utf-8", errors="replace") as f:
        return f.read().split("\n")


def shape(text):
    """A said line with its names and numbers masked: the sentence pattern it is one filling of."""
    out = []
    for sentence in re.split(r"(?<=[.!?])\s+", text.strip()):
        words = sentence.split(" ")
        kept = []
        for i, w in enumerate(words):
            bare = w.strip(".,!?;:'\"")
            if i > 0 and bare[:1].isupper() and bare != "I" and not bare.startswith("I'"):
                tail = w[len(w.rstrip(".,!?;:'\"")):]
                if kept and kept[-1].rstrip(".,!?;:") == "N":
                    kept[-1] = "N" + tail
                else:
                    kept.append("N" + tail)
            else:
                kept.append(w)
        out.append(NUMBER.sub("#", " ".join(kept)))
    return " ".join(out)


def predicate(claim):
    return claim.split("(", 1)[0]


def claim_and_rest(text):
    """Splits `verb(role:value ...) rest` at the bracket that closes the claim."""
    depth = 0
    for i, ch in enumerate(text):
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return text[: i + 1], text[i + 1:].strip()
    head, _, tail = text.partition(" ")
    return head, tail


class Run:
    def __init__(self, folder):
        self.folder = folder
        self.name = os.path.basename(os.path.normpath(folder))
        self.kinds = collections.Counter()
        self.world = collections.Counter()
        self.ops = collections.Counter()
        self.intents = collections.Counter()
        self.drives = collections.Counter()
        self.deeds = collections.Counter()
        self.board = collections.Counter()
        self.learnt = collections.Counter()
        self.learnt_pred = collections.Counter()
        self.learnt_claims = set()
        self.faded = collections.Counter()
        self.beliefs = collections.defaultdict(dict)
        self.health = {}
        self.per_person = collections.defaultdict(collections.Counter)
        self.rel = []
        self.trades = collections.Counter()
        self.first_day = None
        self.last_day = None
        self.lines = []
        self.said = []
        self.head = []
        # the incidents no deed came of: nobody did them, nobody had them done to them
        self.unexplained = set()
        self.parse()

    def parse(self):
        log = os.path.join(self.folder, "life.log")
        for raw in read(log):
            m = LINE.match(raw)
            if not m:
                continue
            _, day, clock, place, kind, rest = m.groups()
            day = int(day)
            rest = rest or ""
            words = rest.split(" ")
            if self.first_day is None:
                self.first_day = day
            self.last_day = day
            self.kinds[kind] += 1
            self.lines.append((day, clock, place, kind, rest))
            if kind == "WORLD":
                sub = words[0]
                if sub == "incident":
                    self.unexplained.add(raw.split(" ", 1)[0])
                if sub in ("incident", "shock", "strain", "tidings", "trouble"):
                    sub = sub + " " + words[1]
                elif sub == "hit":
                    sub = "hit " + words[2]
                elif sub == "stores":
                    why = [w for w in words if w.startswith("why:")]
                    sub = "stores " + (why[0][4:] if why else "?")
                elif sub == "attack":
                    sub = "attack by " + words[1]
                    self.per_person[words[2]]["attacked"] += 1
                elif sub in ("talk", "quarrel"):
                    for who in words[1:3]:
                        self.per_person[who][sub] += 1
                self.world[sub] += 1
            elif kind == "OP":
                sub = words[0]
                self.ops[sub] += 1
                if sub == "TRADE":
                    self.per_person[words[1]]["sold"] += 1
                    self.per_person[words[2]]["bought"] += 1
                    self.trades[words[3]] += 1
                elif sub == "REL":
                    self.rel.append((day, rest.split(" because:")[0]))
                elif sub == "WOUND":
                    self.per_person[words[1]]["wounded"] += 1
            elif kind == "INTEND":
                self.intents[words[1]] += 1
                self.per_person[words[0]]["intent " + words[1]] += 1
                for w in words:
                    if w.startswith("drive:"):
                        self.drives[(words[1], w[6:])] += 1
            elif kind == "DEED":
                self.unexplained.discard(rest.rsplit(" because:", 1)[-1])
                self.deeds[" ".join(words[1:4])] += 1
                self.per_person[words[0]]["deed"] += 1
            elif kind == "BOARD":
                if words[0] == "down":
                    why = [w for w in words if w.startswith("why:")]
                    self.board["taken down: " + (why[0][4:] if why else "?")] += 1
                else:
                    self.board["put up: " + words[1]] += 1
            elif kind == "LEARNT":
                who = words[0]
                claim, after = claim_and_rest(rest[len(who) + 1:])
                channel = "?"
                for w in after.split(" "):
                    if w.startswith("because:") or w.startswith("entry:"):
                        continue
                    if w.startswith("from:"):
                        channel = "the board" if w == "from:board" else "told by a person"
                        break
                    if ":" not in w:
                        channel = w
                        break
                self.learnt[channel] += 1
                self.learnt_pred[(predicate(claim), channel)] += 1
                self.learnt_claims.add(claim)
                self.per_person[who]["learnt: " + channel] += 1
            elif kind == "FADED":
                gone = len(words) > 1 and words[1] == "-"
                self.faded["forgotten" if gone else "blurred"] += 1
            elif kind == "SNAP" and len(words) >= 5 and words[-1].startswith("beliefs:"):
                self.beliefs[day][words[0]] = int(words[-1][8:])
                for w in words:
                    if w.startswith("health:"):
                        self.health[words[0]] = int(w[7:])
        speech = os.path.join(self.folder, "life.speech")
        if os.path.exists(speech):
            for raw in read(speech):
                m = EMIT.match(raw)
                if m:
                    _, at, speaker, target, volume, _, text = m.groups()
                    self.said.append((int(at) // DAY_SECONDS, speaker, target, volume, text))
        out = os.path.join(self.folder, "run.out")
        if os.path.exists(out):
            self.head = read(out)

    @property
    def days(self):
        return (self.last_day - self.first_day + 1) if self.first_day is not None else 0


def table(rows, head):
    out = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    return "\n".join(out)


def counted(counter, days, top=None):
    rows = []
    for key, n in counter.most_common(top):
        rows.append((key, n, f"{n / days:.1f}" if days else "-"))
    return rows


def report(run):
    d = run.days or 1
    out = [f"# Town life: {run.name}", ""]
    if run.head:
        out += ["```", *run.head[:3], "```", ""]
    out += [f"Days lived: {run.days} (day {run.first_day} to day {run.last_day}). Chronicle lines: {len(run.lines)}.", ""]

    out += ["## What happened in the world", "", table(counted(run.world, d), ["happening", "times", "per day"]), ""]
    out += ["## What people decided", "", table(counted(run.intents, d), ["intent", "times", "per day"]), ""]
    drive_rows = [(k[0], k[1], n) for k, n in sorted(run.drives.items(), key=lambda kv: -kv[1])[:16]]
    out += ["By the drive behind it:", "", table(drive_rows, ["intent", "drive", "times"]), ""]
    out += ["## What people did", "", table(counted(run.ops, d), ["operation", "times", "per day"]), ""]
    if run.trades:
        out += ["Goods traded: " + ", ".join(f"{k} {n}" for k, n in run.trades.most_common()) + ".", ""]
    if run.deeds:
        out += ["Deeds: " + ", ".join(f"{k} ({n})" for k, n in run.deeds.most_common()) + ".", ""]
    if run.rel:
        out += [f"Bonds changed by a deed {len(run.rel)} times:", ""] + [f"- day {day}: {what}" for day, what in run.rel[:12]] + [""]
    out += ["## The board", "", table(counted(run.board, d), ["entry", "times", "per day"]), ""]

    total = sum(run.learnt.values()) or 1
    out += ["## What people learnt, and how", "",
            table([(k, n, f"{100 * n // total}%") for k, n in run.learnt.most_common()], ["way", "times", "share"]), "",
            f"Distinct things learnt: {len(run.learnt_claims)}.", ""]
    preds = collections.Counter()
    for (p, _), n in run.learnt_pred.items():
        preds[p] += n
    rows = []
    for p, n in preds.most_common(20):
        ways = ", ".join(f"{c} {m}" for (q, c), m in sorted(run.learnt_pred.items(), key=lambda kv: -kv[1]) if q == p)
        rows.append((p, n, ways))
    out += [table(rows, ["what it is about", "times", "ways"]), ""]

    out += ["## What stays in a mind", ""]
    days = sorted(run.beliefs)
    picks = [x for i, x in enumerate(days) if i in (0, 1) or (x - days[0]) % 10 == 0 or x == days[-1]]
    rows = []
    for day in picks:
        v = sorted(run.beliefs[day].values())
        if v:
            rows.append((day, v[0], int(statistics.median(v)), v[-1]))
    out += [table(rows, ["morning of day", "fewest beliefs", "median", "most"]), "",
            f"Beliefs blurred {run.faded['blurred']} times and were forgotten {run.faded['forgotten']} times over the run.", ""]

    out += ["## What people said", ""]
    said = run.said
    if said:
        texts = collections.Counter(t for *_, t in said)
        shapes = collections.Counter(shape(t) for *_, t in said)
        open_lines = sum(1 for _, _, target, _, _ in said if target == "open")
        out += [f"Lines said: {len(said)} ({len(said) / d:.0f} a day, {len(said) / d / max(1, len(run.per_person)):.1f} a person a day); "
                f"{open_lines} to nobody in particular. Distinct wordings: {len(texts)}. Distinct sentence patterns (names and numbers masked): {len(shapes)}.", ""]
        first = {}
        for day, _, _, _, t in said:
            first.setdefault(shape(t), day)
        base = min(day for day, *_ in said)
        windows = collections.Counter((day - base) // 10 for day in first.values())
        lines_in = collections.Counter((day - base) // 10 for day, *_ in said)
        out += [table([(f"{10 * w + 1} to {10 * w + 10}", lines_in[w], windows[w]) for w in sorted(lines_in)], ["days", "lines said", "patterns heard for the first time"]), ""]
        top = shapes.most_common(40)
        covered = sum(n for _, n in top)
        out += [f"The 40 commonest patterns are {100 * covered // len(said)}% of all lines:", "",
                table([(n, f"{100 * n / len(said):.1f}%", s) for s, n in top], ["times", "share", "pattern"]), ""]
        once = sum(1 for n in shapes.values() if n == 1)
        out += [f"Patterns said once only: {once}.", ""]
    else:
        out += ["No speech records.", ""]

    out += ["## Person by person", ""]
    by_speaker = collections.Counter(s for _, s, *_ in said)
    cols = ["talk", "quarrel", "sold", "bought", "attacked", "wounded", "deed"]
    rows = []
    for who in sorted(run.per_person):
        c = run.per_person[who]
        learnt = sum(n for k, n in c.items() if k.startswith("learnt"))
        intents = ", ".join(f"{k[7:]} {n}" for k, n in sorted(c.items()) if k.startswith("intent ") and k != "intent nothing")
        last = run.beliefs[days[-1]].get(who, "-") if days else "-"
        rows.append([who] + [c[k] for k in cols] + [learnt, last, run.health.get(who, "-"), intents])
    out += [table(rows, ["who"] + cols + ["learnt", "beliefs at the end", "health", "intents"]), ""]
    if by_speaker:
        out += ["Lines said by speaker (the speech records name people by number): " + ", ".join(f"{k} {n}" for k, n in by_speaker.most_common()) + ".", ""]
    return "\n".join(out)


def compare(runs):
    keys = [("WORLD", r.world) for r in runs]
    names = collections.Counter()
    for _, c in keys:
        names.update(c.keys())
    out = ["# Towns side by side", "", "Times in the whole run.", ""]
    rows = [[k] + [r.world[k] for r in runs] for k in sorted(names, key=lambda k: -names[k])]
    out += [table(rows, ["happening"] + [r.name for r in runs]), ""]
    for title, attr in (("intent", "intents"), ("operation", "ops"), ("way of learning", "learnt")):
        allk = collections.Counter()
        for r in runs:
            allk.update(getattr(r, attr))
        rows = [[k] + [getattr(r, attr)[k] for r in runs] for k, _ in allk.most_common()]
        out += [table(rows, [title] + [r.name for r in runs]), ""]
    rows = []
    for r in runs:
        shapes = set(shape(t) for *_, t in r.said)
        rows.append((r.name, len(r.said), len(set(t for *_, t in r.said)), len(shapes)))
    out += [table(rows, ["town", "lines said", "distinct wordings", "sentence patterns"]), ""]
    if len(runs) > 1:
        sets = [set(shape(t) for *_, t in r.said) for r in runs]
        out += [f"Sentence patterns heard in every town: {len(set.intersection(*sets))}; in any of them: {len(set.union(*sets))}.", ""]
    return "\n".join(out)


# What a lived town must show (docs/overmind.md, "The town that lives"): name, how it is read, the bound, whether it is a floor.
def measures(run):
    """(measure, value or None when the run holds no record of it, bound, floor) for each target of the design."""
    head = "\n".join(run.head)
    learnt = sum(run.learnt.values())
    shares = dict((k, int(v)) for k, v in re.findall(r"(\w+):(\d+)", (re.search(r"kind_share_pm=(\S+)", head) or [""])[0]))
    bonds = dict((k, int(v)) for k, v in re.findall(r"(\w+)=(-?\d+)", (re.search(r"^bonds .*$", head, re.M) or [""])[0]))
    sold = sorted((c["sold"] for c in run.per_person.values()), reverse=True)
    incidents = len(run.unexplained)
    # a resident who answers "What do you mean ...?" did not read the line it was told
    lost = sum(1 for line in run.said if line[4].startswith("What do you mean"))
    return [
        ("knowledge that came from a person, %", 100 * run.learnt["told by a person"] / learnt if learnt else None, 40, True),
        ("lines about people and deeds, %", sum(shares.get(k, 0) for k in ("news", "hearsay", "ask_after", "people")) / 10 if shares else None, 25, True),
        ("greetings, %", shares["greeting"] / 10 if "greeting" in shares else None, 25, False),
        ("change of the mean liking, points", abs(bonds["liking_end"] - bonds["liking_start"]) / bonds["pairs"] if bonds else None, 5, False),
        ("sales by the one who sells most, %", 100 * sold[0] / sum(sold) if sold and sum(sold) else None, 60, False),
        ("incidents with nobody in them", incidents, 0, False),
        ("lines a listener did not understand, %", 100 * lost / len(run.said) if run.said else None, 1, False),
    ]


def judge(runs):
    """The targets, a column a town, and how many are missed over all of them."""
    missed, rows = 0, []
    for name, _, bound, floor in measures(runs[0]):
        row = [name, f"{'at least' if floor else 'at most'} {bound}"]
        for run in runs:
            value = next(m[1] for m in measures(run) if m[0] == name)
            bad = value is None or (value < bound if floor else value > bound)
            missed += bad
            row.append(("no record" if value is None else f"{value:.1f}") + (" MISSED" if bad else ""))
        rows.append(row)
    return table(rows, ["measure", "wanted"] + [r.name for r in runs]), missed


def diary(run, who, day):
    for d, clock, place, kind, rest in run.lines:
        if (day is None or d == day) and re.search(r"(^| )" + re.escape(who) + r"( |$)", rest) and kind not in ("GO", "SNAP", "FADED"):
            print(f"d{d} {clock} {place} {kind} {rest}")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--engine", required=True)
    r.add_argument("--out", required=True)
    r.add_argument("--seed", type=int, default=1)
    r.add_argument("--days", type=int, default=60)
    r.add_argument("--people", type=int, default=16)
    r.add_argument("--size", type=int, default=44)
    r.add_argument("--profile", default="full")
    q = sub.add_parser("report")
    q.add_argument("folders", nargs="+")
    q.add_argument("--out")
    j = sub.add_parser("judge")
    j.add_argument("folders", nargs="+")
    y = sub.add_parser("diary")
    y.add_argument("folder")
    y.add_argument("name")
    y.add_argument("--day", type=int)
    a = p.parse_args()

    if a.cmd == "run":
        os.makedirs(a.out, exist_ok=True)
        cmd = [a.engine, "--seed", str(a.seed), "--size", str(a.size), "--people", str(a.people), "--days", str(a.days),
               "--profile", a.profile, "--log", "life.log", "--speech-log", "life.speech", "--speech-metrics", "--state"]
        began = time.time()
        with io.open(os.path.join(a.out, "run.out"), "w", encoding="utf-8") as out:
            code = subprocess.run(cmd, cwd=a.out, stdout=out, stderr=subprocess.STDOUT).returncode
        print(f"engine exit {code}, {time.time() - began:.0f} s for {a.days} days")
        if code != 0:
            return code
        text = report(Run(a.out))
        with io.open(os.path.join(a.out, "report.md"), "w", encoding="utf-8", newline="\n") as f:
            f.write(text + "\n")
        print(os.path.join(a.out, "report.md"))
    elif a.cmd == "report":
        runs = [Run(f) for f in a.folders]
        for run in runs:
            with io.open(os.path.join(run.folder, "report.md"), "w", encoding="utf-8", newline="\n") as f:
                f.write(report(run) + "\n")
        text = compare(runs) if len(runs) > 1 else report(runs[0])
        if a.out:
            with io.open(a.out, "w", encoding="utf-8", newline="\n") as f:
                f.write(text + "\n")
        else:
            print(text)
    elif a.cmd == "judge":
        text, missed = judge([Run(f) for f in a.folders])
        print(text)
        return 1 if missed else 0
    else:
        diary(Run(a.folder), a.name, a.day)
    return 0


if __name__ == "__main__":
    sys.exit(main())
