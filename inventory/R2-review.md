# R2 review (agent H3, read-only)

Scope: worktree `E:\Git\uknown-lingua-wt\sol`, branch `lg/p09-live` (HEAD 2825e4c). Fix commit 0420467 is an ancestor. Nothing built, nothing run, no slot, no edits. Read as the compiler would, one section per packet item, in packet order.

## 1. `crates/lingua/src/plan/turn.rs` after the fix (0420467)

Fix check (A-1, A-2, A-3-Clarify, A-5, A-9 status):
- A-1 fixed: `only()` now requires `self.gaps.is_empty()` (turn.rs:203).
- A-2 fixed in part: `TurnReadings::of` takes the scope from `Scope::of` (turn.rs:189). Still open where `Scope::of` does not look (see 1.2 a, b).
- A-3 (Clarify) fixed: `Clarify` is no longer allowed by `can_act`. A-3 (Offer part, "Shall I ...?") is still open, see 1.2 c.
- A-5 fixed: `read_turn` now wraps `read_direct` (plan/mod.rs, default body).
- A-9 open: `of()` still sets `declined` for an empty reading (turn.rs:186).
- A-6 fixed: `validate` refuses `confidence > 100` (turn.rs:147-149); `of()` clamps with `min(100)` (turn.rs:191).

### 1.1 Would not compile
None found by reading. Checked: the new `use crate::mcl::{Act, Ent, Message, Node, NodeId, Op, Role}` (all `pub` in mcl/mod.rs); `Node: PartialEq` (derived, mcl/mod.rs:243) for `Some(&Node::En(Ent::Speaker))`; the `let ... else` on `Option<&Node>`; `usize::from(u8)`; the match arm `Op::Not => match args.first() { Some(&inner) if inner.0 > at.0 => at = inner, _ => return ... }` unifies to `()`; the outer `loop` has type `!`, which coerces to `Scope`; `Op::InCase`, `Op::AsIf`, `Op::Wishes`, `Op::AsksFor(_)` are real variants (mcl/mod.rs:173-180); the struct literal in `of()` borrows `c.meaning` (scope) before it moves it (meaning), which is the right order; `c.confidence.min(100)` is `Ord::min` on `u8`. `can_act`'s `matches!` names exist.

### 1.2 Wrong behaviour

**a. `Scope::of` does not look inside most operators. High, sure for the code, likely for reader output.**
- File: `turn.rs:37-50`. The loop follows only `Op::Not` (line 42). Every other operator returns at once. `And`, `Or`, `Because`, `SoThat`, `Before`, `After`, `While`, `Although`, `Result`, `Causes`, `Rel` return `Direct` at line 49 without looking at their arguments. The same holds for an event's proposition-valued role (valid.rs:143-154 allows `topic` to be a proposition), since the walk never leaves `Op` nodes.
- Smallest input: a root `Op And` over `Ev Sell agent:speaker theme:flour recipient:addressee` (Offer) and `Op If.open` over two events. `Scope::of` returns `Direct`. `can_act()` is then true, although the condition conjunct is supposed (lingua.md §22.1: "if you sold it, ..." is `Supposed`).
- The reader builds such a root: `english/constructions/read/joined.rs:24` maps `and` to `Op::And`, and `english/frame.rs:1187` does the same.
- Expected: `Supposed`, or the move must not act. Actual: `Direct`.

**b. The `Not` walk stops on a non-ascending index. Medium, sure for the code on a hand-written message, unlikely for reader output.**
- File: `turn.rs:41-44`. The walk moves to the inner node only when `inner.0 > at.0`. Otherwise it returns `Direct`.
- Smallest input: a root `Op Not n2`, with `n2 Op Not n1` and `n1 Op If.open n3 n4` (indices not ascending on the second step). `Message::parse` accepts it. `Scope::of` returns `Direct` at n2, although `n1` is a condition. The text form allows any order; only `canonical()` renumbers, and the reader does not canonicalise every path (canonical is used at `english/adapt.rs:632` and `frame/b2.rs:85,114`, not in `port.rs add_reading`).
- Expected: `Supposed`. Actual: `Direct`. The termination argument (the index strictly grows) is correct, so the loop does end.
- Fix: follow any inner index, and bound the steps by `meaning.nodes.len()`.

**c. "Shall I sell you flour?" still passes `can_act`. High, sure for the code, likely for reader output.**
- File: `turn.rs:95-99` allows `Act::Offer`. The reader makes `Offer` from an inverted question: `english/analyze.rs:1373` (`Modal::Will` with `aux == "shall"` and speaker subject, reached through `inverted()` at analyze.rs:1315 and called at analyze.rs:1782). The move is `Direct`, its `Sell` event has agent speaker, theme flour and recipient addressee, so `slots` is empty and `can_act()` is true.
- Expected, from A-3's own rule ("a question never acts", turn.rs test at line 232): false. The commit fixes Clarify only; this Offer case is not mentioned in 0420467. "Shall we ...?" (`Propose`, analyze.rs:1374) has the same problem.
- Fix options: an interrogative test in the reader (scope `Asked`), or drop `Offer` and `Propose` from `can_act` when the move is a question.

### 1.3 Notes
- `Scope::of` makes `InCase` and `AsIf` `Supposed` for the whole move (turn.rs:45). The action in "I take an umbrella in case it rains" is said for itself, so the move is over-blocked. Safe direction.
- `Scope::of` treats `Op::Believes|Knows|Wants|Wishes` with a non-speaker holder as `Reported` (turn.rs:48), except for `AskIf` roots. Safe direction.
- `can_act` now whitelists the acts (turn.rs:97-98). That is the right shape. `Accept` and `Refuse` can lead to a deed by design (reply.rs:1486, 1498).
- `of()` clamps confidence to 100, so `validate` never sees `> 100` from `of()`-built turns (turn.rs:191). That is fine, but the `validate` check (turn.rs:147) now only guards hand-built turns.
- Tests: none added for the fix. No test covers `Scope::of` (conditional, reported, belief, `Not` chain, `And`), `only()` with a gap, or the `confidence` error. The existing test at turn.rs:232 still checks only `AskIf`. Needed before the reader lands: the cases in 1.2 a to c.
- A-9 (empty reading is `declined`, turn.rs:186) is not changed by the fix.

## 2. `crates/lingua/src/english/families.rs` with `languages/en/families.txt`

Checked against the real definitions: `mcl::legend` (`concept`, `entry` returning `&'static Entry`, `signature` with pub `needs: Vec<Vec<Role>>` and `may: Vec<Role>`, `name_of`, `Class` derives PartialEq), `mcl::Role` (Copy, Ord, `from_name`, `Until` present), `mcl::Node::Ev { concept, roles: Vec<(Role, NodeId)>, attrs: Attrs }` (Attrs is Copy), `mcl::Message` (pub `nodes`, Clone, Debug, equality by canonical spell), `english::entry` (`Register` with Neutral/Formal/Informal/Slang, PartialEq, Debug; `ENTRIES` pub const; `entries_for` pub), `english::morph::Cat` (PartialEq, Verb), `english::frames::valency` (pub), lint settings (`lib.rs` forbids only `unsafe_code`; `english` is `pub mod`, so the test-only helpers are not dead code in a normal build).

### 2.1 Would not compile
None found by reading. Specifically checked: every `let [a, b] = rest else` (add_converse, add_sense, add_attachment) binds `&&str` and passes through deref coercion to `&str`; `Some(&"loose")` pattern on `Option<&&str>`; the `Duplicate` format string `format!("{prep} {kind_name}")` on `&&str` locals; `a.prep == *prep` (`String == &str`); `s.lemma == lemma` (`String == &str`); the `binary_search_by` closures compare tuples of identical types; `other_view` `matches!(role, Role::Time | ...)` on `&Role` (match ergonomics); `*attrs` (Attrs is Copy); `from.converse?` (Option<ViewId>, Copy); the `Reason` Display match is exhaustive (11 variants); `fail::<T>` infers at every return site; the `include_str!` path `../../../../languages/en/families.txt` resolves to the repo root; `use super::super::frames` from `families::tests` resolves to `english`; the test `use super::*` brings in the private `use` imports of the parent.
- Pin formatting: `assert!(cond, "... {} verbs, hash {hash:#x}\n{}", lemmas.len(), lemmas.join(" "))` is valid (mixed inline and positional arguments).

### 2.2 Wrong behaviour
None found in the code paths. Every test expectation was traced against the file and the code:
- Line numbers in `bad(...)` tests: BASE is exactly 4 lines, so the first extra line is 5 (`error_unknown_concept` 5, `error_two_roles...` 6, `error_duplicate_sense` 6). Correct.
- `error_family_role_without_carrier`: the family is at line 2, so `e.line == 2` is correct.
- `error_role_the_signature_does_not_allow`: Lend needs (agent, theme, recipient) with no `may`, so `Amount` gives `RoleNotAllowed`. Correct.
- Fixtures parse: `t:past`, `t:now`, `a:done`, `a:state` (text.rs:379-416); `En D Bread x1` (text.rs:453-472); `Nu 2c` (text.rs:340-345); `Be`, `Give`, `Lend`, `Borrow`, `Buy`, `Sell` signatures (mcl/table.rs:6,14,17-20).
- `other_view` none-cases: `validate` checks `needs` (valid.rs:124-128), so a Buy or Sell missing its agent is refused. Give has no converse (`converse` lines only pair Buy/Sell and Lend/Borrow). Be has no view.
- Node renumbering in `assert_eq!(f.other_view(&buy), Some(sell))` is safe because `Message` equality is the canonical spell (mcl/mod.rs:367-369).
- Attachments and senses are sorted in `parse` with the same key that `role_of` and `sense` search by. Correct.
- Sorted-order assertion at line 515-516 holds.

### 2.3 Notes
1. **The pin's stated rule is already broken by its own data. Low, sure.** `families.rs:673-674` says "a later family that takes one of them must change this pin". `purchase` is in the 227 (entry.rs:433 has no concept; frames.rs:1234 has a valency) and `families.txt:24` already takes it as a sense of Buy. The pin was introduced in 477fa39, the same commit, and never changed. `obtain` (entry.rs:432, frames.rs:1231) is also in the pin and is used by the in-memory test at line 704. The pin test does not read `families.txt`, so nothing enforces the rule. Fix: either say "the lexicon's verbs; families.txt is not checked here", or add an assertion that no sense of `families.txt` is in the pinned set (then `purchase` must be dropped from the pin, which changes 227 and the hash).
2. **Pin value checked, not run.** Counting distinct verb lemmas with `concept: None` (entry.rs) that also have a VALENCY entry (frames.rs, 298 lemmas) gives 227. An FNV-1a over those lemmas in byte order (same as the Rust `sort_unstable` + `dedup` + `bytes()` + `\n`) gives `0x38a31d965d1a8928`. Both match the test. No verb lemma is duplicated in entry.rs, so `dedup` changes nothing. The method in the comment and the code agree.
3. **Error Display text is not tested.** The tests compare `Reason` values and line numbers only. The text of `Error`'s Display (families.rs:86-105) is never asserted, so a wording change would not fail anything. Acceptable for now.
4. **Comment and code differ on `loose`. Note.** `families.txt:11-12` says a `loose` role "has no MCL carrier in any view". The code (families.rs:208) accepts a `loose` role even when a view carries it. Harmless for the data as written, but the comment overstates the rule.
5. **`add_converse` reports a family mismatch as `Syntax`** (families.rs:313). The reason is semantic, not syntax. Note only.
6. **Not checked:** the hash is computed outside the crate, not by `cargo test`; `Message` `spell()` (canonical) not read in full; `legend::signature` internals (the `needs` alternatives) only inferred from its use in `validate`.

### 2.4 Tests that must exist at the end (for the list in section A.4 style)
- `other_view` with `amount` and `place` both present (only a Buy-Sell round trip with place and amount is tested; no test that Lend-Borrow keeps place).
- `Families::parse` of the file with a loose role that a view does carry (accepted; behaviour is intended).
- A family role whose attachment is `projectable == false` for every preposition in the file (only beneficiary is covered).
- The Display text of at least one `Error` (none is tested).

## 3. `crates/town/src/speech/view.rs`

Read against the real definitions: `speech.rs` (`Reach` 64-72 Copy/PartialEq/Eq/Debug; `Delivery` 74-83 fields `listener, reach, understood, heard`, derives Clone/PartialEq/Eq/Debug; `Quote` 124-131 Copy; `Member` 372-376 `who, engagement: u8, last`; `Exchange` 379-391 eight fields; `Conv` 393-429, 23 fields; `Clarification` 448-453; `STALE: u64` 205; `Chat::new` 754; `conv_of` 1168 returns `Option<usize>`; `hash_into` 3386), `speech/interpret.rs` (`LocationTopic` 7-10 Copy/Eq; `Anchor` 43-64 Copy, Default via `#[default] None`; `Claim` 68-77 Clone/Debug/PartialEq/Eq; `Claim::shared` 80), `kernel` (`GameTime(pub u64)` Default/Copy/Eq/Debug, `since(self, earlier) -> u64` saturating; `id_type!` derives Copy/Eq/Ord/Hash/Debug with pub u32; `Hash64` re-exported at root with `const fn new` and `finish -> u64`), `world::things::ThingId(pub u32)` Copy/Eq/Debug, `lingua` (`verdict::Trouble` Clone/Debug/PartialEq/Eq; `verdict::Kind::Unknown { span: (usize, usize), class: String }`; `reference::Mention` Clone/PartialEq/Eq/Debug with the seven fields the test uses; `reference::KEEP: usize = 12`; `concepts::Concept` Copy/PartialEq/Debug with `Bread`), `know::context::Context::new(conv: u32)`.

### 3.1 Would not compile
None found by reading. Checked specifically:
- `ThreadView` derives `Clone, PartialEq, Debug, Default`. Default needs `GameTime: Default` (time.rs:17 yes), `Anchor: Default` (`#[default] None`, interpret.rs:45 yes), and empty `Vec`/`Option`. Clone and PartialEq need `Anchor`, `Claim` (Clone, PartialEq, Debug), `Quote` (Copy, PartialEq, Debug), `Mention` (Clone, PartialEq, Debug), `LocationTopic`, `ClarifyView`, `Concept`, `lingua::mcl::Message` (manual PartialEq, Clone, Debug). All present.
- `ClarifyView` derives `Eq`, which needs `Trouble: Eq` (verdict.rs:32 yes).
- `Hearing` and `TurnKey` derive `Eq`, which needs `PersonId: Eq`, `GameTime: Eq` (yes).
- `view_of`: `c.open.iter().copied()` needs `Quote: Copy` (speech.rs:124 yes); `c.locations.iter().copied()` needs `(PersonId, PersonId, LocationTopic)` Copy (yes); `anchor: c.anchor` needs `Anchor: Copy` (interpret.rs:43 yes, every payload is Copy: `household::Route`, `dialogue::Work`, `dialogue::Detail`, `reply::LoanGround` at reply.rs:2062, `dialogue::Route`); `now.since(c.last_at)` returns `u64` matching `idle: u64` and `STALE: u64`.
- `newest(&open, VIEW_OPEN)` takes `&Vec<Quote>` to `&[T]` through deref coercion with a generic `T`; this compiles.
- Struct literal `ThreadView { ... }` in `view_of` sets all 12 fields. The test literal `Conv { ... }` sets all 23 fields of `Conv` (speech.rs:393-429). `Member`, `Exchange` (8 fields) and `Clarification` (4 fields) literals match too.
- Field visibility: `Member`, `Exchange`, `Conv`, `Clarification`, `Chat.convs` are private items of `speech.rs`. Their private fields are visible to the descendant `speech::view` and its tests, so no `pub` is needed. `Anchor`, `Claim`, `LocationTopic` are `pub(super)` in `speech::interpret`, which is visible in `speech` and below. `Claim::shared` is `pub(super)`. `STALE` and `Chat` are reachable from `super::`.
- Imports all resolve: `kernel::{Hash64, PlaceId, PersonId, GameTime}` are root re-exports (kernel lib.rs:11-14); `world::things` is public (speech.rs uses it); `know::context` is `pub mod`; `lingua::english::graph::verdict` is `pub mod`; `english::Concept` is `pub use crate::concepts::Concept`.
- Test code: `Gap::Unknown { span: (0, 1), class: "noun".to_string() }` matches `verdict::Kind::Unknown`; `Mention { kind, concept, name, id, coins, plural, said }` matches all seven fields; `Delivery { listener, reach, understood, heard }` matches; `Quote { me, asker, thing, qty: 1, coins: 3 }` matches (`qty: u16`, `coins: u32`); `GameTime(NOW.0 + STALE)` uses `u64`; `Hash64::new()` and `chat.hash_into(&mut h)` match.
- `#![allow(dead_code)]` (line 7) comes after the `//!` inner doc lines and before the first item, which is legal.
- Lints: no `deny` or `warn` attribute in the lingua, town or kernel crates; only `#![forbid(unsafe_code)]` (town/src/lib.rs:18). No `clippy.toml`. So unused-import and dead-code warnings are not errors here.

### 3.2 Wrong behaviour
None found. The caps and ordering in the field docs match the code:
- `VIEW_OPEN = 4`: `speech.rs:2831` removes the oldest once `open.len() > 4`. `VIEW_REPORTS = 8`: `speech.rs:2887` at `== 8`. `VIEW_LOCATIONS = 8`: the local `KEEP` in `note_location` (speech.rs:437). `VIEW_MENTIONS = 12`: `reference::KEEP`. Each matches the doc.
- Mentions are newest first: `reference::note` inserts at index 0 (reference.rs:216) and truncates to `KEEP`. `take(VIEW_MENTIONS)` keeps the newest 12, as the doc says.
- `open`, `reports` and `locations` are oldest first (they are pushed at the back and trimmed from the front). `newest()` keeps the last `cap` rows, which are the newest. Correct.
- `view_of` is read-only, and the test `building_a_view_twice_changes_no_hash_and_no_state` checks it. The clarification filter `q.player == speaker && q.listener == listener` matches "copied only for the listener it was asked of" (Clarification.listener is the asker, as in the test).
- The idle check: `since` saturates, so a `now` earlier than `last_at` gives 0 and no panic.

### 3.3 Notes
1. **The module is not wired on this branch.** No code outside `speech/view.rs` calls `view_of`, `ThreadView` or `Hearing` (grep over `crates/town/src`). The module doc says "P09 wires it in", and the branch is `lg/p09-live`. If the wire-in belongs on this branch, it is missing. If it is a later packet, the branch name is misleading. Ask the coordinator which. `#![allow(dead_code)]` hides the difference, so a missing wire-in will not show as a warning.
2. **`ThreadView` derives `PartialEq` but not `Eq`**, while `Hearing` has `Eq`. Harmless for now; note only.
3. **Test coverage gaps** (to list at the end): the claim filter (`claim.shared` in either direction) is not tested; `last_question` is tested only for the pair that is set; the `c.members.len() != 2` branch is not tested; `Hearing::from_delivery` with `Reach::Responding` or `Ignored` is not tested.
4. **Not read:** the `interpret.rs` changes beyond lines 1-80 (they are in this branch's diff, +82 lines), and `speech.rs` changes outside the struct definitions above (+39 lines). I read only what `view.rs` touches.

## 4. `answers/exchange.rs`, `site.rs`, `when.rs`; changes in `place.rs`, `fallback.rs`, `motive.rs`

Scope read: the three new files in full; `place.rs` (new `meant`, `sought`, `origin`, `bearing`, `route_to`, `route` refactor, `by_name`, `told` branches); `fallback.rs` `topic`; `motive.rs` (one visibility edit, 1011); `answers/mod.rs` (four `pub(crate) mod` lines); `lib.rs` (`mod methods;`). Checked against `reply.rs` (`wares` 1917, `would_sell` 1837, `workplace` 632, `available` 662, `place_stock` 639, `sale_stock`/`own_things` 695/701), `speech.rs` (`Ground` 136, `Quote`), `living.rs` (`furnish` 328, counter 343, shelf 380), `ledger.rs` (`Account` 19, `coins` 276), `world` (`Place`, `PlaceKind` derives, `things::Kind`, `At::Room`, `ThingStore::root` 469), `lingua` (`Time` enum, `Daypart`, `concepts::Concept` 102-139 and `is_verb` 321, `manner::is_article` 65).

### 4.1 Would not compile
None found by reading. Specific checks that pass:
- `site.rs:36-53` `named`: `match found.as_slice() { [] ..., [one] => Named::One(*one), _ => Named::Several(found) }` moves `found` in the last arm while the scrutinee borrow is unused there. NLL accepts this (no binding of the borrow is live in that arm).
- `site.rs:45`: `p.kind != PlaceKind::Home` (PlaceKind derives PartialEq, world/lib.rs:131); `key(&p.name)` coerces `&String` to `&str`; `Place` has pub `id`, `kind`, `name` (lib.rs:146-149).
- `exchange.rs:43-44`: `motive::shortages` returns `Vec<(Stuff, u32, StateKey)>` with `Stuff = world::things::Kind` (motive.rs:30), which is `Ord` and `Copy`; `reply::concept_of(kind)` takes `Kind`; `lacks: u32` matches `Need`.
- `exchange.rs:62`: `Account::Person(PersonId)` (ledger.rs:20), `coins(&self, Account) -> u32`, `Living.ledger` is pub (living.rs:127).
- `exchange.rs:85-86`: `Thing.kind` is `Copy`; `root` returns `At` by value; `At::Room(PlaceId, Pos)` (things.rs:189) matches the two-field pattern.
- `exchange.rs:96`: `Stand` (re-export of `world::things::Stand`, built with struct literals from `handle.rs`, so `who` and `place` are pub).
- `exchange.rs:109`: `reply::GOODS` is `pub(crate) const [Kind; 16]` (reply.rs:342), so `into_iter()` yields `Kind` in edition 2021.
- `exchange.rs:7-13`: `crate::ledger::Account`, `crate::reply::{self, Trade}` (Trade pub, reply.rs:85), `crate::speech::Ground` (pub, `living: Option<&Living>` Copy).
- `when.rs:132-156`: `span` covers the nine `Time` variants exactly (english/mod.rs:134-146: None, Now, Today, Tonight, Tomorrow, Yesterday, Day(u32), Later, Earlier, Until(Box<Time>)). `Until(inner)` passes `&Box<Time>` where `&Time` is expected (coercion). `u64::from(*n)` for `Day(n)`.
- `when.rs`: `GameTime::hour()` returns `u32` (time.rs:40), which the range patterns accept; `day()`, `second_of_day()`, `DAY`, `HOUR` are `u64`; `since` saturates (time.rs:80-82). Edition 2021, so `u32::try_from` is in the prelude.
- `place.rs:568-` `by_name`: `Told = Option<SpeechPlan>` (place.rs:408), so `which()` returns the right type; `Response::WhichPlace` is a unit variant (lead.rs:145); `.plan(a.reg)` takes `Register` (reply.rs passes `direct(reg)`, which returns `Register`, reply.rs:361); `hear::met` returns `impl Fn(&str) -> Option<PersonId>` (hear.rs:319), so `met(...)(name)` with `&str` and `met(...)(&name)` with `&String` both compile (coercion at the closure call).
- `place.rs:330-353`: `origin` returns `(world::Pos, Option<PlaceId>)`; `Pos` is `Copy` (world/lib.rs:40), so `route` (363-386) can use `from.0` and then pass `from` whole. The `world` binding removed from `route` is not used later in the function.
- `place.rs:280-293` `meant`: `Concept::Place` constant pattern; `own.into_iter().chain(stands).find(fits)` (`fits: |&PlaceId|`); `kinds_of` returns `Option<Vec<PlaceKind>>`.
- `place.rs:310-328` `sought`: `Target::Distance(Arg::Name(name))` moves out of the owned `Target`; `dialogue::Route::{Location, Distance}` exist (dialogue.rs:124).
- `fallback.rs:72-79`: `concept.is_verb()` on `&Concept` (`is_verb(self)`, `Concept: Copy`), and `lingua::english::Concept` is the same type that `is_verb` is defined on (lingua/concepts.rs:321).
- `answers/mod.rs`: `pub(crate) mod exchange; buying; site; when;` (buying.rs exists; not read, see 4.4).
- `reply.rs:1924-1933`: the call `answers::exchange::wares(me, asker, place, g, tr)` matches the signature; the match covers all four `Wares` variants; `reply.rs:20` imports `crate::answers`, so the bare `answers::exchange::Wares` path resolves.
- Lints: no `deny` or `warn` attributes anywhere (only `forbid(unsafe_code)`), so unused items are warnings at most. The three new files carry `#![allow(dead_code)]`.

### 4.2 Wrong behaviour

**a. The day number is one-based on the status line and zero-based everywhere else. Likely. Medium.**
- The status line and "what day is it" say `displayed_day(now.day())`, which is index + 1 (`answers/time.rs:133`; `when.rs:209-211`, whose doc says "This is the one place that adds the one; the rest of the town counts days from zero").
- Daily accounts and other spoken days do not go through `displayed_day`. `when::relative` returns `Time::Day(index)` for any day two or more away (`when.rs:167-171`); `day.rs:211` turns it into `Node::Nu { n }`; the realizer prints `day {n}` as-is (`realize.rs:285-290`, `say.rs:560-563`, `adapt.rs:266-269`).
- The reader's `Time::Day(n)` from a typed "day n" (`analyze.rs:588-591`) reaches `when::span` as an index (`when.rs:144`, via `recall.rs:530`) with no conversion.
- Smallest input: day index 3, two or more days after the account's day. The status line says "day 4" (`time.rs:133`); the account says "on day 3" (`realize.rs:290`, via `day.rs:211`). A player who asks "what happened on day 4?" gets index 4, one day later than the one the status line showed.
- The code's own convention (`when.rs:206-211`) implies every player-facing number goes through `displayed_day`. The account and reader paths do not. Sure about the mismatch in the code; the intended convention is the owner's call, so the fix is either a conversion at the realizer and reader, or displayed numbers everywhere.

**b. `label` falls back to the start day for any span it does not recognise (`when.rs:199-203`). Note, latent.** A part-of-day span (`part_span`) passed to `label` would come back as "today" and lose its hours. Only `day_word` calls `label`, with whole-day spans, so nothing reaches the fallback today. A `None` for unknown shapes would make the contract explicit.

**c. Ordering and rule in `by_name` (P11 B). Checked, no defect.** `met` (place.rs:568-) uses the same predicate as `person()` (a met resident, not the asker), so "person when only a person fits, place when only a place fits, which-place when both or several fit" matches the packet. "How far is X?" with a person only gives `None`, the same as the baseline (`target_of` returns `Target::Person`, which the baseline distance branch refuses).

**d. Home rule (P11 A). Checked, no defect.** `site::named` drops `PlaceKind::Home` (site.rs:45). That matches `kinds_of` (place.rs:78-84), which reads no kind from "home", and `day.rs` (which hides Home and Farm). `known_places` sorts and dedups by id (place.rs:257-258), so the id order claim holds.

**e. Verb in `thing` (P11 C). Checked, no defect.** `is_verb` is `Be..=Open` (concepts.rs:102-139) plus a list. `Want` (104), `Buy` (113) and `Sell` (114) fall in the range. `topic()` keeps searching the other roles (`find_map`).

**f. The forbidden shortcut (P11 D). Checked, no defect.** `workplace()` returns the workplace only while the resident stands there (reply.rs:632-635); `available` and `in_stock` use it (reply.rs:662-665, 668-); `place_stock` reads room stock only for that workplace (reply.rs:639-648). `needs` reads beliefs via `believed` plus ledger-based planned use (motive.rs:1011-1026), not true stock. `sells_at` reads fixtures (Counter, Shelf), not stock; `furnish` gives counters only in the Tavern (living.rs:343) and shelves only in the Store (living.rs:380), so the doc claim holds.

**g. "Same order and limit as reply::wares" (P11 D). Checked, no defect.** The baseline `reply::wares` (`git show tested-baseline`: reply.rs:1857-1866) walks `GOODS` through `would_sell` and stops at 3; `exchange::WARES = 3` and the same `GOODS` order.

**h. P21a list, by reading (`when.rs`). All pass.** Day 0 with "yesterday" gives `BeforeTheWorld` (126-143). 23:59:59 then 00:00:00 labels `Yesterday` (190-191). Day 27 to 28 gives `Tomorrow`. Day 111 to 112 is numerically the same (YEAR = 112 days; no season logic is involved). Night over midnight gives `Tonight` on its own day and `Yesterday` the morning after (194-198, `night_of` 121-123). "Until tomorrow" round-trips through `Until` (147-154, 200-201). The largest `u64`: `Now` gives `TooFar` (checked_add); `Today` gives `TooFar` at `day+1` (`at` uses checked_mul; 213503982334 days fits, the next day does not).

### 4.3 What each function reads, and cases to test at the end
- `site::named` (site.rs:36): `known_places` (standing place, public places, own home and work, homes and workplaces of familiar residents, held claims); `world.places` names and kinds of those places only. Test: "Ember Plow" and "The Ember Plow" match; case ignored; two places with one name give `Several` sorted by id; a Home-only name gives `None`; a Home plus a shop of one name gives `One(shop)`; an unknown name gives `None`.
- `exchange::needs` (40): resident's beliefs (`believed`) about its workplace stock; ledger's recent use (`planned_need`). Test: three needs at most, by lacks then kind; duplicates by concept dropped; no belief gives empty; a kind without a concept is left out.
- `exchange::can_pay` (61): the resident's own ledger account only. Test: coins only in the workplace account gives `false`.
- `exchange::wares` (95): where the resident stands, its workplace, the workplace fixtures, held or owned goods, and the workplace stock only while standing inside. Test: at = None inside a selling workplace with stock gives `Goods`; empty gives `Empty`; outside gives `Elsewhere(work)`; asking about another place gives `NotASeller`; a non-seller workplace gives `NotASeller`; the stock of a workplace the resident is not in never appears.
- `when::span`, `label`, `day_range`, `day_word`: none (pure). Tests: the P21a list above, plus the Day-number convention once fixed (4.2 a).
- `place::by_name` (568): `met` plus `site::named`. Tests: person and place of one name gives `WhichPlace`; two places give `WhichPlace`; a person only gives the person; a place only gives the place with distance; an unknown name gives today's answer.
- `fallback::topic` (72): the roles of the content. Test: "want to buy" never gives "Do you want to buy?".

### 4.4 Not read
- `answers/buying.rs` (+104, new, `answers/mod.rs` declares it), `methods/` (`mod methods` in lib.rs, +551), `reply.rs` outside `wares`, `would_sell` and their helpers, `concepts.rs` (+14), `place.rs` lines not in the diff.
- `reply.rs:1933`: `NotASeller` with a named place answers `GoodsAt { mine: false }`. The wording of that answer was not checked.
- Note: `site::named` hides Homes only; `day.rs` also hides Farms. The comment in `site.rs` cites `day.rs` for the rule, which holds for homes. A decision for the owner, not a defect.

## 5. `scripts/trace-compare.py` at `lg/p01-runner` (b832357)

Read as a whole (648 lines). Not executed: no run of the script or of its tests, per the owner rule.

### 5.1 Which Python the repository uses, and whether the script runs on it
- The repository asks for Python 3.11 or newer: `docs/masterplan.md:1099` ("Use Python 3.11 or newer"), run as `python -I` / `python -B`; the logs cite Python 3.14.7 (`LOG.md:861`, `:899`).
- This machine's `python` resolves to 3.14.7 (`C:\Users\ppotepa\AppData\Local\Programs\Python\Python314\python.exe`); a 3.12 install is also present.
- Reading the script: standard library only (`argparse`, `json`, `pathlib`, `re`, `sys`); no `match`, no `type` statement, no PEP 701 nested same-quote f-strings (lines 595, 603 use mixed quotes, which work from 3.6). `sys.stdout.reconfigure` needs 3.7+. So it runs on 3.11 through 3.14. Verdict: runs, by reading; not run.
- Note: the shebang is `#!/usr/bin/env python3`, but the repository invokes `python -I`. Both work on Windows; the shebang is not used there.

### 5.2 Grammar tables against `mcl/text.rs` (p01 worktree)
All match: ROLES (15 names); OPS (incl. `If.open|unlikely|counter`, `Rel`, `Although`, `Result`, `Wishes`, `Causes`; text.rs:120-144); TENSES, ASPECTS (`state, ong, done, hab, doneong`, text.rs:409-413); MODALITIES (`may, can, must, should, intend`, text.rs:422-427); SOURCES and `Told(<entity>)` (text.rs:242-249); entities `speaker|addressee|unknown|asked`, `#n`, `name:n`, `Pn`/`Ln`/`Tn` (text.rs:41-51, 218-236); `D <concept> x<n> q:<concept> of:n<k> given` (text.rs:52-60); `Nu n[c]` (text.rs:199). Attribute order `t, a, m, neg` (text.rs:73) matches `ATTRIBUTE_RANK`.
- Interface: `turn-trace.py` writes exactly the keys the script reads: `{turn, input, audible, errors, why}`, `{digest, tick, world_hash, town_hash}`, `{error}` (turn-trace.py:14-16, 94-96, 156-165).

### 5.3 Does the order of severity hide anything? Yes, in four places.

**a. EFFECT and RECEIPT rows drop the other differences of the same turn. Sure (code), likely to matter. Medium.**
- `classify` returns on the first class that applies (trace-compare.py:440-462). `EFFECT` is returned with `detail = ""` (line 442), so `format_lines` and `format_table` print only the effect fields (`what = row["detail"] or fields`, lines 602, 611). A `chosen` or `reply` meaning change on the same turn is then invisible in both summaries.
- `RECEIPT` (line 452) is returned with `detail = ""` as well, so `errors` and every other FIELD difference (`read`, `verdict`, `anchor`, `gap`, `choice`, `graph`, lines 453-459) disappear from the summary. They survive only in `old_turn`/`new_turn` in the JSON.
- Smallest input: turn 3 with `deeds` changed and `chosen` changed. Output: `EFFECT turn 3 '…': deeds`. The meaning change is not printed.
- Fix: keep the worst class in `class`, and list every other non-SAME class of the row (for example `also: MEANING chosen`).

**b. Digests are never in the exit code. Sure (code), likely to matter. Medium.**
- `digest_status` (541-547) is printed ("digest …: different", summary line 595), but `compare_traces` sets `exit` from `rows` and `engine_errors` only (line 562). Two runs whose every turn is SAME, but whose `world_hash` or `town_hash` differ (or whose digest counts differ), exit 0.
- Smallest input: identical turn records, final digest `world_hash` differs. Exit 0.
- The state digests are the only evidence of a change that no reply shows (for example an inventory move with no words). The module docstring (lines 24-25) describes the exit as "every turn SAME or WORDING and no engine stopped", which matches the code, so the docstring does not warn about the gap. Fix: exit 1 when a digest differs, or say so in the docstring.

**c. Two refusals with equal errors pass. Sure (code), by design, note.**
- When both `why` are None and both `errors` are present, `classify` does not return MISSING (lines 433-435). It then compares two empty dicts and returns SAME when the errors and audible lines match (lines 456-462). Exit 0 for that row.
- Smallest input: both traces `{"why": null, "errors": ["unreadable"]}` for turn 2, equal audible lines. The row is SAME. This is right if an identical refusal is wanted, but the row should say "refused on both" instead of SAME.

**d. ROLE ranks above MEANING. Note, design.**
- The order in `CLASSES` and `classify` puts ROLE before MEANING (lines 35, 445-450), so a turn with `chosen` a role swap and `reply` a real meaning change is labelled ROLE. The MEANING reason still appears in `detail` (line 444), so nothing is lost, but the class column understates it. Whether a role swap is less severe than a wrong event is the owner's call.

### 5.4 Other notes
- Pairing is by position (lines 555-558). A dropped or extra turn makes every later row MISSING. This is loud, not hidden.
- `engine_errors` reach the summary and the exit code (lines 562, 592-593). Not hidden.
- A non-string `chosen` or `reply` (not produced by turn-trace) would raise `AttributeError` in `parse_mcl`, which is not caught (only `McLError` is). Exit 1 with a traceback, not 2. Latent.
- `anchor` (the referent for a later "that") is a FIELD-level difference, so it is masked by any RECEIPT, MEANING, ROLE or EFFECT row. Worth deciding whether it is an effect.

### 5.5 Not read
- `scripts/test_trace_compare.py` (if any) and `turn-trace.py` beyond the record writer.
- The P01 runner branch at `lg/p01-runner` beyond `trace-compare.py`.

## 6. The branch moved during the review (read before using sections 1-5)

The packet pins `lg/p09-live` at 2825e4c. When this review ran, the branch in `E:\Git\uknown-lingua-wt\sol` was at 6c0c694, 22 commits later (all after 2825e4c, all on p09-live). The worktree is clean and matches HEAD. Sections 1 to 5 above describe 2825e4c, which is the commit the packet asks for. What HEAD changes in my scope, checked from the diffs only:

**Section 1 (turn.rs), commit 0b35d9b.** `Scope::of` is rewritten (turn.rs:34-60 at HEAD). It now extends the walk into every operator that is not matched above (`_` arm, turn.rs:52-55) and combines the results with `scope.max` over `Scope` (`Direct < Asked < Reported < Supposed < Quoted`, turn.rs:17-29; the most restrictive wins, which is the intent). Effect on this review:
- 1.2a, the operator half (And, Or, Because, SoThat, Before, After, While, Although, Result, Causes, Rel): resolved at HEAD.
- 1.2a, the event half (a proposition-valued role such as `topic` on an `Ev`): still open. The walk extends only `Op` arguments; an `Ev` node ends the branch at turn.rs:42 (`else { continue }`).
- 1.2b (`Not` chain with non-ascending indices): resolved. The index-order condition is gone; only the `seen` vector remains, which prevents revisits.
- 1.2c ("Shall I sell you flour?" still `can_act`): still open at HEAD. The turn.rs diff has one hunk (`of`), so `can_act` is unchanged.
- No test was added for the new walk, so the cases in 1.2 a to c are still needed.

**Section 2 (families), HEAD.** `languages/en/families.txt` grew from 56 to 211 lines; the test at families.rs:511 now expects 35 senses (was 6). The pin test at families.rs:675-697 was not re-checked at HEAD, so the 227-verb pin and the 2.2 findings are for 2825e4c only.

**Section 4 (answers), HEAD.** `when.rs` 204 to 234 lines, `place.rs` 912 to 980, `view.rs` 349 to 352, plus `buying.rs`, `claims.rs`, `holdings.rs`, `movement.rs`, `reach.rs`, `telling.rs` and `day.rs` (+275) that were not in 2825e4c. Not re-reviewed at HEAD. The Day-numbering finding (4.2 a) was checked at 2825e4c only; `day.rs` at HEAD may change it.

**Section 5 (trace-compare.py), HEAD (commit 6c0c694, p09-live).** The packet names `lg/p01-runner` b832357, which is what section 5 reviews. The HEAD diff against b832357 is 20 insertions and 13 deletions:
- 5.3a partly fixed. EFFECT and RECEIPT rows now carry the other differences of the turn in `detail` (the `also` variable). ROLE and MEANING rows still return only the meaning reasons (`detail` at lines unchanged), so FIELD differences such as `errors`, `read` or `verdict` remain hidden by a ROLE or MEANING row. Medium.
- 5.3b fixed. `clean` now requires every digest to agree (exit 1 on a state difference).
- 5.3c and 5.3d unchanged.
- The docstring's exit-status paragraph was updated to match.
- Grammar tables and the record keys are unchanged, so section 5.1 and 5.2 still hold.

Corrections made in this session: section 5.2 aspect citation now text.rs:409-413 (was 384-416). Section 4 and 5 citations were otherwise checked against the source at the commits named.
