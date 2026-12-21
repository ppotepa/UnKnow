# Handoff: lines about oneself (decision 307), 2026-12-20

## Where it stands
- `origin/main` is at `f97be66`, pushed and tested: `cargo test --workspace` 3729 passed, 0 failed, 68 ignored.
- The working tree on `main` holds the **uncommitted** changes of FLOW-2 (`FLOW-2.md`). They are not reviewed, and the full suite has not been run on them:
  - `crates/lingua/src/english/analyze/sentences.rs`, `constructions/intro_tests.rs`: K3, partly done
  - `crates/lingua/src/english/entry.rs`, `entry/rows_b.rs`: K4
  - `crates/lingua/src/english/worldread.rs`: K5
  - `crates/town/src/answers/visitor.rs`, `visitor_tests.rs`: K2, done
  - `crates/town/src/player_facts.rs`: K1
  - `crates/town/src/speech/tests/opening.rs`: K5
  - `crates/worldgraph/tests/packs.rs`, `world/packs/core/en/words.txt`: K4
- All five workers (K1 to K5) have finished; no agent is running.
- To keep the old state and start other work: `git stash push -u -m flow2` (the owner's choice), or commit these files to a branch.

## Measurement
- The 300 lines: `F:\Build\uknown-lingua\tmp\intro300` (baseline) and `intro300-after` (now). Scripts are `s_*.txt` (cold) and `g_*.txt` ("Hello." first). Build `parse.py` with `PRE=out|gout`.
- Counting: `python F:\Build\uknown-lingua\tmp\count.py intro300 intro300-after`. A reply of "None" means silence.
- Run: `uknown-headless --seed 1 --days 1 --profile dev-talk|full --script FILE`. Build env: `CARGO_TARGET_DIR=F:\Build\uknown-lingua\lead`, TEMP/TMP `F:\Build\uknown-lingua\tmp\lead`.
- Profile `full` after "Hello", at `f97be66`:

  | Reply | Baseline | Now | Target |
  |---|---|---|---|
  | content | 54 | 133 | — |
  | bare "I see." | 72 | 64 | < 15 |
  | clarify | 99 | 79 | < 30 |
  | silence | 75 | 24 | < 15 |

  Cold, silence went from 170 to 5. Per-line breakdown: `final\after_breakdown.txt`.

## FLOW-2: what each card left
- **K1 (done):**
  - Now read: origins, arrival, purpose, plan, states, Mira's brother, "don't like" (`Kind::Like`, new), "I'm twenty".
  - Still not read: "I work as a miller", "I grow wheat", "I live with my family", "make tools", "work with wood", "work at the mill".
  - To decide: busy, ready, old and young were added to `STATES`, so they lapse after a day.
- **K2 (done):** 23/23 visitor tests pass.
  - New replies: fine or well → "I am glad."; not well, sad or angry → "I am sorry to hear that."; busy → "Oh, you are busy!"; looking for a room → "You can sleep at The Ember Plow."; settling or living here → the open work request, else nothing; plan to go → "Goodbye."; old or young → nothing.
  - An origin given as a compass or landscape word gets no line. Other unknown places are asked about ("Where…?") only when capitalised.
  - Not done: `Kind::Like` has no reaction, because the composer cannot say "too"; check that K1's `Kind::Like` is in `player_facts.rs`. There is no "There is work at …" wording.
- **K3 (partly done):** lingua lib 790 passed, 0 failed.
  - Now read: "I'm Kael, and you?" (the question-back tail) → "Nice to meet you, Kael. I am Bedre Harlley."; "Hi, I'm Kael. I just arrived." → "I know you. I see." The second part of that reply is weak.
  - Blocked: unknown-word spans are fixed before parsing in `crates/lingua/src/english/analyze.rs` (about lines 383–442), which was outside the card. So "Everyone calls me Mira.", "This is Kael speaking." and lines with a capitalised name (Anna, Varn, Oren, Pawel) still get "What?". The fix: filter the spans that a reading has claimed.
  - Still open:
    - lexicon gaps: month, bake, read, away, after;
    - "got here" reads as Take, not Arrive;
    - "I can pay" lacks its recipient;
    - "Good morning, my name is …" gives only the greeting.
- **K4 (partly done):**
  - Added to the chart rows: surname, thirsty, married. Mother maps to Parent, sister to Sibling.
  - Hunter, fisherman, shepherd, worried, scared and bored are still unknown in the game. They sit in the general table, and the chart's `classify` (`morph::analyse` over `ENTRIES`) does not read that table. The fix is in code: let `classify` fall back to the general table.
  - "What is a mother?" remains despite the row.
- **K5 (done, with a side effect):**
  - `judge` no longer offers a far guess for a line of known words. `a_tied_guess_is_not_offered` is un-ignored and passes.
  - Side effect: the 11 lines it covered ("I bake bread.", "I came to find work.", and so on) are now **silent**, because the reader reads none of them. Either give them a plain clarify ("Sorry, what do you mean?") or teach the reader those lines. Silence must not grow.
- **Seen in K1's run:**
  - `asked_tests::family_is_the_household…` now gives "sibling" for "sister". The likely cause is K4's rows; check it.
  - `said_corpus_is_pinned` moved at row 21 ("Where are north?"). After K2's fix it matches again, as K2 reports.

## Closing steps
1. Review each diff.
2. Run `cargo test --workspace`.
3. Re-record: `UPDATE_GOLDEN=1 cargo test --workspace`, then `cargo run --release -p lingua-bench`.
4. Re-measure the 300 lines and compare with the targets.
5. Add to the 2026-12-20 entry in `LOG.md`.
6. Commit by path and push with the ppotepa token (`gh auth switch -u ppotepa`, push with an `http.extraheader` basic `x-access-token`, then `gh auth switch -u clickbytes`).

## Known open faults outside FLOW-2
- worldgraph scores "salt" and "ham" equal (463/463).
- "Why did you come?" cannot be built: `fix_question` refuses `Wh::Why`.
- `crates/town/src/player_facts.rs` is about 900 lines, over the 600 limit.
- `docs/dialogs/v4-intro.txt`: the `basis mem|told` names were guessed and have not been checked against a run.
- The headless-2 pre-steal checkpoint (`app-headless/src/save/tests/compat.rs`) moves whenever the replies to its three lines change. Re-derive the two states and the checksum as on 2026-12-20 (temporary prints in `save/replay.rs` and `save/codec.rs`).

## Files of this wave
- Evidence: `E:\uknown-lingua-evidence\intro-2026-12-20\` (RULES.md, FIX-FLOW.md done, FLOW-2.md, baseline\, final\).
- Briefs: `docs/lingua.md` 22.20, `docs/overmind.md` "Facts about a visitor", decision 307 in `docs/FOUNDATION.md`.
