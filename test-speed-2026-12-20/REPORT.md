# Test speed: where the time goes and what to change

Research of 2026-12-20. Nothing was compiled or run for it: every number comes from logs already
saved under `E:\uknown-lingua-evidence` and `F:\Build\uknown-lingua`, and from reading the code.
Nothing in the repository was changed.

## 1. Verdict on "one big test"

Do not merge the tests into one. It would make the run slower and the failures harder to read.

- `lingua` is already one test binary: 821 `#[test]` in `src`, no file in `tests/`. It compiles and
  links once.
- libtest runs test functions side by side (12 threads through `scripts/slot.ps1`). One function
  is one thread. The slow binaries are slow because a few functions each do a long serial job
  while the other 11 threads sit idle. One big test is that problem at its largest.
- Estimate, not measured: the lingua binary took 51 to 87 s on 4 threads (2026-12-19) and 41 to
  61 s on 12 threads, so its tests are roughly 150 to 280 CPU-seconds in all. As one serial test
  that is 2.5 to 4.5 minutes in place of about 45 s.

What does help is the opposite: cut the few long tests into parallel pieces, keep them out of the
everyday run, and move the sentence-level language cases into data with one report file. The
second half of the owner's idea (one output file) is sound and partly exists already.

## 2. Measured: where the time goes

`cargo test --workspace` through the slot, 12 jobs and 12 test threads. Cargo runs the binaries one
after another.

| Run | Tests | Binaries | Build | headless | profile | town | lingua | game | All others | Whole command |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15, from LOG.md (16 threads) | 1,935 | 49 | n/a | 16 s | n/a | 11 s | 7 s | n/a | n/a | 83 s gate |
| 2026-12-19 `v4-fix/full-5` (4 threads) | 3,310 | 91 | 1m 29s | 185 s | 109 s | 104 s | 51 s | 30 s | n/a | 586 s |
| 2026-12-20 `intro/final/test5` (quiet, warm) | 3,729 | 95 | 3 s | 94 s | 72 s | 59 s | 42 s | 17 s | 12 s | about 300 s |
| 2026-12-20 `r4/final/test-1` (new target folder) | 3,865 | 96 | 4m 50s | 157 s | 109 s | 92 s | 55 s | 41 s | n/a | 764 s |
| 2026-12-20 `r5/logs/test-1` (new target folder) | 4,333 | 98 | 4m 55s | 255 s | 150 s | 132 s | 61 s | 30 s | 17 s | 945 s |

- Five binaries are 96 to 97% of the run time. 87 to 89 of the other binaries finish in under 1 s each.
- In five days the tests grew 2.2 times in number and 5 to 12 times in run time. The count is not the cause.
- `gate.ps1 -Full` on 2026-12-20 15:49: test step 217 s (63 s build, then 8 binaries at a time,
  the longest 150 s), doc tests 2 s, clippy 25 s, `lingua-bench --check` 34 s. Total 278 s.
  Run 8 at a time, each binary was 2 to 5 times slower than alone (lingua 118 s against 42 s,
  game 83 s against 17 s): 8 binaries times 12 threads on 12 processors.
- `cargo test -p lingua` alone: build 52 s to 1m 58s after a change in `lingua/src`, 24.5 s when
  only the test binary is relinked, then 48 to 90 s to run. One lingua check is 2 to 3 minutes.
- A full build into a new target folder: 2m 34s to 4m 55s. `F:\Build\uknown-lingua` holds about
  40 target folders, 160 GB.

## 3. Which tests are slow, and why

libtest prints no time per test. The names below are the tests that finish last in each binary in
all 8 of 8 runs examined, and the ones libtest flags "running for over 60 seconds". What each does
is from the code.

| Binary | Test | What it runs serially inside one test |
|---|---|---|
| app-headless `tests/profile.rs` | `full_is_pinned_deterministic_and_the_books_balance` | 6 runs of the headless binary, 10 days, `--profile full`: 3 seeds, each twice, one after another. The file already has `run_all` (one thread per run); this test does not use it. |
| app-headless | `verify::tests::a_recorded_run_with_speech_verifies` | 3 seeds: a 10-day run with speech, then `verify_run` replays the same 10 days |
| app-headless | `pairs::tests::the_same_seed_gives_the_same_file` | 12 days of composer pairs and typed lines through the reader: `bytes(3,4)` twice, `bytes(4,4)` once |
| app-headless | `pairs::tests::every_typed_line_is_written_once_over_the_run` | 7 more days of the same |
| app-headless | `save::tests::resume_equals::a_save_cut_before_and_after_a_promise_settles…`, `verify::tests::t35_…`, `speechlog::tests::busy_day_loses_no_line` | long organic runs |
| town | `pin_said::said_run_is_pinned` | `drive()`: 5 seeds, 10 days, organic speech, 5,369 lines said (shared through a `OnceLock`) |
| town | `pin_said::pins_run_twice_alike` | `drive()` a second time, and `corpus()` twice |
| town | `context::tests::reordering_changes_no_decision` | 5 seeds, 10 days, organic, each twice: 100 town-days |
| town | `minds::inputs::tests::the_net_decides_in_a_town_and_the_differences_are_counted` | 5 seeds, 3 runs of 5 days each: 75 town-days |
| lingua | `english::tests::refusals_round_trip_with_the_negation_kept` | every generated refusal written and read back |
| lingua | `english::roundtrip_tests::gate_report` | a report: every depth-two message and 300 deeper ones written and read back, tallies printed with `eprintln!` |
| lingua | `english::say::tests::the_text_of_the_message_is…`, `english::tests::spans_stay_on_character_boundaries`, `english::tests::analyze_after_realize_keeps_the_meaning`, `mcl::tests::bytes_round_trip_on_ten_thousand_generated`, two "every phrase reads back" tests | sweeps over generated sets |
| app-game | `collision_tests::w4_…`, `qa_tests::no_shown_mouse_action_does_nothing`, `qa_tests::no_shown_key_does_nothing` | every door, every key and every mouse action tried in a live game |

Three causes, in order of weight:

1. **Long serial jobs inside one test.** Seeds are looped inside the function, and "the same twice"
   is two whole runs in a row. 100 test names in the workspace say twice, deterministic, same seed
   or alike (town 38, app-headless 15, app-game 14, lingua 8, overmind 4).
2. **Organic speech is the cost of every long run.** 88 test files switch it on. From the
   `pin_said` numbers: 50 town-days and 5,369 lines take 60 to 130 s in the test profile, about
   11 to 25 ms per line said. A 2026-12-15 entry in LOG.md gives a 7-day town of 16 without speech
   as 0.034 s in a release build. A faster reader and composer would shorten all five binaries at once.
3. **Reports and sweeps run as tests.** `gate_report` prints tallies and asserts one threshold.
   In the release build `lingua-bench --check` plays its whole corpus in 1.3 s.

## 4. The lingua tests by shape

A regex classification of the 821 tests (approximate):

| Shape | Tests | Could be data rows |
|---|---|---|
| A loop over literal sentences with expectations | 246 | yes |
| One or a few literal sentences, no loop | 198 | yes |
| A sweep over a generated set | 157 | no: tool or slow tier |
| No sentence literal (tokens, codecs, bounds) | 72 | no: stays a unit test |
| Other | 148 | case by case |

3,889 sentence literals and 3,431 asserts in 13,974 lines of test bodies. The crate is 53,625
lines of source and 21,783 of tests.

About 54% of the lingua tests are "this line reads as that" or "this plan is said as that". The
project already has the pieces for holding them as data: `lingua-bench` writes reports to
`docs/bench/` and `--check` prints each differing line, and `golden::check` pins a text file.

## 5. Options, by gain for the effort

| # | Change | Effect | Effort | Confidence |
|---|---|---|---|---|
| 1 | Measure per-test time once (section 6) | turns the estimates below into numbers | 5 minutes, no compile | high |
| 2 | Cut the tails: use `run_all` in `profile.rs`; one test per seed in place of a seed loop; let "twice" compare against the shared first run | the longest test sets each binary's time, so 150 s falls toward the time of one run | about 10 tests, small edits | high for the direction, numbers unmeasured |
| 3 | Two tiers: the long runs marked `#[ignore = "slow"]`, run by `gate -Full` with `--include-ignored`; `-Fast` and everyday `cargo test` skip them | the everyday run drops to the fast tests; about 20 tests hold most of the time | small; a rule in the masterplan | high |
| 4 | Move `gate_report` and the generated sweeps of lingua to `lingua-bench` (release build) | lingua binary from about 42 s toward a few seconds | small | medium: the sweeps' share is unmeasured |
| 5 | Sentence-level lingua tests as data rows played by `lingua-bench`, expected values in a report file | a language check is 34 s (32 s build, 1.3 s run, measured) against 2 to 3 minutes; a new case needs no Rust | large: about 440 tests, 3,900 sentences | medium |
| 6 | `[profile.test] debug = "line-tables-only"` | less debug information to generate and link; logs show `optimized + debuginfo` | one line | medium; measure |
| 7 | One lasting target folder per lane | saves the 2.5 to 5 minute full build each new folder costs | process only | high |
| 8 | Profile the reader and composer in an organic run | shortens every long run, and the game | unknown | unknown until profiled |
| 9 | `cargo-nextest` (a tool, not in the package) | time per test and a JUnit file | install | medium: it starts one process per test, so `OnceLock` runs such as `pin_said::said` are repeated |

Trade-offs of option 5, to decide before starting:

- A hand-written assert states intent ("the act is Refuse", "the text holds won't"). A recorded
  full output can be re-recorded without thought. Keep the expected column hand-written for
  migrated cases, and allow partial expectations (act, predicate) beside whole messages.
- Whole-output rows move whenever wording changes; partial asserts do not.
- It does not shorten the compile of the lingua test binary much: that cost is the 54,000-line
  crate built a second time under `cfg(test)`, not the test code. The gain is that language work
  can be checked through the tool without that binary.
- Tests of internals stay unit tests.

Not recommended: merging tests into one function (section 1); merging the small integration-test
files (87 binaries take 12 to 17 s together).

## 6. Not checked, and the next step

- No time per test exists. Section 3 names the slow tests by order of finishing and by the
  60-second flag, not by a clock.
- The per-line cost of organic speech is derived from binary times.
- The gains of options 2 to 8 are estimates.
- Timings in the logs were taken while other work ran on the machine; the quiet warm run is
  `intro-2026-12-20/final/test5.log`.

The one measurement that settles most of this needs no compile. The test binaries of the r5 run are
still in `F:\Build\uknown-lingua\r5-final\cargo\debug\deps\` (`lingua-c84ac68a5bd9fa37.exe`,
`town-5394a390e08dd1fb.exe`, `uknown_headless-15ca9af68236cb12.exe`, `uknown-97e008d0b2664725.exe`,
`profile-a499e0fdee601a65.exe`). Each run with `RUSTC_BOOTSTRAP=1` and
`-Z unstable-options --report-time` prints the time of every test; about 5 minutes for the five.
They are older than the working tree (wave 7 is not compiled), which does not matter for timing.
It is a test run, so it waits for the owner's word.

## 7. Measured per test (added 2026-12-20, step 0)

The five heavy r5 test binaries run one at a time through the slot (12 test threads, 80% of the machine) with
`RUSTC_BOOTSTRAP=1 ... --format pretty -Z unstable-options --report-time`: it works on rustc 1.99. Total 662 s.
Every test time is in `times-r5.tsv` (binary, test, outcome, seconds; 3,208 timed tests) and the raw output in
`times-r5-<binary>.log`. These are the r5 binaries (uncompiled work of wave 7 not in them); 104 of their tests fail,
so the failing ones are timed up to their failure.

| Binary | Wall | Sum of its tests' seconds | Floor at 12 threads (sum / 12) | Longest test |
|---|---|---|---|---|
| uknown_headless | 258 s | 1,500 s | 125 s | 180 s |
| profile (integration test) | 173 s | 189 s | 16 s | 173 s |
| town | 140 s | 856 s | 71 s | 105 s |
| uknown (app-game) | 28 s | 195 s | 16 s | 27 s |
| lingua | 62 s | 140 s | 12 s | 60 s |

- **The wall time is the larger of two things: the longest test and the sum divided by the threads.** `profile`,
  lingua and app-game sit at the longest test (one test holds the binary): cutting those into parallel jobs
  gives most of the gain there. headless and town sit above their floor (125 s, 71 s) by a factor of 2; cutting
  the tail brings them toward the floor, and below it only less work helps (fewer repeated runs, a faster reader,
  or the quick tier).
- **The quick tier is the larger lever for the everyday run.** Tests of 25 s or more are 33 of 3,208 and
  66% of all test seconds; of 30 s or more, 23 tests and 56%; of 60 s or more, 10 tests and 39%.
  The 33 are named in the table of section 3 and in `times-r5.tsv`.
- The earlier estimate "app-headless 255 to about 80 s" was too hopeful: the floor of that binary is 125 s with all
  its tests; skipping the tier brings the quick run well under it.
- `refusals_round_trip_with_the_negation_kept` is 60 s alone. It says and reads back about 30 refusals, so one
  `analyze` of a short refusal line takes about 2 s in this build (opt-level 1). That is a reader cost, and the
  best single target for the reader work of point 6.
- Organic speech got more expensive in r5: the same `pairs::the_same_seed_gives_the_same_file` was flagged over 60 s in
  the quiet run of this morning and measures 140 s here; `town` was 59 s then and 140 s now; the full-profile golden shows
  1,177 lines said for seed 1 against 987 recorded. This is not yet explained and is a second target for point 6.
- `profile::full_is_pinned…` failed on the stale golden (`golden/profile-full.txt`, seeds 1 to 3: the lines said and
  the state hashes moved with r5); its time (173 s) is still the time of the work.

### Corrections to sections 1 to 6

- Section 5, row 3 says the slow tier would use `#[ignore = "slow"]`. It does not: more than 30 existing `#[ignore]`
  tests are probes, reports, known failures and one 16-minute test, so `--include-ignored` would run those too.
  The tier is a name: a module `slow` or the prefix `slow_` (decision 309).
- The "1.3 s" of `lingua-bench` is the 344-line corpus, not the reads-back sweep (5,093 depth-two texts and
  300 deeper ones). The time of that sweep in the release build (opt-level "z") is not measured; the sweep now lives
  in `lingua-bench` and its first run will give the number.
- The estimates of section 5 are replaced by the figures above.
