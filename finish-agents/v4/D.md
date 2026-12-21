# Lane D: world, beliefs, lab (`crates/{world,genesis,know}`, `town/src/{trace,canon_claims,plausible,hear,lore_seed,deceit,listening}.rs`, `crates/app-headless`, `docs/dialogs`, `scripts`)

Do one round per message from the lead. Read COMMON.md first.

## Round 1
**Z1 (PLAN.md 302-337)** with these corrections:
- `Rel::Exists` at the end of `Rel` (a fact that the thing is there at all, object `None`): most people know that there is a king, few who. Reach of the facts: `Exists` 85-95, `Rules` 35, `LiesToward` 40, dragons `Exists` 60 (a legend), `LivesIn` 30, legends 20-50.
- `World` gets `canon` as its LAST field. Literals to extend: `genesis/src/{lib.rs (89, 124),road.rs,towns.rs}`, `overmind/tests/item_check.rs:50`, `sim/src/tests.rs:280`, `world/src/things.rs:1157`. `World::hash` (world/src/lib.rs 366) and the sim's digest do NOT take it.
- `generate_setting` has two arms and other callers use `genesis::generate` directly, so fill the canon in `generate` (all scenarios) and in `prototype`, after the world is built: `world.canon = canon::generate(params, &world)`. The random stream: `Rng::new(seed, stream::GENESIS, subject)` is a numbered run per subject (`genesis/src/rng.rs`), so a canon stream needs a constant of its own. Add `CANON: u16 = 9` to `kernel/src/rng.rs::stream` (the numbers 1-8 are taken; check that no crate uses 9).
- A forebear is a `CanonKind::Person`, `Reality::Past`, concept "Grandfather" or "Grandmother" (drawn), name from `genesis/src/names.rs`, `KinOf(crate::Kin::Parent)` to the old person, `years_ago` 40-60. `Subject::Person(p)` is not needed for them: the subject is the forebear, so `Fact` needs the living person: give `Rel::KinOf { who: PersonId, kin: Kin }` in place of `KinOf(Kin)`.
- No dragon in the capital's or the king's name lists; no name equal to a resident's.
- `town/src/canon_claims.rs`: the shapes are in COMMON section 5. Build the messages by hand from `lingua::mcl::{Message, Node, Ent, Attrs, ...}` as `town/src/lore_seed.rs::{be_claim, labour_claim}` do. `Ent::{Kind, Canon}`, `Source::Legend` and the new concepts come from lane A.
- `instantiate_person` in `canon_claims.rs`, `appears` in `world/src/canon.rs` (kernel only).

**Z17 (PLAN.md 168-198)**: `trace.rs`, the field `Trade.trace` are done. Where the trace lives: in the lab record of `Chat` next to `trace_families` (`speech.rs`, `grep -n "trace_families\|FamilyTrace" crates/town/src/speech.rs`; `family_trace` is a local `RefCell` taken into the lab at about 2545; do the same for `Trace`, on with the same flag).
You may edit these places of `speech.rs` (the two `reply::Trade {` literals: `trace: None` -> yours; the take at 2545; a getter beside `take_family_trace`) and the top of `respond_to` in `reply.rs` for the writing of the stages: `read`, `message`, `dialogue`, `plan`, `source`. The text of `source`: `basis=<Basis::name()> by=<recalled|family|arm>` of the first part.
`construction` and `intention`: `respond_to` has no text; write them in `speech.rs` where the line is read (`graph::view(..)`, `intention::meant`), and `text` where the words are made. If the reading happens at hearing and the reply at a later tick, keep the trace in the `Pending` entry.
`chatlab/inspect.rs` (`Command::Why`, 23; `self.why` is filled in `session.rs`): keys `stage.<name>`.

## Round 2
**Z9 (PLAN.md 382-395).** `Minds::discredit`; calls: `request.rs::found_out` inside `for &p in backers` (you may add that line), and where `deceit::find_out`'s pairs make trust fall (`grep -rn "find_out" crates/town/src`). The order: the trust first, then `discredit`. Look up `Origins`, `Source::set_confidence`, `recompute_confidence` in `know/src/evidence.rs`; `BeliefChange` in `lib.rs:213`.
**Z2 (PLAN.md 453-467).** `seed_canon` next to `seed_residents`; calls in `lib.rs` at the two `seed_residents` calls (478, 689; you may add these lines) when `self.chat.organic().canon`, once, with its own `bool` like `wide_seeded`, also when `wide_memory` is off.
The forebear's fact is `Evidence::Told`, `teller: None` (a dead forebear has no `PersonId`), and the claim's message names the forebear as `C id`, so the answer can say who told it. What the old person holds: both `KinOf` and `Saw`.
"Everyone knows there is a king, few know who" comes from `Exists` against `Rules`.
**Z8 (PLAN.md 470-488).** `plausible.rs` and its use. `hear::normalise_with` has no `Ground`; its callers are `listening.rs:531` and `speech.rs:1983` (`normalise_line`). Put the percent into `struct Hearing` as a new last field `likely: Option<&'a dyn Fn(&Claim) -> u8>` (`None` = as today), filled at `speech.rs:1983` when `canon || norms`.
The doubt: `react` in `reply.rs` (`fn react`): when the rule gives under 20, answer by `listening::doubt_reply`/`plan_for_contrary_held` if they fit, else a new `lead::Response::Doubtful` "I doubt it."; you may edit that place of `react`, and give it `Basis::Inferred(rule)` through `tr.beside` (lane B extends `Beside` with `basis`).

## Round 3
**Z10 (PLAN.md 513-527).** `Evidence::Opinion` in `world/src/social.rs:288`. CAUTION: the order of the variants is their strength (`evidence >= Evidence::Witnessed` in about 30 places) and `evidence as u8` is hashed. So: the variant LAST, `PartialOrd`/`Ord` written by hand with Opinion below Hearsay, no derive. All exhaustive matches: `app-game/src/book.rs:60`, `overmind/src/{picture.rs:93,record.rs:40,replay.rs:117}`, `phrase/src/lib.rs:233`, `town/src/answers/{opinion.rs:100,sources.rs:59}`, and what else Grep finds.
`hear.rs`: the third level has its reason at the end of `REASONS` (22 -> 23). An opinion never settles anything: check `claims::does` callers and `request.rs::settle_inner` (`held_of` without a look at the evidence).
`answers/people.rs` (lane B is done with it by then): the two questions and "Nobody says much about you.".
**Z18a (PLAN.md 201-262).** The seven files, the check kind `basis <value>` in `scripts/check-talk.py::CHECK_KINDS` and in `dialogs/judge.rs` (the value comes from `stage.source` of the trace), `gate.ps1` (reports, does not block). The suite needs `town small` for the boar (44 tiles, 16 people; the directive exists, see `docs/dialogs/owner-2026-12-19.txt`). "Every stated part has a basis" as a count in the report (Z4 step 3).
Lines the current tree answers in other words (a refusal's wording, "I will pay you N coins.") are written as the code says them, not as the plan guessed.
