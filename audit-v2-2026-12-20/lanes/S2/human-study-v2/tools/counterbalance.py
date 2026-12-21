# Counterbalancing for the human-study package (S2a repair). Fixed seed; stdlib; python -I.
# Writes: answer-key/assignment.csv (RESTRICTED: pair -> machine side, control flag),
#         rater-packets/Rnn.csv (anonymised pair ids and presented order only, no key, no scenario id),
#         counterbalance-summary.md (counts per rater, per scenario, per side).
import random, os, csv, collections, sys
SEED = 20261220
N_RATERS = 39; PER_RATER = 10                       # N = 390 pairs (sample_size.out.txt)
N_SCEN = 60                                         # 10 families x 6 scenarios (protocol.md); ids are placeholders until the held-out lock
N_CONTROL = N_RATERS                                # one control pair per rater, separate block
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = random.Random(SEED)
pairs = []
n_pairs = N_RATERS * PER_RATER
scen_seq = [f"S{(i % N_SCEN) + 1:02d}" for i in range(n_pairs)]   # 390 = 60 x 6 + 30: thirty scenarios get seven pairs
rng.shuffle(scen_seq)
anon = set()
def new_anon():
    while True:
        a = "%08x" % rng.getrandbits(32)
        if a not in anon: anon.add(a); return a
# assign pairs to raters in blocks of 10; machine side balanced 5 A / 5 B within each rater
main = []
for r in range(N_RATERS):
    sides = ["A"] * 5 + ["B"] * 5; rng.shuffle(sides)
    for pos in range(PER_RATER):
        k = r * PER_RATER + pos
        main.append({"pair_id": f"P{k+1:03d}", "block": "main", "rater": f"R{r+1:02d}", "position": pos + 1,
                     "scenario": scen_seq[k], "machine_side": sides[pos], "anon_id": new_anon()})
# control pairs: one per rater, simplified bot against the human actor; sides balanced 20 A / 19 B
ctrl_sides = ["A"] * 20 + ["B"] * 19; rng.shuffle(ctrl_sides)
control = []
for r in range(N_CONTROL):
    control.append({"pair_id": f"C{r+1:03d}", "block": "control", "rater": f"R{r+1:02d}", "position": PER_RATER + 1,
                    "scenario": f"S{(r % N_SCEN) + 1:02d}", "machine_side": ctrl_sides[r], "anon_id": new_anon()})
# goal-card allocation: each scenario's card is used on both sides; check
allp = main + control
os.makedirs(os.path.join(HERE, "answer-key"), exist_ok=True)
os.makedirs(os.path.join(HERE, "rater-packets"), exist_ok=True)
with open(os.path.join(HERE, "answer-key", "assignment.csv"), "w", newline="", encoding="utf-8") as f:
    w = csv.writer(f); w.writerow(["anon_id", "pair_id", "block", "rater", "position", "scenario", "machine_side", "bot_is_control_machine"])
    for p in allp:
        w.writerow([p["anon_id"], p["pair_id"], p["block"], p["rater"], p["position"], p["scenario"], p["machine_side"], "yes" if p["block"] == "control" else ""])
by_rater = collections.defaultdict(list)
for p in allp: by_rater[p["rater"]].append(p)
for r, ps in sorted(by_rater.items()):
    with open(os.path.join(HERE, "rater-packets", r + ".csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f); w.writerow(["anon_id", "position", "transcript_A", "transcript_B"])
        for p in ps:
            w.writerow([p["anon_id"], p["position"], f"transcripts/{p['anon_id']}_A.txt", f"transcripts/{p['anon_id']}_B.txt"])
# summary
cnt_side = collections.Counter(p["machine_side"] for p in main)
per_rater = {r: collections.Counter(p["machine_side"] for p in ps if p["block"] == "main") for r, ps in by_rater.items()}
bal = all(c["A"] == c["B"] == 5 for c in per_rater.values()) if False else all(c.get("A", 0) == 5 and c.get("B", 0) == 5 for c in per_rater.values())
scen = collections.Counter(p["scenario"] for p in main)
L = ["# Counterbalancing (generated, seed %d)" % SEED, "",
     f"Main block: {len(main)} pairs = {N_RATERS} raters x {PER_RATER}. Control block: {len(control)} pairs, one per rater, outside the main result.",
     f"Machine side in main block: A {cnt_side['A']}, B {cnt_side['B']} (every rater: 5 A and 5 B: {'yes' if bal else 'NO'}).",
     f"Scenarios in main block: min {min(scen.values())}, max {max(scen.values())} pairs per scenario id; {len(scen)} ids used of {N_SCEN}.",
     "Scenario ids S01-S60 are placeholders: the scenario list is taken from the held-out lock, which does not exist yet (lanes/S2/human-study-v2/README.md).",
     "", "| rater | machine A | machine B | pairs |", "|---|---|---|---|"]
for r, c in sorted(per_rater.items()):
    L.append(f"| {r} | {c['A']} | {c['B']} | {sum(c.values())} |")
L += ["", "Files: `answer-key/assignment.csv` (RESTRICTED, never given to a rater or to the assessor); `rater-packets/Rnn.csv` (anonymised, no key)."]
open(os.path.join(HERE, "counterbalance-summary.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")
print("\n".join(L[:6]))
