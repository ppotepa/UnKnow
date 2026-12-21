# P03 inventory: routes, state and effects of a typed line in Town (S2, read-only)

Base commit tree: `E:\Git\uknown-lingua-wt\baseline`. All paths are under `crates/town/src/` unless marked. `S` = speech.rs, `I` = speech/interpret.rs, `R` = reply.rs, `PL` = answers/place.rs. Nothing was built or run; every claim is from reading code.

## Headline
No question reading can reach `Chat::apply`. `respond_one` returns a deed only from Farewell (R:1323), requests (answers/requests.rs:216), Promise/Accept/Propose of a taken price (R:1475,1486,1508,1526), Promise to bring (R:1531), borrow (R:1523), road (R:1524) and bring (R:1560). The `Deed` enum has no resident-buys variant (R:27-33), so "Do you want to buy?" can only become words. The two real barriers are `Trade.guard_sales` (R:811-818, Sell only) and `ambiguous_action` (S:2417-2421).

## 1. Route of a typed line (P pure, C writes conversation state, W writes world)

| # | Function (file:line) | Class | What it does |
|---|---|---|---|
| 1 | `Life::say` lib.rs:468 | W | `one_purse` before and after (lib.rs:469,471); calls `say_inner` |
| 2 | `Life::say_inner` lib.rs:475 | C+W | seeds wide memory once (476-479); builds `Ground` with `quote: None` (481); `chat.say_with` (483); then `hear_held` into minds for each `take_heard` and `overheard.take_waiting` (485-490): this is a mind write |
| 3 | `Chat::say_with` S:1317 | C | sets `used`, `next_id`; calls `route(.., may_answer=true, minds)` |
| 4 | `Chat::route` S:1323 | C | `expire` (1324, drops stale convs, S:1239), clears `heard`/`kept`, counts line, `note_history` (1328), `take_clarification` (1342, consumes the one slot, S:1165), clears `exchange.in_focus` (1344-1352), `emit` (1359), then per-listener loop 1362-1568, then selection 1572-1627, then engage loop 1629-1668, then `floor.note_turn` (1674) and `seen.push` (1676) |
| 5 | per-listener hearing, S:1368-1420 | C | whisper skip, overhear noise, `delivery::clarity`, `delivery::hear` (logs `log_heard`, S:1408), or old-mode `blur` (S:1413) |
| 6 | `Chat::interpret` I:530 | P (`&self`) | `direct_question` projection (I:535), else `composition::parses` (I:540), `bind_questions` per turn, `select_questions` (I:557). Called only when `player && grammar && intent && !blurred && (attention||repair)` (S:1449-1453); else plain `Engine.analyze` plus `graph::trouble` (S:1455-1467) |
| 7 | `Chat::bind_questions` I:569 | P | binds each composed question, refuses the turn unless every part is a clean Ask/Request (I:590-596); sets `before.information_only = questions>1 || embedded` (I:622) |
| 8 | `Chat::interpret_one` I:629 | P | maps the reading to a `Dialogue` (`Form` match I:687-1000); reads `Conv` (`anchor`, `follow_topic`, `claim`, `open`, `locations`) but writes none; resolves `Day::resolve(now)` at hearing (I:1021-1023) |
| 9 | `lab` ReadTrace push S:1471-1477 | C (lab only) | one record per listener, selected or not; no ground, no clarification, no selection flag |
| 10 | selection S:1572-1627 | P | addressee, else named, else most engaged, else greeting rules (`greeting_answerers` S:1747, `open_line` S:1689) |
| 11 | `Chat::engage` S:1971 | C+W(minds) | creates/updates the `Conv` (1975-2012), `ctx.next_turn` (2022), engagement (2042-2045), `ingest_message` (2049); `speak_decision` writes mind state and a prediction (S:2084, minds.rs:688-712); builds `Trade` (2099); PREVIEW `respond_to` (2103); `conv.mentions`/`last` (2107-2109); superseded `pending` dropped (2119); pushes `Pending` (2132) with latency only |
| 12 | `Pending` S:459 | C | the immutable anchor: `heard`, `dialogue`, `before`, `gap`, `line`, `completed`, `because`, `due`; no hearing time field |
| 13 | `Chat::tick` S:2237 | C | from `chat_tick` lib.rs:571-582; `expire`, `settle_days`, `settle_watches`, takes due pendings, `line_in_the_way`, `speak` |
| 14 | `Chat::speak` S:2287 | C+W | cancels if out of range, superseded (`newest != because`) or asleep (2307); `restore_quotes` (2312); `repair` words (2330-2383); `earlier` respond_to on a clone (2389-2390); FINAL `respond_to` (2402), writes `conv.ctx` back (2404) |
| 15 | `respond_to` R:777 | C (only `ctx`, plus RefCell outs `told`, `line`) | returns a `Turn`; see below |
| 16 | guards S:2417-2421 | P | `ambiguous_action`: information-only or an `earlier` part with a deed or recall turns the answer into a bare Clarify |
| 17 | `Chat::apply` S:3185 | W | the only world write of a reply: Sell (3193), Lend (3228), Promise (3253), Support (3188), Leave (3187); called once, S:2509 |
| 18 | wording S:2522-2622 | C (reads `lang`, writes `vary`) | `wording::realise` (wording.rs:38-55) tries migrated port, then compatibility, then `Engine.realize_varied`; `lost` tracked at wording.rs:55,107 |
| 19 | delivery S:2755 | C | the spoken line is fed back to `route(.., may_answer=go_on, None)` (not as a player command: `player` needs `!resident(speaker)`, S:1449) |
| 20 | after-delivery writes S:2771-2910 | C | `last_said`, `locations`, `ctx`, `mentions`, `refs`, `open`/`quote`, `exchange`, `claim`, `anchor`, `reports`, `follow_topic`, `clarification`, turns |

`respond_to` calls. Preview (no state change besides a discarded `ctx` clone): S:2103 in `engage` (only latency and Some/None are kept; the Turn is dropped), and S:2390 for `before.question` on `ctx.clone()` (its deed is blocked by S:2417). Final: S:2402 only, whose `ctx` is stored (S:2404), whose deed is applied (S:2509) and whose lies are told (`lies_told`, S:2473). Inside `respond_to`: R:779-788 `context::decide` is pure; R:793 builds RefCells for lies and recalled line; `told`/`line` are drained at R:822-823, so a preview collects lies it never tells.

Where a question becomes an action: never inside `respond_one` for AskIf/AskWh. The change from words to deed happens (a) upstream in `interpret_one`, which turns a confirmation, `TakeNamed`, `TakeSelected`, `Goods::Take` into a `Promise Take` reading plus `Dialogue::Take(q)`/`Select(q)` (I:699-770, I:889-900, I:463-470); (b) in `respond_to`, where `selected` binds the quote (R:794-798) and `guard_sales` demands the Sell thing equals it (R:811-818); (c) in `buy`/`counter` (R:1922-1963, R:1834-1855) building `Deed::Sell`; (d) at `apply` after the recheck `in_stock` (S:3194). `intention::meant` (R:1138-1142) can rewrite a wish into a request before this.

Preview/final divergence found: `restore_quotes` runs only in `speak` (S:2311-2313), so the preview sees `tr.open` empty (S:2088) while the final may see restored quotes. Preview and final can disagree on silence (no `Pending` is made when the preview is None, S:2124).

## 2. Smallest observation point (decides P09)
Best point: S:1629-1635, inside the `for (turn, (i, looking)) in chosen` loop, immediately before `self.engage(...)` and after `follow_up`. It runs once per line per selected listener, never from `speak`, `tick` or either `respond_to` preview, and before any `Conv` write for that listener. `route` is entered once per typed line (S:1317-1321) and again only for a resident's reply (S:2755), where `u.speaker` is a resident; filter on `!g.resident(u.speaker)` for typed lines.
What is missing at that point: `cx` (made at S:1445 and dropped), the `trace`/`Choice` (destructured at S:1451), `repair`/clarification (S:1450, `Clarification` has no `Clone`, S:444), `blurred`/`attention`/`addressed` (loop locals). So the loop must keep a parallel `Vec` next to `readings` (S:1567-1568).
Signature it would need (no change to existing public items):
```rust
pub struct Observed<'a> {
    pub line: u64, pub speaker: PersonId, pub listener: PersonId, pub conv: Option<u32>,
    pub heard: &'a str, pub blurred: bool, pub addressed: bool, pub attention: bool,
    pub cx: &'a LanguageContext, pub clarification: Option<&'a Clarification>,
    pub analysis: &'a Analysis, pub reading: &'a interpret::Reading, // dialogue, gap, before, completed, level
    pub trace: Option<&'a str>, pub ground: &'a Ground<'a>, pub now: GameTime,
}
pub trait ListenerObserver { fn selected(&mut self, o: &Observed<'_>); }
// Chat { observer: Option<Box<dyn ListenerObserver>> } , in no hash.
```
The existing `ReadTrace` (S:638-651, filled S:1471) is per listener for all listeners, so it cannot say who was selected; extending it with `selected` plus owned copies is the cheaper but lossier alternative (no `Ground`).
The `Choice` here is `interpret::Choice` (analysis, reading, trace; I:196-205 area). The reply-side decision (`Turn`) exists only at `speak` S:2402.

## 3. State owners (Conv S:391-425, Pending S:459-484, Chat S:658-738)
Hash = `Chat::hash_into` S:3363-3526. Saved: none. `Chat` has no serde (no `Serialize` in S); saves are an input-sourced replay (`app-headless/src/save.rs:1-9`), so only the hash matters. Expiry of a `Conv`: removed when idle over `STALE` = 10 minutes and no pending (S:203,1243-1253), or replaced when a new one is opened for the same pair (S:1978-1980). `closed` convs stay until stale.

| Field | Writer (when) | Reader | Expires | Hashed |
|---|---|---|---|---|
| id, members, started | engage create S:1983-2009; engagement S:2042-2045 | everywhere, `conv_of` S:1160 | with conv | members yes; `started` only with `memory` (S:3387) |
| ctx | engage `next_turn` S:2022, `ingest_message` S:2049; speak S:2404 (decision's mentions), S:2783-2798 after delivery | `lang` S:1199, engage clone S:2061, speak S:2314 | with conv | yes, `ctx.digest` S:3367 |
| refs | speak after delivery S:2799-2803 (cap 6) | `lang` S:1194, `thread_of` S:1033 | with conv | id+concept only (S:3374) |
| last | engage S:2109 (the heard utterance); speak S:2794 (said plan) | `lang` S:1194 | replaced | no |
| mentions | engage S:2107; speak S:2793 | `lang`, episodes fallback S:1229-1231, `note_unspoken` S:1267 | with conv (episodes keep topics) | no |
| last_at, closed | engage S:2021,2113; speak S:2724,2745 | `expire`, `engage` since S:1974 | n/a | yes |
| newest | engage S:2055 | speak cancel test S:2306 | with conv | yes |
| quote, open | speak S:2728-2741 (withdraw/sold), S:2809-2819 (fresh in-stock prices, cap 4); `restore_quotes` S:2938-2942 | engage `tr.open` S:2088,2099; `ExchangeView::offer` I:423; respond_to R:795-798 | until sold, withdrawn, `in_stock` fails | yes (S:3377-3382) |
| pardoned, haggled | speak S:2492-2503 | speak same | with conv | no |
| last_said | speak S:2773 (only if `received && visible_main`) | engage S:2098 `again`; speak S:2319 | replaced | no |
| locations | engage clears S:2018; speak S:2780 sets (cap 8, S:432-441) | `Form::Where` I:934 | per pair | yes (S:3383) |
| follow_topic | speak S:2875 (needs `focus`, `understood`, not Clarify) | I:674-686 `substitute` | replaced each delivery | yes (S:3396) |
| anchor | speak S:2864 via `Anchor::delivered` (I:111) | `interpret_one` S:633, `player_listening` S:1844 | replaced each delivery | yes, as Debug text (S:3399) |
| claim | speak S:2849-2859 | `Form::Challenge` I:974; `tr.assertion` S:2099 | `after()` per turn (I:82) | yes (S:3402) |
| reports | speak S:2869-2873 (cap 8) | `tr.reports` S:2099 | with conv | yes (S:3407) |
| clarification | speak S:2887 (only when `received`) | `take_clarification` S:1165 consumes it on the next player line even if addressed elsewhere or lost | one line | yes (S:3408) |
| exchange | speak S:2838-2841; route clears `in_focus` S:1344-1352 | engage `report` S:1647-1664 | replaced | only with `memory` (S:3386-3395) |
| Pending.* | engage S:2132; superseded by a newer line of the same speaker S:2119; removed in `tick` S:2247 | speak | `due`, or cancelled S:2307 | conv, me, speaker, because, due, looking always; understood/report with `memory`; before.{greet,information_only,question}; dialogue and gap as Debug; completed (S:3417-3444). NOT hashed: volume, heard, line, bias, decision |
| Chat.watches, history, loans, promised, supports, counters | speak/apply | minds credit, attention | 2 minutes (S:497 `FOLLOW_UP`), 64 (`HISTORY`) | yes |
| Chat.kept, heard, overheard, lies, lab, seen | route | `Life::say_inner`, tests | per line | no ("in no hash" S:700-737) |

Unhashed but behaviour-affecting: `mentions`, `last`, `last_said`, `pardoned`, `haggled`, `Pending.bias`/`volume`. Two runs that differ only there hash alike.

## 4. Information-only barriers
| Guard | Where | What it stops | Test that proves it |
|---|---|---|---|
| `before.information_only` + `ambiguous_action` | I:622; S:2417-2421 | any deed from a multi-question or embedded turn becomes a Clarify; also an `earlier` part with a deed | `the_deed_trace_keeps_a_suppressed_sale_and_an_applied_sale` S:6081; `two_projected_questions_cannot_make_a_loan` S:6812 |
| `bind_questions` clean-part rule | I:590-596 | a wrapper cannot promote an offer, declaration or acceptance (only Ask/Request parts) | same S:6812 (`Do you know if I can borrow your axe?`, `I wonder if ...`) |
| `guard_sales` | R:811-818 (set S:2099, S:2323; needs grammar+intent+non-resident speaker) | a Sell deed unless it equals the selected quote | S:6921 `a_quote_cannot_follow_a_lot...`; S:6972 `wrong_quantities...` |
| `selected` quote | R:794-798 | `Take`/`Select` need `g.quote` or `tr.open` to match, asker, seller, `in_stock` | S:6972 |
| `earlier` gets no deed | S:2452 | the first of two questions never carries a deed or a recall | S:6812 |
| recall `past_deal` guard | I:1025-1030 | past sale or loan question is never a present request | S:6836 `a_past_loan_question_never_asks_the_visitor_to_borrow` |
| report/repeat | S:2425-2451 replaces the Turn, `print` kept; `report` cannot reopen a price | S:7285 `a_report_of_the_last_price_cannot_reopen_it`; S:7736 |
| repair/clarification | `take_clarification` S:1165; `Report` | a confirmation of a repair never settles a price | S:6855 `a_repair_confirmation_cannot_settle_an_earlier_price` |
| price check/size | `CheckPrice`, `QuoteSize` R:990-1010 | keep but do not issue/change quote | S:7334, S:7350 |
| decline/withdraw | S:2728-2738 | keeps a grain quote, cannot buy | S:7462 |
| `class_only`/`unknown` committing guard | R:1258-1262 | a class-only word never leads to a committing reply | pin_said.rs:321 |

Gaps: `guard_sales` covers `Deed::Sell` only (R:812); Lend, Promise, Support and Leave rely on the reading being a Request/Promise. `bring` can produce a free `Deed::Sell{coins:0}` (R:2170) that `guard_sales` would turn into "Which item?" for a player under grammar+intent (inferred from R:811-815, not tested here). The barrier fields are in `Pending`, not in the observer (see 2).

## 5. Exchange evidence
- `would_sell(kind, me, asker, g, tr)` R:1779: `sale_stock(g, me, kind) > 0` and `ask_for(..).is_some()`. `sale_stock` = `own_things` filtered by `in_stock` (R:676-684). That reads the real `things` store, not beliefs. Only Bread (`item_of` R:340), and in organic mode Grain (R:1769) and Flour (R:1770) have a price; every other GOODS kind (R:331) gives `ask_for = None`, so a keeper "does not sell" an axe even holding one.
- `own_things` R:688-698 and `available` R:649: held by `me`, owned by `me`, or workplace stock. `place_stock` R:626-636 requires the thing to be in the room of `work` and owned by that place, or on a surface and owned by a coworker. The workplace test `workplace()` R:619 requires `me` to be standing in `Person.work` now. A keeper who is away sells only what they carry or own.
- `in_stock` R:655-674: place-owned goods need the seller at work and the lot inside the place; a thing held by `me` but owned by another fails (R:670); otherwise `handle::vet(world, things, stand, &[], Take(Lot))` (R:673), a holding, ownership, state and quantity check with `others` empty, reach taken from the lot (`at_lot` handle.rs:23).
- `seller_of_stock` R:639: owner if the thing is not in `me`'s hands and has a person owner, else `me`. Used by `apply` (S:3202). Place goods go through `sell_from_place` (R:703), coins to `Account::Place`; personal through `Ledger::sell`, coins to the owner.
- `handle::vet` handle.rs:32: reads and changes nothing; not given `others`, so no one blocks it.
- `bid_for` R:2878: `needed_kind` (motive.rs:1030) = a workplace shortage the resident believes (`shortages` motive.rs:~1004, from `believed` minds state of `place_key`) AND `funds` = `ledger.coins(Account::Person(me))` (R:2880), the real personal purse. The workplace account is never read, so a keeper's bid for shop goods is limited by personal coins. Also `hungry_for` motive.rs:1039 (a non-working diner short of food in an inn).
- Keeper vs host vs farmer: no branch by trade in these functions. The difference is only `Person.work` and where they stand. A host sells Loaf only if the loaf is in the inn room; a farmer's farm room holds Grain only if the store places it there (not checked). Trade appears only in `intention` rules and `answers::own`.
- "Usual wares" versus "in stock now": nothing says usual. `wares` R:1857 uses `would_sell` (in stock now, here, at most three goods) and `NoWares` otherwise; `have` R:1625 reads `own_things`. The only belief-based stock is `stock_answer` R:1879 (minds state, admission). A job title proves nothing: no code maps trade to assortment.
- What the resident may know of its own need and funds: need only as the believed shortage; funds as the real ledger value. Nothing models "not knowing my own purse".

## 6. Places
- `known_places` PL:232: the stand's place; for residents (body index below `bodies().len()`) all public kinds `public()` PL:213 (Tavern, Store, Well, Square, Shrine), own home and work, home and work of everyone with `familiarity > 0` (private homes included), and every place in a held claim (`held_place` PL:218). Sorted, deduped.
- Name to `PlaceId`: only `Form::NamedWork` I:797-802: `known_places` filtered by `eq_ignore_ascii_case(label)`, accepted only when exactly one matches (duplicates give `None`, then `site_id` None). No article or alias handling; `Where is <name>` never uses it.
- `PL:99` `target_of(Arg::Name)` always yields `Target::Person`; `person()` PL:345 resolves through `hear::met` (a name the listener has met), so a place name falls to "don't know" (known, only cited). The routing via `Place` kinds (`kinds_of` PL:78) needs a concept, not a name.
- Duplicates: `Route`/`nearest_from` PL:267 picks the nearest, ties by lowest id, no ambiguity report; `NamedWork` is the only unique-name test. `known_trade_works` PL:167 scans all `world.people` when the resident holds no wide claims (omniscient workplace of a trade).
- Private homes: `known_places` exposes home entries of familiar people; `where_content`/`route` do not hide `Home` kind; day account hides Home and Farm destinations (answers/day.rs:81-82).
- `person()` with a name that is also a place: no check; first `met` match wins.

## 7. Time
| Conversion | Where | Note |
|---|---|---|
| day u64 to u32 `now.day() as u32` | S:2084,2326,3089,3235,3264,3309; answers/recall.rs:499,524,800; memory When `{day:u32, minute:u16}` S:3089 | silent truncation, no checked cast |
| minute of day `second_of_day()/60` | S:3089, answers/day.rs:73, recall.rs:499 | u16 |
| minute = hour*60+minute | I:31 (`LocationTopic`), answers/work.rs:36, own.rs:217, requests.rs:183 | schedule `slot_at` |
| daypart hour ranges 5-10,11-16,17-20 | S:3663-3671 `daypart` (context), answers/time.rs:46-52 `part`, work.rs:67 | three copies |
| day number shown `day()+1` | answers/time.rs:138 | one-based display |
| season/weather | answers/time.rs:136,140 | `now.season()` |
| `day_of` R:737 | `Today/Tonight/Now` today, `Day(d)`, `Until`, else `today+1` | `Yesterday`, `Tomorrow`, parts all become tomorrow; used for promise due day R:1530 |

"Yesterday" is resolved in two places: (a) at hearing, `Day::resolve(now)` (answers/day.rs:22-25) from `interpret_one` I:1021-1023 into `Dialogue::DayAccount(Option<u64>)`; (b) at answering, `recall::cue_of` answers/recall.rs:515-540 (`today - 1`, day 0 gives the empty range `(1,0)`) using the speak-time `now`. Even the (a) path then re-labels at answer time: `day_label` day.rs:57-64 and the `m.first <= latest` filter day.rs:76 use the speak-time `now`, so a "today" question answered after midnight is worded "yesterday" and its time cut is wrong. `Pending` stores no hearing time (S:459-484); `history` (`note_history` S:1303) keeps `(id, speaker, now)` only 64 deep.

## 8. Privacy
- Whisper to someone: all others `OutOfRange`, no heard text (S:1371-1376).
- Distance, noise, crowd: `delivery::clarity`/`hear` per ear (S:1377-1411). Clarity zero gives `OutOfRange`.
- Asleep or unwilling: `Reach::Ignored` yet `Delivery.heard` still carries the text (S:1437-1442): no state is written, but a record holds it.
- Blurred line: `interpret` is skipped (S:1449-1453 needs `!blurred`), so the plain reader runs with no gap (S:1455-1467); `understood` is false (S:1484); `Delivery.understood` false so `before` is reset in the Pending (S:2133); `acquire`/`hear_player` skipped (S:1551-1560); the overhear store may still keep a partial claim for the addressee (S:1522-1548).
- Not-addressed or `third` (addressed to another): `keeps` (S:1522-1527) runs `overhear::keep` (overhear.rs:258) to hold hearsay at reduced confidence (`OVERHEARD_PCT`, `Evidence::Hearsay`, hops 2); player lines go to `self.heard`, resident lines to `overheard.hold`. Such listeners are never `chosen` when `u.to` is set (S:1574-1576).
- Attentive and clear: `hear_player` S:1851 keeps `player_facts` and normalised claims (S:1869-1877).
- `Chat::seen` keeps the full original `u.text` (S:1676) and `emit` keeps it (S:1086); both are read-only records outside the hash (S:661-737 comments).
- Pending replies are cancelled if the listener moves out of range or the line is superseded (S:2305-2309), so a replied-to bystander never speaks.

## 9. Five smallest changes first
1. Observer hook before `engage` (S:1629-1635): keep `cx`, clarification (add `Clone`), choice per listener, call `ListenerObserver::selected`. Tests that fail before (do not compile): spy observer sees exactly one call for a line with two nearby residents and one addressee; zero during `tick`; hash unchanged with and without observer. Files: speech.rs only.
2. Freeze the heard day: add `heard_at: GameTime` to `Pending` (set at S:2132 from `now`) and use it for `DayAccount` label and `recall::cue_of`. Test in answers/day.rs or speech.rs: ask "What did you do today?" 5 s before midnight, answer after; expect "today", not "yesterday". Fails now (day.rs:57-64).
3. Resolve a named place for `Where is X`: in `target_of` (PL:99) try `known_places` unique case-insensitive name match before `Target::Person`; keep `person()` as fallback; duplicate names and a person who shares a place name answer "which one"/unknown. Tests: named tavern known gives its position; two places with one name gives no guess; a private home of an unmet person gives "don't know". Today the first fails (known).
4. Make `wares` honour the place: pass the asked `PlaceId` (from `Anchor::Place`/`site_id`) so a keeper not at that place answers "not here" instead of the stock where they stand, and say "in stock" explicitly (no "usual"). Tests: `What do you sell in the store?` from a keeper standing in the inn; keeper at counter unchanged. Files: reply.rs:1857, I:830 (`Form::Wares`).
5. Align preview and final: let `engage` build `tr.open` through a read-only twin of `restore_quotes` (S:2931) so the preview Some/None and latency match the final; add a test with `episodes` on: ask a price, cool the conv, say "I'll take it" and compare preview plan and final plan. Also extend `guard_sales` to every deed kind the player cannot select (Lend, Support) and test with the gift path (`bring`, R:2170).

## Not checked
Did not run or build anything; did not read `lingua`/`grammar` internals (`composition::parses`, `direct_question` ranks); did not read `turns.rs`, `floor.rs`, `episodes.rs`, `overhear` tests or `answers/combine.rs`; the farmer's stock location and whether `guard_sales` truly blocks the gift path were inferred only; `Source::Direct` fallback to `subject()` inheritance (brief section 2) was not traced here.
