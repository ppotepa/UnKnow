# STOP: no builds and no tests (the owner's order, 2026-12-19, over everything below and in your packet)

Do not run cargo in any form (check, build, test, clippy), nor `slot.ps1`, `gate.ps1`, the lab, the dialogue suites or the game, and do not start an executable
that is already built. Everything is checked once, at the end, when the owner says so. Until then:
- Write the code and its tests by reading: look up every signature, enum variant, field, import and visibility you use with Grep/Read before you use it.
- After each packet re-read your own diff (`git diff`) as a compiler would: types, borrows, missing match arms on enums you extended, unused imports, callers of a changed signature.
- Commit per packet. The last line of the message body before the trailer is: `Not compiled, not tested.`
- In the report write "not compiled, not tested" and list the places you are least sure of, with file:line.
- `git diff --check` and other git commands that only read are allowed.

# Rules for the three workers (read once)

Goal: no line a player says about the world ends blind. It gets an answer from knowledge, a true "I don't know",
or a refusal with a reason. Design: `docs/lingua.md` sections 22.14 and 22.15 in your worktree. Read only those two
sections, not the whole file.

## Where you work
| Worker | Worktree | Target folder | Wave 1 branch |
|---|---|---|---|
| R | `E:\Git\uknown-lingua-wt\pkt-1` | `I:\UnKnow-Lingua\target-pkt-1` | `lg/w1-r` |
| Z | `E:\Git\uknown-lingua-wt\pkt-6` | `I:\UnKnow-Lingua\target-pkt-6` | `lg/w1-z` |
| O | `E:\Git\uknown-lingua-wt\pkt-a` | `I:\UnKnow-Lingua\target-pkt-a` | `lg/w1-o` |

The branch is already checked out. Use absolute paths for Read, Edit and Grep, always inside YOUR worktree.
Never build another worktree into your target folder: cargo cannot tell the two apart and serves stale code.

## Heavy commands: Bash tool, `cd` first, always through the slot
```
cd /e/Git/uknown-lingua-wt/<dir> && pwsh -NoProfile -File scripts/slot.ps1 'I:\UnKnow-Lingua\target-<dir>' cargo test -p town --lib answers::recall > /e/uknown-lingua-evidence/finish-agents/w2/logs/<worker>-<n>.log 2>&1; grep -E "^test result|FAILED|panicked|^error" <log>
```
- The slot is shared by all three; others wait while you hold it. Compile with a test filter while you work; run whole
  crates once, at the end of the wave. Use `timeout` 600000, or `run_in_background` for a long one, and do not poll.
- To hear a resident: `cargo build -p app-headless` through the slot, then, without the slot,
  `printf '/seed 1\n/profile full\n/cast farmer\nWhat do you do?\n/why\n' | <target>/debug/uknown-headless.exe chat --serve`.
  `/parse LINE` shows the reading, `/why` the rule that answered, `/mem` the memory.

## Hard rules
1. Core crates: no floats, clock, files, threads, `HashMap`. Chance only by `kernel::draw_below` with a stream and your own salt.
2. `Concept::ALL` is frozen. New words are already added by the lead (`Post`, `Notice`, `Reward`, `Monday`..`Sunday`,
   `Animal`); add no others. Never insert into the middle of `table.rs` or of `enum Concept`.
3. A spoken line is built with `Say`, never written as text (only `lead.rs` holds formulas), and must read back as the same
   message.
4. New behaviour toward the player is gated by `tr.intent` (in `Life`: `self.chat.organic().intent`). With that switch off no
   reply, no hash and no pin may change. Add no new switch.
5. Invent no fact. The answer comes from a record the resident has.
6. Every packet has at least one unit test that FAILS without your change (say so in the report).
7. Edit only the files of your zone. A change needed elsewhere goes into the report, with file:line and the exact text.
8. No push, stash, reset, rebase, `cargo fmt`, `UPDATE_GOLDEN`. Commit only on your branch, one commit per packet, message in
   English, ending with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Before each commit: `git diff --check`.
9. If a golden or pin moves, name it and its first differing line; do not record it.
   Already failing before you, ignore: town `pin_said::said_run_is_pinned`; lingua `the_chart_is_pinned`; phrase
   `plain_of_every_verb_in_every_mode`, `trade_notice_heed_and_greeting`; lingua-bench `the_committed_reports_match`;
   app-headless `full_is_pinned_deterministic_and_the_books_balance`.
10. A packet may be wrong. Do the right thing and name the deviation. No questions back.
11. Read narrowly: the anchors give file and line (lines are of commit 27e429c, they may be off by a few). Do not survey the repo.

## Zones
- **R**: `crates/lingua/**`, `crates/grammar/**`, `languages/**`, `crates/kernel/src/time.rs`, `crates/town/src/concepts.rs`.
- **Z**: in `crates/town/src`: `request.rs`, `claims.rs`, `hear.rs`, `memory.rs`, `turns.rs`, `turns_tests.rs`, `lib.rs`, `speech.rs`,
  `speech/**`, `answers/news.rs`, `answers/requests.rs`, new `answers/takeup.rs` and `answers/query.rs`; `crates/app-game/src/request.rs`,
  `wild.rs`; in `reply.rs` only: `enum Deed`, `work_step`, `needs_a_hand`, `react`, `meet_wish`, the `Promise`/`Offer` and news arms.
- **O**: in `crates/town/src`: `answers/{recall,time,when,own,me,people,place,fallback}.rs`, new `answers/plans.rs`, `episodes.rs`,
  `idiolect.rs`, `player_facts.rs`; `crates/app-headless/**`; `crates/app-game/src/side/status.rs`; `docs/dialogs/**`, `docs/measures/**`,
  `scripts/**`; in `reply.rs` only: the new plans arm, the `time` and `own` arms, the `Concept::Name` arm and the `Assert` + `Name` arm.
- `answers/mod.rs`: one `mod` line each.

## Report (at most 120 words)
Branch and commits; packets done; tests run with totals; each owner line before and after; pins moved; what is not done.
