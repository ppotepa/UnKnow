#!/usr/bin/env python3
"""Play corpus lines in the real game through the development probe and classify who answered.

Usage:  python -I scripts/chat-corpus.py --corpus baseline|dev --out D:\\Temp\\corpus-<name>.tsv [--port 47121]

Method (docs/chat-english-analysis.md section 2.1): for each set a fresh game (seed 1, plain launch,
organic speech and living world by default), `goto inn` (the probe's own planned walk to the inn;
there is no teleport command), then each line is sent with `say`, followed by `wait reply secs=8`
(8 game seconds, stops at the first line addressed to the player). The reply is every
`line ... src=heard` of that wait; `src=overheard` chatter between others is not a reply.

Classification rules (first match wins, applied to the first reply of a line; no judgement of adequacy):
  silence        no reply within the wait.
  repair         the villager asks what was meant: starts with "Sorry"/"Pardon", or contains "what do you mean",
                 "say that again", "did not understand", or has the form "What is a/an ...?"; or is one of the
                 short repair lines of town::speech ("I didn't catch that.", "Come again?", "I don't follow.", "Hm?").
  honest-unknown contains "I don't know", "I do not know", "I have not heard", "I haven't heard", "no idea",
                 "I can't say", "nobody told me".
  social         a short reply (at most 6 words) that is a greeting, thanks, farewell or a how-are-you answer:
                 starts with hello, hi, hey, good day/morning/evening, greetings, well met, farewell, goodbye,
                 bye, take care, thanks, thank you, you are welcome, yes of course, fine, well, I am well,
                 not bad.
  answer         contains a digit or a number word, or a content word of the question (a word of 4 or more
                 letters not in a small stop list; plural "s" ignored), or a capitalised word that is not the
                 first word (a name or place).
  reaction       anything else that was said.
"""
import argparse
import os
import re
import subprocess
import sys
import time

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROBE = os.path.join(REPO, "scripts", "probe.ps1")
CLASSES = ["silence", "repair", "honest-unknown", "social", "answer", "reaction"]
DOCUMENTED = {  # chat-english-analysis.md section 2.2, "Game replies"
    "smalltalk": 5, "intro": 8, "place": 0, "trade": 8, "work": 5,
    "news": 0, "grammarB2": 0, "grammarC1": 0, "followup": 6, "self": 0,
}

STOP = set("""this that with have what when where which who whom whose does your yours mine from they them their
there here would could should will shall been being were are was and but for not you the any some about into than then
very just also only more most much many can may might must let get got say said tell please thanks thank hello""".split())
NUMBERS = set("""one two three four five six seven eight nine ten eleven twelve twenty thirty forty fifty hundred
dozen half several none no""".split())
REPAIR = re.compile(r"^(sorry|pardon)\b|what do you mean|say that again|did not understand|^what is an? [^?]*\?$|"
                    r"didn'?t catch that|^come again\?|^i don'?t follow|^hm\?$", re.I)
UNKNOWN = re.compile(r"i don'?t know|i do not know|i have not heard|i haven'?t heard|no idea|i can'?t say|nobody told me", re.I)
SOCIAL = re.compile(
    r"^(hello|hi|hey|good (day|morning|evening|night)|greetings|well met|farewell|goodbye|bye|take care|thanks|"
    r"thank you|you are welcome|you're welcome|yes of course|fine|well|i am well|i'm well|not bad)\b", re.I)


def words(s):
    return re.findall(r"[A-Za-z']+", s)


def stem(w):
    w = w.lower()
    return w[:-1] if w.endswith("s") and len(w) > 4 else w


def classify(question, reply):
    if not reply:
        return "silence"
    if REPAIR.search(reply):
        return "repair"
    if UNKNOWN.search(reply):
        return "honest-unknown"
    if len(words(reply)) <= 6 and SOCIAL.search(reply):
        return "social"
    if re.search(r"\d", reply):
        return "answer"
    rw = words(reply)
    if any(w.lower() in NUMBERS for w in rw):
        return "answer"
    qstems = {stem(w) for w in words(question) if len(w) >= 4 and w.lower() not in STOP}
    if any(stem(w) in qstems for w in rw):
        return "answer"
    if any(w[0].isupper() and w != "I" and not w.startswith("I'") for w in rw[1:]):
        return "answer"
    return "reaction"


def load_baseline():
    path = os.path.join(REPO, "docs", "chat-english-baseline.tsv")
    rows = []
    with open(path, encoding="utf-8") as f:
        next(f)
        for ln in f:
            c = ln.rstrip("\r\n").split("\t")
            if len(c) >= 2 and c[0]:
                rows.append((c[0], c[1], ""))
    return rows


def load_dev():
    env = dict(os.environ, CARGO_TARGET_DIR=r"D:\Temp\w-a2")
    r = subprocess.run(["cargo", "test", "-p", "lingua", "dev_tsv", "--", "--nocapture"], cwd=REPO, env=env,
                       capture_output=True, text=True, encoding="utf-8")
    rows = []
    for ln in r.stdout.splitlines():
        if ln.startswith("DEVTSV\t"):
            c = ln.split("\t")
            rows.append((c[1], c[4], c[7]))  # set, text, expected reply
    if not rows:
        sys.exit("no DEVTSV lines from cargo test:\n" + r.stderr[-2000:])
    return rows


def run_probe(cmds, tmp, port):
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(cmds) + "\n")
    for _ in range(12):
        p = subprocess.run(["pwsh", "-NoProfile", "-File", PROBE, "-Port", str(port), "-Start", "-NoWindow",
                            "-GameArgs", "--seed 1", "-File", tmp, "-Stop", "-TimeoutSec", "300"],
                           capture_output=True, text=True, encoding="utf-8")
        if "cargo build failed" in p.stderr or "no game answers" in p.stderr:
            time.sleep(60)  # another session may hold the build folder
            continue
        return p.stdout.splitlines()
    sys.exit("probe kept failing:\n" + p.stderr[-2000:])


def play_set(name, lines, port):
    cmds = ["goto inn", "ping"]
    for text in lines:
        cmds += ["say " + text, "wait reply secs=8", "ping"]
    out = run_probe(cmds, os.path.join(os.environ.get("TEMP", "."), "chat-corpus-%s.txt" % name), port)
    segs, cur = [], []
    for ln in out:
        if ln == "pong":
            segs.append(cur)
            cur = []
        else:
            cur.append(ln)
    if len(segs) != len(lines) + 1:
        sys.exit("set %s: expected %d segments, got %d" % (name, len(lines) + 1, len(segs)))
    res = []
    for seg in segs[1:]:
        replies = []
        for ln in seg:
            m = re.match(r'line t=\S+ who=("[^"]*"|\S+) text=("(?:[^"\\]|\\.)*"|\S+) src=heard$', ln)
            if m:
                replies.append((m.group(1).strip('"'), m.group(2).strip('"')))
        res.append((replies, any(x.startswith("err") for x in seg)))
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", choices=["baseline", "dev"], required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--port", type=int, default=47121)
    a = ap.parse_args()
    rows = load_baseline() if a.corpus == "baseline" else load_dev()
    sets = []
    for s, _, _ in rows:
        if s not in sets:
            sets.append(s)
    out = ["set\tline\texpected\tspeaker\treply\tclass"]
    stats = {}
    for s in sets:
        mine = [r for r in rows if r[0] == s]
        res = play_set(s, [r[1] for r in mine], a.port)
        st = stats.setdefault(s, {"lines": 0, "replies": 0, "match": 0, "errs": 0, **{c: 0 for c in CLASSES}})
        for (_, text, exp), (replies, err) in zip(mine, res):
            cls = classify(text, replies[0][1] if replies else "")
            out.append("\t".join([s, text, exp, " | ".join(r[0] for r in replies),
                                  " | ".join(r[1] for r in replies), cls]))
            st["lines"] += 1
            st["replies"] += 1 if replies else 0
            st["errs"] += 1 if err else 0
            st[cls] += 1
            st["match"] += 1 if exp and cls == exp else 0
    with open(a.out, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    total = {k: sum(v[k] for v in stats.values()) for k in next(iter(stats.values()))}
    for name, v in list(stats.items()) + [("TOTAL", total)]:
        extra = ""
        if a.corpus == "dev":
            extra = " matches_expected=%d/%d" % (v["match"], v["lines"])
        else:
            doc = sum(DOCUMENTED.values()) if name == "TOTAL" else DOCUMENTED.get(name, "?")
            extra = " documented_replies=%s" % doc
        print("%-12s lines=%d replies=%d %s%s send_errors=%d" % (
            name, v["lines"], v["replies"], " ".join("%s=%d" % (c, v[c]) for c in CLASSES), extra, v["errs"]))


if __name__ == "__main__":
    main()
