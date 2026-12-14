# Supplier experiment · one person learns which supplier delivers

Packet L3 of [living-world-implementation.md](living-world-implementation.md), section 4. It asks whether one
`mind` (crate `mind`, profile P64) learns from observed outcomes which of two suppliers is reliable, keeps that
preference when the reliability is reversed, and changes nothing when outcomes are not observed.

The experiment is an integration test: `crates/mind/tests/supplier.rs`. The packet named
`crates/app-headless/src/exp_supplier.rs`; the test lives in `crates/mind` as assigned for this run.

Status: protocol fixed before the run. Four of five hypotheses pass on the dev seeds. H2 fails and is kept as an
ignored test with its reason. Held-out seeds were only printed, never used to decide anything. Edits after the
first run: H2 marked ignored with its reason, a clippy fix (redundant closure) and rustfmt. No protocol change.

## Protocol (fixed before the run)

- **Topology and mind.** `Topology::build(Profile::P64, seed)`; the person is `MindState::new(&t, seed, MindId(1))`.
  Seeds: dev 1..=16 (decide), held-out 101..=116 (report only).
- **Input.** 32 inputs. Fixed context: every input is 1/2. Per-trial draw: input `i` at trial `t` adds
  `(draw_below(seed, 0x5349, 1, t, i, 9) - 4) / 32`, so the draw is at most 1/8 in either direction.
- **Trial** (`t` = 0..399, 0-based):
  1. `expire(t)` drops predictions whose time has passed.
  2. `step` once with the input; read `scores` for outputs 0 ("order from A") and 1 ("order from B").
  3. Choose the higher score; ties go to output 0.
  4. `expect` a `Prediction` for the chosen output: `expect` = its score, `features` = the eligible readout
     indices `k*8 + j` with activity `h[executive + j]` for the 8 Executive units, `expires = t`.
  5. Delivery succeeds with `chance(seed, 0x5344, 1, t, chosen, p)`; `p` is 0.8 for A and 0.3 for B before
     trial 200, and reversed from trial 200 on (A 0.3, B 0.8).
  6. Unless the condition is "not observed", `observe` an `Outcome` with id `t + 1`, decision `t`, value +1 when
     delivered and -1 when not.
- **Reversal** at trial 200. The better supplier is A for trials 0..199 and B for 200..399.
- **Conditions.** `Off` (`Learner::Off`, observed); `Bandit` (`Learner::Bandit { rate: 1/16 }`, observed);
  `Silent` (`Learner::Bandit { rate: 1/16 }`, `observe` never called, so predictions expire).
- **Common random numbers.** Inputs and deliveries are pure functions of seed and trial, so the three conditions
  face the same world on each seed.
- **Measures** (per seed and condition; percentages are integers, floored):
  - `rate100`, `rate300`: realized delivery rate in trials 100..199 and 300..399.
  - `best100`, `best300`, `best200_249`: share of choices of the currently better supplier in 100..199,
    300..399 and 200..249 (the last one is needed for H3).
  - `mad_milli`: mean absolute readout delta at the end, over all 128 readout entries (16 outputs x 8 units),
    in thousandths of one `Fx` unit (1.0 = 65536 raw). Printed integer.
  - `credited`: `observe` calls that returned an `Update` (credited outcomes).
  - `updates`: `MindState::updates()`, updates that changed a parameter.

## Hypotheses

| | Hypothesis | Test | Result on dev seeds |
|---|---|---|---|
| H1 | Off and Silent change no parameter and make the same choices | `h1_off_and_unobserved_change_nothing_and_choose_alike` | **pass**: 16 of 16 seeds; zero deltas, zero updates, zero credited, identical choices and deliveries |
| H2 | Bandit delivers more than Off in trials 100..199 on at least 12 of 16 dev seeds | `h2_bandit_delivers_more_than_off_before_reversal` | **fail**: Bandit higher on 7 of 16 seeds (ignored, reason in the test) |
| H3 | After reversal, the share of the better supplier in 300..399 exceeds that in 200..249 | `h3_bandit_recovers_the_better_supplier_after_reversal` | **pass**: pooled over 16 dev seeds, 66% in 200..249 and 100% in 300..399 |
| H4 | Two minds from one topology: only one observes, the other's digest is unchanged | `h4_personal_learning_stays_personal` | **pass**: the other mind's digest equals its control on 16 of 16 seeds; the learning mind has deltas |
| H5 | Encode and decode at trial 150 (after the choice, before the outcome), then continue: identical to an uninterrupted run | `h5_save_and_resume_matches_uninterrupted_run` | **pass**: choices, deliveries, mind and digest identical on 16 of 16 seeds |

H3 compares pooled shares: 16 seeds x 100 trials in 300..399 against 16 seeds x 50 trials in 200..249.

## Results

Command: `CARGO_TARGET_DIR=D:/Temp/lw-exp cargo test -p mind --test supplier -- --nocapture`. Means over seeds,
integers. `best` is the share of choices of the better supplier; `mad` is `mad_milli`.

| Set | Condition | rate100 | rate300 | best100 | best300 | best200-249 | mad | credited | updates |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| dev (1..16) | Off | 56 | 53 | 56 | 43 | 43 | 0 | 0 | 0 |
| dev (1..16) | Bandit | 78 | 81 | 100 | 100 | 66 | 16 | 400 | 400 |
| dev (1..16) | Silent | 56 | 53 | 56 | 43 | 43 | 0 | 0 | 0 |
| held-out (101..116) | Off | 54 | 54 | 47 | 51 | 52 | 0 | 0 | 0 |
| held-out (101..116) | Bandit | 81 | 78 | 100 | 99 | 59 | 15 | 400 | 400 |
| held-out (101..116) | Silent | 54 | 54 | 47 | 51 | 52 | 0 | 0 | 0 |

Seeds where Bandit is above Off (of 16):

| Set | rate100 | rate300 | best300 |
|---|---:|---:|---:|
| dev | 7 | 9 | 9 |
| held-out (not used for any decision) | 9 | 8 | 8 |

Per-seed lines are printed by `report_dev_and_held_out` under `--nocapture`.

## Negative results

- **H2 failed as preregistered** (7 of 16 dev seeds, 12 needed). The protocol was not changed. The cause is the
  frozen control, not the learner. The Off mind keeps one supplier for all of trials 100..199 on every dev seed:
  supplier A on 9 seeds (already the better one, so Bandit can only tie) and supplier B on 7 seeds (where Bandit
  wins). The 9 seeds where Off already chooses A cap the count at 7 of 16, so this seed set cannot reach 12.
  The mean gap (78% against 56%) is real on the dev seeds; the preregistered count is what fails.
- **Recovery is not instant.** After reversal Bandit still prefers the old supplier for a while: the share of the
  better supplier is 66% over trials 200..249, then 100% over 300..399 on dev. On held-out seed 101 the 300..399
  share is 87%, and seed 109 is at 14% over 200..249.
- **Off is not always constant.** On held-out seed 107 the frozen mind's choice varies (52% of trials 100..199 with
  the better supplier). The cause was not investigated.
- **Learning size.** Bandit's mean absolute delta is about 16/1000 of one unit (largest per-seed value 24/1000).

## What this does not show

- One mind, one profile (P64), one readout learner (Bandit). No Td learner, no P128 or P256, no sensitivity to
  the learning rate, the reversal point, the delivery probabilities or the input design.
- No town, no social learning, no shared outcomes between people, no rule-based baseline.
- The frozen control is an arbitrary seed-fixed choice, not a learned or rule-based policy. Its low score is a
  property of the seeds and the topology, not evidence about any alternative.
- Outcome credit-once (W4) is exercised only by the unique outcome ids in this protocol; duplicate replay is
  covered by the unit tests of `mind`, not here.
- The 16 dev seeds were used to decide; the held-out numbers are reported but were not tested against any
  hypothesis.
