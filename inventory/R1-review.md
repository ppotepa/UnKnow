# R1 review (agent H3, read-only)

Status: part A written first, as the coordinator asked after the change of rules. Parts C and B follow below in this file.

Method and limits: read-only. No edit to any branch, no build, no cargo, no slot, no engine run. The owner's rule (code only, no builds or test runs until the end) applies from this point. Before that rule arrived I ran the two Python test files of `lg/p01-runner` once: `scripts/test_dialogue_campaign.py` 16 tests OK, `scripts/test_turn_trace.py` 8 tests OK. I have not run them again.

## A. `lg/p05-contracts` (base `lingua-graph` 187e3b1, head e276966, worktree `E:\Git\uknown-lingua-wt\p05`)

### A.0 Compile check by reading (types, derives, borrows, matches, test messages)

Verdict for compile: PASS by reading. I found nothing that would fail to compile. What I checked against the definitions in `crates/lingua/src/mcl/mod.rs`, `mcl/valid.rs`, `mcl/text.rs` and `plan/mod.rs`:

- Every imported name exists and is visible: `Act`, `Message`, `NodeId`, `Role` (mcl/mod.rs:67, 260, 199, 127), `Gap`, `Readings`, `Candidate` (plan/mod.rs:15, 24, 35). `NodeId(pub u8)` and `Role::Theme` exist. `Act::AskIf`, `AskWh` and `Report` are unit variants (mcl/mod.rs:68-69), so the `matches!` patterns in `can_act` (turn.rs:70) bind nothing and move nothing.
- Derives: `Message` derives only `Clone, Debug`, but it has manual `PartialEq`, `Eq` (mcl/mod.rs:367-373). So `Move`, `Slot`, `Turn` and `TurnReadings` derive `PartialEq, Eq` without error. `Gap`, `Range<usize>`, `Role`, `Bond`, `Open`, `Scope` all satisfy the derives. `TurnReadings` derives `Default`, and all of its fields are `Default`.
- Borrows and moves: `TurnReadings::of` (turn.rs:155-166) moves `readings.candidates`, then `readings.gaps` after reading `candidates.len()` and `is_empty()`. `Readings` has no `Drop`, so the partial moves are legal. In the closure, `c.source` and `c.meaning` are moved and `c.confidence` is copied; `Candidate` has no `Drop`. `only()` (turn.rs:169-173) returns `Option<&Turn>` from `first()?` and `then_some(best)`, both legal. `is_some_and` is already used in the crate (english/analyze.rs).
- Types and conversions: `i as u8` in the tests, `s.event.0 as usize` and `l.from.max(l.to) as usize >= len` (turn.rs:120, 127) are well-formed. `as` binds tighter than `>=`, so these do not hit the generic-argument parse problem.
- Results: `Message::parse` returns `Result<Message, Error>` (mcl/mod.rs:331) and `Error` derives `Debug` (mod.rs:271), so `.unwrap()` compiles. `Message::validate` returns `Result<(), Invalid>` (mod.rs:347), so `.is_err()` and `assert_eq!(…, Ok(()))` compile. `Turn::validate` returns `Result<(), &'static str>`, which also compares and prints.
- Trait change (plan/mod.rs:86-88): the new `read_turn` has a default body, uses only the trait's own `read` and the concrete `TurnReadings`, and has no generics. `LanguagePort` stays object-safe, which matters because `town/src/speech.rs` uses `&dyn LanguagePort`. No existing `impl LanguagePort` (english/port.rs:76, english/speech.rs:415, town/src/speech.rs:6212, 6352, 6420, 6545, 6756, 7228, town/src/speech/wording.rs:145, english/port.rs:248) defines `read_turn`, so none conflicts.
- Test module: `use super::*` brings in the parent's private imports (`Gap`, `Readings`), which is valid Rust. Inline `{scope:?}` capture in `assert!` needs edition 2021 or later (the workspace is 2021).
- Test messages parse and validate. The header keys `sp:`, `ad:`, `c:`, `s:` (text.rs:286-291) and `Op Wants` (text.rs:165), `En D <concept>` (text.rs:444) are right. `wish()` (turn.rs:186): `Buy` needs `agent` and `theme` (legend table.rs:19 "agent theme [source amount]"), both present; `Wants` takes an entity holder first (valid.rs:64-67), and `n1` is an entity. `offer()` (turn.rs:217): `Sell` needs `agent` and `theme`, and `recipient` is allowed (table.rs:20). Reachability, depth and slot indices are fine.
- No `deny(warnings)` in `lib.rs`, only `#![forbid(unsafe_code)]`.

Not checked by reading: the exact runtime results of `wish()` and `offer()` through `analyse` in canon.rs, and the generic `Turn` ordering behaviour under equal confidences. These need a run (later).

### A.1 Behaviour findings (these decide the verdict)

Verdict for A: BLOCK. The compile is clean, but three contract points in the code do not match §22 and decision 251, and the next workers would build on them.

**A-1. `only()` ignores gaps. BLOCK. Sure.**
- File: `crates/lingua/src/plan/turn.rs:169-173`.
- Doc: `docs/lingua.md` §22.3 table, row "A gap | `gaps` | Asks about that gap". The baseline uses the same rule: `crates/lingua/src/english/speech.rs:256-258` returns `None` when `result.gaps` is not empty, and it also needs exactly one candidate.
- Smallest example: `TurnReadings::of(Readings { candidates: vec![candidate(90)], gaps: vec![Gap::Unknown(0..4)] }).only()`.
- Expected: `None`, so the listener asks about the gap.
- Actual: `Some(best)`, so a listener that binds `only()` acts on a line with a known gap.
- The gap test at turn.rs:205-209 uses a gap with no candidates, so it cannot catch this.

**A-2. The default path gives every reading `Scope::Direct`, so a conditional passes `can_act`. BLOCK on the code path. Sure for the code, likely for the reader output.**
- Files: `crates/lingua/src/plan/turn.rs:158-160` (`scope: Scope::Direct` for each candidate) and `turn.rs:69-72` (`can_act` checks only that scope and the root act).
- Example: "If you sell me flour, I will pay." The conditional reader (`crates/lingua/src/english/constructions/read/conditional.rs:95-97`) attaches an `Op::If` link to the main clause and keeps the main clause's act (`Assert` or `Offer`). `to_mcl` then builds an `Op::If` root with the condition as an argument (`english/adapt.rs:453-455`, `english/say.rs:468`).
- Move: `Move { scope: Direct, meaning: root Op::If, act: Assert, slots: [] }`. `can_act()` returns `true`.
- Expected: `false`. §22.1 gives "if you sold it, ..." as the example of `Scope::Supposed` (turn.rs:25-26 says the same).
- Consequence: the default path, which the English adapter uses because it does not override `read_turn`, lets the conditional's consequence and its condition act. This contradicts "Only a Direct move may lead to a deed" (FOUNDATION 251, lingua.md §22.1).

**A-3. Question-form lines read as `Offer`, `Request` or `Clarify` pass `can_act`. BLOCK. Sure for the code, likely for the reader output.**
- File: `turn.rs:70`. It excludes only `AskIf`, `AskWh` and `Report`. The test at turn.rs:201 states "a question never acts", but only the `AskIf` case is tested.
- "Shall I sell you flour?" reads as `Act::Offer` (`crates/lingua/src/english/analyze.rs:1373`, reached through the inverted-question path at analyze.rs:1315). The `Sell` event has agent speaker, theme flour and recipient addressee, so `slots` is empty and `can_act()` is `true`.
- "Can you sell me flour?" reads as `Act::Request` (analyze.rs:1370-1372, with the `AskIf` reading kept as `self.alt`). The `Request` turn passes `can_act`.
- "What?" reads as `Act::Clarify` when it is a question (analyze.rs:2128). It passes too.
- Expected: `false` for all three. Actual: `true` when the slots are empty.
- Severity: high for "Shall I ... ?", because an offer is a deed-type act.

**A-4. Attitude content under an assertion passes `can_act`. Likely, not fully traced.**
- Files: `crates/lingua/src/english/frame/b2.rs:215-240`. Non-`Says` attitudes (`Believes`, `Knows`, `Wants`) get `Act::Assert` for `like`. I did not trace `over_named` to the root act of the returned message.
- Example: "He believes you sell me flour." If the root is `Assert` over `Op::Believes`, the default `Direct` scope lets `can_act()` return `true`. The belief is someone else's, so it is not said for itself.
- Severity: medium. Needs a trace before the reader lands.

### A.2 Other findings (none of them block alone)

**A-5. Default `read_turn` wraps `read`, not `read_direct`. Medium, latent.**
- Files: `crates/lingua/src/plan/mod.rs:86-88` (default calls `self.read`) and `plan/mod.rs:80-82` (`read_direct` is the migrated direct reader). The English adapter overrides `read_direct` (`english/port.rs:77`) and not `read_turn`.
- Expected under decision 250: the migrated family's reader has authority at its step. Actual: a future `read_turn` caller on English reaches the legacy reader.
- No present caller, so nothing fails today. Decide the default before the first caller.

**A-6. Confidence range is not checked. Low.**
- `turn.rs:110` says "0 to 100". `Turn::validate` (turn.rs:116-132) does not check it, so `Turn { confidence: 200, .. }` validates. `TurnReadings::of` (turn.rs:158-162) does not clamp the candidate's confidence either. `direct_question` does check it (`english/speech.rs:259`).

**A-7. "Something" is an answer, or a slot? Low, ambiguous.**
- `Open::Indefinite` says "an answer, not a gap" (turn.rs:34-35). The `Slot` doc says a slot is "a role ... not settled by the line alone" (turn.rs:47-48). `can_act` requires `slots.is_empty()` (turn.rs:71).
- If the reader records "something" as a slot, a Direct "I will buy something" never acts. If it does not, the open role is silently settled. §22.2 should say which.

**A-8. Non-deed acts pass `can_act`. Low, note only.**
- `Greet`, `Thank`, `Doubt`, `NotUnderstood` and similar acts pass (turn.rs:70). That is harmless only if the listener maps non-deed acts to no deed. The docs are silent.

**A-9. An empty reading becomes "declined". Medium, latent.**
- `turn.rs:156`: `declined = candidates.is_empty() && gaps.is_empty()`. A line the reader found nothing in is therefore "not covered", which §22.3 and decision 250 allow to fall to the older reader.
- The English port already conflates the two. `read_direct` returns empty `Readings` both when it declines and when it finds no reading (see B, P02 §1 step 1). `of()` carries that into the turn API. Decide before the first caller.

### A.3 Documents against the code (§22 and decisions 250 to 254)

Disagreements (with file:line):
- §22.3 gap row against `only()` (turn.rs:169-173). See A-1.
- §22.1 and FOUNDATION 251: "Only a move said for itself can lead to a deed" against the default `Scope::Direct` (turn.rs:159). See A-2.
- §22.3 and decision 250 "only the declined outcome reaches an older reader" against the default wrapper (plan/mod.rs:86-88). See A-5.

Agreements checked:
- §22.1 "up to eight moves": `MAX_MOVES = 8` (turn.rs:12), enforced in `validate` (turn.rs:117).
- §22.3 tie: `only()` checks ties (turn.rs:171). Search cut short: `only()` checks `truncated` (turn.rs:172). Not covered: `declined` is set only when there are no candidates and no gaps (turn.rs:156), as the doc at turn.rs:141-142 says.
- §22.1 open roles: the five kinds in `Open` (turn.rs:33-45) match.
- §22 stage names. `Chat::route` (speech.rs:1323), `Chat::engage` (speech.rs:1971), `Chat::speak` (speech.rs:2287), `Chat::apply` (speech.rs:3185), `Chat::interpret` (speech/interpret.rs:530), `reply::respond_to` (reply.rs:777), `town/src/answers` (directory exists), and `word_in_turn` on the trait (plan/mod.rs:75). The impl type of `interpret` was not confirmed.
- §22.2 "Plural": the legend concept exists (`english/adapt.rs:98-100`).
- §22.5 roles: `Buy` is "agent theme [source amount]" and `Sell` is "agent theme [recipient amount]" (legend table.rs:19-20). Both match.
- Decision 251 "nothing in the legend, byte form or saves changes": `mcl/` is untouched in the diff (only `plan/mod.rs`, `plan/turn.rs`, docs).
- FOUNDATION rows 250 to 254 follow row 249 with no duplicates.
- Masterplan heading `## 11. Language graph migration · 2026-12-19` (masterplan.md:1140) gives the anchor used in lingua.md §22.
- Decision 252 "the memory search already reads them" was not checked (the search code was not read).
- Decisions 253 and 254 have no code in this branch. Their content is policy only. §22.4 agrees with 253, and §22 S07 agrees with 254 on the hour.

### A.4 What must be tested before the reader lands (not a reason to block now)
- `only()` with a candidate plus a gap, with a tie plus a gap, and with a truncated search: each must be `None`.
- `of()` on a conditional, on "Shall I ... ?", on "Can you ... ?", on "What?", and on an attitude or reported reading: each must give `can_act() == false` (or the reader must set `Supposed`, `Asked`, or `Reported`).
- `validate` must refuse `confidence > 100`.
- A decision test on whether `read_turn` for English reads `read` or `read_direct`.
- A round-trip test that swapping buyer and seller changes the meaning (the `Buy` and `Sell` roles).

## C. `lg/p01-runner` (base `ce303c6`, head `2f3acb5`, worktree `E:\Git\uknown-lingua-wt\p01`, packet P01.md)

Verdict for C: PASS by reading. No defect that blocks. Notes C-1 and C-2 are low.

Method and limits: read the branch diff, the base runner and analyzer, `gate.ps1`, the two new test files and `turn-trace.py`, against P01.md. The two Python test files were run once before the owner's rule arrived: `test_dialogue_campaign.py` 16 tests OK, `test_turn_trace.py` 8 tests OK. Not run again. The "would the tests still pass without the detection" check is reasoned from the code, not run. The real-engine sample (P01 item 4) was not re-run; I read the saved files.

### C.1 Checks
- **Archive and format unchanged.** `scripts/dialogue-campaign.py` and `scripts/analyze-dialogue-campaign.py` are identical to `ce303c6` (`git diff` empty). The 1,000-session shape, manifest format, trace digests and output format are untouched, so an archive written by the old runner compares as before. No old archive exists in `E:\uknown-lingua-evidence\campaign\` (empty), so none was compared.
- **Detections (P01 item 2).** All seven already exist in base; the branch adds tests only, which is what the packet asks for.
  - Missing decision trace: `dialogue-campaign.py:216-218`.
  - Missing grammar trace: `:217`, `:219-221`.
  - Refused input: `:203-206`.
  - Early exit, death mid-turn, frame without `done`: `:151-152` raises `incomplete`; `:254` catches it.
  - Hang past timeout: `:243-251` (Timer and kill), `:266-267` (message).
  - Manifest changed after the archive: `analyze-dialogue-campaign.py:48-51` (`read_run`), and `dialogue-campaign.py:302-304` for adaptive replay.
- **Would the tests still pass without each detection (reasoned, not run).**
  - Remove `:218`: `test_missing_decision_trace_is_counted` fails (expects 1).
  - Remove `:219-221`: `test_missing_grammar_trace_is_counted` fails.
  - Remove `:203-206`: `test_refused_input_is_counted` and `test_refused_session_makes_the_run_fail` fail.
  - Remove `:151-152`: the early-exit, dies-mid-turn and missing-`done` tests all fail.
  - Remove `:250-251`: the hang test fails, but only after about 60 s (the fake sleeps 60 s).
  - Remove `analyze:50-51`: `test_archive_written_for_another_manifest_is_rejected` fails.
  - Remove `dialogue-campaign:303-304`: `test_adaptive_replay_rejects_a_changed_manifest` fails.
  - Each counter test checks one count, but the no-decision fake keeps the other `why` rows, so it tells "reply missing" apart from "no `why` at all".
- **`turn-trace.py` (P01 item 3).** The 18 fields in `WHY_FIELDS` match the packet. Options `--digest`, `--no-why`, `--table`, `--timeout`, `--file`, repeatable `--say` and `--setup` are present. Standard library only. A missing field is `None` (`value()` uses `or None`, `why_fields`). The engine is killed after a total session timeout (`trace`, the Timer and `kill_expired`). The generator ends on `EngineError` (`read_frame`, `trace`). The four tests the packet names exist (`normal`, `silent`, `missing`, `dead engine`), plus hang, refuse, digest and table.
- **`gate.ps1 -Base` (P01 item 1).** Added to the parameters and the header (lines 6-7). The check sits after `$mode` (lines 361-365), so `-Full -Base` is bad use (exit 2), and an unknown or empty ref is exit 2 before any build. `Get-ChangedPaths` uses `"$Base...HEAD"` (lines 66-67).
- **Digest equality (P01 item 4, read only).** `E:\uknown-lingua-evidence\inventory\p01-sample.txt` and `p01-sample-nowhy.txt` have identical digest lines: initial tick 5220003, world hash c4ec30862ba436f0, town hash 04a6a650e07b1bcc; final tick 5220009, town hash 928a72e8ebdaccc2.

### C.2 Notes
- **C-1 (low).** Without `-Base`, an unresolved `main` is not bad use. `Get-ChangedPaths` throws (line 67), the catch at lines 391-393 records it, and the gate exits 1 (lines 395-397). P01 item 1 says an unresolved ref is bad use, exit 2. Validate the default the same way, or document exit 1.
- **C-2 (low, evidence gap).** `E:\uknown-lingua-evidence\p01-scratch\gate-checks.out` covers unknown and empty refs, `-Full -Base`, and `-Base HEAD`. `HEAD` gives an empty committed list, so the non-empty changed-path case was not exercised. P01.md's example range `main...lingua-graph` cannot pass, because the check is `^{commit}` and the header says "a commit, branch or tag". The example is wrong, not the code. Check the non-empty case with a real ref, for example `ce303c6`.
- **C-3 (note).** `turn-trace.py` applies `--timeout` to the whole session, not to each frame. The packet's wording allows this; the help text says so.

## B. Inventory `E:\uknown-lingua-evidence\inventory\P02-language.md` (checked against `E:\Git\uknown-lingua-wt\baseline`, commit 2b3624b)

Verdict for B: the central claims hold. `LanguagePort::read` has no production caller: its only callers are test code (`crates/lingua/src/english/port.rs:271`, `:278`, inside `#[cfg(test)]` from line 238) and the default `read_direct` (`plan/mod.rs:77`), which the English adapter overrides. Town reads through `read_direct` (via `direct_question`) and three direct calls. The §4 map and the §7 caps are right in substance. Many line numbers are wrong, several in the headline sections and in §9. The author's warning about bulk correction is justified. The file was not edited.

About 110 references were checked: all of §4 (about 15), all of §7 (about 20 rows), all five §9 changes, and the §0 and §1 call sites. No crate differs between baseline and the branch base, so line numbers are shared.

### B.1 Wrong references (claimed → actual)
- §0, §1: `E/speech.rs:253` (the `read_direct` call and "wrapped by") → `english/speech.rs:255`; `direct_question` is at 252-254.
- §0, §1: `E/speech.rs:260` (gaps tested only for emptiness) → `english/speech.rs:258`.
- §1: `E/speech.rs:257-263` (conditions) → 256-262.
- §1 step 3: `interpret.rs:661-663` (no form → `Competing` and `fragment()`) → `T/speech/interpret.rs:657-660`. Lines 661-663 are the `Form::Memory` branch.
- §1 step 1: `speech.rs:274-330` → the direct-question binders are at 269-330 (`plain_direct_question` 269, `bind_direct_question` 282).
- §2: `analyze.rs:346-362` (`Det::My`, owner Speaker) → `analyze.rs:418` (`"my" => (Det::My, Arg::Speaker)`). 344-364 are personal pronouns.
- §2: comment `adapt.rs:202` → `adapt.rs:206-207`.
- §3: `joined.rs:80,408` → the file is `english/constructions/joined.rs`. The line numbers are right.
- §4: "one word" for the prefix table → two-word entries exist (`of course`, `all right`, `analyze.rs:1847`).
- §4: `analyze.rs:1880-1888` → 1878-1887 (the Accept+Promise collapse is 1881-1887).
- §4: `E/segment.rs:640` lists yes/no → "no" is at 640, "yes" at 642.
- §4: `D/examples.tsv` lines 105,247,249,253,517 → row 247 is "Yes, I would love to."; "Yes, of course." is 249. The other rows are right.
- §6, §9.5: `analyze.rs:754` (catch-all `c.place`) → `analyze.rs:742` (`_ => c.place = arg`).
- §6: MCL roles `M/mod.rs:109-126` → `mcl/mod.rs:127-140` (enum `Role` 127-132, `ALL` 136-140). Lines 109-126 are `Certainty` and `Source`.
- §6: "from → patient if person else place" → the code also requires `!movement` (`analyze.rs:729`).
- §7: MAX_NODES, MAX_DEPTH, MAX_NAMES at `M/mod.rs:37-41` → `mcl/mod.rs:59, 61, 63`; `NodeId(u8)` at 199.
- §7: `M/mod.rs:188` (And/Or arity) → the `arity` function is 188; the And|Or arm is 191.
- §7: `MAX_TURNS 64 at composition.rs:437,476` → 437 (const) and 454 (use). There is no line 476.
- §7: "RESULTS 4096 at chart.rs:9-13" → the constant is `MAX_EXPECTATIONS` (chart.rs:13).
- §7: "Depth 2 nesting: `analyze.rs:analyze_lines` DEPTH" → `english/read.rs:583` (`analyze_lines`); DEPTH is at read.rs:590-597, checked at 592. This is in `read.rs`, not `analyze.rs`.
- §7: "MAX_WORDS 24 content words" → only `graph` uses `content_words` (graph/mod.rs:139, 183, 221, 316). `composition.rs:439` and `:652`, and `dialogue.rs:445, 493, 525`, compare total word count with `MAX_WORDS + 1` or `MAX_WORDS`. §1's "longer than 25 words" is right.
- §7: `Gap::Conversion port.rs:65` → 65-66 (the check is at 65).
- §8: `Language (plan/mod.rs:94)` → `plan/mod.rs:98`.
- §8: `T/speech.rs:6753` → 6753 is a `use` line; the impl is at 6756.
- §8: `Readings.candidates/gaps … speech.rs:254-263` → 255-262.
- §9.3: `T/answers/recall.rs:441-443` → the match is at 443-444 and applies only when the event is `Buy`.

### B.2 Checked and correct (sample)
`english/analyze.rs` 1824, 1844-1848, 1891-1894, 1521-1527, 1642, 2135, 2141, 2208 (`analyze` is at 2208), 2305-2306, 386-389, 382, 418, 1129, 139, 684-688, 800-812; `dialogue.rs` 195, 253, 440, 514; `turns.txt` 8, 78, 207-210, 247, 708-713; `classes.tsv:41`; `moves.rs` 500, 513; `read.rs` 429, 432, 436, 441, 459, 464, 488, 497, 505, 583; `interpret.rs` 530, 535, 540, 550, 552-566, 569, 593-594, 622, 635, 648, 662, 671, 699, 1009, 1032, 1034; `reply.rs` 867, 880, 1482, 1486, 1498, 1503, 2878; `T/speech.rs` 747, 2334-2356, 2619, 2699; `app-game/src/game.rs:307`; `app-headless/src/main.rs:285`; `port.rs` 65-66, 69, 77, 83, 90, 130, 154; `adapt.rs` 105-111, 167, 196-215, 212, 422-426, 565, 575, 768-786; `lexicon.rs:115`; `recall.rs` 781, 787; `T/answers/recall.rs` 443-444; `mcl/mod.rs` 175, 185, 224; `valid.rs` 34-50, 92, 107-113, 134-139; `frames.rs` 262, 1120, 1122; `frame/b2.rs` 199, 205, 218; `roles.rs` 175, 313-325, 329-337; `entry.rs:401`; `complex.txt` 11-13 (Request is 12-13), 28-29; `grammar.txt:140`; `english/mod.rs` 704-706 (`realize_many`, `take(3)`); `chart.rs` 9, 11, 13, 15, 423, 467; `spec.rs` 7, 9; `segment.rs` 1066, 1088, 1096; `sequence.rs` 22, 397; `plan.rs:288` (`EchoLanguage`); `plan/mod.rs:66` (`LanguagePort`); `constructions/joined.rs` 80, 408; the §4 coverage rows (446, 453, 456, 462, 587, 594); `checklist.rs:170`; `b2c1.rs` 313, 323, 324; `graph/tests.rs:195`; `graph/complete.rs` 33, 187.

### B.3 Not checked
- §1 step bodies beyond the cited lines; §2 claim that `Ent::Thing(u32)` is never produced; §3 "controller set in exactly two places" (only the two cited sites were read).
- §5 table rows other than `lexicon.rs:495`; `order.rs:334`, `frame.rs:341`, `realize.rs:294` exist but their use was not read.
- `recall.rs:1329-1337` pins; `wording.rs:107,135` (exist, use not read); `E/moves.rs` bodies; `Analysis`/`Reading` internals (`mod.rs:609`, `:630`).
- The legend "Event rows" list in §6; `docs/chat-english-baseline.tsv` (the author also left it unchecked).

### B.4 Meaning-level notes (not line errors)
- §1 step 1 says `read_direct` gives "no gap, so decline and no-reading are indistinguishable". That is the root of A-9.
- §4 says `graph/complete.rs:33` refuses "yes/no/yeah/nope"; the list also has bye, goodbye, okay, ok and deal.
- §6 `from` and `with` rules: confirmed, apart from the `!movement` condition above.

## Summary for the coordinator
- A (`lg/p05-contracts`): compile PASS by reading (nothing fails to compile); behaviour BLOCK on A-1 (`only()` ignores gaps), A-2 (conditional passes `can_act` on the default path), A-3 (question-form Offer, Request, Clarify pass `can_act`). A-4 to A-9 are notes.
- C (`lg/p01-runner`): PASS by reading; C-1 and C-2 low.
- B: central claims hold; the wrong line references are listed in B.1 (about 30). The file was not edited.
