# R3 review (agent H3, read-only)

Packet: `E:\uknown-lingua-evidence\packets\R3.md` (with the addition, items 6 to 9).
Branch: `lg/p09-live` in `E:\Git\uknown-lingua-wt\sol`. Head pinned at **4faf0eede683e4c7cced12484f2131669ff0a8e2** (worktree clean, 0 changed files). The branch moved during the review: first pinned at 413b71b080ab1f31d7066a644e0e3a9878753d34, then 21 commits later (413b71b..4faf0ee, the last being the merge of lg/p32c-answers). Item 1 below was first read at 413b71b; its delta is re-read in the item 1 addendum.
Nothing built, nothing run, no edits outside this file. Read as the compiler would, then as an adversary. Most serious first in each section.

Progress: this file is written as I go. Status line per item is at the end of each section.

## 1. `speech/{expect,story,observe}.rs`, and their use in `speech.rs` and `speech/interpret.rs`

### 1.1 Would not compile
None found by reading. Checked against definitions at 413b71b:
- `speech.rs:2898` `worded_parts.iter().filter(..).filter_map(|part| parts[part.id].source)`: `parts` is `Vec<reply::ReplyPart>` (`reply.rs:147-155`, `source: Option<u64>` is `pub(crate)`), `WordedPart { id, complete, price }` (`wording.rs:25-27`). Yields `u64`, which `Story::after` takes as `impl Iterator<Item = u64>`.
- `speech.rs:2898-2904`: `heard` is moved into `Story::after` in the `if let` arm and used by `heard.next()` in the `else` arm. Different branches, so no move conflict.
- `speech.rs:2082-2085` `restore_quotes(&mut self, ..)`: the `conv` mutable borrow (`engage`, line 2036) has its last use at 2080 (`conv.ctx.clone()`); the next `conv` (2128) is a new binding. NLL accepts the call.
- `speech.rs:2093`-area `Trade` literals: both sites add `heard`, `told`, `recent`; `Trade::OLD` (`reply.rs:136`) already has them. No other `Trade {` literal in the crate was checked (see 1.4).
- `interpret.rs:653-657`: `current: Option<&Conv>`, `Suspended` is `Copy`, `resumes(Option<Self>, Anchor, GameTime)` matches.
- `interpret.rs:711-745` (`Form::Nominal`, `Form::Roles`): `reply::kind_of(Concept) -> Option<Kind>` (`reply.rs:352`), `moves::goods(Goods, Concept, Option<u32>, Option<u32>)` (`lingua moves.rs:504`), `moves::roles_repaired(&Message, bool) -> Option<Analysis>` (`moves.rs:760`), `Source::PrecedingTopic` (`interpret.rs:522`), `Form::Roles { agent_is_listener }` (`dialogue.rs:64`).
- `interpret.rs:928-941` (`Form::Story` arms): `Form::Story(question @ (First | Last))` binds a `Copy` value (`dialogue.rs:86`), so reusing `question` in `Dialogue::Story(question)` compiles. `moves::story` (`moves.rs:136-148`) is exhaustive over all five `Story` variants.
- `interpret.rs:1076-1100` (bound block in `interpret_one`, whose parameters include `g: &Ground` and `now`): `Ask { me, asker, now, reg: Register::Plain, g }` (`place.rs:37-44`; `Register::Plain` at lingua `english/mod.rs:547`), `Sought::{Place{id: PlaceId, kind, query}, Unsettled}` (`place.rs:301-305`), `PlaceId(pub u32)` so `id.0` is `u32` (`kernel/id.rs:7`), `Offered::Unsaid` with `PartialEq` (`buying.rs:18-21`), `Dialogue::{AskedToBuy, WhichPlace, Site{id: u32, kind, query}}` (`reply.rs:58-74`). `analysis` must be `mut` for `analysis.missing.clear()`; not checked in the lines I read (see 1.4).
- `observe.rs`: `read_turn(text, &Context::default())` and the `TurnReadings` fields (`declined`, `gaps`, `turns`, `only()`) are used as the compiler would need; `Message::spell`, `canonical`, `Option<&Message>.map(Message::canonical)` checked (`mcl/mod.rs:362`).

### 1.2 Wrong behaviour, or a case to check
**1.2a. Short trade answers bind to a suspended anchor (`interpret.rs:657`, `speech/expect.rs:47-49`). Behaviour as designed, medium.**
- `trading` = `Suspended::resumes(c.suspended, preceding, now)`: the anchor the talk left, of `Offering` or `Buyer{interested: true}`, returns for up to `WAITS` = 5 minutes after the aside and up to `ASIDES` = 2 asides (`expect.rs:13-15`, `43`).
- Smallest input: `Buyer` anchor by "I want to buy flour" (interpret.rs:~178); resident asks "Do you know the way to the inn?"; visitor asks "Where is the inn?" (aside, reply anchor = Place); then "20 for 5 coins" within 5 min. `Form::LotBid` now uses `trading`, so the bid binds to flour (`interpret.rs:961`).
- The stale-binding question is answered: yes, a short answer 5 minutes and 2 asides after the offer binds to it. Bounded by the time window. What stops a deal is in the reply (item 2). Expected per `expect.rs` docs: "still waits for the goods". Actual: the same. Fine if item 2 confirms a bid still needs stock and price checks at delivery.
- Note: `resumes` checks only `now.since(s.at) <= WAITS`, with `s.at` set when the aside starts. The record is not cleared when the visitor changes the item by a new statement that is not a trade; `settled` only covers `DeclineItem` and a visitor's `Refuse`/`Farewell`. A visitor who turns to a new item ("Some salt.") with `Form::Nominal` resolves through `trading` too.

**1.2b. `Form::Nominal` guard is not symmetric (`interpret.rs:~712`). Likely, low.**
- `Form::Nominal(item) if preceding == Anchor::Offering || (trading == Offering && reply::kind_of(item).is_some())`. When the anchor is `Offering` now, any nominal (including a non-goods concept such as a place or person noun) becomes `goods(OfferSale, item)`, and `attention >= TRACK_REFERENCE` is the only guard. The suspended branch requires `kind_of(item)`. The same guard should apply to both.
- Smallest input: after "What are you offering?" (anchor Offering), visitor says "The inn." Expected: no goods candidate (`WhichItem` fragment). Actual: `goods(OfferSale, inn)` if attention allows.

**1.2c. Story records: `asked` and `aside` (`speech.rs:2901-2904`, `story.rs:46-52`). OPEN, to check in item 8.**
- A question about the account sets `recent = [first fresh complete source of this reply]` (`asked`), with no check that the source is in `told`. Whether a `Story` answer can cite a memory the visitor was never told depends on how `recall`/`telling` picks sources. Not settled yet.

**1.2d. Hash coverage of the new `Conv` fields (`speech.rs:3445-3460`). Checked, see section 5.**

### 1.3 Notes
- `moves.rs:134-135`: the doc comment "Ask what the addressee did within the named day..." belongs to `day_account` (line 151). It now sits above `story`. Documentation only.
- `interpret.rs:~1076`: the bound block (`AskedToBuy`, `Site`, `WhichPlace`) runs only for `Dialogue::Ordinary` and single sentences. `analysis.missing.clear()` drops the open roles of that sentence; the reply is then the bound dialogue. Intent per `Open::Indefinite` docs (`interpret`), not checked further here.
- `speech.rs:2082`: `restore_quotes` runs while the line is heard (`engage`), before delivery, and it mutates `convs[at].quote` and `open` even when the plan is later cancelled or overheard. It only restores quotes that the visitor heard earlier in the same pair's talk (`keep_quotes` runs at delivery, `speech.rs:2846`). Intent is stated ("same open prices"). Item 4 (safety) covers whether a restored price can be accepted.

### 1.4 Not read in item 1 (to read next)
- `analysis` mutability at `interpret.rs:1076` (only the uses were read).
- Every other `Trade {` literal and `ReadTrace {` literal in the crate.
- `speech/obligations.rs` (not in item 1, but it is used by `speech.rs` in the same diff).

Status: item 1 read; no compile error; findings 1.2a (design, needs item 2 check), 1.2b (likely low), 1.3 notes.

### 1 addendum: delta 413b71b..4faf0ee (speech.rs, interpret.rs)
Compile, by reading: `debts_between` (speech.rs ~3161) uses `Owed` fields (`obligations.rs:74-84`), exhaustive `OwedKind` (3 variants, mapped) and `OwedState` (5 variants, mapped; `Broken` returns None); `Debt` fields match (`families.rs:24-49`); both Trade literals use `debts: &debts` (a `&Vec` coerces to the `&[Debt]` field). `remember_work` (speech.rs ~3170-3190): `Entry::{Made, Felled, Eaten}` fields match `ledger.rs:127-129`; `Memory::note_work(&mut self, PersonId, &str, &str, u16, When, &Profile)` at `memory.rs:464`; `Kind` is Ord (BTreeMap key). `goods_word` uses `legend::entry(..).class` with `Class::{Thing, Material, Animal}` (`mcl/legend.rs:9`). `Form::{Closeness{name}, Waiting, WhyLeft, Way{mine, goods, possible}}` (`dialogue.rs:68-77`) and `moves::{closeness, waiting, why_left, way}` (`moves.rs:371-394`) match. `hear::met(&people, &minds, listener)(&name)` matches `hear.rs:319`. Other `Trade {` literals use `..Trade::OLD` (h3_tests.rs:121, infer.rs:240, infer.rs:307, og_tests.rs:77). No compile error found in the delta.
Behaviour: 1.2b is fixed at HEAD (`goods_word` guard, interpret.rs ~752). 1.2a: a bid after an aside (`lot_bid`, `AskIf`, moves.rs:591-598) is answered by `bid_for` through the `(Addressee, Speaker, Buy, AskIf)` arm (reply.rs ~1444-1448): a plan, no deed. Stale binding gives a bid reply, not a sale.

## 2. `reply.rs` and `answers/{buying,place,site,exchange}.rs`
### 2.1 Would not compile
None found by reading in the arms read so far (trade_response 879-890, Dialogue::Route/Site 987-1000, DayAccount/DayMore 1062-1100, Story 1102-1140, Family 1122-1138, AskedToBuy, respond_one 1386-1450, wares 1995-2010). `Dialogue::Route { query, .. } | Dialogue::Site { query, .. }` binds the same type in both alternatives.

### 2.2 Wrong behaviour
**R3-2.a `trade_response` places a goods site with `id: 0` (reply.rs:887). Likely, medium.**
- `Some(R::GoodsAt { site: site.clone(), id: 0, mine: !c.neg })`, for "I sell flour at the Ember Plow" style statements, where the place is named by `Arg::Name(site)`. `GoodsAt.id` is part of the response (lead.rs:132) and `response.rs:194` realizes `GoodsAt { site, id, mine }`. The `wares` path (reply.rs:2004) fills `id: id.0`. The bound place id is never looked up here, so `id` is a placeholder 0 for every name.
- Smallest input: "I sell flour at the Ember Plow." (name the place by a player's words; `Arg::Name`). Expected: `id` = the id of the named place (or the arm does not apply). Actual: `id: 0`. Whether `id` is read anywhere after realization (route, anchor) was not checked; `response.rs:194` should be read to confirm it is text-only.

**R3-2.b `trade_response` answers a Sell question with `NotBuying`/`AskGoods` without the place guard (reply.rs ~881-887). Note.**
- `(Act::AskWh(Wh::What), Concept::Sell) if c.agent == Addressee && c.thing == Arg::Asked => AskGoods`: a "What do you sell at the Ember Plow?" (place set) gives the generic `AskGoods`, not the place's stock. Not checked whether the `wares` arm (1596-1601) is reached first for a named place. Likely behaviour note only.

### 2.3 Safety notes (item 4 material, from reply.rs)
- New dialogues carry no deed: `Dialogue::{Site, DayMore, Story, Family, AskedToBuy}` all return `Turn::one(plan, None, latency)` or `Turn::of(.., None, ..)` (reply.rs 1028-1036, 1062-1100, 1102-1140, 1122-1138, 1177-1182). No new `Deed::` site was added in this range; the Deed sites are 1670, 1988, 2102, 2104, 2132, 2277, 2312 (all pre-existing).
- `respond_one` `family` answer (reply.rs ~1394-1399, 1421-1422) returns `None` deed.
- The deed sites are reached from the older reader's `utt.act`, not from the turn reader's `Scope` (see 4.1).

### 4.1 Safety, by reading (question, correction, supposed, quoted lines into deeds)
The turn reader's gate is not wired into answers. `can_act` (plan/turn.rs:103) is called only in tests (turn.rs:240-263). `read_turn` is called only by `speech/observe.rs:49`, which records a verdict and returns no answer. So the answering path (`respond_one`) decides deeds from `analysis`'s `utt.act` and `content`, and no `Scope` check applies to any `Deed::` site.
- **S-1 Supposed line to `Deed::Promise`. Likely, pre-existing, not changed by this range. Medium-high.** Smallest input: "If you pay me, I'll bring you bread." The conditional reader keeps the main clause's act (`constructions/read/conditional.rs:98`: `Utterance { act: main.reading.utt.act, content: Some(content) }`, with the `If` only in `content.link`). "I'll bring you bread" is `Act::Promise` (`constructions/mod.rs:140`). `respond_one` takes `Act::Promise` with agent Speaker and pred Bring/Give (reply.rs:1667-1670, baseline 1528) and returns `Deed::Promise`. `respond_one` never checks `content.link` (grep: no `Op::If` use in reply.rs). Expected: no deed (the line is supposed; `Scope::of` gives `Supposed`). Actual, by reading: a debt is recorded. `Form::Condition` (dialogue.rs:312-317) is the "condition" construction for state and comparison questions, not an `if` clause, so a declarative conditional most likely reaches `respond_one`. Not run.
- **S-2 Question to `Deed::Lend`, indirect request. Pre-existing, by design? Medium.** "Can you lend me the axe?" is read as `Act::Request` with the question kept in `alt` (analyze.rs:1393-1395). `respond_one` sends `Request` with pred Borrow/Lend (no coins) to `borrow()` (reply.rs:1662), which accepts and returns `Deed::Lend` in the same turn (reply.rs:2132). "Can I borrow the axe?" takes the same path (analyze.rs:1397). Consistent with the team's "indirect request stays a request", but a yes/no question here moves a thing. Owner's call.
- **S-3 Question to `Deed::Support`. Pre-existing. Low-medium.** "Shall we build a road?" / "Should we ..." is `Act::Propose` (analyze.rs:1399, `Third(4)`), and `road()` returns `Deed::Support` when an open road project exists (reply.rs:1663, 2277). A question can pledge support.
- **S-4 "Shall I sell you flour?"**: `analyze.rs:1398` gives `Act::Offer`; respond_one sends (Speaker, Addressee, Sell, Offer) to `bid_for` (reply.rs:1444-1448). The reply is the resident's own bid (`bid_for` returns `None` as deed, reply.rs:3022-3036). No sale. Fine at HEAD; it is still a question answered as an offer.
- **S-5 Restored prices (`restore_quotes`, speech.rs ~2082).** `buy()` (reply.rs:2064-2105) closes a deal only at the resident's own `open_quote` and only when `floor_of(p) <= q.coins <= p`; the visitor's bid price is never used as the deal price, and a bid is answered by `bid_for` (no deed). Restored quotes come from `recent_quotes(me, asker)` and are filtered to the same pair and in stock (speech.rs ~2985-2990). The visitor heard them in an earlier talk. No finding; the price is one the visitor heard.
- **S-6 Stale anchor after an aside (item 1.2a).** A visitor's promise "I'll take it" after an aside reaches `buy()` with `open_quote` (reply.rs:1603-1616). The deal is at the open quote, so a stale anchor can only choose a quote the visitor heard; `buy` re-checks ledger funds (2097) and stock (2081). OK.

## PIN CHANGE (read first)
The branch moved again while this review ran: 4faf0eede683e4c7cced12484f2131669ff0a8e2 -> **0f8feefff9aa1bed6a6518049632feaca000afbd** (merge of lg/p28b-conflict, 27 packet files changed since 4faf0ee, 936 insertions). Every finding above that names a file is read at 4faf0ee unless it says 0f8feef. From here on, all reads use an explicit hash (`git show 0f8feef...:path`), so a moving branch cannot mix states. Findings for the 4faf0ee..0f8feef delta are listed in the section "Delta 4faf0ee..0f8feef" below. Re-check any finding against the head before acting on it.
Correction: the earlier "news.rs SURE_AT/THINK_AT private, compile error" suspicion came from mixing two heads. At 0f8feef `news.rs:40-41` is `pub(crate) const` and `place.rs:32` imports them: compiles.

## Delta 4faf0ee..0f8feef (the current pin), items 1, 2, 4, 5, 8
Compile, by reading (at 0f8feef):
- `Family::Waiting(Option<PersonId>)` (reply.rs:37-45): both the enum and its match arm (reply.rs:1141) are updated. `families::waiting(a, whom)` matches (families.rs:259).
- `Dialogue::Withdraw` (reply.rs:85) is matched at reply.rs:1070 and produced by `interpret.rs:796`; `speech.rs:1581` uses it.
- `Form::Waiting { name: Option<String> }` (lingua dialogue.rs:70) is built in `dialogue.rs:355` and matched in `interpret.rs` by `Waiting { name: None }` and `Waiting { name: Some(name) }`. No unit-style `Self::Waiting` remains in lingua (grep).
- `moves::waiting(Option<String>)` (moves.rs:379) and `moves::withdrawal()` (moves.rs:388) match their callers.
- `Trade` gained `chain`, `episodes`, `beside`: all three are in `Trade::OLD` (reply.rs) and in both full literals (speech.rs:2143 and 2369; each literal names all three). `families::Ask` has `chain` and `episodes` (families.rs:67-69); `families::Reply { plan, source, words: Option<lead::Response> }` and `Beside { source, words }` (families.rs:73-84) match the uses at reply.rs:1140-1150 and respond_one ~1437. `Into::into` from `lead::Response` to `ExplicitResponse` exists (reply.rs ~188).
- `respond_to` (reply.rs ~862-868): `if let (Some(extra), [part]) = (beside.into_inner(), t.parts.as_mut_slice())`: the borrow of `t.parts` ends before the next use. Compiles by reading.
- `BEFORE: u8 = u8::MAX` and `Bond::Resumes` (plan/turn.rs:124-135): exhaustive matches on `Bond` are not checked here (see worker B, item 3).
- Not compile-checked: `crate::chain::Chain` derive `Clone` (`show_chain` clones it; chain.rs derives at lines 25-63 were not all read).

Behaviour, delta:
- **D-1 (NOTE) `Dialogue::Withdraw` answered with `R::Agreed`** (reply.rs:1070). A visitor who takes back a claim gets the "agreed" reply, same as a payment withdrawal. Expected: the reply should say what was taken back (or no reply). Actual: a bare agreement. Confidence likely. Not a safety issue (no deed).
- **D-2 (NOTE) family `None` now says "I don't know" as an assertion** (reply.rs ~1147, `Turn::one(plan(Act::Assert, None, Certainty::DontKnow, reg), None, latency)`). An unanswered "How well do you know X?" becomes a DontKnow assertion rather than `R::NoRecord`. Intended, presumably; confirm the wording is not a claim the resident did not make.

## 4. Safety, delta at 0f8feef
- The delta adds no `Deed::` site (grep: the deed sites at 0f8feef are reply.rs 1686 (Promise), 2004 (Sell, counter), 2118 and 2120 (Sell, buy), 2148 (Lend), 2293 (Support), 2328 (Sell, gift); the same six sites as before, shifted).
- `Dialogue::Withdraw` and `Family::Waiting` carry no deed (`Turn::one(.., None, ..)`, reply.rs 1070 and 1141-1152).
- `respond_to` writes `part.response` from a family answer for a single-part reply only (reply.rs ~862-868). It cannot add a deed.

## 1.2c closed
- `Story` sources: `telling::about` (telling.rs:100-108) accepts any memory whose fingerprint matches `source` (no check against `told`). The sources that reach it come only from `tr.told.first/last` and `tr.recent` (reply.rs Story arm), and `recent` is set only from the sources of earlier told parts (`Story::asked`, `story.rs:46-49`; `Story::after`, `story.rs:37-39`). A question therefore cites only memories the account already told. No defect. Closed.
- NOTE: `Answer::NotTold(_)` gives `R::Decline` (reply.rs Story arm). A withheld detail is refused as a decline, which tells the visitor that a withheld memory exists. Privacy trade-off; owner's call.

## 5. Determinism (at 0f8feef)
- Hashed, new `Conv` fields: `asked` (speech.rs:3521, tag 0x68), `story` (3524-3528, tag 0x6B: day, at, aside, told and recent sources), `suspended` (3529-3531, tag 0x6A: anchor Debug, at, asides). `Anchor` is hashed through `format!("{:?}")`, so a new variant changes the digest. Good.
- Hashed, `Pending`: `heard_at` only when `heard_at.day() != due.day()` (3551-3553); `before.denies` (3568); `before.information_only`.
- **H-1 (NOTE, likely low) same-day `heard_at` is not hashed while a "now" answer depends on the exact second.** `when::span` for `Time::Now` returns `[heard, heard+1)` (when.rs:136-138), and `news.rs:82-89` and `own.rs:140-155` use `Time::Now`. Two runs that differ only in the second a line was heard, on the same day, give equal digests and may answer differently. Needs two runs whose state is otherwise equal, so the risk is small; the cheap fix is to hash `heard_at.0` always when the line uses `Time::Now`, or always.
- The Minds hash covers the withdrawals: `know/lib.rs:334` `hash_withdrawn`, which is hashed only when non-empty and stored per listener in id order (`withdrawn: Vec<Vec<Withdrawn>>`, lib.rs:168). Deterministic.
- `Chat.withdrawn` (speech.rs:749) and `Chat.heard` are transient: cleared in `route` (speech.rs:1347) and drained in lib.rs:486-491; the effect is in `Minds` (`take_in_heard`, `withdraw_last`). Not hashed as such.
- NOTE (comment): the doc comment on `Chat.withdrawn` (speech.rs:746-747) says "drained and hashed as `heard` is". `heard` is not hashed in `hash_into`; only its effect in Minds is. The comment is wrong, the code is fine.
- `Chat.chain` (speech.rs:745-746): "a copy, in no hash". Deterministic only if `show_chain` is called from a deterministic, hashed-state path. Not checked (NOTE).
- Iteration order: `withdrawn` is pushed in the listener loop order of `route` (speech.rs ~1582), a Vec built from ordered structures; `remember_work` uses `BTreeMap` keyed by `(PersonId, &str, Kind)` (speech.rs ~3180). No HashMap iteration found in the new code.

## 8. Story, status
- `Form::Story` / `Form::Why` arms (interpret.rs ~928-941 at 413b71b, unchanged at 0f8feef): order is alive+Next (DayMore), alive+First/Last, nearest, Why with nearest and no preceding anchor, else Ordinary. Each arm is reachable; `nearest` implies `alive`. No defect.
- `speech/story.rs` `after`, `asked`, `alive`, `nearest` (read in full at 413b71b): no defect found.

## Item 1, check of the coordinator's note (at 0f8feef)
- The coordinator wrote that "the view is used by speech/observe.rs now". At 0f8feef it is not: `view_of` (speech/view.rs:135) has no production caller. Its only callers are in `view.rs` tests (lines 244-265). `speech/observe.rs` does not mention `view` and reads only `read_turn` (observe.rs:49) and a verdict. If the wire-in is meant for this branch, it is not in the code at this pin.

## Completion of R3 at 68f7f91

Pin: `lingua-graph`, commit `68f7f9120b003ff8d93485ad49f7b1011b990e7a`. The sections above preserve the earlier review and its pins. This addendum covers items 3, 6, 7 and 9, the P28c and P29c merges and coordinator changes 2983d9f, 05ddc92, 8afca36 and 6211c92. Static inspection only. Inputs below are proposed checks for the final validation. No builds, tests, lints, engine runs or holdout access.

### Would not compile

No definite compile error found in these sections by reading. Checked the new Story arms against the enum and copyable payload, the two full Trade constructors and Trade::OLD, the borrow around clearing c.story, P29c module visibility and copied conflict fields, the method enums and the graph node cloning and ID offset types. This does not substitute for the compiler or evaluate warnings under a deny-warnings gate.

### 3. English moves, responses, lead, turn sequence and port

- **[High] Alternative readings lose conditional scope.** `turns.rs:792–819` calls link_clauses, marking the base moves at both ends of If/Unless bonds Supposed. It then replaces individual moves with attachment variants or sequence alternatives that were generated before those marks. A conditional with an ambiguous attachment on its proposal, for example “If you pay me, I'll buy grain at the market”, should keep both endpoints scoped across every variant. A substituted move can be Direct while the graph still carries an If bond. Recompute final scope from all bonds after assembling each reading or carry the inherited scope through replacement.
- **[Medium] The product of sentence alternatives can exceed the move limit or drop valid alternatives.** `turns.rs:877–893` checks longest prefix plus shortest suffix once, then appends all pairs. With seven moves in the prefix and a following sentence with one- and two-move alternatives, the nine-move result survives although Turn::validate rejects it. Conversely, prefix lengths one and eight followed by a one-move sentence throw away the valid shorter continuation. Bound the length and count on each pair and mark the search as truncated when a pair is omitted.
- **[Medium] Quotation followed by a reporting clause is cut into separate sentences.** For “\"Will you buy bread?\" she asked.”, `sequence.rs:157–163` ends a sentence at the closing quote once it sees the space. The attribution cannot be associated with that question, even though `turns.rs:426–450` has logic to account for reporting words outside a quote. Recognize trailing attribution in the sentence cutter, using the same reporting-head evidence the turn reader accepts.
- **[Low] Repair swaps every deictic person in the proposition.** `moves.rs:827–850` swaps all Speaker/Addressee entities, including an independently specified person in an embedded role. A question with both the corrected actor and a separate “my grain” owner can silently turn into “your grain.” Bind the corrected role and clarify dependent roles whose interpretation remains open.

### 6. Withdrawal and incoming testimony

- **[Medium] A bare withdrawal can target a claim unrelated to the correction.** `town/src/lib.rs:489–490` passes only listener and teller. `know/src/withdraw.rs:131–143` takes the newest remembered told source even if the pair has changed subjects or enough time has passed to start a new conversation. After discussion of one report followed by a different report to the same person, an unbound “I was wrong about that” selects the second, rather than asking which claim is intended. Resolve the delivered conversational referent and call the withdrawal by explicit claim or occurrence. A bare form without a uniquely grounded target should leave beliefs intact.
- **[Medium] The retraction history changes the cost of the same claim based on unrelated withdrawals.** `withdraw.rs:74–76,89–92` consults a 64-entry FIFO per listener, then blocks any other claim of the same verb and mode from that teller. A legitimate correction of one person's distinct sale can exhaust the allowance for another sale. Conversely, after 64 intervening distinct eligible withdrawals from other tellers, a previously exhausted allowance is forgotten. Tie allowance to the retained claim or occurrence and teller, with a stated, measured retention rule.
- **[Medium] Propagation would retract endorsed information and can acknowledge a correction that never happened.** The opt-in is still disconnected from production, as decision 266 records. With it on, player → A, independent witness → A, A → B, player retracts from A: `withdraw.rs:85–95,206–218` refreshes A and queues B based on a matching claim even if an independent source still supports it. `withdraw.rs:223–230` removes the queue entry and returns the claim even when withdraw_held rejected or found no matching source. It also lacks the account ID needed to withdraw an occurrence-specific report. Keep identity of the source actually conveyed, recompute support after applying the replacement, and consume the queued correction only with the intended delivery outcome. Keep alternate testimony intact.
- Separate current sources are not removed wholesale. `withdraw.rs:85–92` removes or trims the selected source and refreshes the surviving views. The ordinary teller path (`telling.rs:187–201`) charges a found-out contradictory repeat when its same-source exception fails. An unsupported first correction is intentionally free under the documented rule, and a bare rejected retraction does not create its own lie record.

### 7. Attachment, turn moves and Story forms

- **[Medium] A composed turn silently drops attachment alternatives and gaps.** `turns.rs:231–248,280–300` takes moves.remove(0) and discards attach::Attached.gaps inside composed_part, while message_part carries the alternatives and gaps. Try an embedded question with “fight with John” (opponent or alongside) or a known unprojectable beneficiary phrase. The selected reading may have no gap where the direct construction would have declared ambiguity or an unsupported phrase. Preserve alternatives and gaps with the same bounded composition policy.
- **[Medium] Noun attachment deletes a place.** `attach.rs:198–214` describes a nominal attachment, but its implementation only removes the role from the event or keeps the original; no corresponding nominal relation is added. For “buy grain at the market” the candidate first in order may be a bare buy with no market anywhere in its graph. Mark the nominal attachment unsupported if it has no carrier, or represent it explicitly.
- **[Medium] Story About can bind a different event than the one told.** `speech/interpret.rs:993–1004` scans all recorded events of the day and selects by topic, ignoring the delivered list. With two separate remembered axe trades, where the visitor heard only the second, “Tell me about the axe” can choose the first. State is no longer covered by the earlier item 1.2c conclusion. Prefer delivered source IDs, require a unique match or ask which event, and route an explicit request for untold events through a fresh disclosure decision.

### 9. Methods, telling, claims and day accounts

- **[Medium] A stock belief becomes advice that a person sells the stock.** `methods/how.rs:147–175` makes a Buy step for any holder with stock belief, independent of evidence that the holder sells. `answers/ways.rs:43–57` presents that step as someone who sells it. Given a resident known to have bread who does not sell, “How can I get bread?” should suggest asking or report uncertainty. Bind seller status separately from possession.
- **[Medium] Affordability compares the wrong lot.** `methods/how.rs:132–141,172–174` matches a quote by pair and kind without checking that it covers the requested quantity. A one-loaf quote plus enough for that quote can mark a purchase of two loaves feasible. Require a quote for the proposed lot and apply the same invariants the sale needs. This concerns method advice; it does not change ledger enforcement.
- **[Medium] Forward evaluation fabricates goods through blocked or unknown prerequisites.** `methods/after.rs:83–106,114–123` applies any step that is not Blocked and treats Tool/Input/Facility as no-ops. In an incomplete bake method with missing grain/flour, the Make step can still have State::Holds and add loaves. An Unknown Receive also adds goods. Check prerequisite completion and carry uncertainty to outcomes. The whole-method helper currently has no production caller, but after is used by ways.
- **[Medium] Contradiction and withdrawal are conflated in the read model.** `answers/claims.rs:52–71` infers Withdrawn if a teller appears in both sets, even where no withdrawal was admitted. It also draws contradictory source names only from aggregated held views, unlike the supporting-side enumeration via sources_of; a merged view can hide additional deniers. Use actual withdrawal records and per-source evidence in both directions. The positive case of no supporting report plus one denying report also needs an answer path that can repeat the denial.
- **[Low] Day-account deduplication can hide a separate event.** `answers/day.rs:98–107` compares consecutive rows only by verb and ID list, apart from minute, source, quantity and amount. Two separate same-pair sales can collapse, removing the second from story follow-ups. Deduplicate repeated observation of an occurrence by occurrence identity, or explicitly aggregate quantities. `answers/telling.rs:100–104` does recheck existing story privacy before reconstructing event detail. The earlier numbered-day issue remains outside this addendum.

### P28c, P29c and coordinator integration

- **[High] The deed veto can use the wrong move and is conditional on a profile.** `plan/turn.rs:225–233` treats an unrelated direct proposal or refusal as enough to make a conditional or quoted proposal on the same line pass the whole-line check. An otherwise clear “If you pay me, I'll bring you bread. Bring me an axe.” needs the specific conditional promise to have no authorization even with the adjacent direct request. The predicate ignores gaps, truncation and the absence of turns. `speech.rs:1491–1494` reads without the actual listener context and skips the check under several listening/profile conditions. `speech.rs:2468–2472` only vetoes an already constructed deed. Bind each proposed deed to its own selected Direct move, including legacy/profile paths, and permit clarification for uncovered or disputed action evidence. Check both this mixed graph and the current motivating conditional under each supported profile.
- **[High] Source and opponent disclosure uses the resident's familiarity instead of the visitor's permitted names.** `answers/sources.rs:55–63` and `answers/quarrels.rs:64–72` use `answers/day.rs:177–179`, which only consults the resident's familiarity. In a town that tracks the visitor's known names, a resident can name a source the visitor has never met. P29c also explicitly omits confidence/private-source rules in sources.rs:7–8. Consume both speakers' name permissions through a shared disclosure projection and carry source confidentiality or use anonymous provenance until it can be checked.
- **[Medium] Explicit truth questions have no decision consumer.** P28c's “Is it true that …?” wrapper exists in `lingua/src/english/turns.rs:542,594–607`. The main path uses family_question (`town/src/speech/interpret.rs:666–671`), whose reader does not consume this lead. P29c's `answers/sources.rs:171` is never called. Keep the proposition as an argument to an explicit information-only dialogue, resolve it to a held claim and call the same evidence assessment as follow-ups.
- **[Medium] Conflict role directions and uncovered cases change the question.** `answers/quarrels.rs:39–59` uses symmetric against/between for both sides of directed Attack. If the resident attacked someone but was not attacked, “Who attacked you?” can cite the resident's attack. “Were you attacked?” is naturally unknown agent plus known patient and has no corresponding arm. `answers/conflict.rs:197–204` additionally drops beasts and unnamed opponents for the who queries, which can induce a flat negative despite a record. Filter by directed roles for Attack, use symmetric roles only where licensed and retain explicit unknown or beast participants.
- **[Medium] Unbound dispute pronoun selects a clash without evidence of reference.** `answers/quarrels.rs:113–118` lets an empty recent list match any recent clash for an unbound “What did they fight over?” and otherwise does not respect the story aside marker. `speech.rs:2926–2933` updates story sources for story dialogues only, so an ordinary conflict answer does not create the referent this code expects. Store the delivered conflict reference and require a bound participant or a current disclosed conflict ID.
- **[Medium] Answering provenance by rerendering can lose or misattribute it.** `answers/news.rs:341–347` finds the first current claim that renders the same canonical message, with certainty and relative time derived anew. Next-day “How do you know?” can lose the source of a still-held news item when “today” changes to “yesterday.” Two claims which render identically can return the wrong sources. Attach claim identity to the delivered answer, as done for some story fingerprints, and use current evidence on that identity.
- **[Medium] P29c date repair substitutes the record day for the date expressed by Yesterday/Tomorrow.** `answers/recall.rs:659–679` maps all three labels through day_word(record.day, now). A stored “yesterday” on day 4, retold day 5, must identify day 3 or preserve explicitly quoted words, but the code says “yesterday” for day 4. The raw report path in `speech.rs:2475–2492` also still uses e.words and the original semantic plan, with no established date reference beyond the stored question. Resolve each relative expression against the time at which it was spoken. Test Today, Yesterday and Tomorrow, separately from the already logged numbered-day discrepancy.
- **[Medium] 6211c92's unknown-word gate misses prebound families and compound clauses.** `reply.rs:1461–1464` checks only respond_one and explicitly bypasses lexical checks for !whole. `reply.rs:864–869,1184–1201` routes prebound Family directly to conversation. The smallest dispatch check supplies Family::Known or Family::Matter plus an Analysis with an unknown in the relevant clause. Expected clarification before evidence lookup. The family branch can answer or say WhichClaim. Apply one common clause-local prerequisite, preserving intentional open roles.
- **[Reviewed, no new defect found]** 8afca36 includes the full heard_at second in the Pending hash when event memory is on and retains the former cross-day condition. This addresses earlier H-1 on the inspected memory-enabled paths. No digest reruns were performed.

**Counts for this addendum**: 3 high, 18 medium, 2 low, 0 definite compile blockers. **Scope limits**: static review of the named files and their directly relevant call paths. Broader family-routing changes after these merges, campaign behavior, sizes, digests and execution of every acceptance line remain unverified. Earlier findings remain at their recorded pins unless explicitly reopened here.

## Runtime (B-heavy at `0dd2057`, 2026-12-19)

Run with `CAND chat --script` (seed 1, full profile, lab output in `I:\UnKnow-Lingua\validation-0dd2057\post\lab`, `lab2`, `lab3`; table in `post\R3-checks.tsv`). CAND SHA-256 `260FE89A3F306684F3D6AF3D874F34B25D85FB5DFC4F0F2CF6EECC1662BB022A`. `/why` shows the moves of the turn reader without scope or links, so scope defects (items 1, 2) cannot be confirmed or excluded in the lab. Inputs for the rows marked D-guess were written by D and could not be made to give the situation the review describes (names that do not exist in seed 1, `/knows` refusals `name` and `concept`, unknown words); they are not evidence for or against the finding.

| id | severity | result |
|---|---|---|
| R3-1 | High | not exercised: no deed under full, dev, dev-economy |
| R3-2 | High | not exercised: no deed under full, dev, dev-economy, dev-talk, nor with the host |
| R3-3 | High | D-guess: not testable (claim cannot be planted) |
| R3-4 | Medium | D-guess: not reproduced |
| R3-5 | Medium | CONFIRMED |
| R3-6 | Medium | D-guess: not decidable |
| R3-7 | Medium | D-guess: not reproduced (no trust change visible) |
| R3-8 | Medium | unit-test only (D) |
| R3-9 | Medium | D-guess: not testable |
| R3-10 | Medium | not reproduced |
| R3-11 | Medium | not testable (setup unreachable) |
| R3-12 | Medium | not reproduced |
| R3-13 | Medium | D-guess: not reachable |
| R3-14 | Medium | D-guess: not reachable |
| R3-15 | Medium | D-guess: not testable (claim cannot be planted) |
| R3-16 | Medium | D-guess: no held claim reachable |
| R3-17 | Medium | CONFIRMED (flat 'don't know' despite a record) |
| R3-18 | Medium | not reproduced |
| R3-19 | Medium | PARTIAL (source lost next day) |
| R3-20 | Medium | D-guess: not testable |
| R3-21 | Medium | D-guess: family not prebound |

Counts: CONFIRMED 2 (R3-5, R3-17), PARTIAL 1 (R3-19), not exercised 2 (R3-1, R3-2: no deed in 4 profiles, the veto path is not reached), not reproduced 3 (R3-10, R3-12, R3-18), not testable 1 (R3-11), D-guess 11 (R3-3, 4, 6, 7, 9, 13, 14, 15, 16, 20, 21), unit test only 1 (R3-8).
