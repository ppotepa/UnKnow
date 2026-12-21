# Compares each ablation run (seed 1, full, 95 fixture cases) with the baseline ref run (same binary, same cases).
import os, re, glob, json, sys
ROOT = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2"
BASE = os.path.join(ROOT, "runs/ref/decisive-full-dev/full-s1")
def read(path):
    t = open(path, encoding="utf-8", errors="replace").read()
    def f(k):
        m = re.search(r"^\s*" + k + r": (.*)$", t, re.M); return m.group(1).strip() if m else None
    replies = [m.group(1) for m in re.finditer(r"^(?:Wina|Ada|Bran|John|Rivin|Cara|Jola|Mara|Smith|Smith|[A-Z][a-z]+): (.*)$", t, re.M)]
    return {"reader": f("reader"), "turn_graph": f("turn_graph"), "reply": "|".join(replies)}
def main(names):
    base = {os.path.basename(p)[:-4]: read(p) for p in glob.glob(os.path.join(BASE, "*.txt"))}
    proc = {c for c, v in base.items() if v["reader"] in ("turn", "composition")}
    out = {"baseline_cases": len(base), "baseline_procedural_reader": len(proc)}
    for name in names:
        d = os.path.join(ROOT, "a4/ablations", name, "out/ref", name, "full-s1")
        if not os.path.isdir(d): out[name] = "not run"; continue
        abl = {os.path.basename(p)[:-4]: read(p) for p in glob.glob(os.path.join(d, "*.txt"))}
        common = [c for c in base if c in abl]
        r = {"cases": len(common),
             "reader_changed": sum(1 for c in common if base[c]["reader"] != abl[c]["reader"]),
             "graph_changed": sum(1 for c in common if base[c]["turn_graph"] != abl[c]["turn_graph"]),
             "reply_changed": sum(1 for c in common if base[c]["reply"] != abl[c]["reply"]),
             "procedural_cases": sum(1 for c in common if c in proc),
             "procedural_reply_unchanged": sum(1 for c in common if c in proc and base[c]["reply"] == abl[c]["reply"]),
             "reader_changed_cases": [c for c in common if base[c]["reader"] != abl[c]["reader"]][:20],
             "reply_changed_cases": [c for c in common if base[c]["reply"] != abl[c]["reply"]][:30]}
        out[name] = r
    print(json.dumps(out, indent=1, ensure_ascii=False))
if __name__ == "__main__":
    main(sys.argv[1:] or ["A0-families-legacy", "A1-turns-off", "A2-grammar-off", "A3-intent-off", "A4-worldgraph-off", "A5-peel-off", "A6-native-vocab-off", "A7-ladder-off", "A8-repair-off", "A9-frame-only-env"])
