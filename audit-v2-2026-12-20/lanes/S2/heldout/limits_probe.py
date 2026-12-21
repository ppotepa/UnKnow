# Limits probe for S2 A4 (Phase 2 driver, written now). Generates probe inputs at, just under, and just past each limit in
# limits.md, and times chat runs from outside (time.perf_counter around each subprocess; no engine timing hook exists, so the
# wall time includes process start-up). Probe inputs are NOT held-out sentences and are not part of inputs.tsv.
# Modes:
#   python -I limits_probe.py --generate OUT.tsv            # writes the probe inputs only (no engine run)
#   python -I limits_probe.py --smoke BIN OUTDIR             # dev-smoke: 5 known-set sentences, timed (not a result)
#   python -I limits_probe.py --run BIN OUTDIR --locked-only  # refused: the probe run waits for REF READY and the lead's go
import argparse, csv, io, os, re, subprocess, sys, time, json, hashlib
EVID = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
KNOWN = os.path.join(EVID, "lanes", "S2", "known-set", "known.tsv")
FILLER = "Tom has flour."
def probes():
    p = []
    def add(lim, n, text, note):
        p.append(dict(limit=lim, n=n, text=text, note=note))
    # words per line: 24 at the limit, 25 just past (MAX_WORDS, graph/mod.rs:32)
    for n in (23, 24, 25, 30):
        words = (["I", "see", "the", "bread", "and", "the", "flour"] * 10)[:n]
        add("MAX_WORDS=24", n, " ".join(words) + ".", "words %d" % n)
    # moves per turn: 8 coordinated clauses at the limit, 9 past it (MAX_MOVES, plan/turn.rs:15)
    for k in (7, 8, 9):
        add("MAX_MOVES=8", k, ", and ".join(["I see the bread"] * k) + ".", "clauses %d" % k)
    # turns per line: 16 sentences at the limit, 17 past (MAX_TURNS, plan/turn.rs:17)
    for k in (15, 16, 17):
        add("MAX_TURNS=16", k, " ".join(["Hi."] * k), "sentences %d" % k)
    # leads: 2 at the limit, 3 past (MAX_LEADS, turns.rs:947)
    for k in (2, 3):
        add("MAX_LEADS=2", k, " ".join(["No, but I see the bread."] * k), "leads %d" % k)
    # pronoun distance: antecedent before 0, 11, 12, 13 filler sentences (KEEP=12, reference.rs:49)
    for k in (0, 11, 12, 13):
        add("KEEP=12", k, "Ada came in. " + " ".join([FILLER] * k) + " She sold bread.", "filler %d" % k)
    # candidate budget: prepositional phrases stacked (attach variants MAX_VARIANTS=4, attach.rs:57; composition 64)
    for k in (3, 4, 5):
        add("MAX_VARIANTS=4", k, "I fought" + " with the saw" * k + ".", "pp %d" % k)
    # interruption: bystander lines within the 10-minute gap (INTERRUPT_GAP, floor.rs:42) are recorded as a separate suite
    return p
def interrupt_suite(out_path):
    """Interruption probe (dialogs-suite syntax of docs/dialogs/owner-2026-12-19.txt): the gap between the player's lines is
    set around INTERRUPT_GAP=10 min (floor.rs:42), QUIET=5 min (floor.rs:32) and REFILL=20 min (floor.rs:36); bystanders
    make a group (GROUP_MIN=3, floor.rs:28); the question is repeated after the gap to test 'interruption and return'."""
    lines_ = ["# S2 interruption probe (limits.md). Not held-out. Not run until the lead's go.",
              "suite s2-interrupt-probe", "seed 1", "profile full", "time 10:00", "resident role keeper",
              "bystander smith at 2", "bystander jola at 3", "bystander mara at 3", ""]
    for n, gap in enumerate([4, 9, 10, 11, 21], 1):
        lines_ += ["scenario gap%02d" % n, "say Do you have any apples?", "wait %dm" % gap,
                   "say What did you say about the apples?", "wait 1m", "say Do you have any apples?", ""]
    lines_ += ["scenario queue8", "say Do you have any apples?"] + ["wait 20s", "say Do you have any apples?"] * 8 + [""]
    io.open(out_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines_) + "\n")
    return out_path

def pct(xs, q):
    if not xs: return None
    xs = sorted(xs); k = max(0, min(len(xs) - 1, int(round(q * (len(xs) - 1)))))
    return xs[k]
def timed(binary, text, out_dir, i):
    script = os.path.join(out_dir, "scripts", "P%03d.chat" % i)
    os.makedirs(os.path.dirname(script), exist_ok=True)
    open(script, "w", encoding="utf-8", newline="\n").write("/seed 1\n/profile full\n/time 10:00\n/cast keeper\n/parse %s\n%s\n/why\n" % (text, text))
    t0 = time.perf_counter()
    p = subprocess.run([binary, "chat", "--script", script], capture_output=True, timeout=120)
    dt = time.perf_counter() - t0
    raw = os.path.join(out_dir, "P%03d.txt" % i)
    open(raw, "w", encoding="utf-8", newline="\n").write(p.stdout.decode("utf-8", "replace") + "\n[stderr]\n" + p.stderr.decode("utf-8", "replace"))
    return dict(i=i, wall_s=dt, exit=p.returncode, raw=raw)
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--generate"); ap.add_argument("--smoke", nargs=2, metavar=("BIN", "OUT")); ap.add_argument("--run", nargs=2, metavar=("BIN", "OUT"))
    ap.add_argument("--locked-only", action="store_true")
    ap.add_argument("--interrupt-suite")
    a = ap.parse_args()
    if a.interrupt_suite:
        print("interruption suite ->", interrupt_suite(a.interrupt_suite)); return
    if a.generate:
        rows = probes()
        with io.open(a.generate, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("limit\tn\ttext\tnote\n")
            for r in rows: fh.write("%s\t%d\t%s\t%s\n" % (r["limit"], r["n"], r["text"], r["note"]))
        print("probe inputs", len(rows), "->", a.generate); return
    if a.run:
        sys.exit("REFUSED: the probe run waits for REF READY and the lead's go (PHASE2-GO). Use --smoke for the dev check.")
    if a.smoke:
        binary, out = a.smoke
        rows = list(csv.reader(io.open(KNOWN, encoding="utf-8"), delimiter="\t"))[1:]
        picked = [r for r in rows if r[1].endswith("exchange-controls.txt") and 2 <= len(r[0].split()) <= 6][:5]
        res = [timed(binary, r[0], out, i) for i, r in enumerate(picked, 1)]
        ts = [x["wall_s"] for x in res]
        print("dev-smoke known sentences", len(res), "p50 %.3f p95 %.3f p99 %.3f s (wall, includes process start)" % (pct(ts, .5), pct(ts, .95), pct(ts, .99)),
              "exits", sorted(set(x["exit"] for x in res)))
        return
    ap.print_help()
if __name__ == "__main__":
    main()
