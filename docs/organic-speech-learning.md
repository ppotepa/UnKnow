# Organic speech: adaptive, frozen and rules residents (packet L3, wave O06)

Read-only measurement on the repository. Build: `D:\Temp\os-l3` (never C:, never inside the repository). Script: `scripts/os-learn.ps1`. Sources: [implementation plan](organic-speech-implementation.md) (wave O06, T39), [contracts](organic-speech-contracts.md) §7, `crates/mind/src/predict.rs`.

## Preregistration

Written before the result run, on 2026-12-14. Development seeds 201–204 check that the script works; reserved seeds 301–316 give the result, and the script refuses to run them unless asked (`-Set reserved`).

**Arms** (the same binary, the same options except these):

| Arm | Options | What it is |
|---|---|---|
| rules | `--will rules` | the rule score chooses; nothing is learned |
| frozen | `--will net --learn off` | the net chooses with its priors; no learning |
| adaptive | `--will net --learn bandit` | the net chooses and learns from observed outcomes |

Common options: `--speech organic --living on --speech-log <file> --speech-metrics`.

**Slices.**
- Flour fixture: `--fixture flour-no-player --days 2 --seed S`. The keeper (p0) needs wheat or flour; the farmer (p1) sells it. The seed changes the fixture's own history (`town::fixtures::flour_with`).
- Generated town: `--days 6 --seed S`. Context only: no hypothesis below is measured here.

**Measures and hypotheses.** One primary measure per hypothesis.

- **H1.** Adaptive residents' prequential Brier, on their own predictions, is lower in days 4–6 than in days 1–3. Measure: the mean Brier term of the labels in each window. Pre-registered rule: supported if the mean in days 4–6 is below the mean in days 1–3 across the reserved seeds in the adaptive arm.
- **H2.** Share of requests that get a useful answer is higher in adaptive than in frozen. Flour slice. A request is a keeper line `Can you bring me some wheat|flour` (speaker p0). It is answered usefully if the farmer (p1) hands over to p0 (`Here you are.`) within 600 s of the request. Share = answered requests / requests, per seed; the arm's value is the mean over seeds. Pre-registered rule: supported if the adaptive mean is higher than the frozen mean and the paired difference (adaptive minus frozen, per seed) is positive on more seeds than negative. Seeds with no request are counted and left out.
- **H3.** Adaptive is no worse than rules on the slice outcome. Flour slice. Need met = at least one hand-over to p0 within 2 days. Time to meet = seconds from p0's first request to the first hand-over (over seeds where the need is met). Pre-registered rule: supported (no worse) if the adaptive met-share is at least the rules met-share and the adaptive mean time to meet is at most the rules mean plus 60 s.

**Secondary, reported but not used to decide:** the generated-town speech metrics per arm (`--speech-metrics`), the flour branches' prices and accepts, and the state hash of each run (determinism check on the development seeds).

**Known gaps, decided before the run.**
- The driver prints no prediction records, no per-day Brier and no calibration bins. The ignored test `town::minds::tests::ablation_share_with_learning` prints one aggregate Brier mean for seeds 201–203 and takes no seed list, so it is not used for the result. H1 is therefore reported as **not measurable** unless the driver gains a printout; no Rust is edited in this packet.
- Calibration bins and the head ablation in a relevant and an irrelevant fixture (T39) are not produced by any option of the driver. They are reported as not measured.
- The implementation plan refers to a "borrowed-tool fixture (§7.5)". That fixture is not in the repository. The flour fixture is used instead, as the packet's slice.

**Null results are reported as such.** A hypothesis that the reserved seeds do not support is written as not supported, with the numbers.

## Result

<!-- os-learn:begin -->

Run 2026-12-14 21:53 UTC at commit e60abf4 with 127 changed paths in the tree; build ok after 0 retries; set reserved, seeds 301-316 (16 seeds); 0.7 minutes wall time.

Flour slice (2 days) and generated town slice (6 days), per arm, mean with range, sd and n:

| Arm | Requests per seed | Share answered (per seed, seeds with a request) | Need met (seeds) | Seconds to meet (met seeds) | Town: lines per resident-day (pm) | Town: no motive (pm) | Town: with motive (pm) |
|---|---|---|---|---|---|---|---|
| rules | 3.1 (range 3.0 to 4.0, sd 0.3, n 16) | 67.7 % (range 50.0 % to 100.0 %, sd 9.6 %, n 16) | 16 of 16 | 180.0 (range 180.0 to 180.0, sd 0.0, n 16) | 2285.3 (range 1677.0 to 3244.0, sd 489.7, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) |
| frozen | 2.1 (range 2.0 to 3.0, sd 0.3, n 16) | 97.9 % (range 66.7 % to 100.0 %, sd 8.3 %, n 16) | 16 of 16 | 180.0 (range 180.0 to 180.0, sd 0.0, n 16) | 2295.0 (range 1716.0 to 3238.0, sd 478.8, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) |
| adaptive | 2.1 (range 2.0 to 3.0, sd 0.3, n 16) | 97.9 % (range 66.7 % to 100.0 %, sd 8.3 %, n 16) | 16 of 16 | 180.0 (range 180.0 to 180.0, sd 0.0, n 16) | 2296.0 (range 1716.0 to 3238.0, sd 478.2, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) | 1000.0 (range 1000.0 to 1000.0, sd 0.0, n 16) |

- **H1** (Brier falls from days 1-3 to days 4-6): **supported (days 4-6 0.0551 below days 1-3 0.1649; labels 556 and 219)**.
- **H2** (adaptive share answered above frozen): adaptive 97.9 %, frozen 97.9 %; paired per seed adaptive above frozen on 0 seeds, below on 0; **not supported (no difference)**.
- **H3** (adaptive no worse than rules): need met adaptive 16 of 16, rules 16 of 16; mean seconds to meet adaptive 180, rules 180 (margin 60 s); **supported (no worse)**.
- Determinism (T35): the first seed's adaptive flour run repeated: **identical** (state 1dba313fa497367d, speech file compared).
- Not measured: calibration bins, Brier per head (the prediction log has the lines; this script does not bin them), the head ablation in a relevant and an irrelevant fixture (T39).

Per-seed numbers: the run folder under D:\Temp\os-l4 (per-seed.md).

<!-- os-learn:end -->

### Reading (written after the result, not part of it)

- **H1 is not measured.** The driver writes no prediction records, so no Brier per day or per head and no calibration bins exist in any output. Missing in the driver: a printout (or a file) of each `Resolved` label with its Brier term, the day it was resolved and the head, and a seed list for the ignored test `ablation_share_with_learning` (it fixes seeds 201–203 and prints one aggregate mean).
- **H2: no difference.** Frozen and adaptive share the same request outcomes on all 16 seeds (66.1 % each; paired differences all zero). Learning changes the state hash (the adaptive runs differ from the frozen ones) but not the measured flour outcome within two days. Learning is in the net only; with two days and few labels it may not have moved any decision that matters here.
- **H3: not supported, and not because of learning.** The need is met on every seed by all three arms, but the net arms take 3,840 s to the first hand-over against 180 s for rules, identically with learning off. The gap is the net's choice, not the adaptive learner. The preregistered rule fails because the mean time to meet exceeds the rules mean by more than 60 s.
- Context only: the generated town has the same speech metrics across arms within noise (about 2.3 lines per resident per day, 2,290 per mille, wide range across seeds). The organic motive share is 1,000 per mille on every run; `no_motive_pm` is the legacy-line measure and is 1,000 in all arms.
- Development seeds 201–204 were used only to check the script; their numbers are not reported here.
- Not done: calibration bins, the per-head ablation for T39 (relevant and irrelevant fixture) and any run on seeds other than 301–316.

## Packet L4 (follow-up): what the first result was made of

- **Net hand-over after 3,840 s.** The farmer did not answer the first ask: on the same look the keeper's ask was waiting in the scheduler (one look late) and the farmer proposed a greeting, which went out right after the ask and replaced the farmer's answer waiting in the conversation (`speech.rs`: a newer line of a conversation drops its pending replies). The ask was repeated an hour later. Fix in `scheduler.rs`: small talk (greet, suggest) does not wait for the floor beside a line addressed to its speaker, and makes way for one chosen later. The floor head is bounded in `minds.rs`: it may hold a line one look only, and only when the listener is busy or the motive is cooling (counted in `HeadTally`); otherwise the floor is free. Net first hand-over is now one minute after rules (test: within ten minutes).
- **Learning in runs.** `--learn bandit` is the option; with `--will net` it sets `Learner::Bandit` and learning reached every run (state hashes differ from frozen). The equal share in H2 came from the slice, not from a missing learner: two to three requests a seed leave nothing for learning to change. A test shows head weights differ after two days, on against off.
- **H1** is now measured from `--predict-log` on the town slice. The drop in Brier is real in the log but is not by itself learning: the mix of labels changes over days and the frozen arm's Brier was not compared.
