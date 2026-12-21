# P31 coupling audit: what still goes around the new way

Read-only. Nothing built, run or edited. No file in the repository was written.
Pinned head: `lg/p09-live` at `4faf0eede683e4c7cced12484f2131669ff0a8e2` (worktree `E:\Git\uknown-lingua-wt\sol`, clean). Paths are under `crates/town/src/` unless shown.
Packet: `E:\uknown-lingua-evidence\packets\P31a.md`. Brief read: `brief.md` sections 7 and 8; `docs/lingua.md` section 22 (that file has no line 22 of its own mode table; the mode table is in brief section 7). Read also: `inventory/P02-language.md`, `inventory/P03-town.md`, `inventory/P04-operations.md`.

## Route, as the code runs it (what "the new way" means here)

Order of a player's line in organic speech (`tr.organic` is set from `SpeechMode::Organic`; see Part 5):
1. `reply.rs:818` `respond` → `respond_to` (822) on the `Dialogue` enum (`speech/interpret.rs` forms). Early arms: `Dialogue::AskedToBuy` → `answers::buying::answer` (`reply.rs:1207`); `DayAccount`/`DayMore` → `answers::day::account_with_sources` (`reply.rs:1091`).
2. `respond_inner` (1234) → `reply_to` (1271). Reaction and Assert path only (1293-1300); `combine::reply` for a tool question (1313).
3. `respond_one` (1357). Gates: `player` (1381), `finds` (1383-1385, uses `place::asks`/`own::asks` on `Content`), `clear` from the reading's confidence (1397), `guessed` (1405), `recalled` = `answers::recall::answer` on the MCL message when `tr.organic && tr.memory` (1411-1415), `family` = `answers::families::answer` on the MCL message when `player && !grudge && recalled.is_none() && offered.is_none()` (1419-1421), `clear` again (1423), return on `!clear` (1433), then `recalled` (returned), then `family` (returned), then the older `match utt.act` arms (about 1440-1717).

The MCL message is `lingua::english::speech::heard(reading).0` (`reply.rs:1375`), converted from the older English reader (`lingua/src/english/speech.rs:14`). The `Lost` value is discarded there. Every family answer therefore rests on the English reader's parse.

## Part 1. The table

Mode column: what the code does today, judged from the code. "Selected" = the new route answers its declared rows and returns `None` for the rest; "Legacy" = the answer is made by `Content`-driven older arms; "Organic-gated" = older arms that run only when `tr.organic`; "Unwired" = a module with no caller on the live route.

| Family | Old entry points and conditions (file:line) | New source of meaning | Mode in code | Legacy fields read (`Content`, `Wh`, `Arg`) and what is lost | State owner and expiry | Fall-through after a decline, refusal or doubt |
|---|---|---|---|---|---|---|
| Movement and perception | `place::asks` gate `finds` (reply.rs:1384); place arm (reply.rs:1512, organic); time arm (1536); `own` arm (1543) | `families::answer` → `going::answer` (going.rs:18), `answer_negated` (47), `waiting`/`why_left` (228, 233) via `families::waiting`/`why_left` (families.rs:259, 264) | Selected, rows 1-7 and 9 | `Content` in gates only (`finds`, `clear`, `guessed`). Lost: the `Lost` value (reply.rs:1375). Row 1 with no walk answers "I am not going" (going.rs, `Go` negated), an assertion, not a doubt | `Body` and `Sim` (live, `movement::own`, movement.rs); `movement::next` from the routine (live, no expiry); sightings from `Memory` (memory.rs, decays by `decay` memory.rs:641) | `going::answer` returns `None` for any goal that is not Asked, Place or Kind (going.rs:20-44) and for any row not matched → `caring`, `owing`, `ways` (families.rs:231-245, all `None`) → older arms. Negated: `None` → `owing::answer_negated`, then older |
| Making and care | `Act::AskWh(What)` `how_i_am` (reply.rs:1487); `Dialogue::Need` (reply.rs ~1190); "Are you hungry?" falls to `AskIf` arms | `caring::answer` (caring.rs:32) rows 17, 18, 20, 21, 23, 24, 25; making.rs and wellbeing.rs as evidence | Selected for rows 17-25 listed; rows 19, 22 and tiredness stay older (caring.rs header) | `Content` only in the gates; `Wh` not read by the new route. Lost: the look-alike "can you make bread?" (row 19) is routed to older arms by `who` and modality checks (caring.rs:42, 45) | Making runs: `Living` (live). `made_today` reads the resident's own memory only (caring.rs:105) | `caring::answer` returns `None` for negation and for a non-matching agent (caring.rs:33) → `owing::answer` → `ways::answer` (always `None`, ways.rs:20) → older arms |
| Obligations and holdings | `Act::Request if tr.organic` lend/borrow (reply.rs:1684 `Lend`, 1646 `asked_question_back`); promise arms (reply.rs ~1674-1680); `Act::Refuse if c.pred==Buy` (reply.rs:1652) | `owing::answer` (owing.rs:34): owing, when back, carrying; `answer_negated` (55): kept; `acquaintance` (150) via families.rs:254; `holdings.rs` as evidence used only by owing.rs | Selected for rows 10-13, 15, 36; rows 14 and 16 stay older (owing.rs header) | `Content` in gates only. The debts come in as `Trade.debts`: a slice built from `Chat` records (speech.rs:3162 `debts_between`), not from the MCL message | `Chat.promised` and `Chat.loans` (speech.rs:499, 509, owned by `Chat`, per conversation); `DebtState` by due day (families.rs:40-56) | `owing::answer` `None` → `ways` (`None`) → older. `answer_negated`: `Who::Asker` → `kept`, `Person`/`Me` → `cannot_say` (final), other → `None` → older |
| Ways and suppositions | `Act::AskWh(HowMuch)|Request` `price` (reply.rs:1594, 1885); `sell_offer` (1598, 3040); `Act::AskIf if player && Sell` (reply.rs:1605); `Sell` What (reply.rs:1609) | `families::ways` (families.rs:269) → `ways::ways` (ways.rs:32) from interpret forms; `supposition` (ways.rs:110) from `families::answer` on an `If` root | Selected for the supposition and the Way form. Event rows 43-45 are NOT answered: `ways::answer` is a stub (ways.rs:20-22) | `supposition` reads `exchange::needs` (exchange.rs) and `Assumed::believed` (methods): the exchange family's state. `Content`: none on the new route | `methods::how` search (live, `Trade`); no stored state of its own | Supposition: look-alikes return `None` (ways.rs:113-118) → older Sell arms. `cannot_say` (ways.rs:133) is final |
| Exchange (buying, selling, prices, stock) | `Dialogue::AskedToBuy` (reply.rs:1207); offered arm (1467); `bid_for` (1469, organic); `price` (1594); `Sell` (1605, 1609); `Refuse` with open quote (1652); `Propose` pay (1656); `Request` lend coins (1684); `would_sell` (1928) | `answers::buying::answer` (buying.rs:95, always `Some`); `exchange.rs` evidence (`can_pay` 61, `wares`, `needs`) | Legacy: `Content` (`c.pred`, `Arg::Addressee`, `c.coins`) decides. Organic-gated only for the bid and price-of-stock arms; the price, sell and refuse arms are not gated | Reads `Content` in full (`c.pred`, `c.thing`, `c.coins`, `c.neg`). Loses: `Wh::HowMuch` vs `Wh::HowMany` distinction is by arm, not by the message | Ledger and `Living` stock (live); `Quote` in `Ground.quote` (speech.rs:139) lasts while the conversation holds it (`open_quote` reply.rs:1871) | `buying::answer` never declines. `price` returns `None` → `no_answer` ladder or "I don't know" (1698, 1725) |
| Places | `place::asks` (reply.rs:1512, organic); `combine::reply` fallback (1515) when `wide_memory`; `answers::place::route` (place.rs:361) | `answers::place` (place.rs:149 `asks`, 232 `known_places`, 361 `route`); `combine.rs` `known_places_of` (136) | Organic-gated older (answers from what the listener knows) | `Content` (`c.place`, `c.pred`), `Arg::Asked`. Lost: a direction (language lacks a compass concept, place.rs header) | Map knowledge `Memory`/`Minds` (live). No expiry | place `None` → `combine::reply` if `wide_memory` (1515) → people arm (1524) → time (1536) → own (1543) → news (1550) → "I don't know" (1698, via `no_answer`) |
| Correction and repair | `talk::asks` / `reply_with` (reply.rs:1492, organic); `asked_question_back` ladder (1646); `Refuse` with no content (1647, organic); `Dialogue::Rephrase`/`UnresolvedRecall` (reply.rs:1224-1226) | `answers::talk` (talk.rs:56 `asks`, `reply_with`); `Trade.again` (the last line of the resident) | Organic-gated older | `Content` gate (`c` None for the bare "Ok."/"Yes."). Lost: the reading's act only | `Trade.again` (speech.rs, the last own line); expiry: the next turn | `talk` returns `None` → requests (1497) → place → people → … → "I don't know" |
| Story of a day | Dialogue `DayAccount`/`DayMore` (reply.rs:1090-1091, `day::account_with_sources`, day.rs:81); recall `answers::recall::answer` (reply.rs:1411-1415, organic + memory); `answers::day::request` (speech/interpret.rs:1129) | `answers::recall` (MCL, memory) and `answers::day` (day.rs:81, Memory-based) | Selected for the MCL recall (organic + memory); the dialogue account is a separate route | Reads `Memory` records (`Mem`), not `Content`. The recall gate needs `tr.memory` (1411) | `Memory` per resident (`memory.rs`, decays, `memory::decay` at memory.rs:641); `Trade.told` lists what was already told (reply.rs:1091) | recall `None` → families (1419) → older own (1543) / time (1536) / news (1550) → "I don't know" |
| Conflict | `news::asks` (reply.rs:1550, organic); `combine::reply` (1569, 1578, 1587) | `answers::news` (news.rs:110 `asks`); `answers/conflict.rs` (P28b, header: "Nothing calls it yet") | Organic-gated older for news. Conflict family itself: Unwired | `Content` (`c.pred`, `Arg::Person`). News reads held claims (`Gist`) | `Minds` held claims; expiry by `HELD_AT` (news.rs header) | `news` → `combine::reply` when `wide_memory` → "I don't know" |
| People and leaving | `people::asks` (reply.rs:1524, organic); Farewell arm `Act::Farewell` (reply.rs:1486, not gated: `Deed::Leave`); `LeaveMe` request (requests.rs:216) | `answers::people` (people.rs:139 `asks`, OPEN_AT 30, GUARDED_BELOW 32); `opinion.rs` (Unwired, P36 waits); `presence.rs` (Unwired, P36 waits) | Farewell: Legacy (unconditional). Opinion and presence: Unwired | `Content` (`c.agent`, `c.pred`). Lost in opinion: nothing read yet | `Relation` numbers in `Minds` (live); presence reads `turns.rs` and `wait.rs` (live engine, no expiry) | `people` `None` → time → own → news → "I don't know". Farewell is never declined |
| Common work and tasks | `Act::Propose if c.pred==Build` → `road` (reply.rs:1688, 2268); `Build` What → `status` (1697, 2232); `bring` (reply.rs:1719, 2320); `Support` (speech.rs `Chat::apply`) | `answers/works.rs` (`known`, `progress`, `needs`) and `answers/tasks.rs` (`known`, `orders`, `paid`) (P35a, merged at fa7f81d); no caller on the route | Legacy for every answer; the P35 evidence is Unwired (`works::` used only inside `tasks.rs`; `tasks::` only in `council.rs`, another module) | `Content` (`c.pred == Build`, `c.patient`). Lost: the project's section and pledge (the older arms say "Some" or the status line only) | `Projects` (live, `project.rs`), `Chain` (live, `chain.rs`, `Chain.log`, no expiry) | `road` returns `None` when no open project → older arms → "I don't know" |
| Ways: see Ways and suppositions | — | — | — | — | — | — |

Notes on the table. Every "older" arm in `respond_one` is reached only after `family` returned `None`, except the `recalled` return (1438-1440, which is above `family`). A question that a family matches and declines is therefore answered by an older arm of the same family or a different one, with no record of the decline. The fallbacks that give an answer after a doubt are these, in order: `combine::reply` under `tr.wide_memory` (reply.rs:1515, 1527, 1569, 1578, 1587, 1709, 1717); `hear::recall_plan` on yes-or-no questions (reply.rs:1705); `answers::fallback::ladder` under `tr.ladder` (`no_answer`, reply.rs:1420-1421 region and 1698); and the final `AskWh(_) | AskIf` arm (reply.rs ~1716-1720).

The two cases where doubt does not stop the new route: the `clear` expression at reply.rs:1423, `(clear && !guessed) || ((recalled.is_some() || family.is_some()) && confidence >= 50)`. A family answer makes the reading clear even when `guessed` is set (a word known only by its class, or an unknown role on a committing act). The guard for unknown and class-only words is therefore lifted by a family answer. The second is `clear` at reply.rs:1293 (reply_to, for Assert only), which is a separate definition of clarity from the one at reply.rs:1397 (respond_one).

## Part 2. Duplicates

Each row names the two places that decide the same thing, and the one to keep.

| Decision | First place (file:line) | Second place (file:line) | Difference | Keep |
|---|---|---|---|---|
| Public place kinds | `answers/place.rs:215` `fn public(k)` = Tavern, Store, Well, Square, Shrine | `answers/combine.rs:129` `fn public_place(k)` = the same five | Identical lists in two modules | place.rs `public`; make combine.rs call it |
| Sight distance for a thing | `handle.rs:90-91` `SIGHT_OUTDOORS` 4, `SIGHT_HELD` 2 | `answers/place.rs:30` `SIGHT` = 6 (place route); `speech` memory `sight_tiles` = 3 + Senses/2 (memory.rs:228) | Three sight numbers for one question (how far a resident sees) | handle.rs (used by `reach::seen_thing`, reach.rs) |
| Reach | `handle.rs:92` `REACH` = 1 | `answers/reach.rs:39` `REACH` = 1; `project.rs:47` `REACH` = 16 (a route-merge distance, different meaning) | Same name, same value, two files | handle.rs; reach.rs copies |
| "Near" distance | `answers/place.rs:75` `NEAR` = 10 tiles | `floor.rs:26` 5; `motive.rs:48` 5; `overhear.rs:36` 3; `context.rs:51` 2 | Five "near" numbers for different questions | keep each with its owner, name them apart |
| Who may buy or sell | `reply.rs:1928` `would_sell` (stock > 0 and `ask_for`) | `answers/exchange.rs:61` `can_pay` (coins > 0); `board.rs:737` `selling`; `living.rs:545` `may_spare`; `living.rs:790` `for_sale`; `reply.rs:672` `seller_of_stock` | Five sale rules | `reply::would_sell` for the dialogue; `exchange::can_pay` is a purse fact only |
| Price of a good | `reply.rs:1870` `price`, `1797` `priced`, `2334` `weigh_price`, `2354` `ask_price`, `3040` `sell_offer` | `methods/how.rs:38` `priced` (`item_of` or organic grain/flour); `answers/fallback.rs:344` `held_price` | Five price paths and one more in methods | `methods::how` for new answers; the reply.rs arms are older |
| Quoted or stock clarity | `reply.rs:1293` `clear` (Assert only) | `reply.rs:1397` `clear` (confidence) | Two definitions in one function chain | one definition, reply.rs:1397 after the family route |
| "Met" a person | `hear.rs:319` `met(people, minds, listener)` (name → id) | `answers/people.rs:169` `fn met(a, name)` | Two name-to-person lookups | hear.rs `met` (it is the one used by the yes-or-no arm, reply.rs:1705) |
| Opening thresholds for talk | `answers/people.rs:30` `OPEN_AT` = 40, `32` `GUARDED_BELOW` = 0 | `minds/inputs.rs:80` `open_at(OpenKind)` (an index, not a threshold) | Name clash only; not a second threshold | keep people.rs; note for P36 |
| Day word | `answers/when.rs:232` `day_word(day, now)` | `answers/caring.rs:105` `made_today` (own memory) and `motive.rs:722` `greeted_yesterday` | Day words built in three places | `when::day_word` |
| Kind of goods | `reply.rs:368` `kind_of` | `answers/ways.rs:33` `crate::reply::kind_of` (the same call, no second table) | Not a duplicate; a dependency of the family on the older dialogue file | keep; move to `concepts` later |

Also in Part 2: `answers/families.rs:184` `person_named` (name match, `eq_ignore_ascii_case`) and `families.rs:190` `who_ent` both resolve persons from a message: the name match is the only place a family compares text, and `hear::met` is the other.

## Parts 3–5 completion, 2026-12-19

Pinned read: `lingua-graph` at `614b12cbc3f899a23b674e85ea4ec2c3d32c20c2` (parent `a34d1c4`). Paths below are relative to `crates/town/src` unless prefixed with a different crate. The earlier parts remain at their original pin. This checkout was unindexed according to the read-only `rtk proxy codegraph status`; Git blob and Git grep reads at the pin supply source evidence. Working-tree changes are noted separately. Read the migration protocol, related inventories and the dialogue-stage contract. No build, test, lint, engine run or holdout access.

### Part 3. Unreachable, test-only and deferred code

| Status | Declaration and evidence |
| --- | --- |
| Unregistered module, decision pending | `speech/thread.rs:13–272` implements partial emission/resumption using an independent thread representation. Git grep for `mod thread` and `speech::thread` finds no registration or caller, including from Chat's routing/scheduling. P26a/decision 265 deferred it; P38 should keep it only if the delivered-part model consumes it. |
| Test-only callers | `speech/view.rs:135` `Chat::view_of` is registered by `speech.rs:44` without cfg at the pin. Search `\.view_of\(` in Town: the only calls are fixtures in `speech/view.rs:244–341`. Linguistic family tables have a different view_of. `speech/observe.rs:48–57` reads an independent default-context turn and never asks for this snapshot. |
| Unused wrapper and options | At the pin, `answers/families.rs:236–265` runs the live default Selected mode via answer → answer_with → answer_traced, but the only answer_traced caller supplies None. `answers/modes.rs:117–123` from_args has no caller by search for `Modes::from_args` or `--families` outside its own file. This makes the alternate family modes and trace output unreachable from the shipped entry points at this pin. P31c wiring is separate below. |
| Live reads with orphaned helper | `methods/after.rs:114` follow has only its self-recursive call (:118) and re-export (`methods/mod.rs:23`). Search `methods::(how\|after\|follow)`: `answers/ways.rs:34,123` calls how and after, without calling follow; its presence does not indicate a full follow-through simulation route. |
| Authoring source answers, with missing explicit-claim attachment | `answers/sources.rs:171` is_it_true has one hit across crates, its declaration. about_last is live through Family::Known in reply. The question wrapper lives in the English turn reader and does not call is_it_true. Keep this listed as P28c/P29c wiring pending or retire with evidence. |
| Deferred tellings | `know/src/withdraw.rs:190,223` track_tellings and deliver_correction have no callers across crates. Only definitions and documentation hits. Ordinary pull-in and withdrawal remain live through `hear.rs:485–492` and `lib.rs:486–493`. Decision 266 leaves the storage and delivery switch for P38. |
| Deferred paid task answers | `answers/tasks.rs:202–208` paid is an unused stub always returning NoRecord; search `tasks::paid\|Paid::Received\|OrderKind::(Tax\|Rule\|Warn)` gives no use. known and orders are live via `answers/common.rs:119–139`. Tax/Rule/Warn remain enum declarations with no constructors from orders, and the board route does not learn them as resident claims. The P35b-era payment/other-order route needs evidence before these can be called live. |
| Deferred care/holdings evidence | `answers/wellbeing.rs:63,69` rest is an Unknown stub, and rest_level has no real call. The module states that Ground lacks Needs. `answers/holdings.rs:102,123` of and can_part_with have no qualified production calls; only own is used at `answers/owing.rs:135`. These are pending family breadth, not removal candidates by default. |
| Inactive outcome variants | `answers/conflict.rs:52–59` Won and Parted have no qualified references; the extractor produces only Fled/Unknown (:133–140) and `answers/quarrels.rs` has no ended read. `answers/works.rs:18–31` declares Heard/OnTheBoard/Saw while current works::known constructs TakesPart/Made (:80–97). P28/P35 evidence scope explains the omissions. |
| Stale suppression, module live | `lib.rs:76–77` says nobody calls hear. Search `hear::` finds several live routes including `lib.rs:486–487`, `reply.rs` and `speech/interpret.rs`. Several module-wide allows in movement, reach, tasks, works and telling similarly outlive their original “unwired” comments. Do not remove live modules based on those comments. |

### Part 4. English at the Town boundary

The point of this audit is to identify where player words are interpreted and where resident English is constructed. Existing identity lookup, MCL legend-key comparisons, config/trace serialization, and presentation labels remain visible separately so that they do not get mistaken for grammatical rules.

| Kind of dependency | Source and behavior |
| --- | --- |
| Player-word comparison | `speech.rs:263–278,1883–1894` lowercases the first name and matches it at the line boundary, and also does name lookup for selection. `hear.rs:319–336`, `answers/families.rs:189–196`, `answers/own.rs:544–550`, `answers/people.rs` met lookup and `answers/place.rs`/site resolution compare names. Case and article normalization differ. For `answers/place.rs:494`, the generic fallback strips `the ` and compares a display name to Concept Debug text. This last path is English lexical behavior, beyond identity equality. |
| Rebuilding heard English | `overhear.rs:151–190` handles English articles/prepositions and invents `something` for gaps while building candidate texts, then :230–252 substitutes lexical look-alikes. `delivery.rs:135` and `speech.rs:260` rejoin a lossy heard line by spaces. The bridge should transmit ranges/unknown spans or delegate English reconstruction to Lingua. |
| Realizing an answer as text in Town | `answers/recall.rs:715–748,778–815,885–928` supplies numeric/coin phrases, epistemic prefixes, definite-place articles, and remembered surface instead of one shared lexical policy. `speech.rs:2485,2491` makes quote/report text and :2755 joins a prefix with the reply. `speech.rs:3749–3765` inserts address names around English punctuation and sentence boundaries. `answers/time.rs:53–60,133` puts season/day words into content. |
| Realizing non-conversation narrative | `recall.rs:59–78` uses hand-written folklore and prepends the teller. `leader.rs:22–34` writes task summaries, `treasury.rs:43–48,138–143` writes civic notes, and `item_words.rs:45–66` owns labels, plurals and an article choice. These also cross the language boundary even if the primary chat path uses structured Say. |
| Semantic keys, not raw speech recognition | Family predicates like `e.is("Make")` (`answers/caring.rs`), precision filters in `answers/day.rs` and `answers/telling.rs`, `legend::name_of` comparisons in `answers/conflict.rs`, `hear.rs` and `speech/interpret.rs` use MCL names. These are stringly typed copies of a semantic vocabulary; replacing them with typed stable IDs is a separate task from moving syntax into Lingua. |
| Domain vocabulary coupling | `concepts.rs:177–211` maps world trade identifiers, and `speech.rs:294–299,316` assigns lexical profiles by those strings. `methods/how.rs:198–209` and `answers/work.rs:12` use trade strings as storage IDs and should stay distinct from utterance text. `intention.rs:102–212` parses the intent-rule mini-language, not player English. |

### Part 5. Hidden and indirect route switches

| Selector | Source and effect | Reachability |
| --- | --- | --- |
| SpeechMode Old/Organic | `organic.rs:16–34`; Chat hearing and selection (`speech.rs:1394–1493`), scheduler and reply delivery (:2090–2188, :2355–2492), thought/wording (:2596–2760), and delivery retention (:2840–2946). `happen.rs:31–40` suppresses legacy ambient exchange in Organic. Old remains real behavior for explicit and default combinations, not just a fixture. | Production through game main.rs:176–189, headless run_options.rs:211–225 and dialogue setup. |
| Organic grammar, intent, blur, repair and attention | `speech.rs:1464–1493` enables Chat::interpret with grammar + intent, non-blurred player text and relevant readiness/attention or repair; else legacy Engine analysis. `speech.rs:2148,2374` use grammar + intent for sale guarding. At this pin the independent scope veto additionally requires grammar and not blurred; the live diff changes it as below. | Production. These gates are independent of Selected family mode. |
| Organic 17 feature bits | `features.rs:11–110`; off by default, full enables all. The site index below lists direct and forwarded conditions. Native vocabulary, idiolect and synonyms alter hearing/wording; ladder and repair route failures; deceit and presume alter disclosure/refusal; infer, focus and listening change follow-ups; episodes, overhear, turns and the two memory bits alter state used by the next answer. | Every field has a production consumer. Some hash sites are side effects of switching a feature rather than extra options. |
| Two memory settings | `--memory on` enables the mind's recall configuration in adapters. `--organic memory` enables Chat event memory (`speech.rs:2148,2374`). `--organic wide-memory` admits broader claims/combine fallback through a third path (`lib.rs:475–479`, `reply.rs` combine calls). | Production. Full enables the different settings together, so toggling just one leaves the others. |
| Profile defaults and evidence switches | `profile.rs:51–95,113–145`. CLI overrides per flag. Full requests living, Organic, affect, net/bandit, memory, nested belief, leader and all organic bits; game also attention. Dev adds nothing; dev-talk and dev-fast can run Organic without selecting the 17 bits. Game default chooses full except special runs (`app-game/src/main.rs:311–321`); ordinary headless expansion defaults dev (`app-headless/src/run_options.rs:136`); dialogue lab's Scene default is full (`app-headless/src/chatlab/session.rs:56–68`). Living, player admission, affect, mind choice, leader/chain, nested belief and attention change available evidence/willingness and some gates, not just presentation. | Production. `--will compare` follows a separate mind-choice/reporting system; it is not answer-family Compare. |
| Family mode and trace | `answers/modes.rs:16–39,82–123` declares Legacy/Observe/Selected, no Compare or Primary. `reply.rs:1464` supplies default Selected through the wrapper, `answers/families.rs:264–265` supplies None trace. Sources/Exchange and prebound family dialogues have other live entry points. | At this pin, configurable modes were pending P31c integration. |
| Composer environment | `answer.rs:19–26,155–159` reads `UKNOWN_COMPOSER=old` once into a process-global atomic and flips the Lingua composer. `answers/recall.rs:649–652` explicitly initializes the same selector. `set_old_composer` at :32 has no in-repo caller. This is a true production wording switch, independent of SpeechMode and per-scene flags. | Production reader; setter dormant. Concurrent forced comparison would share the switch. |
| Frame-only environment | `lingua/src/english/speech.rs:14–41` initializes `UKNOWN_FRAME_ONLY` by presence per thread: `heard` drops legacy Content when no frame message exists. `hear.rs:340–355` also changes the fact queried by a yes/no follow-up. This can change family matching and what the resident learns even when the displayed legacy wording is unchanged. | Production environment reader. The explicit `set_frame_only` setter is used only by `pin_heard.rs:189–240` fixtures. |
| Lab and diagnostics | `speech.rs:1029,1496–1505,2996` lab reads extra context-free turns and records deliveries; `speech/observe.rs:48–57` is trace-only. `UKNOWN_FOOD_TRACE`, `UKNOWN_COMPOSER_STATS` (`app-headless/src/main.rs:871,894,911`) and `UKNOWN_SPEECH_MOTIVE` (`app-headless/src/speechlog.rs:126–128`) control diagnostic output. Lingua also reads UKNOWN_COMPOSER_LOG to print wording diagnostics (lingua/src/english/realize.rs:1686,1757,1990–2026). | Lab is a real adapter mode. Diagnostics do not select an answer family. |
| Fixture environment | `attention.rs:338–339` S1_DAYS and suite parameters, `minds/inputs.rs:457` S2_DAYS, `pin_heard.rs:194,231` UKNOWN_SAIDBACK/PROBE. The pin module is registered under cfg(test) at `lib.rs:109`. Game art/live-test variables choose fixture output locations. | Test-only. |

### Working-tree delta observed separately

At the time of this review Git reported tracked edits to Town, Lingua, headless, scripts and docs. Reads in the previous tables were pinned to Git objects. The then-current worktree diffs showed `speech.rs` making view test-only, using `protects_deeds()` for player lines regardless of organic grammar (blur now vetoes), adding family mode storage, and collecting a delivery-time family trace. `answers/families.rs` removed the two default wrappers and added choose; `answers/modes.rs` removed the unused CLI parser; `app-headless/src/chatlab/{command,session}.rs` added `/families` and `/why` reporting. These address the pinned evidence above and need their own integrated review. No claim is made that every mode or mixed scope now behaves as intended.


#### Source-line index for literal switches

The direct feature and forwarded Trade reads below are gathered from pinned Git grep. Test-module tails are excluded. Conditions expressed through local aliases such as `organic`, `wide`, `hush`, `old`, `listening` or `profile` are described in the route table rather than all counted as new settings. The cited constructor lines copy multiple settings to Trade and therefore appear more than once.

| Feature | Direct source sites, Town-relative |
| --- | --- |
| overhear | `speech.rs:1399,1470,1551` |
| episodes | `speech.rs:1251,1281,1319,2107,2148,2361,2374,2688,2873,3149,3649` |
| turns | `speech.rs:1267,1461,1513,1659,1695,2314,2342,2969,3652` |
| native_vocab | `speech.rs:1162` |
| idiolect | `speech.rs:862,1164,3642` |
| ladder | `speech.rs:2148,2374` |
| repair | `speech.rs:2148,2374,2394,2449,2535` |
| deceit | `deceit.rs:114,117` |
| presume | `deceit.rs:114,117` |
| infer | `speech.rs:2148,2374` |
| wide_memory | `speech.rs:1898,2148,2374` |
| focus | `speech.rs:1219,1862,1871,2058,2090,2148,2374,2839,2953` |
| listening | `speech.rs:1857,2057,2058,2370,3055,3106`, `speech/attention.rs:66` |
| synonyms | `speech.rs:852,1163` |
| memory | `speech.rs:1257,1670,1876,2148,2282,2288,2374,2722,2734,2765,3173,3214,3335,3367,3514,3559,3565,3655`, `speech/attention.rs:66,94` |
| grammar | `speech.rs:1199,1474,1484,1492,1676,2148,2374,2415,2829,2898` |
| intent | `intent.rs:270`, `minds.rs:299,332`, `speech.rs:1475,1676,2148,2374,2829,2898` |

**Explicit SpeechMode sites (crate-relative):** `app-game/src/bubbles.rs:429,676,964,1254`, `app-game/src/draw_bench.rs:32`, `app-game/src/ending.rs:389`, `app-game/src/game.rs:513,1044,1602,1605,1611,1612`, `app-game/src/hints.rs:845`, `app-game/src/lines.rs:148`, `app-game/src/main.rs:178,181,189,753,1032,1130,1174,1175`, `app-game/src/probe.rs:625,639`, `app-game/src/side/slash.rs:246,299,333`, `app-game/src/view.rs:523`, `town/src/organic.rs:28,29,37,38`, `town/src/speech.rs:795,1161,1199,1353,1377,2107,2137,2139,2148,2165,2178,2314,2324,2361,2366,2374,2532,2596,2778,2804,2805,2829,2864,2898,2969,3339,3342,3450,3472,3631`, `town/src/speech/attention.rs:66`, `town/src/talk.rs:23`.


#### Candidate source-line index for English in Town

This intentionally over-inclusive index retains quoted comparisons, name/string joins and generation, including MCL semantic names and local protocol output. It supplements the manually classified Part 4. Comments and the obvious test files/tails were excluded. It is not a Rust parser and does not prove that a missed multiline comparison is absent.

| Town source | Candidate lines |
| --- | --- |
| `act.rs` | 214 |
| `acts/mod.rs` | 275 |
| `answer.rs` | 22 |
| `answers/buying.rs` | 52, 72 |
| `answers/caring.rs` | 33, 46, 54 |
| `answers/combine.rs` | 183, 236, 239, 253, 314, 320, 379, 403, 475, 479, 488, 502, 504, 588, 665, 691, 754, 895, 986, 1054, 1055, 1056, 1101 |
| `answers/common.rs` | 44, 48 |
| `answers/conflict.rs` | 89, 90, 135 |
| `answers/day.rs` | 32, 43, 44, 145, 202, 213 |
| `answers/fallback.rs` | 102, 204 |
| `answers/going.rs` | 53, 250 |
| `answers/making.rs` | 108, 147, 177, 178, 181 |
| `answers/modes.rs` | 104, 105, 106, 110, 119 |
| `answers/news.rs` | 192, 202, 208, 214, 219, 220, 225, 228, 246 |
| `answers/people.rs` | 342 |
| `answers/place.rs` | 86, 87, 88, 187, 365, 494 |
| `answers/recall.rs` | 166, 170, 212, 213, 214, 215, 216, 217, 256, 351, 367, 373, 402, 404, 416, 428, 437, 446, 448, 488, 508, 509, 510, 511, 512, 513, 514, 515, 576, 577, 594, 604, 636, 715, 733, 734, 748, 781, 783, 813, 882, 888, 890, 904, 919, 928 |
| `answers/social.rs` | 46, 142 |
| `answers/telling.rs` | 125 |
| `answers/time.rs` | 133 |
| `answers/wellbeing.rs` | 146, 147, 148, 149, 150 |
| `answers/work.rs` | 12, 20, 25, 27 |
| `board.rs` | 146, 467, 502, 548, 571, 578, 712, 749 |
| `context.rs` | 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194 |
| `delivery.rs` | 135 |
| `drive.rs` | 306 |
| `episodes.rs` | 356, 479, 485 |
| `features.rs` | 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 91, 92, 99, 107 |
| `hear.rs` | 149, 281, 304, 306, 307, 322, 436, 437, 439 |
| `hunt.rs` | 128, 133 |
| `idiolect.rs` | 48, 54, 60, 61, 67, 71 |
| `infer.rs` | 53, 54, 55, 56, 57, 58, 59, 60, 61, 68, 69, 70, 71, 72, 73, 74, 88 |
| `intent.rs` | 82, 83, 92, 153, 154, 155, 156, 157, 158, 159 |
| `intention.rs` | 82, 83, 101, 102, 103, 104, 109, 113, 126, 132, 138, 140, 143, 145, 151, 152, 153, 154, 164, 165, 172, 174, 182, 183, 184, 189, 191, 195, 196, 199, 205, 208, 212 |
| `item_words.rs` | 64, 65 |
| `leader.rs` | 34 |
| `ledger.rs` | 550, 565 |
| `listening.rs` | 291 |
| `living.rs` | 183, 220, 221, 222, 223, 224, 302, 303, 304, 488, 498, 809, 847, 954, 967 |
| `memory.rs` | 116, 120, 121, 123, 151, 153, 156, 157, 160, 161, 162, 165, 166, 167, 168, 170, 330, 331, 362, 577, 590, 592, 595, 759, 770, 771 |
| `methods/how.rs` | 202 |
| `minds.rs` | 235, 237, 238, 455 |
| `motive.rs` | 119 |
| `organic.rs` | 28, 29 |
| `overhear.rs` | 162, 170, 180, 188, 189, 249, 252, 260 |
| `pin.rs` | 122, 126, 135, 138, 140, 149, 152, 155, 158, 161, 164, 171, 172, 185, 192, 193, 202, 203, 205, 206, 212, 221, 226, 232, 256, 258, 272, 279, 287, 290, 299, 300, 311, 331, 337, 347, 352, 357, 365, 373, 391, 396, 401, 412, 433, 452, 455 |
| `pin_heard.rs` | 127, 129, 130, 139, 145, 154, 156, 203 |
| `pin_said.rs` | 114, 146, 147, 155, 166, 167, 169, 230, 254, 258, 264, 283, 301, 307, 315, 316, 335, 339, 346, 355, 360 |
| `player_facts.rs` | 289 |
| `presume.rs` | 25, 26, 27, 28, 29 |
| `profile.rs` | 103, 108, 130, 132, 141 |
| `recall.rs` | 59, 62, 63, 67, 68, 69, 70, 71, 72, 76 |
| `record.rs` | 27, 32, 33, 34, 35, 36, 37, 38, 67, 68, 69, 92 |
| `report.rs` | 156, 158, 159, 160, 161, 164, 173, 175, 176, 177, 178, 179, 180, 181, 182 |
| `request.rs` | 100, 146, 147, 149, 212 |
| `said_record.rs` | 66, 69, 75, 77, 92, 93, 101, 102, 123, 124, 140, 141, 142, 143, 158, 159, 160, 166 |
| `speech.rs` | 260, 264, 294, 295, 296, 297, 298, 299, 316, 1888, 2485, 2755, 3336, 3531, 3538, 3578, 3582, 3754, 3755, 3763, 3764 |
| `speech/interpret.rs` | 19, 28 |
| `talk.rs` | 138 |
| `treasury.rs` | 143 |
| `turns.rs` | 462 |
| `usage.rs` | 21, 22, 23 |
| `weigh.rs` | 27, 29, 30, 31, 32, 81, 82, 96, 125 |

