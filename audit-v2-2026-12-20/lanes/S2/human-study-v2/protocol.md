# Protocol v2 (written before any data; HUMAN = UNVERIFIED)

No human data exist. Nothing here was run with people. Do not treat any figure in this file as a result.

## Questions and end points (pre-registered)

- **P1 identification (gated).** In a blind pair a rater says which side is the machine. Primary: the observed rate of correct identifications against the key, its 95 % Wilson interval on effective n, and whether that interval lies inside [0.40, 0.60]. Ties count 0.5 and are also reported as a count.
- **P2 usefulness (gated).** Goal completion in the machine arm minus the human arm (per session, confirmed by the assessor). The lower 95 % bound of the difference must exceed −0.10, and at least 85 % of the resident's goals must be met in the machine arm.
- **P3 naturalness (reported, not gated).** 1–5 per side.
- **P4 live player identification (reported, not gated).** After both live sessions, the player names the human interlocutor (correct / incorrect / not named).

## Designs

1. **Blind rater study** (P1, P3). Each rater sees 10 pairs of transcripts of the same scenario and seed, one machine and one human-actor transcript, side order random (seed recorded). Raters never see the key.
2. **Live player study** (P2, P4). A live player plays two sessions of the same scenario and seed, one with the human actor and one with the machine, in a balanced order. The player receives only the scenario's goal in the moderator's script and is asked afterwards which session had the human.
3. **Control pair** (outside the result): one pair per rater with a deliberately simplified bot; see `control-pair.md`.

## Counterbalancing

`counterbalance-summary.md` gives the generated plan: 39 raters, 10 main pairs each, 5 machine-A and 5 machine-B per rater; 60 scenario ids used 6 or 7 times each; one control pair per rater. The generator is `tools/counterbalance.py` with seed 20261220; re-running it reproduces the plan.

## Sample size (fixed before data)

From `sample_size.out.txt`:

- **Q1 (P1).** Assumptions: true rate 0.50 (indistinguishable), 95 % two-sided, power 0.80 for "interval inside [0.40, 0.60]", ICC 0.05, 10 pairs per rater (design effect 1.45). Effective n needed 263, so 382 pairs, so 39 raters: **N = 390 pairs**.
- **Q2 (P2).** Assumptions: equal goal completion 0.85 in both arms, independent sessions (no rater cluster), margin −0.10, power 0.80: 201 per arm. At N = 390 per arm the power is 0.974 under equal rates. Under a true gap of −0.05 (0.80 vs 0.85) the power is 0.45: a real five-point gap would not be detected reliably at this N, and this is reported as a limit of the study.
- **Decision.** Q1 is the larger requirement, so N = 390 pairs (39 raters). S4's 300 pairs fails the 0.80 power target under clustering (its own simulation gives 0.67 clustered).

Reserve: 10 % of N as pre-assigned replacement pairs (39 reserve pairs), used only for excluded pairs, same scenarios. The replacement rule is written here, not chosen later.

## Pass rule

Pass requires both P1 and P2 at once. If P1's interval is wider than the test allows at N = 390 (effective n below 263), or P2's lower bound cannot be computed, the result is **NIEROZSTRZYGNIĘTE** (undecided), not a pass or a fail. Both figures are reported with the dependence (clusters) stated.

## Freeze rules (fixed before the first session)

- N = 390 main pairs; control block 39 pairs reported apart; reserve 39 pairs.
- Ties (rater cannot decide): 0.5 in the rate, reported also as a count.
- Drop-outs: a rater who completes fewer than 5 pairs is excluded; all their pairs are listed with reasons.
- Technical faults: a session aborted by a fault is logged, re-run, not scored.
- Clusters: raters, scenarios, seeds. Interval by cluster bootstrap over raters (seed recorded) and Wilson on effective n with ICC estimated from data; the wider interval decides.
- Attention check: a pair with an obvious control line excludes the rater; judges are never removed afterwards for other reasons.
- No optional stopping: one analysis after the planned count.
- Analysis script is written against the empty `blind-template.csv` and checked only on synthetic rows that are labelled synthetic.

## What cannot be said without people

Any statement about naturalness, usefulness, identification or indistinguishability. A model judge may not stand in for a rater.
