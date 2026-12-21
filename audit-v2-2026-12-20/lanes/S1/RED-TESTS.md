# RED-TESTS: diagnosis of the eight failures of P0 (`39e1cff`)

Read-only. Pristine `E:\Git\uknown-lingua` was not edited and no golden was re-recorded. Source: `manifest\p0-results.md`, log `F:\Build\uknown-lingua\audit-v2\logs\p0-test-1.log` (lines 3946–4110 town, 4224–4292 worldgraph). Commit dates are from `git log` in the checkout; ancestry of every commit below was checked against `39e1cff`. Nothing was bisected or run at an old commit, so "moved by" means the commit that changed the code path, not a verified bisect.

Verdict scale is for the engine at `39e1cff` against the test: **better** = engine's new behaviour is the intended one, the test lags; **same** = no change of meaning; **worse** = a real loss.

## 1–3. News: "took" for a seen theft (3 tests)

| Test (line) | Expected (right) | Actual (left) |
|---|---|---|
| `what_happened_is_the_newest_most_confident_thing_held` (news.rs:626) | "Yora Harlley stole Bedre Brantham's bread earlier." | "Yora Harlley took Bedre Brantham's bread earlier." |
| `the_five_questions_of_the_news_are_read_and_answered` (news.rs:812) | "...stole Bedre...'s bread yesterday." | "...took...yesterday." |
| `the_reader_reads_the_questions_it_can` (news.rs:784) | "Yora Harlley stole your bread yesterday." | "Yora Harlley took your bread yesterday." |

- Code: `crates/town/src/answers/news.rs:215` `let verb = if view { Concept::Take } else { Concept::Steal };`; `news.rs:276-283` `narrated()` sends a `Steal` the listener **saw** (`Evidence::Own | Witnessed`) to the view (`Take`). All three tests hold the theft with `Evidence::Witnessed` (lines 625/686-type holds at 784, 812 and 626's fixture).
- Moved by: `4ef83df` (Audit wave 2b, 2026-12-20 08:37): "Steal kept as content", seen theft narrated as `Take`. Before it, `5b8e677` (02:11) and `061cc21` had `Take`/`Steal` differently; the tests pin the pre-4ef83df wording.
- Decision: FOUNDATION section 4, decision 296 (2026-12-20, `docs/FOUNDATION.md:389`): "A seen theft is worded as taking, a told one as stealing."
- **Verdict: better (engine); the tests lag decision 296. Not a defect.** Fix is to re-pin the three lines, not the engine. (Left unrepaired, as P0 asked.)

## 4. News: the amount of a told theft is lost ("3 coins")

- Expected (news.rs:682, test `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told`, fixture line 679: `Gist::new("Steal")...thing(Stuff::Coins(3))`): `"{Mara} said that {Bran} stole 3 coins from you yesterday."`
- Actual (log line 3958): `"Bedre Brantham said that Yora Harlley stole coins from you yesterday."`

**Yes: the Steal path drops the amount.** The chain, all in `crates/town/src/answers/news.rs`:
1. `:122-123` `item_concept(t: Stuff)`: `Stuff::Coins(_) => Concept::Coin`. The number is matched away with `_`.
2. `:216` `event_as` (Steal): `.thing(bare(item_concept(f.thing)?))`, a bare noun phrase with no count.
3. `:225` (and `:292` for `Need`) repeat the same `bare(item_concept(...))`. `bare()` (`news.rs:~140`) returns `Np::Bare(concept)`; no count is ever attached.

So a `Stuff::Coins(3)` in the held Gist reaches the wording as the word "coins" only. The amount exists in the data (`Stuff::Coins(u16)`, `crates/lingua/src/mcl/gist.rs:426`, `:872`), so this is a defect of the wording, not of the held claim.
- When it started: the line `Stuff::Coins(_) => Concept::Coin` is in `061cc21` (4S6, 2026-12-15 20:12), the commit that created the news answers. Earlier `Thing::Coins(_)` form of the same match exists at `f6be309`'s parent. So the drop is about as old as the news module.
- The test expectation "3 coins" was added in `e81e741` (2026-12-20 02:17, "Isolate reported theft attribution fixture"), with the same `item_concept` line in the tree. Reading says that test could not pass at its own commit; this was not run to confirm.
- Also visible in the pin: `golden/town-pin-said-corpus.txt` lines 62 and 69 pin "stole Fala Tarn's coin" (no count) — the pin records the defect too.
- **Verdict: worse (real defect).** The told theft loses its quantity. Fix: a count for `Stuff::Coins(n)` in `event_as`/`need` (a numbered Np), then re-pin. Not a stale pin alone.

## 5. `pin_said::said_corpus_is_pinned` (`crates/golden/src/lib.rs:72`, golden `golden/town-pin-said-corpus.txt`)

Expected vs actual, from the log (lines 3521–3530 and the golden diff):
- line 62: expected `Fana Dray said that Almon Vennley stole Fala Tarn's coin at Harl Joinery earlier.` / actual `... stole coins from Fala Tarn at Harl Joinery earlier.`
- line 69: same pair for the question "What are people talking about these days?".
- smalltalk (printed by the test): `"Good morning!"` expected `Hello.`, actual `Greetings.`; `"Hello there, how are you doing today?"` expected `Sorry, what do you mean?`, actual `I am well. / Hey. / Greetings, Mata Nesk! / Greetings, Dad Woldham!`; `"Nice to meet you."` expected `(silence)`, actual `What do you mean?`.

Movers:
- Lines 62/69: `3082f3d` (merge, 2026-12-20 02:49) re-pinned these from "took" to "stole" (the golden's `took` → `stole`). Then `327346f` (Audit wave 3, 09:26) added the patient form for a theft reported by a named teller (`news.rs:225`, `:270` `event_as(a, g, false, true)`, comment at `news.rs:~205`): "stole coins from Fala Tarn" instead of "stole Fala Tarn's coin". This is deliberate per the code comment. **Verdict for the wording: better (teller and victim explicit); the golden lags.** The missing count is the defect of section 4 and is also pinned.
- Smalltalk lines: the default path changed with `32efa91` (4L11, 2026-12-16, "composer's own coverage replaces the old realizer on the default path") and `cce6f21` (4L11b, 12-15). Not bisected. "Good morning!" → "Greetings." is **same** in meaning. "Nice to meet you." → "What do you mean?" is **worse** (it is a reading failure of a greeting, not a wording change) and should be checked by the owner; "(silence)" → "What do you mean?" is a change of kind. This line is a candidate defect, not proven.
- **Verdict: mixed.** Re-pinning the wording is a decision; the "Nice to meet you." line is a real candidate defect to look at before re-recording.

## 6–8. Worldgraph golden: counts, frames, likeness (`crates/worldgraph/tests/golden.rs`)

- `counts` (line 19, `assert_eq!(g.frames.len(), 37)`): left 40, right 37. Three frames were added on purpose by `ee736a9` (Audit wave 2a, 2026-12-20 08:37: "owe, pay and lend frames, steal of ordinary goods, Bake from one recipe"). Its message says "Goldens that will move: worldgraph frames.tsv. Not compiled, not tested." The golden was not re-recorded. **Verdict: better (engine); the test lags a decision that was taken and labelled.**
- `frames` (line 176, 6 differ): the log lists pay, lend, borrow, owe, steal, rob. Pay, lend and owe are new (`ee736a9`); steal widened to "ordinary goods" (`ee736a9`). The borrow and rob lines were not traced to a commit in this pass (`frames.tsv` was also touched by `3082f3d`, 4 lines). **Verdict: better for pay/lend/owe/steal (decision in ee736a9); borrow/rob: not traced.**
- `likeness` (line 61, 24 pairs): the pairs contain pay, owe and the changed frames (e.g. `pay ~ owe: 429 vs 1000`). Follows the frame change. **Verdict: better (follows the frame change); a re-record, not a repair.**

## Summary

| Test | Verdict | Lags a decision? | Real defect? |
|---|---|---|---|
| news `what_happened…` (626) | better | yes, decision 296 | no |
| news `the_five_questions…` (812) | better | yes, decision 296 | no |
| news `the_reader_reads…` (784) | better | yes, decision 296 | no |
| news `what_was_heard…` (680) | worse | no | **yes: amount dropped, news.rs:122-123, 216, 225** |
| `pin_said` | mixed | partly (wording) | the amount (same defect); "Nice to meet you." → "What do you mean?" candidate |
| worldgraph `counts` | better | yes, ee736a9 labelled | no |
| worldgraph `frames` | better (borrow/rob not traced) | yes | no |
| worldgraph `likeness` | better | yes | no |

Limits: no bisect; no test run at old commits; `e81e741`'s red state is read from code, not run. The "Nice to meet you." line needs the owner's reading.
