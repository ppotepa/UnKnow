# Driver for the S2 held-out inputs (Phase 2). Runs `uknown-headless chat --script` once per sentence and saves the
# raw transcript (the /parse and /why blocks) under lanes/S2/observations-raw/heldout/.
# Usage (python -I):
#   run_heldout.py --binary BIN --smoke-known 5 --out DIR        # dev-smoke: 5 known-set sentences only, never an audit result
#   run_heldout.py --binary BIN --heldout --out DIR              # held-out: refused unless manifest/heldout-lock.json matches
# The held-out mode reads inputs.tsv only after the lock hash is present and equal to the file's sha256.
import argparse, csv, hashlib, io, json, os, re, subprocess, sys, time

EVID = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
HERE = os.path.join(EVID, "lanes", "S2", "heldout")
KNOWN = os.path.join(EVID, "lanes", "S2", "known-set", "known.tsv")
LOCK = os.path.join(EVID, "manifest", "heldout-lock.json")
TMP = "F:/Build/uknown-lingua/audit-v2/tmp/S2"

def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()

def run_one(binary, sid, sentence, out_dir, env, seed=1, limited=False):
    script = os.path.join(out_dir, "scripts", sid + ".chat")
    os.makedirs(os.path.dirname(script), exist_ok=True)
    # setup per COMMON.md / exchange-controls.txt header: seed, profile, clock, resident, then /parse and the said line
    sw = "/switch native-vocab off\n" if limited else ""   # limited variant: the lead's definition (2026-12-20)
    text = "/seed %d\n/profile full\n%s/time 10:00\n/cast keeper\n/parse %s\n%s\n/why\n" % (seed, sw, sentence, sentence)
    open(script, "w", encoding="utf-8", newline="\n").write(text)
    t0 = time.time()
    try:
        p = subprocess.run([binary, "chat", "--script", script], capture_output=True, timeout=120, env=env)
        code, so, se = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as e:
        code, so, se = -999, (e.stdout or b"").decode("utf-8", "replace"), "TIMEOUT 120s"
    wall = time.time() - t0
    raw = os.path.join(out_dir, sid + ".txt")
    open(raw, "w", encoding="utf-8", newline="\n").write(so + ("\n[stderr]\n" + se if se else ""))
    return dict(id=sid, sentence=sentence, exit=code, wall_s=round(wall, 3), raw=os.path.relpath(raw, EVID).replace("\\", "/"),
                sha256=sha(raw))

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--smoke-known", type=int, default=0)
    ap.add_argument("--heldout", action="store_true")
    ap.add_argument("--matched-known", action="store_true", help="run the distinct known-set sentences matched to the held-out rows (no lock needed; known side of the gap)")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--limited", action="store_true", help="profile full + /switch native-vocab off; tag full-limited")
    a = ap.parse_args()
    tag = "full" + ("-limited" if a.limited else "")
    if a.matched_known:
        a.heldout = False
    if a.heldout == (a.smoke_known > 0) and not a.matched_known:
        sys.exit("choose exactly one of --heldout or --smoke-known N")
    os.makedirs(TMP, exist_ok=True)
    env = dict(os.environ, TEMP=TMP, TMP=TMP)
    items = []
    if a.smoke_known:
        rows = list(csv.reader(io.open(KNOWN, encoding="utf-8"), delimiter="\t"))[1:]
        picked = [r for r in rows if r[1].endswith("exchange-controls.txt") and 2 <= len(r[0].split()) <= 6]
        for i, r in enumerate(picked[: a.smoke_known], 1):
            items.append(("K%02d" % i, r[0]))
        label = "dev-smoke (known-set sentences only; not an audit result)"
    elif a.matched_known:
        rows = list(csv.reader(io.open(os.path.join(HERE, "inputs.tsv"), encoding="utf-8"), delimiter="\t"))[1:]
        seen = []
        for r in rows:
            sent = (r[10].split(" | ")[0] if len(r) > 10 else "").strip()
            if sent and sent not in seen: seen.append(sent)
        items = [("KM%03d" % (i + 1), sent) for i, sent in enumerate(seen)]
        label = "matched known-set sentences (known side of the gap; not an audit result)"
    else:
        if not os.path.exists(LOCK):
            sys.exit("REFUSED: %s does not exist. No held-out sentence is run before S4's lock." % LOCK)
        lock = json.load(io.open(LOCK, encoding="utf-8"))
        inputs = os.path.join(HERE, "inputs.tsv")
        if lock.get("files", {}).get("inputs.tsv") != sha(inputs):
            sys.exit("REFUSED: inputs.tsv sha256 does not match the lock")
        rows = list(csv.reader(io.open(inputs, encoding="utf-8"), delimiter="\t"))[1:]
        items = [(r[0], r[5]) for r in rows]
        label = "held-out run (locked inputs)"
    out_dir = os.path.join(a.out, "smoke-dev" if a.smoke_known else ("matched-known-%s-s%d" % (tag, a.seed) if a.matched_known else "run-%s-s%d" % (tag, a.seed)))
    os.makedirs(out_dir, exist_ok=True)
    index = []
    for sid, sentence in items:
        index.append(run_one(a.binary, sid, sentence, out_dir, env, a.seed, a.limited))
    with io.open(os.path.join(out_dir, "index.jsonl"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(dict(label=label, binary=a.binary, binary_sha256=sha(a.binary), profile="full", tag=tag, seed=a.seed, limited=a.limited)) + "\n")
        for r in index:
            fh.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(label, "rows", len(index), "exit codes", sorted(set(r["exit"] for r in index)), "dir", out_dir)

if __name__ == "__main__":
    main()
