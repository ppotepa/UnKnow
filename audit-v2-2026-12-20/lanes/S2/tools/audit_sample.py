# Fixed-seed sample of FAIL rows for the scorer audit (S2b, 2026-12-20). Seed 20261220. Prints for hand reading.
import io, json, random, re, sys, importlib.util
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2"
spec = importlib.util.spec_from_file_location("sh", EV + "/tools/score_heldout.py"); sh = importlib.util.module_from_spec(spec); spec.loader.exec_module(sh)
def load(p): return [json.loads(l) for l in io.open(p, encoding="utf-8")]
def sample(results, n, rng):
    fails = [r for r in results if r["status"] == "FAIL"]
    return rng.sample(fails, n)
def show(r, traces, exp_meaning, exp_roles):
    text = io.open(traces + "/" + r["id"] + ".txt", encoding="utf-8", errors="replace").read()
    obs = sh.observed(text)
    msg = obs["msg"] if obs else None
    first = r.get("checks") and next((c for c in r["checks"] if c.get("ok") is False), None)
    print("%s | %s" % (r["id"], r["sentence"]))
    print("   expected: %s" % exp_meaning[:170])
    print("   engine:   %s" % (msg or "(no MCL)")[:230])
    print("   first mismatch: %s" % ((first["name"] + ": " + first["detail"][:90]) if first else r.get("first_cause") or r["reason"][:90]))
if __name__ == "__main__":
    rng = random.Random(20261220)
    H = load(EV + "/observations-raw/heldout/score-v1/held-out-full-s1/results.jsonl")
    K = load(EV + "/observations-raw/heldout/score-v1/known-matched-full-s1/results.jsonl")
    inp = {l.split("\t")[0]: l.split("\t") for l in io.open(EV + "/heldout/inputs.tsv", encoding="utf-8").read().splitlines()[1:]}
    kexp = {l.split("\t")[0]: l.split("\t") for l in io.open(EV + "/heldout/known-matched-expected.tsv", encoding="utf-8").read().splitlines()[1:]}
    hs = sample(H, 20, rng); ks = sample(K, 20, rng)
    print("== HELD-OUT (20) ==")
    for r in hs: show(r, EV + "/observations-raw/heldout/run-full-s1", inp[r["id"]][6], inp[r["id"]][11])
    print("== KNOWN-MATCHED (20) ==")
    for r in ks: show(r, EV + "/observations-raw/heldout/matched-known-full-s1", kexp[r["id"]][2], kexp[r["id"]][3])
