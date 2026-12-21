# R1 review: wave-1 repair (read-only, nothing compiled or run)

Scope: `crates/town/src/answers/news.rs`, `crates/town/src/chain.rs`, `crates/worldgraph/src/source.rs`, `crates/worldgraph/tests/diagnostics.rs`. Every added line was checked by reading the real source (CodeGraph and Read). No cargo, build or test was run.

Files as reviewed (md5):
- chain.rs `a54f263b0f0060cc8438ad8d068cc3ce`
- news.rs `5dc81ee32a5713de46c5d0bf5b6219fc`
- source.rs `a5409e3420b2a53af67a6b0fd72c1539`
- diagnostics.rs `58a3b29af361c24647c76d8224a50e7e`

Process note: chain.rs changed on disk during this review. The first read had 700 lines and `reports(..., day)` with no `told` argument. At the final check it had 838 lines, with a new `told_shortage` / `stock_claim` / `TOLD_SHORTAGE` feature, a fifth `told` parameter on `reports`, and six new tests. The hash above is the state reviewed; the rest of the review is on that state. The owner should confirm that the told-shortage feature belongs to this wave. Other repository files (analyze.rs, reply.rs, world/FORMAT.md, attach_tests.rs) also show as modified in git status; they are outside this scope and were not reviewed.

## Defects

1. **sure**. `crates/worldgraph/tests/diagnostics.rs:54` (minor, naming). The test asserts that all six broken packs are refused. D3 (line 65 onward) is in fact asserted through `notes_of` / `Source::notes`, and the file header (lines 1-4) says D3 is a note and not an error. The name therefore contradicts the body.
   Fix:
   ```rust
   #[test]
   fn the_broken_packs_are_refused_with_their_line() {
   ```
   (D1, D2, D4, D5 and D6 are refusals; D3 is the note checked after them.)

## Checked and found right

- news.rs:139-144 `item_amount`: `Stuff::Coins(u16)` (gist.rs:64), so `u32::from(n)` is valid; `Stuff` is Copy; `Stuff::Item(u8)` matches `Item::Meat as u8`.
- news.rs:224, 234, 303 `.qty_if(Option<u32>)`: `Say::qty_if` exists (lingua say.rs:235) and takes `Option<u32>`.
- news.rs test expectations at lines 635-645, 657-663, 682, 793, 821, 878-882: "took" comes from the witnessed narration (`narrated`, news.rs:284-290); "stole" from Hearsay/Told and from the reported-speech path. The new "I heard that ... stole" at 882 matches line 662 and the `Evidence::Hearsay` path.
- news.rs:863-866 `Give` with coins: `DITRANSITIVE` (realize.rs:501-506) puts the patient before the thing, so "gave you 2 coins" is the expected shape, and a coin thing has `Holder::Thing`, so the quantity is kept (realize.rs:69-77, 415-417). Likely right; not run.
- chain.rs:109-115 `default_lack`: `PlaceKind::Tavern`, `Kind::Grain` and the `(Kind, PlaceId, u16)` shape match the lacks field (line 72); the `Option` is Copy, so `self.lacks[m].or_else(...)` compiles.
- chain.rs run_errands `match deed`: exhaustive over `Deed { Bring, Make, Repair, Find, Guard }` (overmind leader.rs:12-18).
- chain.rs new code, types checked against lingua/src/mcl/mod.rs:136-285: `Role::Theme` and `Role::Amount` exist; `NodeId(pub u8)`, so `usize::from(id.0)` compiles; `Ent::Desc { concept, count: Option<u16>, .. }`; `Ent::Kind(Concept)`; `Node::Ev { concept, roles, attrs }`; `Node::Nu { n: u32, coins }`; `Attrs.negative: bool`; `Message.nodes` is pub.
- chain.rs `things_of_mcl` (concepts.rs:69) returns `&'static [ThingKind]`, and `ThingKind` is `world::things::Kind` (concepts.rs:9), which is the type `measure_of` takes.
- chain.rs `GameTime::since(self, earlier) -> u64` (kernel time.rs:125); `GameTime` derives PartialOrd (time.rs:51); `GameTime::DAY: u64`; `3 * GameTime::DAY` is u64.
- chain.rs `Held` (know held.rs:10-22): `claim`, `confidence: Unit`, `evidence: world::Evidence`, `acquired: GameTime` are pub; `Claim::message(&self) -> &Message` (know claim.rs:195); `Minds::held_of -> &[Held]` (know lib.rs:242); `Society.minds` is pub (society.rs:132); `Learnt` is not must_use.
- chain.rs `Leader.who`, `Leader.character` (pub, leader.rs:137-138), `Character.alarm_below: u8` (leader.rs:115), so `alarm.checked_sub(1)` gives `Option<u8>`.
- chain.rs test helper `told_line`: `Hearing` has exactly the six fields used (hear.rs:27-41); `normalise_with(&Reading, &Hearing, bool, u8) -> Result<Heard, Refused>` (hear.rs:65); `Refused` derives Debug (hear.rs:51); `Heard.held: know::Held`; `hear` is a private module of the same crate, so it is reachable from `crate::chain`.
- chain.rs tests: `Run` has `soc` and `board` fields; `Leadership::report`, `Leader::act/take/task/tasks/picture` exist and are pub (leader.rs:203, 211-220, 261); `Picture::len` (picture.rs:165); `Picture::take` keys by measure, evidence and day (picture.rs:154-158), so the "two days, two reports" expectation at the end of `the_same_claim_does_not_pile_up` follows from the code; `Living.things` and `Living.ledger` are pub; `Things::get/ids/root/consume` (things.rs:383, 388, 461, 507) match their uses; `Ledger::import` (ledger.rs:439) returns `Result<ThingId, No>` and `No` derives Debug; `world::rooms::lay(...).spots: Vec<Pos>` (rooms.rs:31, 38); `At::Room(PlaceId, Pos)`, `Owner::Place(PlaceId)`.
- chain.rs:473 `use world::things::{At, Owner}` is used by the new tests; no duplicate test names in chain.rs.
- chain.rs `told_shortage` logic: integer arithmetic only (`u32::from(conf) * 100 / 65_535`, the same formula as news.rs:393); no floats, no HashMap, no wall clock.
- chain.rs reports call sites: the four old test calls now pass `None` (lines 527, 531, 535, 542); the one production call passes `told` (line 305).
- source.rs `word_clashes` (1368-1386): `Word` fields (lang, pos, lemma, marks: Vec<String>, concept: String, at: At, which is Copy) match; `m == "local"` on `&String` compiles (the same form is used at source.rs:896 and 1325); `o.at.line: u32` matches `Problem.line`; `Problem` fields are pub (source.rs:17-21); `notes()` seeds `out` with `word_clashes()` and the type is Vec<Problem>.
- source.rs parser: `n bread [local] = rope` gives lemma `bread` and mark `local` (source.rs:763-768); `local` is in `MARKS` (source.rs:412), so the mark is valid.
- source.rs messages used by diagnostics.rs exist verbatim: "is a kind of itself" (1033), "the frame `{f}` has no role `{role}`" (1156), "the frame `{f}` wants for `{role}`" (1162); the word-clash text at 1380 matches the `want` string in diagnostics.rs:70.
- source.rs `problem()` (461-463) takes the file name from `files[at.file]`, which is the path as passed, so `WORDS_FILE` and `CONCEPTS` match.
- diagnostics.rs fixtures: `Source::read(&[(&str,&str)], Option<&[&str]>)` (source.rs:419) and `Source::parse` (432) accept `&files`; `FILES` is `&[(&str, &str)]` (build.rs:58); `kind()` accepts `schema.txt`, `packs/t/frames.txt`, `packs/t/concepts/a.txt`, `packs/t/en/words.txt` (source.rs:390-403); the base world reads cleanly (the same base is read with `unwrap()` in tests/packs.rs:182).
- diagnostics.rs line-of helper: `line_of(...) -> u32` with `as u32 + 1`; `Problem: Debug + Display` (used by lint.rs and packs.rs).
- No HashMap, no float, no wall clock in any added line of the four files. No unused imports in news.rs, source.rs or diagnostics.rs; every chain.rs import added is used.

## Not settled by reading (needs a run; no snippet possible)

- chain.rs `food_task_taken` (test at line 671) and `a_safety_task_carries_nothing`: assume that `Leader::act(0, 100)` turns one Told report of value 10 (Food) into one Bring task, and one Own report of value 10 (Safety) into one Guard task.
- chain.rs `a_told_shortage_starts_a_food_task`, `the_same_claim_does_not_pile_up`, and `a_negated_shortage_makes_no_report`: assume that `learn_held` keeps the normalised "I have no bread." claim, that its message is `Ev Have` with a `Theme` and a negative attribute (or a Desc with count 0) as `stock_claim` requires, and that `Leader::act` starts a task from a value of 39 (alarm 40 minus one).
- news.rs tests at 863-866 ("gave you", "2 coins"): see the note above; likely right.
- diagnostics.rs `the_core_packs_still_read`: duplicates the check build.rs already makes (build.rs:50); it should pass if the crate builds.
