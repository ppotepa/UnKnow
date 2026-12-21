# Defects found in the audit of `39e1cff` (2026-12-20)

Status of this file: measurement report, English. Read-only audit: nothing in `E:\Git\uknown-lingua` was edited, committed or re-recorded. Every line reference was checked with `git show 39e1cff:<path>` (read-only) unless marked otherwise. Source paths are relative to `E:\uknown-lingua-evidence\audit-v2-2026-12-20\` and appear in brackets.

**Severity scale (by consequence):** critical = a wrong effect in game state (a deed, a transfer, a claim acted on) with no sign to the player; major = a wrong reply or report, a crash, or a silent failure that the player or author would believe; minor = weak wording, a low-impact verdict, or a defect that only shows in test or lab tooling.

**Status:** `reproduced (by whom)` = run on a binary or test and the output seen; `lane-run only` = seen in a lane's run record, not repeated by the lead; `code-inferred` = read from code, not run.

## Summary table

| ID | Severity | Area | Symptom | Status |
|---|---|---|---|---|
| D-01 | major | town: news wording | a told theft of coins loses the amount | reproduced (lead, cargo test, P0) |
| D-02 | major | lingua: families loader | a second sense for a lemma crashes the engine at start | lane-run only |
| D-03 | major | lingua: reading limits | lines over the limits are cut without a message | lane-run only |
| D-04 | major | overmind: leader orders | a Bring order carries no goods; stock stays at 0 | lane-run only |
| D-05 | major | overmind / town: typed line to leader | a typed line never reaches the leader's picture | lane-run only, code-inferred |
| D-06 | major | worldgraph: data check | an alias for a diagnostic is accepted and silently does nothing | lane-run only |
| D-07 | minor | town: small talk | "Nice to meet you." is read as a broken line | lane-run only |
| D-08 | minor | town: reply to a negated theft | reply "I see." is weak | lane-run only |
| D-09 | minor | lingua: deed attachments | `attach Buy on money price` is ignored | lane-run only, code-inferred |
| D-10 | minor | worldgraph / town: professions | a profession outside `TRADES` cannot be created from data | reproduced (lead, copy, Rust edit) |
| D-11 | minor | town: recipes | a recipe outside the `Recipe` enum is not executed | lane-run only, code-inferred |
| D-12 | minor | test tooling: `/why` observer | `chosen` shows only the last move of a line | lane-run only |
| D-13 | minor | test tooling: fixture parser | a misspelled directive is skipped without error | lane-run only |
| D-14 | minor | test tooling: relation oracle | a `| names` trailer makes the oracle reject a valid line | lane-run only |
| D-15 | minor | test tooling: kit inventory | `inventory.py` raises on a valid pack line | reproduced (S4 run) |

Duplicates merged: the silent move-limit cut (S2 `len25`, `len40`, `leads3`) and the missing `/why` key that would show it (S4 G12, T24c) are one defect, D-03. The amount loss in `what_was_heard` and the `pin_said` golden line that records it (`golden/town-pin-said-corpus.txt:62,69`) are one defect, D-01.

---

## D-01 — major — a told theft loses its amount

- **File and symbol:** `crates/town/src/answers/news.rs:122-123` `item_concept` (`Stuff::Coins(_) => Concept::Coin`); used without a count at `news.rs:216` (`event_as`, Steal) and `news.rs:225` and `:292` (`bare(item_concept(...))`). Verified at `39e1cff`.
- **Minimal input:** a held Gist `Steal`, thing `Stuff::Coins(3)`, told to the player yesterday (fixture of test `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told`, `news.rs:679-682`).
- **Expected:** `Mara said that Bran stole 3 coins from you yesterday.`
- **Actual:** `Bedre Brantham said that Yora Harlley stole coins from you yesterday.` (the test log line; the same loss is pinned in `golden/town-pin-said-corpus.txt:62,69` as `stole coins from Fala Tarn`)
- **First divergence:** the wording of the Steal, at `news.rs:216`. The held claim keeps the number (`Stuff::Coins(u16)`, `crates/lingua/src/mcl/gist.rs:426`, `:872`).
- **Repeatability:** 1 of 1 run (`cargo test --workspace`, debug, P0 log). The chain is read from code, not run.
- **Closing test:** `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told` (`news.rs:680`), which must pass after a count is attached to `Stuff::Coins(n)` in `event_as`/`need`. Then re-pin the two golden lines.
- **Source:** [`lanes/S1/RED-TESTS.md` §4]; [`manifest/p0-results.md`, row 4]; log `F:\Build\uknown-lingua\audit-v2\logs\p0-test-1.log` (lines 3946–4110).
- **Status:** reproduced (lead, cargo test, P0). Chain: code-inferred.

## D-02 — major — a second sense for one lemma crashes the engine at start

- **File and symbol:** `crates/lingua/src/english/families.rs:411` (`Reason::Duplicate { what: "sense" }`, keyed by lemma only) and `families.rs:566` (`families()` calls `.expect("checked English families")`, which panics). Verified at `39e1cff`.
- **Minimal input:** `languages/en/families.txt` with a second line `sense fight view Quarrel` next to the existing `fight` sense (the ext3 patch).
- **Expected:** the duplicate is reported as a data error with its line number, or the second sense is accepted for its object.
- **Actual:** exit code 101 at start, `Duplicate sense fight (families.rs:566 / 303)`. The data author gets a panic, not a message about the line.
- **First divergence:** `families.rs:411` returns the error; `:566` turns it into a panic.
- **Repeatability:** 1 run, copy of `39e1cff` (ext3). No sense restriction by object exists in the data format, so the fix is code, not data.
- **Closing test:** a unit test loading a families text with two senses of one lemma must expect `Err` with the line number (the existing `error_duplicate_sense`, `families.rs:680-683`, tests only the error value, not the start path); and an engine start with the same file must not exit 101.
- **Source:** [`lanes/S2/ext/RESULTS.tsv` row ext3]; panic log [`lanes/S2/smoke/ext3.err`]; [`lanes/S2/copies/INDEX.md`, ext3 line]; [`lanes/S2/REPORT-SECTION-S2a.md` §e].
- **Status:** lane-run only.

## D-03 — major — lines over the reading limits are cut without any message

- **File and symbol:** `crates/lingua/src/english/graph/mod.rs:32` (`MAX_WORDS` 24); `crates/lingua/src/plan/turn.rs:15` (`MAX_MOVES` 8, cut and marked `truncated`, `:227-230` `only()` returns None); `crates/lingua/src/plan/turn.rs:17` (`MAX_TURNS` 16); `turns.rs:927` (`stopped_at_limit`); `interpret.rs` `binding` (reads `truncated` as "no bind"). Verified at `39e1cff` for `turn.rs:13-18`; the other lines are from [`lanes/S2/limits.md`] and [`lanes/S2/A2-REPORT.md`].
- **Minimal inputs (S2 limit set, ref binary, full profile):**
  - `len24`: a 24-word line; reply "Do you mean wheat?" (a gap, not the content).
  - `len25` and `len40`: lines above 24 words; reply `several`/`unread`, the same answer for both.
  - `leads3`: a line with three "No, but…" leads; the third is dropped (the reply "I see. I see.").
  - T24c: a 10-question line; 8 moves kept, `unknown: cheese`, and a clarification reply.
- **Expected:** the player is told the line was too long or that a part was not read; no silent cut.
- **Actual:** no message, and no `/why` key shows the cut (S4 G12: `truncated` is not printed).
- **First divergence:** `turn.rs:15` / the word limit, followed by `only()` returning None (`turn.rs:230`) and a reply from the older analysis.
- **Repeatability:** `len10` PASS and `pron2`/`pron14` PASS; the failing classes each ran 30 processes (`lanes/S2/a4/limits/`); T24c 1 run (`lanes/S4/t24/T24-REPORT.md`, row c).
- **Closing test:** a limits case: a 25-word line must produce a visible "not read" marker in `/why` (new `truncated: true` key, patch named in `lanes/S4/adapter/GAPS.md` G12, not applied) and no silent cut; plus the existing `len24` case with an expected answer.
- **Source:** [`lanes/S2/limits.md`]; [`lanes/S2/a4/limits/summary.json`]; [`lanes/S4/adapter/GAPS.md` G12]; [`lanes/S4/t24/T24-REPORT.md` lines 6, 8, 18].
- **Status:** lane-run only.

## D-04 — major — a Bring order carries no goods, so stock stays at 0

- **File and symbol:** the leader's Food task is built in `crates/town/src/chain.rs` (`Chain::reports`, `:172-221`; not re-read at `39e1cff` in this pass); the goods of an errand are `None` in the leader's orders. Measured in the lane, not from code.
- **Minimal input:** a store lowered to 0 (channel 2), leader enabled (`full`), 8 days, seeds 1–3.
- **Expected:** a Bring task names a good and the stock rises after delivery.
- **Actual:** a Food task is posted on day 61 and again on day 64 (3 of 3 seeds), "goods in errands: none" in all runs, and the stores stay `0 -> 0`.
- **First divergence:** the order's goods field is `None` (lane observation); the stock never changes.
- **Repeatability:** 3 seeds × 8 days, positive control; the negative control (store unchanged) has 0 Food tasks on 3 of 3 seeds.
- **Closing test:** an overmind test in which a Bring order with a good must move the store count after delivery; the lane's positive-control cell (`OV-path`) as a golden.
- **Source:** [`lanes/S3/results/OV-path-summary.md`, rows pos s1–s3 and the reading line 11]; [`lanes/S3/REPORT-SECTION-S3.md` §5]; [`lanes/S3/design/LEADER-EDGE.md` line 13].
- **Status:** lane-run only.

## D-05 — major — a typed line never reaches the leader's picture

- **File and symbol:** `crates/overmind/src/picture.rs` / `crates/town/src/picture.rs:122-126` `read_board` (reads only `Source::Town` notices); `crates/overmind/src/leader.rs:199` `Leader::hear` (callers: `Leadership::report`, `Council::hear`, tests). No writer takes chat text, a `Chat` reply, `hear.rs` or `Notice::Talk`. Code read at `39e1cff` by CodeGraph; the lines are from [`lanes/S3/A2-REPORT.md`].
- **Minimal input:** the player tells the town that the bread is gone (line B) or a false report (line D), leader enabled, seeds 1–3.
- **Expected:** the leader's view changes after the line (the design says a resident may later pass it on).
- **Actual:** no difference in the leader's view on 3 of 3 seeds; a store lowered to 0 is seen (that channel works).
- **First divergence:** `hear::normalise_line` (`town/src/speech.rs:2311`) → `take_in_heard` (`town/src/lib.rs:502`) → `know::Minds`; none of them calls `Leadership::report` or adds a notice.
- **Repeatability:** 3 of 3 seeds (lane A5, 2 required situations; 0 confirmed).
- **Note:** whether this is a defect or a missing feature depends on what the docs promise for typed talk to the leader. This report did not check `docs/overmind.md`; the owner decides the severity after that check.
- **Closing test:** after a typed "The bread is gone." a `/chainwatch` block must differ from the control on one seed.
- **Source:** [`lanes/S3/design/LEADER-EDGE.md`]; [`lanes/S3/A2-REPORT.md` §1]; [`lanes/S3/REPORT-SECTION-S3.md` §5].
- **Status:** lane-run only; code-inferred.

## D-06 — major — a diagnostic alias is accepted and silently does nothing

- **File and symbol:** `crates/worldgraph/src/source.rs` (the data check accepts a `n bread = rope` line; the rejecting checks are at `:1033`, `:1156`, `:1162`, `:1399`). Five other diagnostics (D1, D2, D4, D5, D6) are rejected at build; D3 is not.
- **Minimal input:** `world/packs/diagD3/en/words.txt` with `n bread = rope`, `/switch worldgraph on`, asked "Do you have bread?" and "I want a rope." on seeds 1–3.
- **Expected:** either the alias works, or the build reports that it does not.
- **Actual:** the build is silent; "Do you have bread?" → "I don't have bread." and "I want a rope." → "I see." before and after the alias, identical on 3 seeds. The world hash is unchanged (`c4ec30862ba436f0`).
- **First divergence:** the alias line is accepted and never read by the reader for the noun (no effect).
- **Repeatability:** 3 seeds × 2 prompts, identical before and after. The after-binary hash was not captured; the record names the dbg binary.
- **Closing test:** the build of the D3 pack must fail with a line number (as D1, D2, D4–D6 do), or the reply must change for "Do you have rope?".
- **Source:** [`lanes/S1/results/D3.jsonl`]; [`lanes/S1/copies/D3-words.patch`]; [`lanes/S1/copies/INDEX.md`]; [`lanes/S1/A3-SUMMARY.md` §8].
- **Status:** lane-run only (copy `F:\ukaudit\S1`, reverted).

## D-07 — minor — "Nice to meet you." is read as a broken line

- **File and symbol:** the reader verdict for a greeting with a name; `/parse` shows `verdict: broken: unexpected word`. The pin expects `(silence)` for this line (`golden/town-pin-said-corpus.txt`, test `pin_said::said_corpus_is_pinned`, `crates/golden/src/lib.rs:72`). The lab answer is a greeting from the resident; the pin's "What do you mean?" was not reproduced in the lab.
- **Minimal input:** "Nice to meet you." on seeds 1–3, variants: alone, after a name, after "Hello.".
- **Expected:** a greeting reply or silence, with a verdict that is not `broken`.
- **Actual:** the resident greets; `/parse` gives `verdict: broken: unexpected word`.
- **Repeatability:** 18 runs (`lanes/S1/observations-greet/`).
- **Closing test:** `/parse Nice to meet you.` returns a verdict other than `broken`; the pin line matches the chosen reply.
- **Source:** [`lanes/S1/RED-TESTS.md` §5]; [`lanes/S1/REPORT-SECTION.md`]; [`lanes/S1/observations-greet/`]; masterplan `docs/masterplan.md:147`; `docs/reader-gaps.md:22` (row 002). Not checked: the cause in the reader.
- **Status:** lane-run only.

## D-08 — minor — a reply to a negated theft is weak

- **File and symbol:** the reply path after a negated `Steal` (`Not(Says(speaker, Steal))`); the reply "I see." is the output in cases X13 and X14.
- **Minimal input:** cases X13, X14 (`neg-theft-*` records), ref binary, full profile.
- **Expected:** a reply that answers the denial (for example, that the theft is denied).
- **Actual:** "I see." (the old build reads "stole" as Take and asks "What do you mean, stole?"; the ref reads the negation but answers weakly).
- **Repeatability:** the cases in [`lanes/S2/a4/runs/`]; the lane does not give a count per seed.
- **Closing test:** X13 and X14 with a reply that names the denial.
- **Source:** [`lanes/S2/REPORT-SECTION-S2a.md` §c]; [`lanes/S2/a4/runs/`]; [`lanes/S2/results/`]. The 24 "no-trace-field" rows in [`report/broken-links.tsv`] are X13/X14 and must be checked against the trace before a PASS is claimed.
- **Status:** lane-run only.

## D-09 — minor — the `on` attachment of a deed is ignored

- **File and symbol:** `crates/lingua/src/english/analyze.rs:809` (the `_ => c.place` arm; `families::role_of` is not called here); `analyze.rs:803-809` (`with` also bypasses `role_of`); `analyze.rs:744` and `:775` call `role_of` only for `for`/`alongside` and `against`. Read at `39e1cff` via the S2 lane.
- **Minimal input:** `families.txt` with `attach Buy on money price` (ext4); "I will buy bread on money." type lines.
- **Expected:** the price role is filled.
- **Actual:** no change; the ext4 run is identical to the pristine binary.
- **Repeatability:** 1 run (`lanes/S2/ext/ext4b-on/`).
- **Closing test:** after calling `families().role_of` in the `_` arm, the ext4 case must put the money into the price role.
- **Source:** [`lanes/S2/copies/INDEX.md`, ext4b line]; [`lanes/S2/ext/RESULTS.tsv`]; [`lanes/S2/REPORT-SECTION-S2a.md` §e].
- **Status:** lane-run only; code-inferred.

## D-10 — minor — a profession outside `TRADES` cannot be created from data

- **File and symbol:** `crates/world/src/social.rs:45-48` `TRADES: [&str; 16]` (fixed length, no "ropemaker"); `crates/lingua/src/mcl/codes.rs` (the trade code table); `crates/genesis/src/folk.rs:61-74` `jobs()` (workshop even branch gives `carpenter`). Verified at `39e1cff`.
- **Minimal input:** a data-only ext2 pack with a `ropemaker` role; "Who makes rope around here?", seeds 1–3.
- **Expected:** a ropemaker resident exists; the reply names one.
- **Actual:** the data-only route is read (ext2), but no resident is created. With the Rust edit (3 files, 4 lines), the reply is "A ropemaker makes a rope." and ropemakers are 5/4/3 on seeds 1–3.
- **Repeatability:** the data-only run once; the Rust edit on seeds 1–3.
- **Closing test:** a data-only ropemaker pack creates a resident for each workshop (no change to `TRADES` length).
- **Source:** [`lanes/S1/copies/ext2-rust-edit.patch`]; [`lanes/S1/observations-ext2rust/`]; [`lanes/S1/copies/INDEX.md`]; [`lanes/S2/REPORT-SECTION-S2a.md` §e] (ext2 data route).
- **Status:** reproduced (lead, measured in copy with the Rust edit, reverted).

## D-11 — minor — a recipe outside the `Recipe` enum is not executed

- **File and symbol:** `crates/town/src/ledger.rs:31-92` `Recipe` enum (no "rolls"); `ledger.rs:312-314` `make` (one stack); `crates/town/src/answers/frames_q.rs:206-210` `recipe_of`; `crates/town/src/living.rs:1019-1024` cook order (`[Recipe::Bake, Recipe::Stew]`).
- **Minimal input:** "What do I need to bake rolls?" and "I will bake rolls." (data-only: `Origin` route, ext6; ext5 for `Rolls`).
- **Expected:** the recipe is recognised and the bake executed with the alternative recipe.
- **Actual:** "You need flour and you need wood." (the recipe read from the enum, not from data); "I will bake rolls." → "Say it another way?".
- **Repeatability:** the two lines in the lab run (`lanes/S1/observations-ext5/`); the Rust edit (22 lines, 1 file) passes `a_rolls_recipe_executes` in the copy.
- **Closing test:** `a_rolls_recipe_executes` (copy, `ledger.rs`) plus a chat line that reaches it.
- **Source:** [`lanes/S1/copies/ext5-rust-edit.patch`]; [`lanes/S1/observations-ext5/`]; [`lanes/S2/REPORT-SECTION-S2a.md`]. Not done: the cook schedule in `living.rs` for a town without the enum.
- **Status:** lane-run only (chat); reproduced (lead, copy test). Code-inferred for the schedule.

## D-12 — minor (test tooling) — `/why chosen` shows only the last move

- **File and symbol:** the `/why` output key `chosen` (`crates/app-headless/src/chatlab/session.rs`, the `why` rows); the first move is only in `earlier` and `turns`.
- **Minimal input:** a multi-move line (cases S03, W01, T15; T24a/b).
- **Expected:** `chosen` names the first move, or the harness reads `turns`.
- **Actual:** only the last move; the adapter reads `turns`, so no decision is affected today.
- **Repeatability:** the T24 run (T24a, T24b detected on the release binary; `lanes/S4/t24/T24-REPORT.md`).
- **Closing test:** the adapter's reading of `turns` against a case whose first move differs.
- **Source:** [`lanes/S4/adapter/GAPS.md` G11]; [`lanes/S4/t24/T24-REPORT.md`].
- **Status:** lane-run only.

## D-13 — minor (test tooling) — a misspelled fixture directive is skipped without error

- **File and symbol:** the fixture parser in `kit/check-talk.py:109-112` (a directive that is not `# mcl` or `# expect` is treated as a comment).
- **Minimal input:** `exchange-controls.txt` with `# mclx` for `# mcl` (344 of 354 checks run, no error); `# expekt` (348 of 354); `#  mcl` with two spaces (344).
- **Expected:** the run reports an unknown directive and stops.
- **Actual:** the checks are silently dropped; the run shows no error.
- **Repeatability:** 3 spellings, 1 run each (MT10, MT11).
- **Closing test:** a fixture with `# mclx` must exit non-zero with the line number.
- **Source:** [`lanes/S4/A1-REPORT.md` row 10]; [`manifest/criteria-notes.md:22`]; [`lanes/S4/adapter/GAPS.md`].
- **Status:** lane-run only.

## D-14 — minor (test tooling) — a `| names` trailer makes the relation oracle reject a valid line

- **File and symbol:** `parse_mcl` in the checker (S4 `kit` oracle, `check-talk.py:278` per `lanes/S4/CONTEXT.md:211`); the engine's MCL writer `crates/lingua/src/mcl/text.rs:9-27` writes ` | names a,b`.
- **Minimal input:** an `mcl1` line with a `| names` trailer.
- **Expected:** the oracle reads the relations.
- **Actual:** no match; the oracle rejects the line. Whether real exchange cases produce the trailer is not known (UNKNOWN in the lane).
- **Repeatability:** 1 run of `parse_mcl` (S4 A1, F7).
- **Closing test:** `parse_mcl` on a line with `| names` returns the same relations as without.
- **Source:** [`lanes/S4/A1-REPORT.md` F7 and lines 43–44]; [`lanes/S4/CONTEXT.md:211`].
- **Status:** lane-run only.

## D-15 — minor (test tooling) — `inventory.py` raises on a valid pack line

- **File and symbol:** `kit/inventory.py:99-103` (demands that every word after `predicts` is a role); the data line is `world/packs/core/frames.txt:151` (`predicts clears owes payer coin` in frame `pay`); `owes` is a relation word, not a role. Verified at `39e1cff` (line 151 of the frames file).
- **Minimal input:** `inventory.py` run against HEAD.
- **Expected:** the inventory runs and reports the relation word.
- **Actual:** `ValueError('pay unknown role predicts clears owes payer coin')`.
- **Repeatability:** 1 run (`a1-inv-kit-1`, see the S4 first-attempts list).
- **Closing test:** `inventory.py` on HEAD exits 0 with the relation word listed, or the line is changed in the kit only (not the pack).
- **Source:** [`lanes/S4/CONTEXT.md` §3]; [`lanes/S4/kit-conflicts.md` row 10]; [`lanes/S4/tools/inventory_head.py`].
- **Status:** reproduced (S4 run).

---

## NOT A DEFECT

These were checked and are not defects. Each has its reason.

1. **Three news tests pin "took" for a seen theft** (`news.rs:626`, `:784`, `:812`). Engine is better; decision 296 (2026-12-20, `docs/FOUNDATION.md:389`): a seen theft is worded as taking. The tests lag. Re-pin, do not repair. [`lanes/S1/RED-TESTS.md` §1–3].
2. **`counts`, `frames`, `likeness` worldgraph goldens** (`crates/worldgraph/tests/golden.rs:19,61,176`). `ee736a9` added the frames pay, lend, owe and changed steal on purpose ("Goldens that will move"). Re-record with `UPDATE_GOLDEN=1` by the coordinator only. `borrow` and `rob` frame diffs were not traced to a commit. [`lanes/S1/RED-TESTS.md` §6–8].
3. **Steal chosen instead of Take** (S02, S03, S06, S08, MP03a, MP04b). Ref is better than `e9795c0`. [`lanes/S2/REPORT-SECTION-S2a.md` §c].
4. **Negated theft "regression" (MP04a, X13, X14)**: withdrawn by S2 after the `e9795c0` comparison. Ref builds the correct negation; the weak reply is D-08. [`lanes/S2/REPORT-SECTION-S2a.md` §c].
5. **"Good morning!" → "Greetings."** in the `pin_said` corpus: same meaning; the golden lags. [`lanes/S1/RED-TESTS.md` §5].
6. **Legacy share 0.726 (ref, full)** and **164/164 legacy in `dev-talk`**: a measurement of the reader route; `dev-talk` sets `--speech organic` but not `--organic all` (`crates/town/src/profile.rs:49-79`), and organic switches are off by default (`features.rs:10`). A profile setting, not a defect. [`lanes/S2/REPORT-SECTION-S2a.md` §a].
7. **ext1 `vend` not read**: data gap (the pack has no entry); a data change is needed, not a code defect. [`lanes/S2/ext/ext1b-*`].
8. **W12b "Can you bake six loaves before noon?" not understood**: data gap. The cast has a cook but no baker trade; seed 3 has no cook. [`lanes/S3/results/A3.jsonl` line 103–104]; [`lanes/S3/REPORT-SECTION-S3.md` §3].
9. **28 of 89 kit cases** cannot be staged (residents Ada, John and Bran do not appear in seeds 1–40): harness, not engine. [`lanes/S2/REPORT-SECTION-S2a.md` §b].
10. **Interrupt test** did not use `mara at 3` (rejected by the lab: "at most two others stand by"): harness. [`lanes/S2/REPORT-SECTION-S2a.md` §f].
11. **T21 / M08 (meat queue, kill the boar)** and **T19 (knowledge leak)**: no-observable; no command stages the precondition. Not a defect until measured. [`lanes/S1/A3-SUMMARY.md`].
12. **24 rows in `report/broken-links.tsv`**: no trace field in S2 X13/X14 records; a reporting gap, not an engine defect (see D-08 for the cases).
13. **`len10`, `pron2`, `pron14`, `candidates`**: PASS in the limits set.

## Not sourced (listed, not counted)

- "57 of 66 mutations unnamed" (brief item for S4): no lane file in this audit contains these numbers; not included as a defect.
- "M02 hypothetical 'Sorry, what do you mean?'" (brief item for S1): the pin expects this line for "Hello there, how are you doing today?" (`pin_said`, RED-TESTS §5); the engine's reply in the pin run is a list of greetings. Not a separate defect; part of the pin discussion.

## Limits of this report

- No command was run at `39e1cff` for D-03, D-05 or D-09 in this pass; they come from lane runs (copies or the ref binary).
- The severity of D-05 depends on the docs (not checked here).
- No bisect; "moved by" is the commit that changed the code path, not a verified bisect.
- No fix is proposed in the repository; nothing was edited.
