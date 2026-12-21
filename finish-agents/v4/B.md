# Lane B: answers and memory (`town/src/answers/**`, `memory.rs`, `basis.rs`, `reply.rs`)

Do one round per message from the lead. Read COMMON.md first.

How a basis gets out: `respond_one` (reply.rs, `fn respond_one`) returns only `(SpeechPlan, Option<Deed>, u32)`, and `respond_to` builds the `Turn`. The existing side channel is
`Trade.beside: Option<&RefCell<Option<families::Beside>>>` (`answers/families.rs`, `struct Beside { source, words }`), read near the end of `respond_to` ("Only for the reply of one part").
Extend `Beside` with `basis: Basis` and `why: Option<Message>` (derive `Default` for it if it can be) and copy them into the part there. Where a family returns a whole `Turn`, use `with_basis`/`because`.

## Round 1
**Z5, town side (PLAN.md 129-165).** Steps 1 and 2 are done by the lead. Yours:
- Step 3: `memory.rs`: `Kind::Decision` (ALL 8, "decision"), `Mem.why: Option<Message>`. 7 literals `Mem {` in the workspace get `why: None` (`grep -rn "Mem {" --include=*.rs crates`).
  The line format: the message is the LAST field and may hold ` | `, so a thirteenth `|` field cannot be told apart. Write a decision's line with the tag `UK-MEM-2` and the fields `...|from|<length of the mcl text in bytes>|mcl text|why text`; every record without a `why` keeps `UK-MEM-1` byte for byte. `parse_line` reads both.
  Where `Memory` picks by kind (`grep -n "Kind::" memory.rs`, `impressions`, caps), treat `Decision` like `Move`; the same for `match`es in other files (`grep -rn "memory::Kind::\|Kind::Summary" crates/town/src crates/app-headless/src`).
- Step 4: `decision`, after `memory::talk` as the pattern.
- Step 5: already checked by the lead: `speech.rs` notes only HEARD lines (`memory::heard`, around line 3361) and a talk. So write `memory::said` and one call at the delivery block in `speech.rs`
  (`fn` with `let deliveries = self.route(line.clone(), ...)`, around 2887; the meanings are in `worded_parts`/`main_meaning`, `fresh`, `understood`). You may edit that block only. Behind `self.organic.basis && self.organic.memory`, so nothing moves with it off.
  In the same place: for every delivered part with `why: Some(w)`, note `memory::decision(p.me, p.speaker, <meaning of the part>, &w, when, &profile)`.
- Step 6: reasons. The arm `Name` with the owner the addressee in `respond_one` (`grep -n "Concept::Name" reply.rs`), `answers/own.rs::{refusal, plain_refusal, refuse_kin}` and what calls them, `answers/requests.rs::reply`, `answers/takeup.rs` declines.
  The reason is the one the code decided by: not known -> `Know agent:speaker patient:addressee negative`; disliked -> `Like ... negative`; a secretive nature -> the general wish not to tell (`Want .. Tell .. negative`). Build it with `Say::..message()` (look up its real name in `lingua/src/english/say.rs`) and bind speaker and addressee to the world's ids the way `memory::heard` does.
- Step 8: `answers/recall.rs::answer`: the question is `AskWh(Why)` of `Refuse`, `Tell` (negative) or `Say` with the addressee as agent (lane A writes the reader; see COMMON section 5). The last `Decision` toward this asker since `a.since` -> "Because I do not know you.". `Op::Because` exists (`say.rs:497`); if a bare reason clause cannot be worded, add `lead::Response::Because { reason: String }` whose text is "Because " + the reason's own sentence with a small letter unless it begins with "I" or a name. None -> `lead::Response::WhyWhat` "Why what?" with `Basis::Formula`.
  First look at what `Dialogue::{RefusalReason, WhichReason, StockReason, WaresReason}` answer today: those keep going first.

**Z7 (PLAN.md 364-379).** `Memory::consolidate` at the end of `impl Memory`; the call in `board.rs` at `cx.soc.minds.fade(` (about 356), before it, for each of `memory.people()`, only with `Organic.memory` and `Organic.basis` (the second so that old goldens stay). `Chat` gives `memory_mut()`.
"How often" in `answers/recall.rs` (`lead::often_said`): a `Summary` with `Aspect::Habit` first.

## Round 2
**Z6a (PLAN.md 340-361).** `answers/query.rs` exists with another shape (`Ask`, `Found { plan, certainty, source }`, `reply`, called by `last_resort` in reply.rs) and answers three questions about the board.
Move it to the contract of COMMON section 5: keep those three as the source "requests", keep `last_resort` working by calling `query::answer` (it has no `tr` today: pass it). New `answers/selfmodel.rs`: the self as messages with world ids (name, trade, home, work, age, kin from `bio`, the routine slot now and tomorrow; `plans.rs` already reads the routine).
Match: same event concept, each role the question gives agrees (`Who::covers`, `Site::covers` in `mcl/gist.rs`; for wide claims compare nodes), the asked role is filled in the record. Order of sources and ties as in the plan; no guess.
`AnswerFamily` is `answers::modes::Family` (`modes.rs:29`, `ALL` 9 -> 11 with `Own`, `People` at the end; look at what else is indexed by it: `Modes`, the lab's `/settings`). New arm in `respond_one` right after the `family` block.
With `tr.basis` off the mode `Own`/`People` behaves as `Legacy`, so nothing moves. In `Selected` the new way answers only when it finds something, else the old arm.
Set `Basis` in everything these two families say, also in the old arms `answers::own`, `answers::people`.
The differential test of step 5 is for later; write the differences you can see by reading into `docs/measures/query-diff.txt`.

## Round 3
**Z6b (PLAN.md 438-450)** with families `Place`, `News`, `Time`, `Holdings`, `Plans` (step 1-2; the rest is for later), **Z2b (580-592)** `answers/canon.rs` and the referral in `fallback.rs`, **`answers/coined.rs`** (PLAN.md step 5 of Z11, line 505; the data is `tr.learnt`), **Z4 (529-536)**: every arm of `respond_one` and `conversation` gets its basis.
- Canon (shapes in COMMON section 5). Names only from a belief that carries them: the belief says WHICH entry (`Ent::Canon(id)`), the entry gives the name. A resident who holds only "a king exists" says "There is a king. I do not know his name." without "his": "I do not know the name."
  Bind the reader's description (`Desc King`, `Desc Sea`, `Arg::Thing { concept: King, .. }`) with `g.sim.world().canon.by_concept(..)`. Only with `tr.canon`.
- Z4: the `debug_assert!` sits at the end of `respond_to`, only with `tr.basis`, for parts whose act is `Assert`. A single fall-back there may set `Formula` for acts that state nothing; it must not hide an `Assert`.
