# R4 refactor batch — plan for 4 Sonnet (medium) workers, code only, compile and test at the end

## Context

The outside review R4 (`E:\Git\uknown-lingua\refactor_batch\`, excluded from Git) holds 48 task cards: K40 (start), K41 (final check) and 46 work cards. The owner wants the whole queue done by **four Sonnet workers at medium effort**. Each worker works in **its own thread made of batches**. A batch closes one topic completely, with its write set, anchors, contract and acceptance tests given up front, so the worker does not have to navigate the project. **Nothing is compiled or tested until the end** (the same mode as decision 300). The lead (K) then runs K41: one build and test window, a fix loop and the documentation.

Facts checked for this plan (2026-12-20):
- HEAD `f97be66b` on `main`. A second worktree `E:/Git/uknown-lingua-cleanup` (branch `cleanup/docs`) exists and is left alone.
- **Uncommitted FLOW-2 work (11 files) is frozen.** No lane writes these files and the lead never stages them: `crates/lingua/src/english/analyze/sentences.rs`, `english/constructions/intro_tests.rs`, `english/entry.rs`, `english/entry/rows_b.rs`, `english/worldread.rs`, `crates/town/src/answers/visitor.rs`, `answers/visitor_tests.rs`, `town/src/player_facts.rs`, `town/src/speech/tests/opening.rs`, `crates/worldgraph/tests/packs.rs`, `world/packs/core/en/words.txt`.
- Decision 300 covered the previous batch of 72 cards and is closed. For R4 the owner ordered the same mode again, which becomes decision 308 (K40).
- Current sizes: `town/src/reply.rs` 2574 lines (the export had 2472, so the card's line numbers have drifted), `app-game/src/qa_tests.rs` 939, `town/src/answers/frames_q.rs` 599 (no room left), `scripts/rules.py` 488, `scripts/gate.ps1` 518.
- The rules CLI today has `list`, `context`, `add`, `sync` and `check` (`scripts/rules.py:431–446`). Extension point: `crates/town/src/motive/candidates.rs:58–117`, with `Source = fn(&mut Life, &Gather, &mut Ctx, &mut Vec<Candidate>)`, generated `rules/index.rs` and `append()` as the single id-giver.

## Operating rules (apply to every worker; the lead copies them into RULES.md)

1. **One checkout, `main`, no worktrees.** Read-only git only (`status`, `diff`, `log`, `show`, `blame`, `ls-files`). No add, commit, stash, reset, restore, checkout, rebase, merge, push or clean. The lead commits by path after reviewing each batch.
2. **Code only.** No cargo, rustc, clippy, pwsh test scripts or Python tests. Allowed: CodeGraph MCP (`codegraph_explore`, `projectPath` = `E:\Git\uknown-lingua`), `rtk proxy python -I -B refactor_batch/nav.py task|check|context|find|moved <ID>` (read-only), targeted Read/Grep. Every status is `PATCHED_PENDING_VALIDATION`, `ALREADY_FIXED` (shown by code reading with an anchor) or `BLOCKED`.
3. **Write only the batch's write set.** New files only in the folders it names. A `mod` line goes only into a file the write set names. Never: `Cargo.toml`, `Cargo.lock`, `golden/*`, recorded hashes or digests, `docs/*`, `LOG.md`, `AGENTS.md`, the 11 frozen files. Wording meant for the docs goes in the report.
4. **600 lines.** A new file stays at or under 600 lines. A file already over 600 must not grow, except for `reply.rs`, which only shrinks. `frames_q.rs` (599) gets room by moving its tests out first.
5. **Determinism in core crates.** No floats, no hash-map iteration order, no clock, threads, files or network. Random draws stay pure and keep their order. `unsafe` only in `platform-win32`.
6. **Method per card.** (a) `nav.py check <ID> --repo .`: on DRIFT, find the place by symbol through CodeGraph. (b) Read the hypothesis path and decide whether it holds, citing callers. (c) Write the test that would fail on the old code and say why in the report. (d) Fix the cause, never an expected value. (e) Refactor cards change no behaviour. (f) Save `git diff -- <files of the card>` to `E:\uknown-lingua-evidence\refactor-r4\logs\<ID>\diff.patch`.
7. **Report** to `E:\uknown-lingua-evidence\refactor-r4\reports\lane-<n>.md`, appended per batch, at most 150 words per card: `ID · STATUS · files · test written (name, what fails on old code) · deviations from the batch · interface changes · golden or hash moves expected · doc wording for K · risks`. No questions back. When a card is blocked, the worker names the blocker and goes on with the rest of the batch.
8. English in code, comments, test names and game text. Non-public repositories are never named.

## Shared contracts (fixed by the lead now; lanes code against them in parallel)

**C-RULE v2: motive extension contract** (lane 3 implements in Rust, lane 1 renders it in the generator)
```rust
// crates/town/src/motive/extension.rs (new, lane 3)
pub(crate) const RULE_CONTRACT: u32 = 2;
pub(crate) struct RuleView<'a> {            // shared references only
    pub who: PersonId, pub me: &'a Stand, pub near: &'a [(i32, PersonId)],
    pub working: bool, pub variants: bool,
    pub earlier: &'a [Candidate],           // what the 8 built-in sources emitted
    pub life: &'a Life,                     // read-only
    pub sim: &'a Sim,                       // or whatever Ctx can lend immutably; deviation goes in the report
}
pub(crate) struct Emitter<'a> { out: &'a mut Vec<Candidate> }   // private field
impl Emitter<'_> { pub(crate) fn emit(&mut self, c: Candidate) -> u16 /* via append() */ }
pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);
pub(crate) struct Rule { pub id: &'static str, pub enabled: bool, pub source: RuleSource }
pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>);
```
Generated files (rendered by `rules.py`, never written by hand): `rules/<id>/mod.rs` holds `pub(super) const ID: &str = "<id>";` and `pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>)`. `rules/index.rs` holds `pub(super) const RULES: [Rule; N]` with `id: "<manifest id>"`, plus `pub(super) const MODULE_IDS: [&str; N] = [<mod>::ID, …]`. `rules.py` has `CONTRACT_VERSION = 2` and writes it into index.rs as `pub(super) const CONTRACT: u32 = 2;`. A Rust test asserts `CONTRACT == RULE_CONTRACT` and `RULES[i].id == MODULE_IDS[i]`. The 8 built-in `SOURCES` keep their mutating signature; only generated rules use v2.

**C-OUT: room for a recipe's outputs** (lane 3 writes it, lane 2 calls it)
`impl Living { pub(crate) fn room_for_outputs(&self, world: &World, tavern: PlaceId, seller: PersonId, outputs: &[(Kind, u16)]) -> bool }`. It is pure, and the executor in `living/work.rs` uses the same function, so the answer and the action cannot diverge.

**C-WAIT: end of a wait** (lane 4, inside `dialogs/scenario.rs`)
`pub(crate) fn wait_end(now: GameTime, w: &Wait) -> Result<GameTime, WaitError>` with checked mul/add, used by the parser, the scenario lab and ChatLab.

**C-SHIFT:** `chat_script::Cmd::shifted(&self, base: GameTime) -> Option<GameTime>` (checked). Its caller in `save/cli.rs` handles `None` as a readable error.

**Exit codes of `line_gate.py`:** 0 = ok or report-only, 1 = over the limit (strict), 2 = BLOCKED or tool error (always passed on by `gate.ps1`, even in report-only mode).

## Sync points (the lead releases the dependent batch only after integrating the first one)

| SP | First | Then | Why |
|---|---|---|---|
| SP1 | 3.3 (C-OUT) | 2.9 | the cook's answer calls `room_for_outputs` |
| SP2 | 1.4 + 3.4 | lead runs `rules.py sync` once | index.rs re-rendered with v2 |
| SP3 | 1.5, 2.10, 3.6, 4.8 | 1.8 | data split after the code splits and validators |
| SP4 | 2.3 | 4.5 | /why tests depend on the refusal contract of L41 |
| SP5 | 3.5 | 3.7 | add-on tests use the trade projection |

---

## Lane 1 — Tooling, gates and the extension CLI (12 cards + the CLI goal)

**1.1 Line gate honest about Git conflicts — T43**
- Write: `scripts/line_gate.py`, `scripts/test_line_gate.py`.
- Anchors: the index reader that drops `_stage` and keeps the last stage per path (`line_gate.py:108–154`, by symbol); the tests at `test_line_gate.py:97–110,161–176`; `refactor_batch/proof/probe_v4.py` (T43 case: stages of 1, 601 and 2 lines give exit 0).
- Do: in `--source index`, any path with stage ≠ 0 → `BLOCKED: unresolved conflict <path> (stages 1,2,3)` and exit 2. In `--source worktree`, read `git ls-files -u -z` and report unmerged paths as BLOCKED (exit 2). The policy goes into the module docstring. `--source <rev>` never looks at the index. Read errors give exit 2 in every mode.
- Tests: stages 1/2/3, add/add (2+3), modify/delete (1+2), resolved index (only 0) passes, plain deletion, UTF-16 and CRLF still handled, report mode still gives 2 on a tool error.

**1.2 Gate report integrity and path union — T41, T42**
- Write: `scripts/gate.ps1`, `scripts/gate-plan.ps1`, `scripts/test-gate-artifacts.ps1`, `scripts/test-gate-paths.ps1`.
- Read: `gate.ps1:67–72,99–130,181–267`, `compare-gate.py:27–62`, `check-talk.py:38–39`, `trace-compare.py:36–50`.
- T41: separate stderr from the JSON stream. An unparsable line → a named problem that fails the run (not `Odd`). Compare each binary's libtest summary (`N passed; M failed; K ignored`) with the test rows received. A legal zero is allowed when the summary says 0. Keep "execution failed" apart from "evidence incomplete". The guarantee (integrity of the received stream; a whole lost artifact is caught only by the expected-target list) goes in a comment.
- T42: `@(ConvertFrom-DiffZ …) + @(ConvertFrom-PorcelainZ …)`, normalised and deduplicated after the union. Map helper modules to their real tests (`check_talk_graph.py` → `test_check_talk.py`, `test_check_talk_run.py`; `trace_compare_mcl.py` → its tests). Golden-only and `docs/ui-baseline` changes select the compiled tests that read them. Anything unassigned prints `UNMAPPED: <path>`. `gate.ps1` passes on exit 2 from line_gate.
- Tests: two artifacts with the second object cut; two exit-0 processes, the second claiming 2 passes and sending 1 row; a valid zero-test binary; ignored tests; both concurrency modes. Path union with 0, 1 and many paths per side, duplicates, spaces, renames, plus the case `crates/town/src/features.rs` committed and `scripts/check_talk_graph.py` local.

**1.3 Rules CLI tells the truth — A41, A42 (Python half)**
- Write: `scripts/rules.py`, and new `scripts/rules_kit/*.py` if needed to stay under 600 (`rules.py` stays the entry point; it adds its own folder to `sys.path` because `-I` drops it). Also `scripts/test_rules.py`, and new `scripts/test_rules_cli.py`.
- Read: `rules.py:180–189,245–320,395–428,448–466`, `candidates.rs` `SOURCES`, `motive/tests/registry.rs:117–159`, `proof/probe_v4.py` (A41, A42).
- Do: one `analyze()` result used by `check`, `context` and `list`. `requested_profile` (manifests) is kept apart from `index_profile` (parsed from the generated index.rs), with `status: current|stale|unknown` and `evidence: "source-text"`, never a claim about the binary. Built-ins point to the real file `crates/town/src/motive/tests/registry.rs`, the test function names found there, and a cargo filter that matches them. A new rule gets `planned: true` paths. On error the output is still JSON, `{"ok":false,"problems":[…]}`, with exit 1. Id check under C-RULE v2: textual comparison of the generated `ID` line with the manifest, and the report names the authority, `rust test motive::tests::registry::generated_rule_ids_match_their_modules`. No Rust parser beyond the two fixed generated lines.
- Tests: each of the 8 built-ins, a new rule, a disabled rule, an enabled rule, a stale index (manifest-only change), a broken manifest. Every built-in filter matches at least one test name. `list`, `context` and `check` change nothing (the test compares a tree hash before and after).

**1.4 Extension CLI for agents (primary goal; A43 template part)**
- Write: the same files as 1.3.
- Commands (JSON by default, `--text` for people, read-only unless marked):
  - `contract`: version 2, the Rust signatures of C-RULE v2, contract file paths (`motive/extension.rs`, `candidates.rs`), the ranking anchor (`motive/rank.rs`), the privacy guarantees.
  - `new <id> [--after X] [--dry-run]` (writes; `add` stays as an alias): renders the v2 `mod.rs`, manifest and tests.
  - `register [--check]` (writes unless `--check`; `sync` stays as an alias): renders `index.rs` with `RULES`, `MODULE_IDS` and `CONTRACT`.
  - `deps <id>`: resolved run order, predecessors, cycle diagnostics.
  - `tests <id>`: existing test files and filters (verified to exist), or the planned ones.
  - `validate [<id>]`: manifest, ids, index freshness, wiring and contract version, plus the cargo commands for K. It runs no cargo.
  - `context <id>`: a one-shot bundle with the contract, the files to create or edit, tests, deps and validation commands, so an agent needs no other navigation.
- Tests in `test_rules_cli.py`, one temporary layout per command (the pattern of `test_rules.py:64–89`). `--help` documents each command. The report gives a ≤10-line usage block for the AGENTS.md note.

**1.5 One validation entry for K — T44**
- Write: `scripts/validate-refactor.ps1`.
- Read: `gate.ps1:85–105,270–277`, `validate-refactor.ps1:77–136`, `test_recovery.py:322–332`.
- Do: before generation and before compiling, `python -I -B scripts/rules.py validate` (no automatic sync). Then the whole Python discovery (`-m unittest discover -s scripts -p "test_*.py"`), separate runs of `test-gate-artifacts.ps1`, `test-gate-paths.ps1` and `test-gate-v4.ps1`, `test-worker-checkout` kept, and `UKNOWN_TEST_BIN` = the release folder with `uknown-headless.exe` and `trace.exe`. A test skipped for lack of a binary is listed as skipped. The line report prints its exit code, the files and the difference from `-Base`. Each step logs to its own file with its exit code.

**1.6 Source-rule tests that survive moves — U45, A44**
- Write: `crates/pane/src/widgets/tests.rs`, `crates/pane/src/tests.rs`, new `crates/pane/src/source_rules.rs` (test-only shared list, with a `#[cfg(test)] mod` line in `crates/pane/src/lib.rs`); `crates/town/src/pin_heard.rs`; the HeardSpeech text test in `crates/town/src/admit.rs`; `crates/lingua/src/inventory_tests.rs`; the source-check test in `crates/app-game/src/stage6.rs`.
- U45: one list of allowed sources and rules, a recursive walk (including `widgets/text/`), and production declarations after the first `cfg(test)` are also checked. Where text can't be split reliably, require tests to sit after the production code or in their own file. All 74 cases are kept.
- A44: replace indentation-exact text reads (347 entries, 120 TSV rows) with typed or token reads. Expected results stay independent. An exhaustive destructuring pattern (no `..`) forces review of each new field. No lingua→town dependency, no file access outside tests. The report names the perturbations K should try (moved entry, changed entry, extra field).

**1.7 Lingua tests that check what they claim — L42, L43**
- Write: `crates/lingua/src/english/attach_tests.rs`, `crates/lingua/src/english/graph/tests.rs`.
- L42: for every accepted reading find the Buy event (also under an operator), require exactly one `Amount` of the expected type and value, the right Theme and a valid message. Cover "on 3 coins", a conflict, and a control without the rule. `money` without a number invents no price. Keep the older-analysis path apart from the graph path (`attach.rs:119–159,239–248`, `turns/links.rs:163–179`).
- L43: keep source spans (`plan/turn.rs:100–101`), require a Greet covering the second clause or a documented merge spanning both. Cases with a name and with "Hello" alone. "Nice to meet you. I buy the": error placed in the second clause. No parser change.

**1.8 Line limit for data and fixtures — A45 (after SP3)**
- Write: `world/packs/core/concepts/{20-people,30-items,80-activities}.txt` and the new split files next to them; `crates/lingua/data/intents.txt` and its loaders (`english/intents.rs:32`, `english/graph/inventory.rs:15`); `languages/en/turns.txt` and `english/dialogue.rs:260`; `crates/worldgraph/tests/golden/{describe,roundtrip}.tsv`, `tests/golden.rs`, `examples/golden_dump.rs`; `crates/worldgraph/src/source.rs`, `build.rs`.
- Excluded: `en/words.txt` (frozen), `meanings.txt` and `hints.txt` (only if the loader accepts parts without change; otherwise BLOCKED with the reason), `golden/*.txt` (proposal only), `docs/*` and `LOG.md` (a split proposal for K), Cargo.lock files (never).
- Step 0: explain the five growths in `proof/limit_v4.txt`. Then for each set: prove the loader order (`source.rs:415–425`, `build.rs:34–50`). Split only on section boundaries, with names that sort into the same place. Separators, headers, order and line diagnostics stay the same. Write a test that compares the joined stream before and after (or the generated tables and ids).

## Lane 2 — Conversation: speech, answers, reply, chain (12 cards)

**2.1 A refused long line never comes back — D41**
- Write: `crates/town/src/speech/{engage,route,waiting,planning}.rs`, new `speech/long_line_tests.rs` (mod line in `speech.rs`), `answers/frames_q.rs`, plus new `answers/frames_q_tests.rs` (move the existing tests out first to make room).
- Anchors: `engage.rs:215–258`, `frames_q.rs:121–158,415`, `lingua english/turns/parts.rs:225–232`, `interpret.rs:588–595`.
- Do: when the port refused the turn (over 24 words: `Gap::Unsupported` + `truncated`), `frames_q::from_text` is not tried on the raw text. Use a private enum to tell over-limit from not-understood from search-exhausted. No second tokenizer: use the reading's flag.
- Tests: "Who bakes here?" still answered; "Who bakes here" + 22×"bread" + "?" gives no `Pending.work`, no effect, no learning; the 24-word boundary; a variant without worldgraph.

**2.2 Reach checked the way delivery hears — D42, D44**
- Write: `speech/{reach,waiting,learning}.rs`, `speech/learning_order_tests.rs`, `speech/hearing_tests.rs`, `speech/tests/settlement.rs`, new `speech/tests/partial_path.rs`. Read: `route.rs:53–94,305–335`, `delivery.rs:47–99`, `repair.rs:34–68`, `quote.rs:9–16`, `settle.rs:78–115` (edit only on proof).
- D42: one pure `reaches(speaker, addressee, mode)` in `reach.rs` that uses the same mode and topology as route and delivery. The guess check in `waiting.rs` uses it; route is not run twice.
- Tests (D42): "Fancy some bread?", the guest walks away in the same room, returns and says "yes" → `OutOfRange`, no new hypothesis, no change of commitments. Boundaries 1/2, 6/7, 12/13/14, a wall, the original hearing mode.
- D44: the real path text → Delivery → Pending → settlement with fixed seeds and ids, recording the words each NPC got. "Five bags." with the number or unit lost leaves two open roles, and when complete it gives Which. TakeMeat, Lend and Promise with a lost condition create no order, debt or promise. A control with clean consent reaches the effect. If the planner blocks, the first blocker is recorded and no rule changes.

**2.3 Language refusal reaches the NPC's answer — L41**
- Write: `crates/lingua/src/plan/{mod,listener,contract_tests}.rs`, `crates/lingua/src/english/compat.rs`, `town/src/speech/route.rs`, `speech/interpret/select.rs`, `speech/tests/language.rs`.
- Do: town calls `read_for_listener`. A declined reading carries an explicit refusal that tells "declined" from "pass to another reader", and no English analysis is glued on. The English adapter gives its analysis through `compat`. `dyn LanguagePort` stays. Nothing is read twice. List the remaining `read_listener` callers through CodeGraph. Remove the bridge test in `contract_tests.rs:149–174` only once the last caller has moved. The exact signature change goes under "interface changes" in the report.
- Tests: with the test adapter of `language.rs:335`: decline with a gap → no English effect; English still reacts; a second listener gets no leaked reading; adapter call counts; `read_direct` and `composition::parses`.

**2.4 The inn does not sell a private loaf; denial restated only when plain past — D43, D45**
- Write: `town/src/reply.rs` (only call sites), new `reply/stock_claim.rs` (mod line in `reply.rs`), new `reply/stock_claim_tests.rs`, `reply/reaction.rs`, `reply/denial_reply_tests.rs`.
- D43: a claim about the inn's stock counts only lots that `sale_lots` or visibility allows (a counter, or an open container held for sale). Contents of a closed private chest never count. Pricing still checks the concrete lot. Bystander knowledge does not change (a note for K and the brief).
- D45: `is_plain_theft_denial` also reads the frame: past simple only, with no modal, aspect or future. Cases: "I did not steal it." (restated "earlier"), "I will not steal it.", "I cannot steal it.", "I do not steal it.", a built `Content` with `Time::None` and a future frame. The case without a frame is kept.
- Tests per card filters: `s5_a_statement_of_need`, `a_private_closed_chest`, `a_quote_cannot_follow`, `denial`, `denied_theft`.

**2.5 An ambiguous product is resolved before choosing an activity — W44**
- Write: `answers/frames_q.rs`, `answers/frames_q_tests.rs`.
- Do: `act_making` (`frames_q.rs:75–109`) does not pick the first activity when the product has more than one producer. It gives a safe general answer. Explicit activities and the Who and Origin rules are kept. `bread_act` (`:378–380`) is ambiguity-aware.
- Tests: two activities with the same output and different needs, plus a third with no recipe; swapping the producers gives the same Message, SpeechPlan and words; the old test at `:554–575` no longer demands a single producer across all packs; no fixed count or requirement that comes only from order.

**2.6 The morning measures a report's age from 06:00 — S43**
- Write: `town/src/timeline.rs`, `town/src/chain.rs`, `chain/shortage.rs`, `chain/tests/path.rs`, `crates/app-game/src/tasks.rs` (call site only), `crates/app-headless/src/main.rs` (call site only). Read `kernel/src/time.rs:125–126`.
- Do: the morning entry receives the real `GameTime`. Deadlines and taxes keep `now.day()`. A future-dated claim keeps today's behaviour, with a test that documents it.
- Tests through the morning entry, not `told_shortage`: 72 h, 72 h + 1 s, the 76 h example; the logged report is told apart from the earlier task and the correction report; both time-step modes.

**2.7 G7 trial through real talk and the leader's morning — S44**
- Write: new `crates/app-headless/src/dialogs/g7_tests.rs`, plus one `#[cfg(test)] mod g7_tests;` line in `dialogs/mod.rs`. Read: `dialogs/mod.rs:48–78`, `play/lab.rs:175–197,284`, `leader_run.rs:101–116`, `town/src/chain.rs:208–229`.
- Do: find the actual clerk for seeds 1 and 2. Compare "I have no bread." with "I have bread." with the leader off and calm, plus a scene out of hearing. Record the utterance id, receiver, words heard, reading status, new Held, evidence, trust, report, decision and board. Add a scene where no hunger measure masks the effect. No thresholds changed, no claims inserted by hand.

**2.8 A delivery is paid once — S45**
- Write: `town/src/chain.rs`, `chain/tests.rs` (helper), `chain/tests/delivery.rs`, `town/src/treasury.rs` and its tests.
- Do: the finished transport is kept apart from the pending payment, and only the payment is retried. If the chain state is saved or hashed, the new field goes into the current layout only (as in decision 307); this is flagged for K.
- Tests through real `Chain::day`: one refused payout, then paid → one `Event::Done`, one source decrement, one target increment, one `WHY_WAGE` payout, nothing in progress afterwards; expiry before payment; a partial delivery; unpaid errands unchanged.

**2.9 The cook's answer at a full counter — W45, answers half (after SP1)**
- Write: `answers/making.rs`.
- Do: use `Living::room_for_outputs` per recipe instead of the whole-list `NoPlace`. Today's report keeps priority. "Could" stays apart from "did". No re-simulation, no ownership change.
- Tests (pattern `living/tests.rs:305–316`): a matching stack, a foreign owner, a consumed product, only the second recipe having room; also `making.rs:239–276`.

**2.10 Finish splitting reply.rs — D46 (pure move)**
- Write: `town/src/reply.rs` and new `reply/*.rs`.
- Order: `reply/mood.rs` (mood and pace), `reply/stock.rs` (stocks and sale execution, next to 2.4's `stock_claim.rs`), `reply/work_needs.rs`, `reply/buy_from_player.rs`. Then whole neighbouring arm groups of `respond_one` go into `reply/respond/*.rs`, each arm as a function returning `Option<…>`, called in the same order. Find places by symbol (`FLOUR_NEIGHBOUR`, `sell_from_place`, `seen_of`, `posted_hands`, `respond_one`), since the line numbers have drifted. Keep the facade and exports, the difference between no answer and a chosen refusal, the priority blocks, and `StockView`/`QuoteView`. Check whether `families.rs` `verdict` has non-test users and report it.
- Done when: every file is ≤600 lines and there is no logic change. The report holds a moved-symbol map (old → new file) for review.

## Lane 3 — Simulation and world data (12 cards)

**3.1 Conversation memory independent of order — S41**
- Write: `town/src/memory.rs`, `memory/records.rs`, `memory/notes.rs`, `memory/tests.rs`.
- Decision (K): order-independent. `first = min`, `last = max`, topic = the topic of the latest-minute record that has one (equal minutes: the last inserted). In-order input behaves as before. If a field is needed, it is persisted and hashed in the current layout only.
- Tests: all 6 permutations of 600 Apple / 620 none / 610 Bread → Bread, 600, 620, 3; the full record; persist and reload after the second entry; transaction directions kept apart.

**3.2 The scheduler hash sees what it will do — S42**
- Write: `town/src/scheduler.rs`, `town/src/state.rs` (layout version only if needed), `town/src/motive_sched_state_tests.rs`.
- Test first: two pending lines that differ only in `need_plan` flour 2 vs 3, with and without a plan → equal `hash_active` (the bug). Fix: explicit field-by-field encoding (no Debug) of plan, motive, evidence and intent, in the current layout. Frozen old paths and the empty queue are unchanged. Note for K41: headless-2/3 saves.

**3.3 Many outputs at a full counter — S46, W45 living half (provides C-OUT)**
- Write: `town/src/living/work.rs`, `living/eating.rs`, `living/tests.rs`, new `living/outputs_tests.rs` (mod line in the living module file).
- Decision (K): every output of one production goes to sale only if all of them fit (a matching stack of the seller or a free slot per new kind), planned before any input is used. Otherwise the recipe does not run. Core recipes (one output) and draw order are unchanged.
- Tests: an isolated Loaf+Stew fixture; a full counter with a stack matching the first and then the second product; reversed product order; one free slot and two new kinds. Check inputs used, ownership and position.

**3.4 Motive extension runtime with the narrow contract — A42 (town half), S47, A43**
- Write: `motive/candidates.rs`, new `motive/extension.rs` (C-RULE v2), `motive/tests/registry.rs`, new `motive/tests/extension.rs`. Not `rules/index.rs` (generated; K re-renders it at SP2).
- Do: `candidates()` builds a `RuleView` after the 8 sources and calls `run_rules(&rules::RULES, …)`. Tests feed a test list through the same `run_rules`. `generated_rule_ids_match_their_modules` checks `CONTRACT == RULE_CONTRACT` and `RULES[i].id == MODULE_IDS[i]`.
- Tests: the strict parity test of the 8 sources (`registry.rs:117–159`) with an empty list; with a test list: a disabled rule is not called, an enabled one is called exactly once, the prefix is unchanged, the new entry's position and id = len, ranking, ties and winner as in `rank.rs:146–156`, repeated runs equal. The report gives a snippet that should fail to compile (clearing `earlier`, touching `Emitter.out`) for K to try.

**3.5 Trade names cannot collide with other legend classes — W42, L45**
- Write: `crates/lingua/src/mcl/codes.rs`, `mcl/gist/{message,nodes}.rs`, `mcl/tests*.rs`, `crates/overmind/src/spell.rs`, `crates/town/src/concepts.rs`, `crates/worldgraph/src/source/game.rs`, `docs/mcl-legend.tsv` (only column 4 of the Baker row, explicitly allowed).
- Do: one projection in `lingua::mcl::codes` used by both codecs. It requires legend class Trade, a matching target and a unique code. Otherwise the trade is a counted Person from the first gap (decision 301), or worldgraph rejects the contradicting declaration as a `Problem`. Word aliases in town stay legal. Core codes and the content of old saves do not change.
- Tests: a u8 reversibility matrix; `trade boar = baker` (not Beast 0); `trade Smith = baker` (not 7); an alias; a case collision; an unknown trade; a valid entry after the gap; the three tests named in L45.

**3.6 Recipe outputs unique; cook and workplace validated as executed — W43, W46**
- Write: `crates/worldgraph/src/recipe.rs`, `source/game.rs`, `tables.rs`, `tests/recipe_lines.rs`, `tests/diagnostics.rs`, `crates/world/src/roster.rs`.
- W43: one uniqueness check for both lists. `wood*1>plank*1,plank*2` → error naming the product, the side and the line. No silent sum. The tool-vs-input check stays. The old test that accepted 255 copies now expects an error, with new cases of 255 and 256 distinct names. The generator still calls the shared parser.
- W46: a second `cook N = bake` is a located `Problem`, not a panic in `tables.rs`. `NON_WORK_PLACES` (Home, Well) is defined in worldgraph, used by its validator and read by `world::roster`, so world → worldgraph stays the direction. `workplace Well = …` is rejected at validation.

**3.7 Trades and recipes with a real add-on pack — W41 (after SP5)**
- Write: `worldgraph/tests/{trades_and_recipes,pack_order}.rs`, new `worldgraph/tests/addon_pack.rs` with its fixture under `crates/worldgraph/tests/fixtures/addon/`; tests in `crates/world/src/{social,roster}.rs`; `crates/town/src/concepts_graph_tests.rs`; the test in `concepts.rs:500–510`.
- Do: tests aware of the active set. Exact prefix checks for core (codes 0–16 and 0–3), extensions at 17 and 4, a missing legend legal per decision 301, `home 6 = ropemaker`. Core-only selection follows `packs.rs:10,309–312` (read only). The report gives K the steps to build the second configuration with the add-on in the real packs folder, in a separate target.

## Lane 4 — Apps, platform and grammar (12 cards)

**4.1 Memory export keeps foreign files — H41**
- Write: `crates/app-headless/src/chatlab/session/memexport.rs` and its tests.
- Do: new names are reserved without replacing foreign files. A missing index is told apart from an unreadable one. The last complete index and the retry/cleanup list are kept until the operation ends. Only confirmed own files are deleted. No sweep of `*.mem`.
- Tests: resume the `:98` case after removing the cause; a taken name with foreign content; an unreadable index; a delete error; /undo, /reset and /seed kept.

**4.2 A save is published whole even without hard links — H42**
- Write: `crates/app-headless/src/save/publish.rs`, `save/tests/guards.rs`, new `save/tests/publish.rs` (mod line in the `save/tests` module file).
- Do: a narrow injectable `trait Link { fn link(&self, from: &Path, to: &Path) -> io::Result<()> }`, with the real hard-link implementation. `Unsupported` → an explicit `NoSafePublish` error. No plain rename, and no target created before its content exists.
- Tests: forced unsupported, access denied, failure before publishing. A read at the moment of publishing sees no target or a complete Save that decodes and resumes. A foreign target stays untouched.

**4.3 Script lines exact and overflow-safe — H43, H44 (C-SHIFT)**
- Write: `crates/app-headless/src/chat_script.rs`, `crates/app-headless/src/save/cli.rs` (the `shifted` caller only).
- H43: match the addressee on word boundaries of the original. Compare normalised copies. Tie the longest matching name to the end position in the original.
- H44: guard before multiplying, `checked_add` for both shifts, the whole script validated before the first command, with line numbers kept.
- Tests: `lines_are_read_with_or_without_an_addressee` with 1 and 4 × İ, a multi-word name, `TO`, combining marks, a non-BMP character; `+213503982334601 07:01`, hour `u64::MAX`, `+2 08:30`, a bad second line after a good one (readable error, nothing executed, no file); the two existing time tests kept.

**4.4 A wait's end is computed once and checked — H45 (C-WAIT)**
- Write: `dialogs/scenario.rs`, `chatlab/command.rs`, `chatlab/session/speech.rs`, `dialogs/play/lab.rs`, `chatlab/session/commands.rs`.
- Do: the parser and both labs use `wait_end`. In ChatLab a refusal is an `Err` event, so the log rule in `commands.rs:25–31,70` holds.
- Tests: the boundary of each unit, `/wait 18446744073709551615s`, crossing midnight, `/wait next day`; state, clock and log after a refusal.

**4.5 /why tests tell one candidate from a full choice — H46 (after SP4)**
- Write: `chatlab/session/why_facts.rs` (tests), `chatlab/inspect/tests.rs`.
- Cases: no trace → `none`; one complete turn; a real tie; one candidate with a gap; truncation; an over-limit refused turn → `unspecified`. Confirm the player-only observation (`route.rs:134–153`) first. Check `used_moves` and `observer_moves` and a stable order.

**4.6 Keyboard: the first letter after T; W released by what was pressed — U41, U42**
- Write: `crates/app-game/src/main.rs` (event loop extraction only), new `crates/app-game/src/input_batch.rs` (mod line in `main.rs`), `side/say.rs`, `side/say/letter_tests.rs`; `crates/platform-win32/src/{lib,state,keymap,focus_tests}.rs`.
- U41: a testable `fn apply_batch(...)` used by `run`. Only the character that came from the opening `PressLetter(Talk,'t')` is dropped. No timer.
- U42: release by the key actually delivered as held, whatever the modifiers are at key-up. After a lost focus there is no second Release. No `WindowState` borrow across re-entrant WinAPI calls.
- Tests: `PressLetter(Talk,'t')`, `Press(WalkUp)`, `Char('t')`, `Char('w')` → the draft is exactly `w`; `t` then `ż`; poll boundaries; T and Shift+T; paste; close and reopen; "tt"; AltGr+Z; Enter; Esc. W → AltGr → release W; AltGr+W with no movement; W → focus lost → late key-up; press again. One release per held key.

**4.7 Output files reserved together; the probe never blocks a frame — U43, U44**
- Write: `crates/app-game/src/{main,main_session,journal,journal_tests}.rs`, `probe/{protocol,machine,transport,tests}.rs`.
- U43: check every active output (log, record, chronicle, probe-log) before the first open. Default names check every reservation at each suffix. Path errors are told apart from collisions.
- U44: keep the unsent tail of a reply and its position between polls. Take no new command before the reply is settled. Write readiness is kept apart from `busy`. On quit, "bye" and "end" are finished, or a transport error is reported.
- Tests: three pairs of outputs plus the suffixed version, relative paths; explicit-name conflict leaves content untouched; `b.log` taken and `b-2.log` reserved → `b-3.log`. A test writer giving partial → WouldBlock → ok: poll returns without sleeping, identical bytes, one execution, no extra headless step.

**4.8 Split qa_tests.rs — U46 (pure move)**
- Write: `crates/app-game/src/qa_tests.rs` (facade: shared setup, sizes, tables), new `qa_tests/{keys,waiting,mouse,vocabulary}.rs`.
- Cut by declarations and attributes. Both CSV paths and `live_tests.rs:210–218` are kept. No re-recording. Report the meaning of the two identical `dead_labels` assertions at 960×540; nothing is removed. Every file ≤600 lines, with the 10 tests unchanged.

**4.9 Construction cost cannot overflow — L44**
- Write: `crates/grammar/src/{spec,chart,chart/alternatives}.rs`, `grammar/src/tests/search.rs`.
- Decision (K): the spec penalty stays `u32`. Internal sums use `u64` (in `best_roots` and `alternatives.rs:104–113`, `chart.rs:288–301`). The tie rule for valid data is unchanged.
- Tests: two constructions `seq N`, penalties 4294967295 and 0, one N token with penalty 1 → the 0 one first, for `parse` and `parse_alternatives`; the exact `u32::MAX` sum.

---

## Lead workflow

**K40 (no code, before any agent starts)**
1. `rtk proxy git status --short --branch`, `git rev-parse HEAD`, `git worktree list`. Record the base `f97be66b` and the 11 frozen files.
2. `rtk proxy python -I -B refactor_batch/nav.py check <ID> --repo .` for all 48 cards → MATCH, DRIFT or MISSING into the ledger.
3. Create `E:\uknown-lingua-evidence\refactor-r4\` with `RULES.md` (the operating rules above), `CONTRACTS.md` (the shared contracts), `lane-1.md` … `lane-4.md` (batch texts verbatim from this plan), `ledger.tsv` (`id lane batch status owner files test_evidence blockers commit`), `reports/` and `logs/`.
4. Draft decision 308 for FOUNDATION §4: "R4 batch (2026-12-20): 48 cards, four Sonnet workers in fixed file lanes on `main`, code only; the coordinator commits per batch, compiles and tests once at the end."

**Launch:** four `Agent` calls in one message, `model: sonnet`, `effort: medium`, `run_in_background: true`, no isolation. Prompt: "You are worker N of lane N. Read RULES.md and CONTRACTS.md, then lane-N.md. Do batch N.1 only, write your report, stop." Each later batch goes to the same agent through `SendMessage` (the thread keeps its context).

**After each batch:** review `git diff -- <write set>`: the files are within the set, nothing frozen, the contract is respected, no expected value was edited, determinism is kept. Commit by path with `refactor(r4): <batch> (<IDs>)` + "Not compiled, not tested." + the attribution line. Update the ledger and release the next batch, respecting SP1–SP5. Status reports to the owner say what % is left. At SP2, run `python -I -B scripts/rules.py register` (generation, not a test) and commit index.rs.

## Verification — K41 (one window at the end)

Environment: `CARGO_TARGET_DIR=F:\Build\uknown-lingua\r4\cargo`, `TEMP`/`TMP`=`F:\Build\uknown-lingua\r4\tmp`, logs in `E:\uknown-lingua-evidence\refactor-r4\final\`, heavy commands through `scripts/slot.ps1` (12 of 16 threads), one at a time, every exit code kept.

1. `python -I -B scripts/rules.py validate`, then `check`; `recheck_v3.py`, `probe_v4.py` from `refactor_batch/proof`.
2. `cargo check --workspace --all-targets` → fix loop: the lead triages each error by crate and sends the exact error to the owning lane agent (SendMessage). Repeat until clean.
3. `cargo test --workspace`, then the extra configurations: `-p app-game --features probe`, `-p platform-win32` (with a positive count), `-p grammar --release`, `--manifest-path tools/talk-tui/Cargo.toml`, the second worldgraph configuration of 3.7, the compile-fail snippet of 3.4. Same fix loop. Before and after, compare the test lists per package (`-- --list`) against the baseline `f97be66b`, with special care for reply, speech, answers and qa_tests.
4. `cargo clippy --workspace --all-targets`.
5. `cargo build --release -p app-headless -p app-trace -p app-game`, release size reported (target about 500 KB, last 5.1 MB).
6. `UKNOWN_TEST_BIN=F:\Build\uknown-lingua\r4\cargo\release`; `python -I -B -m unittest discover -s scripts -p "test_*.py" -v`; `pwsh scripts/test-gate-artifacts.ps1`, `test-gate-paths.ps1`, `test-gate-v4.ps1`, `validate-refactor.ps1 -Target … -Logs …`, `gate.ps1 -Full`.
7. `line_gate.py --source worktree --mode migration --base f97be66b` and `--mode strict`; every remaining file over 600 is listed with its reason (lockfiles, goldens, docs).
8. Deterministic replay: `scripts/same_run.ps1 -Old <f97be66b build> -New <HEAD build> -Days 2 -Sequential -ExactState`. Every first difference is explained (expected changes: S42 hash, S41/S45 layout if changed, S46). Save and resume of headless-2/3.
9. Goldens: only if moved, reviewed line by line, re-recorded with `UPDATE_GOLDEN=1` with the reason in the commit.
10. Docs: decision 308 (and any contract decisions: C-RULE v2, C-OUT, refusal), the briefs touched (overmind.md for motive rules and chain, lingua.md for L41 and MCL codes, gameplay.md for keyboard), a short "Adding a motive rule" note in AGENTS.md pointing to `rules.py context <id>`, LOG.md entry. Then the matrix ID → SHA → result → evidence → remaining risk in `final/MATRIX.tsv`, with honest limits (G1/G3/G7/G9 not closed by test counts).
11. Commit, then wait for the owner's word to push (push as ppotepa with the gh token).