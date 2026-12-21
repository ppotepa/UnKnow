# S2b final scoring (2026-12-20). Variants: v1 (scorer as run), v2 (E1-E6 rules), each with the absent-t assumption
# (primary) and without it (score_heldout_noabs.py: absent t = unverifiable). Skips runs whose traces are incomplete.
# Usage: python -I tools/final_score.py score | tables
import io, json, os, sys, importlib.util, collections
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2"
OUT = EV + "/observations-raw/heldout/final"
LOCK = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/manifest/heldout-lock.json"
def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m
def rows(path): return [l.split("\t") for l in io.open(path, encoding="utf-8").read().splitlines()[1:] if l.strip()]
RUNS = [("full-s%d" % s, EV + "/observations-raw/heldout/run-full-s%d" % s, EV + "/heldout/inputs.tsv") for s in (1, 2, 3)] + \
       [("limited-s%d" % s, EV + "/observations-raw/heldout/run-full-limited-s%d" % s, EV + "/heldout/inputs.tsv") for s in (1, 2, 3)]
def complete(tdir, inp):
    rs = rows(inp); return all(os.path.exists(os.path.join(tdir, r[0] + ".txt")) for r in rs), len(rs)
def run_variant(mod, variant, fn):
    concepts = mod.legend_concepts(); mod.load_named_only(LOCK)
    for tag, tdir, inp in RUNS:
        ok, n = complete(tdir, inp)
        if not ok: print("skip incomplete", variant, tag); continue
        out = os.path.join(OUT, variant, tag); os.makedirs(out, exist_ok=True)
        with io.open(out + "/results.jsonl", "w", encoding="utf-8", newline="\n") as f:
            for r in rows(inp):
                x = fn(r, os.path.join(tdir, r[0] + ".txt"), concepts); x["set"] = tag
                f.write(json.dumps(x, ensure_ascii=False, default=str) + "\n")
        print("scored", variant, tag, n)
def main_score():
    base = load("v1", EV + "/tools/score_heldout.py")
    noabs = load("noabs", EV + "/tools/score_heldout_noabs.py")
    v2 = load("v2", EV + "/tools/score_heldout_v2.py")
    run_variant(base, "v1", lambda r, p, c: base.score_row(r, p, c))
    run_variant(noabs, "v1-noabs", lambda r, p, c: noabs.score_row(r, p, c))
    for mod, variant in ((base, "v2"), (noabs, "v2-noabs")):
        orig = mod.role_check
        v2.v1 = mod; v2.V1 = orig; mod.role_check = v2.role_check_v2
        def fn(r, p, c, mod=mod):
            v2.CUR["sentence"] = r[5]; v2.RULES_FIRED.clear()
            x = mod.score_row(r, p, c); x["rules_fired"] = sorted(set(v2.RULES_FIRED)); return x
        try: run_variant(mod, variant, fn)
        finally: mod.role_check = orig
def main_tables():
    for variant in ("v1", "v2", "v1-noabs", "v2-noabs"):
        for tag in sorted(os.listdir(os.path.join(OUT, variant))) if os.path.isdir(os.path.join(OUT, variant)) else []:
            R = [json.loads(l) for l in io.open(os.path.join(OUT, variant, tag, "results.jsonl"), encoding="utf-8")]
            print(variant, tag, len(R), dict(collections.Counter(r["status"] for r in R)))
if __name__ == "__main__":
    if sys.argv[1] == "score": main_score()
    else: main_tables()
