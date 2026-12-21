# H2 static compile-risk review: round 8 (aceeee20..d884b684)

Scope: read-only, static (no cargo, no tests, no commits). Symbols checked with CodeGraph and direct reads.

## Findings

No COMPILE or WRONG defect found in the priority set. Nothing below needs a fix before the build.

| file:line | verdict | note |
|---|---|---|
| crates/lingua/src/english/constructions/read/mod.rs:47 | OK | `Number`, `Person` imported once; both exist in `plan` (plan.rs:102, 110). |
| constructions/read/mod.rs:38-40 | OK | `mod distribute_tests;` and `mod tests;` each keep `#[cfg(test)]`; file exists. |
| constructions/read/mod.rs:182-215 (`clause`) | OK | `agreed`/`tries_of` signatures match call sites; `&idx`, `&said` coerce to slices; `Person`/`Number` are Clone. |
| constructions/read/mod.rs:263-300 (`shares_verb`, `own_idx`) | OK | `borrowed_from_parent` (assemble.rs) is `pub fn` on `Segment`; `lent` Vec<usize> via `flatten` on Range is valid. |
| constructions/read/mod.rs:421 (`collective_gap`) | OK | `Ctx.segs` pub; `joined::collective_gap` is `pub(super)` and visible from read. |
| constructions/read/joined.rs:73-75 | OK | `plan::Gap::Unsupported(Range<usize>)` matches plan/mod.rs:55; `Segmentation` imported via super chain. |
| read/lines.rs:129 | OK | `super::constructions` resolves via the glob from read.rs (pre-existing pattern at line 148); `constructions::read` is `pub mod`. |
| read/lines.rs:124-131 (`analyze_lines`) | OK | `Analysis.unsupported: Option<(usize,usize)>` (english/mod.rs:416) matches `span.start, span.end`. |
| frame/conjoined.rs:293-295 | OK | `#[path = "distribute_tests.rs"]` resolves to frame/distribute_tests.rs (file-level declaration, relative to conjoined.rs's directory). |
| frame/direct.rs:246-249 | OK | `seg` bound at direct.rs:240; `borrowed_from_parent` takes `&Segment`; `.flatten()` on Range items is valid. |
| frame/distribute_tests.rs:4 | OK (fragile) | `super::direct::seg_clauses` resolves only through conjoined's glob `use super::*` (which brings `direct`); compiles, but would break if conjoined stops globbing frame. `seg_clauses` is pub(super), `Clause.before/after` pub(super): both visible. |
| segment/assemble.rs:136 | OK | `distribute_subject(c, &mut segments)`: `segments` is `let mut` (rebound at line 135). |
| segment/assemble.rs:172-250 (`distribute_subject`) | OK | `Segment` literal lists all 12 fields plus `..root.clone()` (Clone derived, segment.rs:104); `Ctx.lc`/`brk` private fields reachable from child module; `subject_np` is pub(super). |
| segment/assemble.rs:225-236 (`borrowed_from_parent`) | OK | `Range` in scope via segment.rs `use std::ops::Range` glob; `Link` is Copy, `matches!` on `Link::Coordinate("and")` is valid. |
| segment/assemble.rs:240-248 (`collective_predicate`) | OK | `Segmentation.words` pub; `find_map` closure with `?` returns Option<usize>. |
| segment/assemble.rs:253-255 | OK | `#[path = "distribute_tests.rs"]` resolves to segment/distribute_tests.rs. |
| segment/distribute_tests.rs:1-74 | OK | `Range`, `Link`, `ClauseForm` (Copy), `Segment` (PartialEq/Debug) all reachable via `use super::*`; `assert_eq!(s.words[at], "together")` String vs &str is valid. |
| analyze.rs:34 / analyze/sum_form_tests.rs | OK | `Engine`, `LanguageEngine`, `Referent` (english/mod.rs:342, pub fields), `Concept::Pay/Bread`, `Arg::Thing {concept,..}`, `Content.coins/qty` all exist. |
| g7_tests/full_effect.rs:65-75 (`lost_bounded`) | OK | `Class` is `Copy` (full_effect.rs:21), so `.copied()` and the test's reuse of `lost` compile; `Loss` in scope via the module's `use super::oracle::{Loss, Pair}`. |
| g7_tests/full_effect.rs:141-151 (test) | OK | `Loss::Route` exists; `expect_err` on Result<(),String> is valid. |
| g7_tests.rs:413-418 | OK | `delivered`, `admission` imported at line 23; `Stock::Has` exists (trial.rs:150); `row::first_loss` is pub(super) with `&Obs`; `bread.visitor` is pub. |
| g7_tests.rs:435-437 | OK | `full_effect::Class` and `lost_bounded` are pub(super), visible from g7_tests. |
| g7_tests/row.rs (moved `tsv`/`emit`) | OK | Pure move, format placeholder count unchanged (9 args for 9 `{}`). |
| floor/tests.rs:367-383 | OK | `say`, `ask`, `room`, `t` helpers exist with matching arity; `Floor::deferrals()` (floor.rs:317) returns `&[Deferral]`. |
| limit_tests.rs:215-282 | OK | `assert_ne!(&String, &str)` compiles (String: PartialEq<str>); `read.turns`/`whole.turns` are `Vec<Turn>` (plan/turn.rs:236), which derives PartialEq/Debug. |
| lexicon.rs:142 | OK | Removing `.alt(...)` keeps a valid `const fn` chain. |
| town/src/opportunity_state.rs (whole file, 395 lines) | OK | Checked: `draw_below(u64,u16,u64,u64,u64,u32)->u32` (kernel rng.rs:50), `stream::TALK`, `learn_held` (know/held.rs:53), `Minds::held` (know/memory.rs:136), `Held` fields, `Evidence::Told`, `Stuff` (re-exported by world lib.rs:494), `Activity::Social/Errand`, `Person.trade: String`, `stock_for(&str)`, `Holdings::count/add`, `Hash64` chaining, `CityId: Default`, `Unit::from_percent(u8)`, `Note` (10 fields), `Source::Lacks`, `Ctx` fields, `Board.notes`, `commerce::fixture::town`, `Life.seed: u64`, `Channels` consts/`has`/`with`. |
| town/src/lib.rs:105-109, 249-253, 355, 278 | OK | `mod opportunity_state;` file exists; `Life` has no derive, so new `Opportunities`/`Trades` (both Default) need no more derives; `morning(&mut self, cx: &mut Ctx)` matches `opportunities_day(&mut self, cx: &mut crate::Ctx)`. |
| town/src/commerce.rs:6-60, 110-130 | OK | `Done{op,note,change,told}` (apply.rs:90), `Exchange.done` (society.rs), `Op::Give n:u16`, `Op::Pay n:u32` match the `trade_of` tuple; `Op` is Clone (test clones it); `binary_search_by_key` on PersonId needs Ord (kernel id.rs, not re-checked). |
| town/src/speech/aftermath.rs:111 vs commerce.rs:111 | OK | Two `record_exchange` methods: aftermath's is on `Chat`, commerce's on `Life`; no duplicate in one impl. |
| town/src/answers/takeup.rs:37-80, 226-236, 330-352 | OK | `takeup::Ask` fields (me, asker, now, reg, g, again) match the struct literal in reply/respond/takeup.rs:17; `direct` is pub(crate) in reply.rs:345 and reachable via `use super::*`; `Content::new` exists (english/quality_impls.rs:157). |
| town/src/reply/respond/takeup.rs:15-20 | OK | Guard block with `{ let ask = ...; c.is_some_and(...) }` is a valid guard expression; `takeup_taken(&mut Arm)` matches. |
| town/src/speech/typed_trade.rs (whole file, 212 lines) | OK | `talk::{Act::Accept/Refuse, Tone::Plain/Firm}` exist (talk/src/act.rs); `phrase::{Speaker, Thing, say_trade, say_counter}` signatures match (phrase lib.rs:27, 342; wording.rs:71,160); `phrase::Tension` is `world::Tension`; `ItemWords::name` is in scope (so no unused import); `Reply` exported (overmind lib.rs:53); concept variants See/Look/Find/Job/Work/Help present. |
| town/src/speech/interpret/exchange.rs:16-30 | OK | `quote_stands` used by `offer` with `&c.anchor`, `&c.open`; `Anchor` variants referenced in test (None, News, NoWares, Offering, Dispute) not re-checked. |
| town/src/speech.rs:51 | OK | `pub mod typed_trade;` and the file exists. |
| town/src/life_digest.rs:113-120 | OK | `opps.is_empty()/hash_into`, `trades.is_empty()/hash_into` exist with matching signatures. |
| town/src/memory/layout_tests.rs | OK | `legend::concept(&str) -> Option<Concept>` (legend.rs:23); `Node::Ev { concept, .. }` (mcl/mod.rs:265); `Ent::Person(u32)` (mcl/mod.rs:223). |
| town/src/speech/tests/spread_cohorts.rs | OK | Local `Measure` enum has `Share {adopted, eligible}` and `Unmeasured` (line 42-44). |
| town/src/overhear/tests.rs | OK | `resident_line(&mut self, &str, ...)` (line 89); `text` bound at line 116 etc. |

## Not verified (no defect seen, not read in full)

- segment/groups.rs: not in the round-8 diff, so not changed here.
- Test-only edits in town (chain/tests/settlement.rs, episodes/tests.rs, repertoire/dispute_tests.rs, player_facts/recall_tests.rs, idiolect.rs, speech/long_line_tests.rs, speech/tests/variant_domains.rs, overhear/tests.rs bodies): only the cited names were checked, not each line.
- engine behaviour (floor order expectations, sum_form expectations, `segment` cut counts): not a compile question, not assessed.
- `PersonId`/`Item` derive lists (Ord, Eq) were assumed from their use in existing BTreeMap/`==` code.
- No cargo run, per instructions. Compile status is unknown until the owner builds.
