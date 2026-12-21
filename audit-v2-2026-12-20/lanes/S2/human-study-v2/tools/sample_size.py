# Sample size for the human-study package (S2a repair, 2026-12-20). Stdlib only, python -I.
# Fixed BEFORE any data. Writes sample_size.out.txt next to this folder.
import math, random, os
from statistics import NormalDist
N = NormalDist()
ALPHA = 0.05; Z = N.inv_cdf(1 - ALPHA / 2)          # two-sided 95 %
POWER = 0.80; ZB = N.inv_cdf(POWER)
# Q1 identification: indistinguishable if the 95 % interval of the rate is inside [0.40, 0.60]; assumed true rate 0.50.
P_TRUE = 0.50; LO, HI = 0.40, 0.60
ICC = 0.05; M = 10                                   # pairs per rater (cap of 10), assumed ICC (S4 power_sim used the same)
DEFF = 1 + (M - 1) * ICC                             # 1.45
# Power of "interval inside [0.40,0.60]" given n_eff, normal approximation: the estimate must fall within
# d = min(p - LO, HI - p) of the truth, with its interval half-width taken at p-hat = 0.5.
def q1_power(n_eff, p=P_TRUE):
    sd = math.sqrt(p * (1 - p) / n_eff)
    hw = Z * sd
    d = min(HI - p, p - LO) - hw                       # room left for the estimate to move
    return 2 * N.cdf(d / sd) - 1 if d > 0 else 0.0
def q1_n_eff():
    n = 10
    while q1_power(n) < POWER: n += 1
    return n
n_eff = q1_n_eff()                                   # about 263
n_pairs_q1 = math.ceil(n_eff * DEFF)                 # about 382
n_pairs_q1_raters = math.ceil(n_pairs_q1 / M)        # whole raters
N_Q1 = n_pairs_q1_raters * M                          # 390
# Q2 usefulness: lower 95 % bound of (machine - human) goal completion must exceed -0.10. Equal rates assumed (0.85 both),
# independent sessions (goal completion is per session; no rater cluster).
A = 0.85; MARGIN = -0.10
def q2_power(n, a=A, b=A):
    se = math.sqrt(a * (1 - a) / n + b * (1 - b) / n)
    d = MARGIN * -1 - Z * se                             # the difference must stay above MARGIN: distance
    return N.cdf((0 - MARGIN - Z * se) / se) if se > 0 else 0.0
def q2_n():
    n = 10
    while q2_power(n) < POWER: n += 1
    return n
n_q2 = q2_n()                                        # about 200 per arm
out = []
out.append("SAMPLE SIZE (fixed before data; no human data exist; HUMAN = UNVERIFIED)")
out.append(f"alpha (two-sided) {ALPHA}, power {POWER}, z_alpha {Z:.4f}, z_power {ZB:.4f}")
out.append("")
out.append("Q1 identification (P1): interval of the rate inside [0.40, 0.60]; assumed true rate 0.50 (indistinguishable)")
out.append(f"  ICC {ICC}, pairs per rater {M}, design effect {DEFF:.2f}")
out.append(f"  effective n needed for power >= {POWER}: {n_eff}  (formula: |p-0.5| <= min(0.10 - z*sd) with sd = sqrt(0.25/n_eff))")
out.append(f"  pairs needed = ceil({n_eff} x {DEFF:.2f}) = {n_pairs_q1}; whole raters of {M}: {n_pairs_q1_raters} raters -> N_Q1 = {N_Q1} pairs")
out.append(f"  check: power at N_Q1 = {N_Q1}: effective n {N_Q1/DEFF:.0f} -> {q1_power(N_Q1/DEFF):.3f}")
out.append(f"  S4 power_sim at 300 pairs (its own numbers): 0.88 independent, 0.67 clustered -> 300 is below the 0.80 target under clustering")
out.append("")
out.append(f"Q2 usefulness (P2): lower 95% bound of (machine - human) above {MARGIN}; equal rates {A}; independent sessions")
out.append(f"  n per arm needed for power >= {POWER}: {n_q2}; at n = {N_Q1} per arm, power {q2_power(N_Q1):.3f}")
dd = (0.80 - 0.85)                                   # true difference machine - human
se = math.sqrt(0.80*0.20/N_Q1 + 0.85*0.15/N_Q1)
p_sens = N.cdf((0.05 - Z*se) / se)                   # P(d-hat - Z*se > -0.10) with d-hat ~ N(dd, se)
out.append(f"  power at n={N_Q1} when the true difference is {dd:+.2f} (0.80 vs 0.85): {p_sens:.3f}  (a real 5-point gap is not detected reliably)")
out.append("")
out.append(f"DECISION: the larger requirement is Q1 ({N_Q1} pairs, {n_pairs_q1_raters} raters). Q2 is met at this N per arm (power {q2_power(N_Q1):.3f}).")
out.append("Not fixed here: scenario list (taken from the held-out lock, not yet locked); reserve pairs (10 % of N, see protocol).")
txt = "\n".join(out) + "\n"
print(txt)
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
open(os.path.join(here, "sample_size.out.txt"), "w", encoding="utf-8").write(txt)
