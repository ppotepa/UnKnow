#!/usr/bin/env python3
"""Writes made-up result folders in the formats the code writes, to test fill.py. Usage: make_fixture.py DIR [bad]"""
import os
import sys

root = sys.argv[1]
bad = len(sys.argv) > 2 and sys.argv[2] == "bad"
for d in ["generated", "inv-on", "inv-off"]:
    os.makedirs(os.path.join(root, d), exist_ok=True)


def w(rel, text):
    with open(os.path.join(root, rel), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


# probe.txt: the printed table of tools/peel-probe/measure.py
groups = [("opening", 60, 40.0, 95.0), ("greeting", 32, 50.0, 96.9), ("address", 40, 30.0, 90.0), ("ending", 80, 60.0, 92.5),
          ("again-tag", 20, 10.0, 88.0 if bad else 91.0), ("middle", 16, 0.0, 100.0), ("often", 24, 20.0, 95.8), ("several", 28, 35.7, 97.1)]
total_after = 89.0 if bad else 93.6
p = ["3 base lines, 300 variants, read by bin\\peel-probe.exe", f"{'group':<10} {'variants':>8} {'before':>8} {'after':>8}"]
for g, n, b, a in groups:
    p.append(f"{g:<10} {n:>8} {b:>7.1f}% {a:>7.1f}%")
p.append(f"{'total':<10} {300:>8} {42.0:>7.1f}% {total_after:>7.1f}%")
p.append("rows written to C:\\x\\probe.tsv")
w("probe.txt", "\n".join(p) + "\n")

# matrix-score.txt: the report of gen-matrix.py --score (the 12 ask/habit-you cells are made up)
fams = ["exchange", "transfer", "conflict", "movement", "perception", "handling", "production", "care", "time", "request", "identity", "state"]
ask_habit = {
    "exchange": ("answer", "Do you buy bread every day?", "No, I'm not looking to buy anything right now."),
    "transfer": ("blind", "Do you give a loaf every day?", "What?"),
    "conflict": ("answer", "Do you fight the boar every day?", "I do not fight."),
    "movement": ("answer", "Do you go to the mill every day?", "I am not going."),
    "perception": ("unknown", "Do you see the river every day?", "I do not know."),
    "handling": ("answer", "Do you carry the wood every day?", "I carry it."),
    "production": ("unknown", "Do you make a bowl every day?", "I do not know."),
    "care": ("blind", "Do you feed the hens every day?", "What?") if not bad else ("unknown", "Do you feed the hens every day?", "I do not know."),
    "time": ("answer", "Do you arrive at noon every day?", "Yes, at noon."),
    "request": ("unknown", "Do you need help every day?", "I do not know."),
    "identity": ("unknown", "Are you a baker every day?", "I do not know."),
    "state": ("unknown", "Are you tired every day?", "I do not know."),
}
if bad:  # a second blind that is not the feed line
    ask_habit["time"] = ("blind", "Do you arrive at noon every day?", "Sorry, what do you mean?")
s = ["cells 384, pass (answer + unknown) 300 (78%): answer 250, unknown 50, blind 84",
     "information only, not in the pass: 129 of 384 replies read back by /parse (verdict correct)", ""]
for title, key in [("family", 0), ("act", 1), ("tense", 2), ("person", 3)]:
    s.append(f"by {title}")
    s.append(f"| {title} | answer | unknown | blind | pass | cells |")
    s.append("|---|---|---|---|---|---|")
    keys = fams if key == 0 else (["tell", "ask"] if key == 1 else (["past", "now", "future", "habit"] if key == 2 else ["me", "you", "third", "someone"]))
    for k in keys:
        s.append(f"| {k} | 20 | 3 | 9 | 23 | 32 |")
    s.append("")
s.append("cells: id | class | parse | line | reply")
for fam in fams:
    cls, line, reply = ask_habit[fam]
    s.append(f"mx-{fam}-ask/habit-you | {cls} | unread | {line} | {reply}")
s.append("mx-exchange-tell/past-me | answer | unread | I bought bread. | No, I don't think so.")
w("matrix-score.txt", "\n".join(s) + "\n")
w("matrix-compare.txt", ("2 cells got worse, 5 got better, of 384\nmx-x-ask/habit-you | answer -> blind | read | line | was: a | now: b\n"
                         if bad else "0 cells got worse, 9 got better, of 384\n"))


# inv-on / inv-off: the table of dialogs --invariance (report::invariance)
def inv(path, rows):
    t = ["| group | agreeing | all | share |", "|---|---|---|---|"]
    for name, k, n in rows:
        t.append(f"| {name} | {k} | {n} | {round(100 * k / n)}% |")
    w(path, "\n".join(t) + "\n")


groups_names = ["opening", "greeting", "address", "ending", "again-tag", "middle", "often", "several"]
off = [("whole", 120, 200)] + [(g, 15, 25) for g in groups_names]
on = [("whole", 150, 200)] + [(g, 10 if (g == "middle" and bad) else 20, 25) for g in groups_names]
inv(os.path.join("inv-off", "invariance.report.md"), off)
inv(os.path.join("inv-on", "invariance.report.md"), on)

# generated/organic.report.md: one section per profile, with the whoami row of the per-intent table
rep = []
for prof in ["dev-talk", "full"]:
    rep.append(f"### Profile `{prof}` (seed 1, n 2000): 2000 lines said, 40 skipped (the resident asleep)\n")
    rep.append("| intent | group | oracle | n | pass | dead | rep | var | init | score |")
    rep.append("|---|---|---|---|---|---|---|---|---|---|")
    rep.append("| whoami | identity | Whoami | 13 | 30% | 70% | 52% | 1.00 | 64% | 30 |")
    rep.append("")
w("generated/organic.report.md", "\n".join(rep) + "\n")

# generated/organic.<profile>.lines.tsv: the header of organic.rs tsv(), one row per exchange
hdr = "scenario\tturn\tresident\tintent\tkind\tpass\tdead\tline\tanswer\twhy\twrap\tbase\n"
for prof in ["dev-talk", "full"]:
    rows = [hdr]
    for r in range(6):
        for j in range(2):
            ok = not (bad and r == 2 and j == 1)
            answer = "" if (r == 4 and j == 0) else f"I am a baker number {r}."
            rows.append(f"mx-{r}-{j}\t1\t{r}\twhoami\topen\t{'true' if ok else 'false'}\t{'false' if answer else 'true'}\tWho are you?\t{answer}\t\t-\tWho are you?\n")
    rows.append(f"mx-9\t1\t0\tname\topen\ttrue\tfalse\tWhat is your name?\tI am Kana.\t\t-\tWhat is your name?\n")
    w(f"generated/organic.{prof}.lines.tsv", "".join(rows))
print("fixture written to", root, "bad" if bad else "good")
