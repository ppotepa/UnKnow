# Experiment: culture over 90 days, two localities

Status: run 2026-12-14 with `scripts/lw-culture.ps1` (build: `bulk` profile of `app-headless`, output under `D:\Temp\lw-culture`, nothing committed). Extends CULTURE and CULTURE2 (progress table in [living-world-implementation.md](living-world-implementation.md)), which ran 30 days.

## Question (preregistered)

Does the median gap between the two localities, for any norm, change sign or grow by more than 10 points against its start value in at least 6 of 8 seeds, both with and without swapped starts? A yes would mean the change is driven by lived experience, not only by the starting priors.

Operational definitions, fixed before the run:

- Gap = median of locality 0 minus median of locality 1, from the probe's "median of locality 0 minus locality 1" line.
- Day 0 = the start value; day 90 = the end value.
- A seed meets the test for a norm when the gap changes sign (both ends nonzero), or when growth exceeds 10 points, where growth = |gap at day 90| minus |gap at day 0|.
- Alternative reading, reported for sensitivity: |gap at day 90 minus gap at day 0| > 10.

## Method

- Command per run: `uknown-headless --seed N --scenario road --living on <condition> --probe --days D`, with conditions `--culture on` (on), `--culture on --swap-starts` (swap), and `--culture off` (control, no swap since it has no effect without culture).
- Seeds 1 to 8; days 30, 60 and 90 as separate runs, because the probe prints only the end state. The day-0 gap is the start value, which was identical across the 30, 60 and 90 day runs of each seed and condition.
- 72 runs (3 conditions, 8 seeds, 3 lengths). All exited 0; none came near the 10-minute limit (4 to 15 s each). Runs wrote only stdout and stderr to `D:\Temp\lw-culture\runs`. No run writes a file in the repository.
- Per-run data: `runs.csv`, `norms.csv`, `answers.csv`; digest: `summary.md`. All under `D:\Temp\lw-culture`.
- Side effect to record: the first version of the script deleted four untracked files that appeared in the repository during the run window and were not written by the runs (`.claude/skills/music-listen/SKILL.md`, `.claude/skills/music-listen/measure.py`, `.claude/skills/music-score/SKILL.md`, `docs/playtest-1.md`). They are not in git and were not recovered. The script now only lists such files.

## Results

Lived events by day 90 (on and swap identical for every seed; control 0): seed 1 10188, 2 9080, 3 10176, 4 8905, 5 7767, 6 10921, 7 9027, 8 7487.

Gap per norm (locality 0 minus 1), day 0 / 30 / 60 / 90.

Culture on:

| Seed | help-strangers | reciprocity | politeness | trust | cooperation |
|---:|---|---|---|---|---|
| 1 | 13 / 13 / 13 / 13 | -20 / -20 / -20 / -21 | -13 / -3 / 2 / -2 | -8 / -8 / -8 / -8 | 14 / 12 / 13 / 14 |
| 2 | 13 / 14 / 13 / 13 | -2 / -2 / -2 / -3 | 2 / -2 / 8 / 8 | 18 / 18 / 18 / 18 | 11 / 11 / 11 / 11 |
| 3 | -1 / -1 / -1 / -1 | 24 / 24 / 24 / 24 | 19 / 10 / 6 / 0 | 5 / 5 / 5 / 5 | -2 / -2 / -2 / -2 |
| 4 | -11 / -11 / -11 / -11 | -17 / -17 / -18 / -19 | 4 / 0 / -6 / 6 | 9 / 9 / 9 / 9 | -2 / -2 / -2 / -2 |
| 5 | 21 / 21 / 21 / 21 | 8 / 8 / 8 / 9 | 9 / 1 / 1 / 1 | -3 / -3 / -3 / -3 | 8 / 6 / 7 / 7 |
| 6 | 19 / 19 / 19 / 19 | 14 / 15 / 16 / 15 | 7 / 5 / 2 / 2 | 7 / 7 / 7 / 7 | 2 / 2 / 3 / 3 |
| 7 | -10 / -10 / -10 / -10 | -6 / -5 / -4 / -6 | 11 / 0 / 5 / 8 | -6 / -6 / -6 / -6 | 6 / 10 / 9 / 8 |
| 8 | 2 / 2 / 2 / 2 | -1 / -1 / 0 / -2 | 5 / 8 / -2 / 3 | 21 / 21 / 21 / 21 | -27 / -27 / -27 / -27 |

Swapped starts:

| Seed | help-strangers | reciprocity | politeness | trust | cooperation |
|---:|---|---|---|---|---|
| 1 | -7 / -7 / -7 / -7 | 10 / 9 / 10 / 10 | 3 / -1 / 3 / -1 | 9 / 9 / 9 / 9 | -9 / -8 / -8 / -9 |
| 2 | -11 / -11 / -11 / -11 | -10 / -9 / -9 / -9 | -4 / -4 / 4 / 3 | -5 / -5 / -5 / -5 | -13 / -13 / -14 / -13 |
| 3 | 1 / 1 / 1 / 1 | -22 / -22 / -22 / -22 | -18 / -14 / -5 / -2 | -2 / -2 / -2 / -2 | -8 / -8 / -7 / -7 |
| 4 | 22 / 22 / 22 / 22 | 17 / 18 / 17 / 16 | 9 / -2 / 2 / 10 | 2 / 2 / 2 / 2 | 14 / 13 / 14 / 14 |
| 5 | 1 / 1 / 1 / 1 | -7 / -7 / -7 / -7 | -5 / -8 / 0 / 1 | 11 / 11 / 11 / 11 | -6 / -6 / -6 / -6 |
| 6 | -11 / -12 / -12 / -12 | -12 / -12 / -12 / -12 | 7 / 2 / 2 / 2 | -7 / -8 / -8 / -8 | 4 / 6 / 7 / 6 |
| 7 | 10 / 10 / 10 / 10 | 6 / 6 / 6 / 6 | -11 / -8 / 2 / 8 | 6 / 6 / 6 / 6 | -6 / -6 / -6 / -6 |
| 8 | 9 / 9 / 9 / 9 | 6 / 6 / 7 / 6 | 6 / 2 / -1 / -1 | 6 / 6 / 6 / 6 | -9 / -9 / -9 / -9 |

The control (culture off) gives the same gap at every day for every seed and norm (the start values), so nothing moves without culture.

Verdicts (test met in a seed; at least 6 of 8 required, unswapped and swapped):

| Norm | Unswapped | Swapped | Verdict |
|---|---|---|---|
| help-strangers | 0 of 8 | 0 of 8 | no |
| reciprocity | 0 of 8 | 0 of 8 | no |
| politeness | 0 of 8 | 5 of 8 (all sign changes) | no |
| trust | 0 of 8 | 0 of 8 | no |
| cooperation | 0 of 8 | 0 of 8 | no |

Any norm in a seed, both conditions: 0 of 8 seeds. Under the alternative reading (|change| over 10), politeness meets it in 2 of 8 seeds in each condition and no other norm does.

Probe answers at day 90 (four lines, every adult probed on a rebuild of the run):

- Greeting, wood request and road plea: no yes and no no in any run, locality, or condition. Locality 0: 426 asked, 361 other, 65 silent; locality 1: 294 asked, 210 other, 84 silent.
- Tool loan: refused where asked (locality 0: 39 asked, 34 no, 5 silent; locality 1: 20 asked, 15 no, 5 silent).
- The answers are identical in all 64 seed, locality and line cells across the culture-on, swapped and control runs. Lived events are identical in the on and swapped runs.

## What the numbers do not show

Eight seeds, one scenario (the road town at default size and population), and 90 days. The probe reads four lines from one stranger at day 90 only, and most answers are "other" or silent, so it is a coarse instrument. The swap is partial: `swap_starts` pairs the first min(n) members of each locality by sorted order, so with localities of 21 and 9 people only 9 start values are exchanged (seed 1, help-strangers: +13 becomes -7, not -13). The probe answers and lived-event counts do not depend on the culture values in these runs, so the experiment cannot show a behavioural divergence, only a drift in the learned values. The 10-point threshold and the growth definition are my operationalization of the preregistered wording, and the alternative reading is reported beside it. The medians are integers over 9 to 21 adults per locality. Politeness flips sign only when the starts are swapped, which fits the preregistered "driven by priors" reading better than lived experience, but with 8 seeds this is one pattern, not a finding. These are simulated dynamics in a made-up town, not evidence about real societies.
