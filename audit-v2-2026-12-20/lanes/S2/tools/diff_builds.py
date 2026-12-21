# Compares e9795c0 and ref full-profile transcripts (seeds 1-3) line by line; groups differences by case family and kind.
import os, re, glob, collections, json
BASE = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/runs"
def fam(cid):
    m = re.match(r"^(WINA|MP|[A-Z]+)", cid); return m.group(1) if m else cid
def kind(line):
    s = line.strip()
    if s.startswith(">"): return "input-echo"
    m = re.match(r"^([a-z_]+):", s)
    if m: return m.group(1)
    if re.match(r"^[A-Z][\w ]*: ", s) or s.startswith("(") or s.startswith("<"): return "reply" if re.match(r"^[A-Z][\w ]*: ", s) else "info"
    return "other"
rows = []; groups = collections.defaultdict(lambda: {"n": 0, "kinds": collections.Counter(), "first": None, "ex": []})
for s in (1, 2, 3):
    ref_d = os.path.join(BASE, "ref/decisive-full-dev", "full-s%d" % s)
    e_d = os.path.join(BASE, "e9795c0/decisive-full", "full-s%d" % s)
    for f in sorted(glob.glob(os.path.join(ref_d, "*.txt"))):
        cid = os.path.basename(f)[:-4]
        a = open(f, encoding="utf-8", errors="replace").read().splitlines()
        b = open(os.path.join(e_d, cid + ".txt"), encoding="utf-8", errors="replace").read().splitlines()
        if a == b: continue
        # first differing pair
        k = next((i for i in range(min(len(a), len(b))) if a[i] != b[i]), min(len(a), len(b)))
        ra = a[k] if k < len(a) else "(end)"; rb = b[k] if k < len(b) else "(end)"
        # kind of the change: silence vs answer, reader label, reply wording, info/MCL
        ka = kind(ra); kb = kind(rb)
        if ka == "reply" and (kb == "info" or kb == "other") or (kb == "reply" and ka == "info"): cls = "reply-vs-info"
        elif ka == "info" and kb == "info": cls = "info:" + (re.match(r"^\s*([\w_]+):", ra) or re.match(r"^\s*([\w_]+):", rb) or [None, "?"])[1]
        elif ka == "reply" or kb == "reply": cls = "reply-wording"
        else: cls = "other"
        g = groups[fam(cid)]; g["n"] += 1; g["kinds"][cls] += 1
        if g["first"] is None: g["first"] = (cid, s, k + 1, ra[:160], rb[:160])
        rows.append({"case": cid, "seed": s, "line": k + 1, "class": cls, "ref": ra[:200], "e9795c0": rb[:200], "ref_path": os.path.relpath(os.path.join(ref_d, cid + ".txt"), BASE).replace("\\", "/")})
json.dump(rows, open(os.path.join(BASE, "..", "diff_rows.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
print("differing transcripts:", len(rows))
for f_, g in sorted(groups.items()):
    print(f_, g["n"], dict(g["kinds"]))
    cid, s, ln, ra, rb = g["first"]; print("   first:", cid, "seed", s, "line", ln); print("     ref:", ra); print("     e97:", rb)
