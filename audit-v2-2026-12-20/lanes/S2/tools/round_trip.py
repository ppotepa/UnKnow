# S2 round trip (A4 item 4). For 40 known-set sentences (not held-out): read the sentence (chat lab, full, seed 1),
# take the engine's own reply MCL (decision_meaning) and its English (worded_text); read that English again in a new
# process and compare the new chosen MCL with the reply MCL on content, operator, perspective and uncertainty.
import subprocess, os, csv, random, re, json, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2"
ENG = r"F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe"
OUT = os.path.join(ROOT, "a4", "roundtrip")
SETUP = ["/seed 1", "/profile full", "/time 10:00", "/cast keeper"]
def chat(lines, tag):
    os.makedirs(OUT, exist_ok=True)
    p = os.path.join(OUT, tag + ".chat"); open(p, "w", encoding="utf-8").write("\n".join(SETUP + lines + ["/why"]) + "\n")
    r = subprocess.run([ENG, "chat", "--script", p], capture_output=True, text=True, encoding="utf-8", errors="replace")
    open(os.path.join(OUT, tag + ".txt"), "w", encoding="utf-8").write(r.stdout)
    return r.stdout, r.returncode
def field(text, key):
    m = re.search(r"^\s*" + key + r": (.*)$", text, re.M)
    return m.group(1).strip() if m else None
def parts(mcl):
    """content = predicate names (Ev/Op heads), operator = Op heads, perspective = sp/ad, uncertainty = c."""
    if not mcl: return None
    heads = re.findall(r"\b(Ev|Op) ([\w.]+)", mcl)
    return {"content": sorted(n for k, n in heads if k == "Ev"), "operator": sorted(n for k, n in heads if k == "Op"),
            "perspective": re.findall(r"\b(sp:\S+|ad:\S+)", mcl), "uncertainty": re.findall(r"\bc:(\w+)", mcl)}
def main():
    rows = list(csv.DictReader(open(os.path.join(ROOT, "known-set", "known.tsv"), encoding="utf-8"), delimiter="\t"))
    rows = [r for r in rows if 3 <= len(r["sentence"].split()) <= 12 and r["sentence"].strip().endswith(("?", "."))]
    by_file = {}
    for r in rows: by_file.setdefault(r["file"], []).append(r["sentence"])
    rng = random.Random(20261220)
    files = sorted(by_file); rng.shuffle(files)
    picked = []
    for f in files:
        if len(picked) >= 40: break
        s = rng.choice(by_file[f]); picked.append((f, s))
    res = []
    for i, (f, s) in enumerate(picked):
        out1, rc1 = chat(["> ".join([""]) + s] if False else [s], "rt%02d-read" % i)
        reply = field(out1, "decision_meaning"); worded = field(out1, "worded_text")
        if not worded or worded == "(silence)":
            res.append({"n": i, "file": f, "sentence": s, "status": "silence-or-no-reply", "reply_mcl": reply, "worded": worded}); continue
        out2, rc2 = chat([worded], "rt%02d-reread" % i)
        chosen = field(out2, "chosen")
        a, b = parts(reply), parts(chosen)
        keep = {k: (a[k] == b[k]) if a and b else None for k in ("content", "operator", "perspective", "uncertainty")}
        res.append({"n": i, "file": f, "sentence": s, "status": "read", "reply_mcl": reply, "worded": worded,
                    "reread_mcl": chosen, "keep": keep, "rc": [rc1, rc2]})
    json.dump(res, open(os.path.join(OUT, "round_trip.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    n = len(res); read = [r for r in res if r["status"] == "read"]
    print("sentences", n, "with a reply", len(read), "silence or no reply", n - len(read))
    for k in ("content", "operator", "perspective", "uncertainty"):
        kept = sum(1 for r in read if r["keep"][k]); print(k, kept, "/", len(read))
    print("all four kept", sum(1 for r in read if all(r["keep"].values())), "/", len(read))
if __name__ == "__main__":
    main()
