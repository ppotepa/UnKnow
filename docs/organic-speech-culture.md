# Do settlements drift apart in their ways of speaking? (packet K2, wave O10, T40)

Status: preregistered 2026-12-14, before the reserved-seed run. Script: [scripts/os-culture.ps1](../scripts/os-culture.ps1). Plan: [organic-speech-implementation.md](organic-speech-implementation.md) (K1, K2, T40). Variant mechanism: `town/src/variants.rs` (packet K1, not yet wired into the driver's output; its effect is visible only in the lines the town speaks).

## 1. Preregistration

**Question (T40).** Under organic speech, do settlements that start from different seeds and live through different days come to greet and name things in different ways, beyond the variation between their own residents? The answer may be no.

**Unit.** One settlement is one generated town: one world seed, `--living on`, `--speech organic`. The driver prints no settlement or variant preferences, and its speech log has no settlement field. So the settlement is the run, read from its speech log (`emit ... text="..."`), not from the `place` field.

**Measures, from the speech log of each run, on the last day only.**
- Greeting form: an `emit` line whose whole text is one of the realizer's greeting forms, with an optional name and the punctuation: `Good morning`, `Good day`, `Good evening`, `Good afternoon`, `Greetings`, `Hello`, `Hey`, `Hi`. Other lines are not counted. The distribution is over these eight forms.
- Item words (descriptive only, not part of H1 or H2): the counts of `wheat` against `flour` and `wood` against `timber` in the lines of the last day.
- Total variation distance (TVD) between two distributions p and q: half the sum over the forms of |p − q|, from 0 (same) to 1 (disjoint).
- A settlement counts only if it has at least 5 greeting lines on the last day.

**Design.** Six game days per run (days 0 to 5; the last day is day 5), seeds 321 to 332 (twelve settlements, reserved). Three arms, each on the same twelve seeds, same binary:
- `base`: the defaults (`--will rules --learn off`). H1 uses this arm.
- `off`: `--will net --learn off`.
- `on`: `--will net --learn bandit`. H2 compares `on` with `off`.

**H1 (base arm).** Between-settlement distance exceeds within-settlement distance.
- between(s) is the mean TVD from settlement s to the other counted settlements, on the last day.
- within(s) is the TVD between the even-numbered and odd-numbered speakers of settlement s on the last day (each half at least 3 greeting lines).
- H1 is **supported** if the mean of between(s) − within(s) over the settlements that have both values is above zero, with a one-sided exact sign-flip p below 0.05 (at least 4 settlements). It is **not supported** otherwise and **not measurable** with fewer than 4 settlements.

**H2 (learning on against off).** Between-settlement distance differs between the arms.
- For each settlement that counts in both arms, the difference d_on(s) − d_off(s), where d is between(s) as in H1, computed inside each arm.
- H2 is **supported** if a two-sided exact sign-flip p is below 0.05, and **not supported: no difference** otherwise. It is **not measurable** with fewer than 4 paired settlements.

**Deviations, stated before the run.**
1. *Within-settlement seed variation is not defined.* A settlement here is one seed, so there is no within-settlement replicate across seeds. H1's "within" is therefore the even/odd split of the same town's speakers. Both halves share the town's starting customs (the variant priors come from the seed), so their difference is what the town's own experience has moved. Limitation: each half has about half the greeting lines, so its TVD is noisier. That noise makes "between exceeds within" harder to meet, so a supported result is not an artefact of that noise.
2. *Isolated against migration (the other arm of T40) cannot be run.* The driver has no migration or traveller option and no way to isolate settlements (`--without` removes items at day 0; `--scenario road` has localities only with `--culture on`, and the driver prints no locality membership outside `--probe`). The results say so and do not estimate it.
3. *Six days, not the time budget.* The speech log keeps at most 256 emissions per game day (`KEPT` in `app-headless/src/speechlog.rs`). Days 0 to 5 have about 50 to 85 emissions each. Day 6 exceeds 256 in some runs and the driver then exits with an error. Six days is the longest run that completes for every seed, so the days are fixed at six and not chosen to fit 30 minutes. The whole experiment takes well under a minute of wall time.

**Seeds.** Development seeds 201 to 204 were used only to check the script (a 6-day run, and a 30-day attempt that stopped at day 6 for the cap in deviation 3). Their numbers are not results. Reserved seeds 321 to 332 are used once, for the result below. Seeds 301 to 316 (used by the learning study) are not used.

**Outputs.** The raw runs and the per-settlement table are under `D:\Temp\os-k2\runs-reserved`. The summary below is written by the script from those runs.

## 2. Result (reserved seeds 321 to 332)

<!-- os-culture:begin -->

Run 2026-12-14 22:13 UTC at commit e60abf4 with 133 changed paths in the tree; build skipped (-SkipBuild, existing binary); set reserved, seeds 321-332 (12 seeds); 6 days; last day 5; 0.2 minutes wall time.

| Arm | Settlements counted | Mean TVD between settlements (pairs) | Mean between(s) | Mean within(s) | Settlements with both halves |
|---|---|---|---|---|---|
| base | 9 of 12 | 0.739 (over 36 pairs) | 0.739 | 0.030 | 9 |
| off | 11 of 12 | 0.693 (over 55 pairs) | 0.693 | 0.079 | 11 |
| on | 11 of 12 | 0.689 (over 55 pairs) | 0.689 | 0.075 | 11 |

- **H1** (between-settlement distance exceeds within-settlement distance, base arm): **supported (mean between minus within 0.709, sign-flip p 0.0020, n 9)**.
- **H2** (learning on against off, between-settlement distance, two-sided): **not supported: no difference (mean on minus off -0.004, two-sided sign-flip p 0.2891, n 11)**.

Per-town numbers: the run folder under D:\Temp\os-k2 (per-town.md, runs-<set>).

<!-- os-culture:end -->

**Reading the result (written after the run).**

- **Exclusions came from the driver cap, not from the rule.** Seeds 321, 327 and 329 (base arm) and 327 (off and on arms) stopped with the 256-emission error on day 4 and wrote no last-day lines, so they fall below the 5-line rule. Seed 327 failed in all three arms, so the H2 comparison uses 11 settlements. The stopped runs are the busiest towns, so the counted set is not a random sample.
- **H1 is supported as preregistered, but the separation is already there on day 0.** A post-hoc check, not preregistered and computed with a short awk script over the same speech logs, gives the mean TVD between the nine counted base settlements as 0.706 on day 0 and 0.739 on day 5. The between-settlement distance comes mostly from the starting customs each seed draws (the variant priors), which differ by seed from the first line. Drift over the six days adds about 0.03. The test does not separate drift from the starting priors, so H1 does not show that settlements drift apart.
- **H2 is not supported.** Learning on against off leaves the between-settlement distance unchanged (0.689 against 0.693 on the means; paired sign-flip p 0.29 on 11 settlements).
- **Within-settlement distances are small** (0.03 base, about 0.08 off and on) because both halves of a town share its priors. The base and learning arms differ in sample size and in which settlements stopped, so their within values are not directly comparable.

## 3. What was not checked

- Migration and isolation (deviation 2): not run.
- Drift against starting priors: H1 as preregistered compares settlements on day 5 only. A day-0 comparison (0.706) shows the separation is already there. Testing drift needs the day-0 to day-5 change, which was not preregistered.
- Variant preferences per person: the driver prints none. The result is measured only from the lines spoken.
- Settlement membership: not in the speech log, so each run is one settlement by construction.
- Item words: reported descriptively only; they do not enter H1 or H2.
