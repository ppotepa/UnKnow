"""POWER SIMULATION ON SYNTHETIC NUMBERS ONLY. No human data exists. Output is labelled SIMULATION and must never be
cited as a result of the study. Standard library only; run with `python -I power_sim.py`.

Question 1 (audit §10): with N pairs, true probability p that a rater picks the machine, does the 95% Wilson interval of the
observed rate lie inside [0.40, 0.60]?  Exact by enumeration of the binomial, plus a seeded Monte Carlo cross-check.
Question 2: usefulness: goal-completion rates a (machine arm) and b (human arm), n per arm; probability that the lower 95%
bound of (a - b) is above -0.10 (Newcombe-style Wilson difference bound).
Clusters: effective n = n / (1 + (m - 1) * icc) for m pairs per rater.
"""
import math, random

Z = 1.959964

def wilson(k, n):
    p = k / n
    d = 1 + Z * Z / n
    c = (p + Z * Z / (2 * n)) / d
    h = Z * math.sqrt(p * (1 - p) / n + Z * Z / (4 * n * n)) / d
    return c - h, c + h

def pmf(n, p):
    return [math.comb(n, k) * p ** k * (1 - p) ** (n - k) for k in range(n + 1)]

def p_inside(n, p, lo=0.40, hi=0.60):
    return sum(w for k, w in enumerate(pmf(n, p)) if lo <= wilson(k, n)[0] and wilson(k, n)[1] <= hi)

def diff_lower(k1, n1, k2, n2):
    l1, u1 = wilson(k1, n1); l2, u2 = wilson(k2, n2)
    d = k1 / n1 - k2 / n2
    return d - math.sqrt((k1 / n1 - l1) ** 2 + (u2 - k2 / n2) ** 2)

def p_useful(n, a, b, margin=-0.10):
    pa, pb = pmf(n, a), pmf(n, b)
    tot = 0.0
    for i, wi in enumerate(pa):
        if wi < 1e-12:
            continue
        for j, wj in enumerate(pb):
            if wj >= 1e-12 and diff_lower(i, n, j, n) > margin:
                tot += wi * wj
    return tot

def mc_inside(n, p, runs=20000, seed=1):
    r = random.Random(seed)
    hit = 0
    for _ in range(runs):
        k = sum(r.random() < p for _ in range(n))
        lo, hi = wilson(k, n)
        hit += (0.40 <= lo and hi <= 0.60)
    return hit / runs

print("SIMULATION ON SYNTHETIC NUMBERS - NOT A RESULT - no human data exists - HUMAN = UNVERIFIED")
print("\nQ1 identification test, Wilson 95% inside [0.40, 0.60]")
print("N pairs  design-effect  n_eff  p_true  P(inside)  [exact]  MC(seed 1, 20000)")
for n in (100, 200, 300, 400, 600):
    for icc, m in ((0.0, 1), (0.05, 10)):
        neff = max(1, int(round(n / (1 + (m - 1) * icc))))
        for p in (0.45, 0.50, 0.55):
            mc = mc_inside(neff, p) if n == 300 else float("nan")
            print("%5d  %5.2f(m=%2d)  %5d  %.2f   %.3f" % (n, 1 + (m - 1) * icc, m, neff, p, p_inside(neff, p)), "  MC=%.3f" % mc if n == 300 else "")
print("\nQ2 usefulness: P(lower bound of difference > -0.10), n per arm")
print("n_arm  a(machine)  b(human)  P")
for n in (40, 60, 100):
    for a, b in ((0.85, 0.85), (0.80, 0.85), (0.75, 0.85)):
        print("%5d  %.2f        %.2f      %.3f" % (n, a, b, p_useful(n, a, b)))
print("\nReading: with 300 independent pairs the interval half-width is about 0.056, so the observed rate must fall in about")
print("[0.456, 0.544] for the interval to sit inside [0.40, 0.60]; even at p_true = 0.50 that is not certain (see Q1).")
