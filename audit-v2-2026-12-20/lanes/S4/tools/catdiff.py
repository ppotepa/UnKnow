"""Field-level diff of two inventory JSON files (kit/catalog.json vs head.json). Reads only. python -I catdiff.py OLD NEW"""
import json, sys
o, n = (json.load(open(p, encoding="utf-8")) for p in sys.argv[1:3])
def d(a, b, path):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(a.keys() | b.keys()):
            if k not in a: print("  +", path + "/" + k, json.dumps(b[k], ensure_ascii=False)[:160])
            elif k not in b: print("  -", path + "/" + k, json.dumps(a[k], ensure_ascii=False)[:160])
            else: d(a[k], b[k], path + "/" + k)
    elif a != b:
        print("  ~", path, json.dumps(a, ensure_ascii=False)[:200], "=>", json.dumps(b, ensure_ascii=False)[:200])
for sec in ("activities", "events", "views", "frames"):
    print("##", sec)
    for k in sorted(o[sec].keys() & n[sec].keys()):
        if o[sec][k] != n[sec][k]:
            print(k); d(o[sec][k], n[sec][k], "")
    for k in sorted(n[sec].keys() - o[sec].keys()): print("ADDED", k, json.dumps(n[sec][k], ensure_ascii=False)[:300])
print("## inputs")
for k in sorted(o["inputs"].keys() | n["inputs"].keys()): print(k, o["inputs"].get(k, "-")[:12] if isinstance(o["inputs"].get(k), str) else o["inputs"].get(k), "=>", n["inputs"].get(k, "-")[:12] if isinstance(n["inputs"].get(k), str) else n["inputs"].get(k)) if o["inputs"].get(k) != n["inputs"].get(k) else None
