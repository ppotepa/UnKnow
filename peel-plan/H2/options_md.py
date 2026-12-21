#!/usr/bin/env python3
"""H2 table 2: verdicts for the optional-group options of intents.txt, written to options.md.

The candidates come from options.py (candidates.tsv). The verdicts are judged by hand and recorded here, key (line, option).
NOISE: the word changes nothing the line asks AND peel.txt has a row that takes it off at that position (row named).
MEANING: it carries a place, a time or the act.
UNSURE: anything else; the reason says why (noise with no peel row or with too short a line, and so on).
Usage: python options_md.py   (writes options.md, prints the counts)
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CANDS = HERE / "candidates.tsv"
OUT = HERE / "options.md"

V = {
    (199, "here"): ("MEANING", "-", "the place of the work: what you do here, in this town"),
    (199, "then"): ("NOISE", "229", "then = so; \"what do you do then\" asks what \"what do you do\" asks; [tail] `then ~now` takes it"),
    (222, "please"): ("UNSURE", "-", "manner only, but peel.txt has no [middle] row for please, so nothing takes it off in the middle"),
    (268, "today"): ("UNSURE", "-", "repeats the present; no peel row for today at the end"),
    (268, "then"): ("NOISE", "229", "\"how are you then\" is \"how are you\" with so; [tail] `then ~now` (the line tells no past)"),
    (268, "now"): ("UNSURE", "-", "may contrast with an earlier state, which the reader does not track; no peel row for now at the end"),
    (356, "now"): ("UNSURE", "-", "the present is what the line asks already; no peel row for now at the end"),
    (356, "please"): ("NOISE", "267", "manner only; [tail] `please` takes it off at the end"),
    (356, "right now"): ("UNSURE", "-", "as now; no peel row for right now"),
    (357, "now"): ("UNSURE", "-", "as line 356; no peel row for now at the end"),
    (357, "please"): ("NOISE", "267", "manner only; [tail] `please` takes it off at the end"),
    (357, "right now"): ("UNSURE", "-", "as line 356; no peel row for right now"),
    (378, "today"): ("UNSURE", "-", "\"what day is it\" already asks today's date; no peel row for today at the end"),
    (379, "today"): ("MEANING", "-", "names the day asked; with \"was\" it is the only sign of which day (\"what was the date\" alone asks a past date)"),
    (382, "today"): ("UNSURE", "-", "as line 378; no peel row for today at the end"),
    (460, "here"): ("MEANING", "-", "the place: what you have in stock here"),
    (461, "here"): ("MEANING", "-", "the place: what you have here"),
    (462, "here"): ("MEANING", "-", "the place where the buying is done"),
    (464, "here"): ("MEANING", "-", "the place of the sale (the packet's own example: \"what is for sale here\")"),
    (519, "again"): ("UNSURE", "-", "repeats the thanks; peel [again] row needs a wh-question first, so no row takes it off"),
    (520, "again"): ("UNSURE", "-", "as line 519; peel [again] needs a question word first"),
    (520, "friend"): ("NOISE", "185", "address at the end: [address] `friend ~free`; the core \"thank you\" keeps two words"),
    (520, "mate"): ("NOISE", "191", "address at the end: [address] `mate ~free`; the core \"thank you\" keeps two words"),
    (522, "again"): ("UNSURE", "-", "as line 519; peel [again] needs a question word first"),
    (522, "mate"): ("UNSURE", "-", "\"thanks mate\": the core would be one word; peel keeps at least two words, so row 191 does not apply"),
    (522, "friend"): ("UNSURE", "-", "\"thanks friend\": one word would be left; row 185 does not apply"),
    (528, "mate"): ("UNSURE", "-", "\"cheers mate\": one word would be left; row 191 does not apply"),
    (528, "friend"): ("UNSURE", "-", "\"cheers friend\": one word would be left; row 185 does not apply"),
    (542, "mate"): ("UNSURE", "-", "\"sorry mate\": one word would be left; row 191 does not apply"),
    (542, "friend"): ("UNSURE", "-", "\"sorry friend\": one word would be left; row 185 does not apply"),
    (546, "please"): ("UNSURE", "-", "\"please forgive me\": the start row for please (line 65) needs a question; no row"),
    (558, "now"): ("MEANING", "-", "\"bye now\": the packet's own example \"goodbye now\"; now marks the leave-taking as now"),
    (558, "then"): ("UNSURE", "-", "\"bye then\": two words; one would be left; row 229 does not apply"),
    (558, "for now"): ("MEANING", "-", "carries a time: until later; no peel row"),
    (558, "friend"): ("UNSURE", "-", "\"bye friend\": one word would be left; row 185 does not apply"),
    (558, "mate"): ("UNSURE", "-", "\"bye mate\": one word would be left; row 191 does not apply"),
    (559, "then"): ("UNSURE", "-", "\"goodbye then\": one word would be left; row 229 does not apply"),
    (559, "now"): ("MEANING", "-", "as line 558: \"goodbye now\" (the packet's example)"),
    (559, "friend"): ("UNSURE", "-", "\"goodbye friend\": one word would be left; row 185 does not apply"),
    (559, "for now"): ("MEANING", "-", "as line 558: carries a time, until later"),
    (560, "then"): ("MEANING", "-", "\"see you then\" means at that time, an arrangement; row 229 would strip it wrongly, so it must not be removed"),
    (560, "again"): ("UNSURE", "-", "\"see you again\" is the same farewell; no peel row for again after a farewell"),
    (590, "please"): ("UNSURE", "-", "\"please leave me alone\" is an order: the start row for please (line 65) needs a question; no row"),
    (597, "please"): ("NOISE", "267", "\"follow me please\": [tail] `please` takes it off at the end"),
    (678, "here"): ("MEANING", "-", "the place: in charge of this place"),
    (709, "friend"): ("UNSURE", "-", "\"hello friend\": one word would be left; row 185 does not apply"),
    (709, "mate"): ("UNSURE", "-", "\"hello mate\": one word would be left; row 191 does not apply"),
    (709, "again"): ("MEANING", "-", "\"hello again\" says we have met before; lines 696 and 703 read that"),
    (711, "friend"): ("NOISE", "185", "\"good morning friend\": address at the end; the core \"good morning\" keeps two words"),
    (712, "friend"): ("UNSURE", "-", "\"morning friend\": one word would be left; row 185 does not apply"),
    (714, "again"): ("MEANING", "-", "\"well hello again\": we have met before"),
    (715, "again"): ("MEANING", "-", "\"good to see you again\": we have met before; line 698 reads again as its own pattern"),
    (765, "here"): ("MEANING", "-", "the place of what happened"),
    (765, "lately"): ("MEANING", "-", "a span of time (lately): not the same question as \"what happened\""),
    (765, "today"): ("MEANING", "-", "a time: the packet's example \"what happened today\""),
    (766, "here"): ("MEANING", "-", "the place"),
    (766, "lately"): ("MEANING", "-", "a span of time"),
    (767, "here"): ("MEANING", "-", "the place"),
    (767, "around here"): ("MEANING", "-", "the place"),
    (767, "lately"): ("MEANING", "-", "a span of time"),
    (767, "today"): ("MEANING", "-", "a time"),
    (770, "around here"): ("MEANING", "-", "the place"),
    (770, "today"): ("MEANING", "-", "the news of the day: a time"),
    (783, "lately"): ("MEANING", "-", "a span of time"),
    (784, "lately"): ("MEANING", "-", "a span of time"),
    (786, "here"): ("MEANING", "-", "the place"),
    (786, "around here"): ("MEANING", "-", "the place"),
    (787, "here"): ("MEANING", "-", "the place"),
    (787, "around here"): ("MEANING", "-", "the place"),
    (788, "here"): ("MEANING", "-", "the place"),
    (788, "around here"): ("MEANING", "-", "the place"),
    (788, "lately"): ("MEANING", "-", "a span of time"),
    (788, "today"): ("MEANING", "-", "a time"),
    (789, "today"): ("MEANING", "-", "a time"),
    (789, "lately"): ("MEANING", "-", "a span of time"),
    (789, "here"): ("MEANING", "-", "the place"),
    (815, "here"): ("MEANING", "-", "any work in this place"),
    (901, "today"): ("MEANING", "-", "a time: the span of the claim (not eaten today)"),
    (909, "here"): ("MEANING", "-", "the place where the lost is"),
    (911, "here"): ("MEANING", "-", "the place: the way around here"),
    (912, "here"): ("MEANING", "-", "the place: where I am here"),
    (945, "here"): ("MEANING", "-", "the place: new to this place"),
    (945, "around here"): ("MEANING", "-", "the place"),
    (946, "here"): ("MEANING", "-", "the place of the arrival"),
    (946, "today"): ("MEANING", "-", "a time: the day of the arrival"),
    (947, "here"): ("MEANING", "-", "the place: no one here"),
    (947, "around here"): ("MEANING", "-", "the place"),
    (949, "here"): ("MEANING", "-", "the place"),
    (949, "around here"): ("MEANING", "-", "the place"),
}

# peel.txt rows the NOISE verdicts name: line -> the wording the row must hold
PEEL_ROWS = {"229": "then ~now < since until till by now and before from back if", "267": "please", "185": "friend ~free", "191": "mate ~free"}

EXTRA = {
    "208": ("and what do you do", "job always",
            "NOISE for \"and\" (peel line 34 [open] `and ~q`: the rest is a question); the rest, \"what do you do\", is read by line 199 of the same intent (job always), whose group is one-of-or-nothing"),
}


def candidates():
    rows = []
    for ln in CANDS.read_text(encoding="utf-8").splitlines()[1:]:
        n, intent, pat, opt, how = ln.split("\t")
        rows.append((int(n), intent, pat, opt, how))
    return rows


def main():
    cands = candidates()
    keys = {(n, opt) for n, _, _, opt, how in cands if how == "exact"}
    assert keys == set(V), (sorted(keys - set(V)), sorted(set(V) - keys))
    out_rows = []
    for n, intent, pat, opt, how in cands:
        if how != "exact":
            continue
        verdict, peel, reason = V[(n, opt)]
        out_rows.append((n, intent.replace("intent ", ""), pat, opt, verdict, peel, reason))
    counts = {v: sum(1 for r in out_rows if r[4] == v) for v in ("NOISE", "MEANING", "UNSURE")}
    lines_all = sorted({r[0] for r in out_rows})
    removable = [n for n in lines_all if all(r[4] == "NOISE" for r in out_rows if r[0] == n)]
    with OUT.open("w", encoding="utf-8", newline="\n") as f:
        f.write("# Table 2: options of intents.txt that the words of talk may take off (H2)\n\n")
        f.write(f"Generated by `options_md.py` from the scan in `options.py` (candidates.tsv). Option rows: {len(out_rows)} "
                f"on {len(lines_all)} pattern lines. NOISE {counts['NOISE']}, MEANING {counts['MEANING']}, UNSURE {counts['UNSURE']}.\n\n")
        f.write("Column `peel row` is the line of peel.txt that takes the word off, with its wording; `-` when none does.\n\n")
        f.write("| line | intent name | pattern | option | verdict | peel row | reason |\n")
        f.write("|---|---|---|---|---|---|---|\n")
        for n, intent, pat, opt, verdict, peel, reason in out_rows:
            f.write(f"| {n} | {intent} | {pat.replace('|', chr(92) + '|')} | {opt} | {verdict} | {peel} | {reason} |\n")
        f.write("\n## The row `and what do you do`\n\n")
        f.write("| line | intent name | pattern | verdict | reason |\n|---|---|---|---|---|\n")
        for n, (pat, intent, reason) in EXTRA.items():
            f.write(f"| {n} | {intent} | {pat} | NOISE for \"and\" | {reason} |\n")
        f.write("\n## Lines where every option is NOISE (only these may lose the option)\n\n")
        f.write(", ".join(str(n) for n in removable) + "\n")
    print("option rows:", len(out_rows), "| pattern lines:", len(lines_all))
    print("verdicts:", counts)
    print("NOISE rows:", [(r[0], r[3], r[5]) for r in out_rows if r[4] == "NOISE"])
    print("lines with every option NOISE:", removable)
    print("written:", OUT)


if __name__ == "__main__":
    sys.exit(main())
