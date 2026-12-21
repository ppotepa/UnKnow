# P04 operations inventory: what the town can really do (H4, packet P04b, read-only)

Scope: `E:\Git\uknown-lingua-wt\baseline` (detached at 2b3624b). Read only. No build, no cargo, no test run. Codegraph (`D:\Git\uknown`) was used only for a first look; every cited line was read in the baseline worktree. Paths are under `crates/` unless shown in full.

Method. Counts: a Python script (Python 3.14, `-I`, scratchpad) read each `enum` body after stripping comments and attributes. Constructors: grep for `Enum::Variant` and for each constructor function, with test regions removed (the first `#[cfg(test)]` directly followed by `mod`, and test-named files). String literals stripped. A variant with no hit outside tests is DEAD. Classes: EXECUTABLE = a resident or the player causes it through a live handler; AUTOMATIC = the simulation does it with no actor; KNOWLEDGE = recorded or spoken only, no world change; DEAD = no constructor outside tests. Where a variant has both a player route and an automatic route, the class is EXECUTABLE and the automatic route is named. Evidence codes: H = sim Happening; L = ledger Entry; M = memory record; B = overmind book / Holdings change; T = Thing state; S = Chat record in speech.rs; "-" = nothing. "not established" = not traced.

## 1. Authoritative enums, counts and method

| Enum | Declared at | Count | Note |
|---|---|---|---|
| town `reply::Deed` (the town Deed) | town/src/reply.rs:27 | 5 | all expanded in section 2 |
| town `handle::Deed` | town/src/handle.rs:48 | 6 | expanded |
| world `capabilities::Action` | world/src/capabilities.rs:51 | 11 | expanded |
| world `things::Operation` (item operations) | world/src/things.rs:701 | 8 | expanded |
| sim `Happening` | sim/src/lib.rs:112 | 18 | expanded |
| town `ledger::Entry` | town/src/ledger.rs:122 | 10 | expanded |
| town `project::Event` | town/src/project.rs:158 | 11 | expanded |
| sim `errand::Goal` (errand record `Errand` at errand.rs:37) | sim/src/errand.rs:28 | 2 | expanded |
| town `commitment::SpokenKind` / `Fate` | town/src/commitment.rs:350 / :359 | 2 / 3 | expanded |
| town `commitment::Asset` / `Condition` / `Resolution` / `Status` | commitment.rs:13 / :27 / :55 / :62 | 2 / 2 / 2 / 4 | expanded |
| overmind `op::Op` (proposal operations) | overmind/src/op.rs:31 | 15 | expanded; header says "fifteen" |
| town `memory::Kind` / `memory::Ev` | town/src/memory.rs:21 / :56 | 7 / 5 | expanded |
| town `household::Route` | town/src/household.rs:15 | 4 | expanded |
| overmind `leader` Deed / Receiver / Lapse / TaskState / Act / Decree | overmind/src/leader.rs:12 / :33 / :41 / :51 / :105 / :178 | 5 / 3 / 3 / 5 / 3 / 7 | expanded (civic work) |
| town `chain::Reply` / `chain::Event` | town/src/chain.rs:26 / :49 | 5 / 7 | expanded |
| town `project::State` / `Stall` / `Why` / `Kind` | town/src/project.rs:83 / :94 / :103 / :77 | 6 / 4 / 3 / 1 | expanded |
| sim `StoresWhy` / `ShockKind` | sim/src/lib.rs:154 / :190 | 4 / 3 | expanded |
| world `Activity` | world/src/lib.rs:237 | 7 | expanded |
| world `capabilities::Change` (effect tag) | world/src/capabilities.rs:165 | 6 | not an action; grouped |
| lingua `mcl::answer::Operation` | lingua/src/mcl/answer.rs:75 | 15 | expanded (overmind.md names some) |
| world `things::Reason` / `Refuse`; town `ledger::No` | things.rs:721 / :221; ledger.rs:138 | 13 / 9 / 6 | refusal reasons, not actions; not expanded |
| town `handle::Done` / `handle::Why` / `handle::Seen` | handle.rs:83 / :59 / not traced | 4 / 6 / 3 | result or reason types; not expanded |
| other enums (not expanded; not action enums) | intent, turns, wait, scheduler, floor, intention, conversation, sim hold, living `Without` (living.rs:90), ledger `Recipe` (ledger.rs:31) | 8, 8, 2, 4, 5, 3, 6, 2, 4, 4 | counts only |

## 2. Variant table (one row per variant; Class per the method above)

| Variant | Family (brief 8.1) | Validator (refuses) | Performer (single function) | Evidence | Class | Constructors outside tests (file:line) |
|---|---|---|---|---|---|---|
| reply::Deed::Sell | Commerce and transfers | `in_stock` reply.rs:655 (at apply speech.rs:3194); place vet reply.rs:713; `Ledger::sell` vet ledger.rs:456 | `Chat::apply` speech.rs:3193-3227 (`ledger.sell` :3203; place sale `sell_from_place` reply.rs:703-727, pay :722) | L: Pay (ledger.rs:479) and Moved (:481) for a personal sale; place sale Pay only; coins 0 = gift via `read_gift` speech.rs:3274 | EXECUTABLE | reply.rs:1849, 1960, 1962, 2170 (bring gift) |
| reply::Deed::Lend | Loans and obligations | `handle::Give` vet handle.rs:298 | `Chat::apply` speech.rs:3228-3251 (handle Give :3233; `Chat.loans` push :3237; memory `loan` memory.rs:280) | T: at = Held(borrower); S: `Loan` (speech.rs:499); M: loan memory | EXECUTABLE | reply.rs:1990 (`borrow` :1968) |
| reply::Deed::Promise | Loans and obligations (promise to bring or give) | recognised item only (speech.rs:3253-3268) | `Chat::apply` speech.rs:3253-3268 (push `Promised` :3266) | S: `Promised` (speech.rs:509); no L, no T | EXECUTABLE (the record is KNOWLEDGE) | reply.rs:1531 |
| reply::Deed::Support | Work and projects | open project required (`road` reply.rs:2101; `Some(pr)` :2135) | `Chat::apply` speech.rs:3188-3192 (`Chat.supports`, `counters.supports`) | S: counter only (speech.rs:543); Projects not changed; read by culture.rs:435 | KNOWLEDGE | reply.rs:2135 |
| reply::Deed::Leave | Waiting and departure | none | `Chat::apply` speech.rs:3187 (returns true; no write) | - (the spoken line) | EXECUTABLE | reply.rs:1323; answers/requests.rs:216 (`LeaveMe`) |
| handle::Deed::Examine | Perception and reach | none | `handle::act` (handle.rs:214), Examined arm; not traced | not established | DEAD | none (probe.rs:1652 `examine` does not build it) |
| handle::Deed::Take | Inventory and equipment | `world::things::check` via vet handle.rs:245 | `handle::act` handle.rs:236-254 | T: Thing.at | EXECUTABLE | objects.rs:325 (player); app-headless player_script.rs:287 (dev harness) |
| handle::Deed::Put | Inventory and equipment | vet Place handle.rs:272 (`place_ok` things.rs:855) | `handle::act` handle.rs:255-275 | T | EXECUTABLE | objects.rs:321; player_script.rs:273 |
| handle::Deed::Open | Interaction | not established | `handle::act` handle.rs:276 | T (chest lid) | EXECUTABLE | objects.rs:297 (chest only) |
| handle::Deed::Close | Interaction | not established | `handle::act` handle.rs:281 | T | EXECUTABLE | objects.rs:298 (chest only) |
| handle::Deed::Give | Commerce and transfers (loan hand-over) | vet Give handle.rs:298 | `handle::act` handle.rs:286-301 | T: owner and at | EXECUTABLE (only via Lend) | speech.rs:3233; player_script.rs:300 (dev harness) |
| capabilities::Action::Look | Perception and reach | `rule` capabilities.rs:219 | `objects::perform` objects.rs:204-257 (Look :209) | - (text only) | EXECUTABLE | offered objects.rs:135 |
| capabilities::Action::Fell | Gathering and production | `rule` :220-222 (axe, mature) | `fell` objects.rs:261 → `Ledger::fell` :270 | L: Felled (ledger.rs:399) | EXECUTABLE (AUTOMATIC too: living.rs:941 `fell_one`) | capabilities.rs:222 |
| capabilities::Action::Pick | Food, rest and care | `rule` :223-224 (Change::None) | `objects::perform` | - (text and minutes; "eat them" changes no state in `rule`) | EXECUTABLE | capabilities.rs:223-224 |
| capabilities::Action::Open | Interaction | `rule` :225-227, :230-231, :234-235 | `swing` objects.rs:281-310 (Door: app-game `g.used.shut`; Chest: handle Open :297; Gate: terrain Edit::Swing) | Door, Gate: app-game/terrain state; Chest: T | EXECUTABLE | capabilities.rs:227 |
| capabilities::Action::Close | Interaction | `rule` :228-229, :232-233, :236-237 | `swing` objects.rs:281-310 | as Open | EXECUTABLE | capabilities.rs:229 |
| capabilities::Action::Sleep | Food, rest and care | `rule` :238-240 (welcome; 06:00-20:00 refused) | `objects::perform` (clock to morning) | - (clock only; sim effect not traced) | EXECUTABLE | capabilities.rs:240 (name also used by an art crate enum) |
| capabilities::Action::Sit | Food, rest and care | `rule` :241 | `objects::perform` | - (text and 10 min) | EXECUTABLE | capabilities.rs:241 |
| capabilities::Action::Drink | Food, rest and care | `rule` :242 | `objects::perform` | - (text and 1 min; relief not established) | EXECUTABLE | capabilities.rs:242 |
| capabilities::Action::Warm | Food, rest and care | `rule` :243 | `objects::perform` | - (text and 10 min) | EXECUTABLE | capabilities.rs:243 |
| capabilities::Action::Put | Inventory and equipment | `rule` :244-245 (`c.holds`) | `carry` objects.rs:313-334 (Deed::Put :321) | T | EXECUTABLE | capabilities.rs:245 |
| capabilities::Action::Take | Inventory and equipment | `rule` :246-247 (`c.lies`) | `carry` objects.rs:313-334 (Deed::Take :325) | T | EXECUTABLE | capabilities.rs:247 |
| capabilities::Change (6: None, Fell, Open, Close, Put, Take) | effect tag | none | `objects::perform` objects.rs:223-241 | - | not an action | capabilities.rs:219-247 |
| things::Operation::Drop | Inventory and equipment | `things::check` things.rs:933-973 (called only at shop.rs:214) | `drop_item` shop.rs:220-229 (mutates `soc.goods`, `self.ground`) | B: Holdings; no L, no H | EXECUTABLE | shop.rs:214 (validator only) |
| things::Operation::Place | Inventory and equipment | `place_ok` things.rs:855 | `handle::act` Put handle.rs:255-275 | T | EXECUTABLE | handle.rs:272 only |
| things::Operation::Give | Commerce and transfers | `things::check` (gates game.rs:545, :565) | overmind `Op::Give` apply.rs:310-324 (player wild.rs:245, :270); handle Give :286-301 (Lend) | B: Holdings count; T for Lend; no L, no H | EXECUTABLE | game.rs:545, 565; wild.rs:242, 267 (check), handle.rs:298 |
| things::Operation::Store | Inventory and equipment (stores) | `things::check` (game.rs:561); `permitted` wild.rs:304 | overmind `Op::Store` apply.rs:364-370 (`book.common`, needs `book.stores`); `sim.add_stores` wild.rs:312 | B: common stores; H: Stores Gift via lib.rs:594 | EXECUTABLE | wild.rs:307 |
| things::Operation::Equip | Inventory and equipment | `equippable` things.rs:875; `use_op` shop.rs:41-47 | overmind `Op::Use` apply.rs:371 → `use_item` :384-404 (Weapon toggles wielded) | B: Holdings wielded and worn; ledger path is validator only (ledger.rs:391) | EXECUTABLE | shop.rs:44; ledger.rs:391 |
| things::Operation::Use | Food, rest and care (and equipment) | `usable` things.rs:895; shop.rs:45 | overmind `Op::Use` apply.rs:371-372 → `use_item` :384-404 | B: food consumed, goods Dropped; no L, no H | EXECUTABLE | shop.rs:197 (`use_item` :188-209) |
| things::Operation::Consume | Food, rest and care | `things::check` (vet ledger.rs:412) | `Ledger::eat` ledger.rs:411-415 | L: Eaten (:415) | AUTOMATIC | living.rs:681, :686, :739 (eat_own, buy_meal, provision_home) |
| things::Operation::Take | Inventory and equipment | `things::check` (MAX_TAKE things.rs:929); ledger.rs:345, :456; reply.rs:673, :713 | `pick_up` shop.rs:247-257 (`soc.goods.add`); handle Take :236-254; `Ledger::sell` :447-481 | B (pick-up); L: Pay, Moved (sale) | EXECUTABLE | shop.rs:249; handle.rs:245; ledger.rs:345 (make), :456 (sell) |
| sim::Happening::Talk | Speech and organization | none | `contact_pass` lib.rs:1154 (emit :1199, :1207) | H | AUTOMATIC | - |
| sim::Happening::Startle | Incidents and automatic changes | none | `shock` lib.rs:741 (emit :777) | H | EXECUTABLE (Dev3 key, game.rs:805-807) and AUTOMATIC (lib.rs:1446-1447) | game.rs:807 |
| sim::Happening::Incident | Incidents and automatic changes | none | `incident` lib.rs:1296 (emit :1321, :1446) | H | AUTOMATIC | lib.rs:1317 (kind choice) |
| sim::Happening::News | Beliefs and relations | none | `gossip` lib.rs:1494 (emit :1508) | H | AUTOMATIC | - |
| sim::Happening::Strain | Incidents and automatic changes | none | `strain_event` lib.rs:1364 (emit :1391); `end_trouble` lib.rs:577-581 | H | EXECUTABLE (boar killed by player, wild.rs:170-172; resident hunter hunt.rs:164) and AUTOMATIC | wild.rs:172 |
| sim::Happening::Tidings | Incidents and automatic changes | none | lib.rs:1358 (enclosing function not traced) | H | AUTOMATIC | - |
| sim::Happening::Shock | Incidents and automatic changes | none | `shock` lib.rs:741 (emit :748) | H | EXECUTABLE (Dev3 only; no dev gate at game.rs:805-807) | game.rs:807 |
| sim::Happening::Hit | Incidents and automatic changes | none | `shock` lib.rs:741 (emit :765) | H | EXECUTABLE (Dev3 path) | game.rs:807 |
| sim::Happening::Relief | Food, rest and care (gathering relief) | none | relief pass lib.rs:1575-1585 | H | AUTOMATIC | - |
| sim::Happening::Eased | Food, rest and care (gathering relief) | none | lib.rs:1588 | H | AUTOMATIC | - |
| sim::Happening::TroubleBegan | Incidents and automatic changes | none | `Sim::new` lib.rs:458 | H | AUTOMATIC | - |
| sim::Happening::TroubleEnded | Incidents and automatic changes | none | `end_trouble` lib.rs:577-580 | H | EXECUTABLE (wild.rs:172 player; hunt.rs:164 resident) | wild.rs:172 |
| sim::Happening::Stores | Gathering and production (stores) | none | `moved_stores` lib.rs:601-603 (callers: `add_stores` :594, day turn :1426, errand.rs:232) | H | EXECUTABLE (Gift, wild.rs:312) and AUTOMATIC | wild.rs:312 |
| sim::Happening::DayTurned | Incidents and automatic changes | none | lib.rs:696 | H | AUTOMATIC | - |
| sim::Happening::Departed | Movement and routines | none | walk start from `at_place` lib.rs:1023 | H | AUTOMATIC | - |
| sim::Happening::Arrived | Movement and routines | none | `arrive` lib.rs:1032 (emit :1035) | H | AUTOMATIC | - |
| sim::Happening::Attacked | Incidents and automatic changes | none | `prowl` errand.rs:243 (emit :260) | H | AUTOMATIC | - |
| sim::Happening::Shunned | Waiting and departure (avoidance) | none | `shun` errand.rs:183 (emit :187) | H | AUTOMATIC | - |
| ledger::Entry::Init | Commerce and transfers (accounts) | none | `set_visitors` lib.rs:503; `Living::seed` living.rs:294 | L | AUTOMATIC | - |
| ledger::Entry::Pay | Commerce and transfers | vet ledger.rs:456; `sell_from_place` reply.rs:713 | `Ledger::sell` ledger.rs:479; reply.rs:722; purse.rs:111-135; treasury.rs:92 (tax, wage); living.rs:1161 (`pay_wages`) | L | EXECUTABLE (sale by typed line); AUTOMATIC (wages, tax) | ledger.rs:479 |
| ledger::Entry::Mint | Commerce and transfers (coins) | none | `set_visitors` lib.rs:506; purse.rs:78, :148 | L | AUTOMATIC | - |
| ledger::Entry::Sink | Commerce and transfers (coins) | none | purse.rs:80, :143 | L | AUTOMATIC | - |
| ledger::Entry::Made | Gathering and production | vet Take of tool ledger.rs:345 | `make` ledger.rs:373; `cook_once` living.rs:1106-1114; `saw_planks` living.rs:982 | L | AUTOMATIC | - |
| ledger::Entry::Felled | Gathering and production | vet Equip ledger.rs:391 | `Ledger::fell` :399; objects.rs:270 (player); living.rs:941 (`fell_one`); project.rs:458 (`step`) | L | EXECUTABLE (player axe) and AUTOMATIC | objects.rs:270 |
| ledger::Entry::Eaten | Food, rest and care | vet Consume ledger.rs:412 | `Ledger::eat` :415; living.rs:681, :686, :739 | L | AUTOMATIC (player food goes through overmind Use, no L) | living.rs:681-739 |
| ledger::Entry::Spoiled | Food, rest and care; inventory | none | `discard` ledger.rs:431-434 via `Living::without` living.rs:416-423 (callers lib.rs:287-293, living.rs:913 `axe_of`) | L | AUTOMATIC | `Ledger::spoil` :422 has no live caller (method only) |
| ledger::Entry::Import | Gathering and production; commerce | none | `put` living.rs:318; `harvest` living.rs:815 (grain); `axe_of` living.rs:914; `Ledger::import` ledger.rs:439-441 | L | AUTOMATIC | - |
| ledger::Entry::Moved | Commerce and transfers | vet ledger.rs:456 | `Ledger::sell` :481; `record_move` ledger.rs:486 via `transfer_goods` living.rs:552 (:579; caller chain.rs:313) | L (delivered field: sale sets it; record_move not traced) | EXECUTABLE (sale); AUTOMATIC (resident errands) | ledger.rs:481 |
| project::Event::Proposed | Work and projects | not established | `propose` project.rs:544 (emit :581), from `Projects::day` :524 | project log | AUTOMATIC | project.rs:571, :932 (`Kind::Road`) |
| project::Event::Pledged | Work and projects | pledge logic (not traced) | project.rs:669 | project log | AUTOMATIC | - |
| project::Event::Refused | Work and projects | pledge logic (not traced) | project.rs:680 | project log | AUTOMATIC | - |
| project::Event::Worked | Work and projects | not established | `work` project.rs:593 (emit :736) | project log | AUTOMATIC | - |
| project::Event::Stalled | Work and projects | not established | project.rs:773 | project log | AUTOMATIC | - |
| project::Event::Resumed | Work and projects | not established | project.rs:750 | project log | AUTOMATIC | - |
| project::Event::Done | Work and projects | not established | project.rs:692, :745 | project log | AUTOMATIC | - |
| project::Event::Abandoned | Work and projects | not established | project.rs:697, :702, :776 | project log | AUTOMATIC | - |
| project::Event::Broke | Work and projects | not established | project.rs:611 | project log | AUTOMATIC | - |
| project::Event::Lent | Loans and obligations (project tools) | not established | `lend` project.rs:955 (called :706) | project log | AUTOMATIC | - |
| project::Event::Returned | Loans and obligations (project tools) | not established | `give_back` project.rs:984 (called :589) | project log | AUTOMATIC | - |
| errand::Goal::Place | Movement and routines | `send` errand.rs:46 (walk_to unless asleep) | errand.rs:46-55; record `Errand` :37-40 | record; H Arrived | AUTOMATIC | errand.rs:177 (Activity::Errand) |
| errand::Goal::Person | Movement and routines | `send` errand.rs:46 | errand.rs:46-55 | record; H Arrived | AUTOMATIC | not traced beyond send |
| commitment::SpokenKind::Promise | Loans and obligations (spoken promise) | not established | `Promises::open_promise` commitment.rs:407 | none live | DEAD | none outside tests: `open_promise` has no caller |
| commitment::SpokenKind::Loan | Loans and obligations (spoken loan) | not established | `Promises::open_loan` commitment.rs:413 | none live | DEAD | commitment.rs:842 (inside test region from :769) |
| commitment::Fate::Open | Loans and obligations | not established | `open` commitment.rs:418 (Open :428) | none live | DEAD (only via dead `open`) | - |
| commitment::Fate::Kept | Loans and obligations | not established | `settle` commitment.rs:461-487 (Kept :479) | none live | DEAD | - |
| commitment::Fate::Broken | Loans and obligations | not established | `settle` commitment.rs:481 | none live | DEAD | - |
| commitment::Asset::Coins | Loans and obligations (winter pacts) | household ledger | household.rs:260 | commitment Ledger; no L, no H | EXECUTABLE (player, winter bed) | household.rs:260 |
| commitment::Asset::Goods | Loans and obligations (winter pacts) | household ledger | household.rs:247, :280; commitment.rs:181-182 | commitment Ledger | EXECUTABLE (player, winter bed) | household.rs:247, :280 |
| commitment::Condition::StayThrough | Loans and obligations (winter pacts) | household ledger | household.rs:242 | commitment Ledger | EXECUTABLE (player) | household.rs:242 |
| commitment::Condition::Deliver | Loans and obligations (winter pacts) | household ledger | household.rs:287 | commitment Ledger | EXECUTABLE (player) | household.rs:287 |
| commitment::Resolution::Fulfilled | Loans and obligations | `settle` | household.rs:224, :329, :352, :359 | commitment Ledger | EXECUTABLE (player close, household.rs:334) | household.rs:224 |
| commitment::Resolution::Breached | Loans and obligations | `settle` | household.rs:224, :329, :352, :359 | commitment Ledger | EXECUTABLE (player close) | household.rs:224 |
| commitment::Status::Accepted | Loans and obligations | `accept` commitment.rs:108-140 | household accept household.rs:187; commitment.rs:140 | commitment Ledger | EXECUTABLE (player, winter bed: app-game ending.rs:308) | commitment.rs:140 |
| commitment::Status::Fulfilled | Loans and obligations | `settle` mapping commitment.rs:187-188 | commitment.rs:187-188 | commitment Ledger | EXECUTABLE (player close) | commitment.rs:187 |
| commitment::Status::Breached | Loans and obligations | `settle` mapping commitment.rs:187-188 | commitment.rs:187-188 | commitment Ledger | EXECUTABLE (player close) | commitment.rs:188 |
| commitment::Status::Expired | Loans and obligations | `expire` commitment.rs:194 | commitment.rs:211; household.rs:325 calls `Ledger::expire` | commitment Ledger | AUTOMATIC | commitment.rs:211 |
| household::Route (Bread, Rent, Sponsor, Promise) | Loans and obligations (winter bed) | `accept` household.rs:187; RENT household.rs:11 (30) | `accept` :187; `deliver` :319; `close` :334 | commitment Ledger; no L, no H | EXECUTABLE (player picks at winter bed) | household.rs:15 (declared); ending.rs:71 (`Winter::new`) |
| overmind::Op::Say | Speech and organization | none (`Done`) | `carry` apply.rs:246 | - (utterance) | EXECUTABLE | rules.rs:76 (`say`); op.rs:164 |
| overmind::Op::Tell | Beliefs and relations | claim and hearer checks apply.rs:248-251 | `minds.tell_held` apply.rs:247-256 | B: Note::Heard | EXECUTABLE | rules.rs:135, :186, :215, :221, :231 |
| overmind::Op::Believe | Beliefs and relations | claim check apply.rs:259-261 | apply.rs:258-270 (mind belief) | B: mind state | EXECUTABLE | rules.rs:222, :233 |
| overmind::Op::Relate | Beliefs and relations | apply.rs:273 | `minds.adjust` apply.rs:278-280 (Familiarity, Liking, Trust) | B: mind state | EXECUTABLE | hunt.rs:105-106; town/src/act.rs:237; app-game room.rs:205 |
| overmind::Op::Tense | Beliefs and relations (tension) | apply.rs:286 | strand change apply.rs:284-293 | B: mind state | EXECUTABLE | rules.rs:84, :440-443 |
| overmind::Op::Rumour | Beliefs and relations (rumour) | claim check apply.rs:295 | `town.add_claim` apply.rs:294-299 | B: claim in town | EXECUTABLE | rules.rs:223, :235 |
| overmind::Op::Remember | Speech and organization (memory) | claim check apply.rs:301-303 | `absorb_held` apply.rs:300-308 | M: remembered claim | EXECUTABLE | hunt.rs:107; rules.rs:214 |
| overmind::Op::End | Speech and organization (ending talk) | none (`Done`) | `carry` apply.rs:246 (no effect) | - | EXECUTABLE | rules.rs:37, :336, :356; app-game journal.rs:655 (report) |
| overmind::Op::Give | Commerce and transfers | count and overflow apply.rs:311-316 (TooFew at :312) | goods move apply.rs:317-323 | B: Holdings; no L, no H | EXECUTABLE | rules.rs:420; wild.rs:245, :270 |
| overmind::Op::Pay | Commerce and transfers | coin overflow apply.rs:330-331 | Holdings coins apply.rs:330-338 (not the Ledger) | B: Holdings coins; no L | EXECUTABLE | rules.rs:421; request.rs:402, :416 (not traced) |
| overmind::Op::Use | Food, rest and care (and equipment) | `real(who)` apply.rs:371 | `use_item` apply.rs:384-404 | B | EXECUTABLE | shop.rs:197 |
| overmind::Op::Practise | Interaction (skills) | guard apply.rs:375 (content not established) | `carry` apply.rs:373-378 | not established | EXECUTABLE | rules.rs:52, :433 |
| overmind::Op::Wound | Incidents and automatic changes (injury) | apply.rs:342 | `carry` apply.rs:340-351 | B: wound state; town note happen.rs:105 | EXECUTABLE | hunt.rs:144; happen.rs:105 |
| overmind::Op::Take | Inventory and equipment | MAX_TAKE, refused whole apply.rs:352-359 | Holdings move apply.rs:360-362 | B | EXECUTABLE | hunt.rs:92 (spoils) |
| overmind::Op::Store | Inventory and equipment (stores) | `book.stores` apply.rs:364-368 | `book.common` apply.rs:369 | B | EXECUTABLE | wild.rs:307 (`store_meat` :302-316) |
| memory::Kind::Sight | Perception and reach | none | record memory.rs:372 (Ev Saw) | M | KNOWLEDGE | memory.rs:372 |
| memory::Kind::Talk | Speech and organization | none | record memory.rs:338 (Ev Did) | M | KNOWLEDGE | memory.rs:338 |
| memory::Kind::Move | Movement and routines | none | record memory.rs:355 (Ev Heard) | M | KNOWLEDGE | memory.rs:355 |
| memory::Kind::Trade | Commerce and transfers | none | records memory.rs:275, :290 (Did, Got) | M | KNOWLEDGE | memory.rs:275 |
| memory::Kind::Deed | Speech and organization | none | record memory.rs:443 (Ev Did) | M | KNOWLEDGE | memory.rs:443 |
| memory::Kind::State | not an action | none | - | - | DEAD | none; only the `ALL` list memory.rs:40 and test :827 |
| memory::Kind::Summary | not an action | none | - | - | DEAD | none; `ALL` memory.rs:40, comparison :178, test :827 |
| memory::Ev::Did / Got / Saw / Heard | (event kinds) | none | memory.rs:338, :275, :372, :355 (Did, Got, Saw, Heard) | M | KNOWLEDGE | as listed |
| memory::Ev::Told | (event kinds) | none | none outside tests (test memory.rs:827) | - | DEAD | none |
| leader::Deed (Bring, Make, Repair, Find, Guard) | Assignments | none | measure mapping leader.rs:23-27 | TaskState Open (leader.rs:300) | AUTOMATIC | leader.rs:23-27 |
| leader::Receiver::Anyone | Assignments | none | leader.rs:293 | - | AUTOMATIC | leader.rs:293 |
| leader::Receiver::Trade / Person | Assignments | - | - | - | DEAD | none (only Anyone is constructed) |
| leader::Lapse::CauseGone | Assignments | state Open, cause gone | `act` leader.rs:262-279 (:268) | Act::Lapse :269 | AUTOMATIC | leader.rs:268 |
| leader::Lapse::Deadline | Assignments | day past deadline | `act` leader.rs:270-273 (:272) | Act::Lapse :273 | AUTOMATIC | leader.rs:272 |
| leader::Lapse::Withdrawn | Assignments | Open only | `withdraw` leader.rs:252-257 (:254) | none | DEAD in live code | `withdraw` has no caller outside tests (leader.rs:446) |
| leader::TaskState::Open | Assignments | - | `reopen` leader.rs:228-232 (callers chain.rs:363, :373); :300 | - | EXECUTABLE (via chain reply handling) | leader.rs:300 |
| leader::TaskState::Taken | Assignments | `take` leader.rs:220-226 | `take` (:222) | - | EXECUTABLE | chain.rs:228 (caller) |
| leader::TaskState::Done | Assignments | `complete` leader.rs:236-242 | `complete` (:238) | wage paid at treasury.rs:105 | AUTOMATIC (wage) and EXECUTABLE (chain.rs:245) | chain.rs:245; treasury.rs:105 |
| leader::TaskState::Failed | Assignments | `fail` leader.rs:244-248 | `fail` (:246) and `act` (:275) | - | EXECUTABLE (chain.rs:386) and AUTOMATIC | chain.rs:386 |
| leader::TaskState::Lapsed | Assignments | - | `withdraw` :254, `act` :268, :272 | - | AUTOMATIC (Withdrawn: DEAD) | leader.rs:268, :272 |
| leader::Act::Publish / Lapse / Fail | Assignments (publication, expiry) | none | leader.rs:302; :269, :273; :276 | - | AUTOMATIC | leader.rs:302 |
| leader::Decree (Tax, Store, Hire, Order, Rule, Warn, Delegate) | Assignments and civic work | not established | leader.rs:324-354; council.rs:119-121 | not established | AUTOMATIC | leader.rs:324-354 |
| chain::Reply (Accept, Refuse, Bargain, Postpone, Impossible) | Assignments | `receive` chain.rs:337 | chain.rs:228-388 (per variant) | chain log | EXECUTABLE (answers an offer) | chain.rs:337 (`receive`) |
| chain::Event::Reported / Answered / Volunteered / Done | Assignments | not established | chain log | chain log | not established | not traced |
| chain::Event::Counter | Assignments | `receive` chain.rs:337 | chain.rs:376 | chain log | EXECUTABLE (via `receive`) | chain.rs:376 |
| chain::Event::Postponed | Assignments | `receive` chain.rs:337 | chain.rs:381 | chain log | EXECUTABLE (via `receive`) | chain.rs:381 |
| chain::Event::Failed | Assignments | `receive` chain.rs:337 | chain.rs:388; `leader.fail` chain.rs:386 | chain log | EXECUTABLE (via `receive`) | chain.rs:388 |
| project::State (Proposed, Gathering, Working, Stalled, Done, Abandoned) | Work and projects | `Projects::day` project.rs:524 | project.rs:581-776 (as Event) | project log | AUTOMATIC | not traced per state |
| project::Stall (NoTool, NoWorkers, Hungry, Blocked) | Work and projects | not established | declared project.rs:94 | not established | AUTOMATIC | constructors not traced |
| project::Why (NoSupport, StalledTooLong, NotNeeded) | Work and projects | not established | declared project.rs:103 | not established | AUTOMATIC | constructors not traced |
| project::Kind::Road | Work and projects | automatic propose | project.rs:571, :932 | project log | AUTOMATIC | project.rs:571, :932 |
| sim::ShockKind::Fright | Incidents and automatic changes | none | `shock` lib.rs:741 | H | EXECUTABLE (Dev3, game.rs:807) and AUTOMATIC (lib.rs:1446-1447; errand.rs:262) | game.rs:807 |
| sim::ShockKind::Insult / Theft | Incidents and automatic changes | none | `incident` lib.rs:1317 | H | AUTOMATIC | lib.rs:1317 |
| sim::StoresWhy::Trouble / Regrowth | Gathering and production (stores) | none | lib.rs:1408 → `moved_stores` :1426 | H | AUTOMATIC | lib.rs:1408 |
| sim::StoresWhy::Gift | Commerce and transfers (stores) | none | `add_stores` lib.rs:594 | H | EXECUTABLE (wild.rs:312) | wild.rs:312 |
| sim::StoresWhy::Unworked | Gathering and production (stores) | none | errand.rs:232 | H | AUTOMATIC | errand.rs:232 |
| world::Activity (Sleep, Home, Work, Meal, Social, Errand, Worship) | Movement and routines | none | schedule (not traced) | not an event | AUTOMATIC | errand.rs:177 (Errand); others not established |
| lingua mcl::answer::Operation::Say | Speech and organization | none | `lingua/src/mcl/answer.rs:136` (match) | - | EXECUTABLE | town/src/answer.rs:107; overmind op.rs `say_operation` |
| lingua mcl::answer::Operation (Believe, Doubt, Remember, Relate, Feel, Intend, Deed, Promise, Pledge, Cancel, Leave, End, Silent, Hold) | Speech and organization; beliefs | - | - | - | DEAD (14 variants) | none; only match arms answer.rs:114-138 and tests lingua/src/mcl/tests_b.rs:193-209 |

## 3. Typed lines and typed questions

Route of a typed line (P03 section 1, re-checked at these anchors): `Life::say_inner` lib.rs:475 → `Chat::say_with` speech.rs:1317 → `Chat::route` :1323 → interpret (not re-read) → `engage` speech.rs:1971 → `respond_to` reply.rs:777 → `respond_one` → `guard_sales` reply.rs:811-818 and `ambiguous_action` speech.rs:2417-2421 → `Chat::apply` speech.rs:3185 (called once, speech.rs:2509).

Deeds a typed line can cause today (requests, offers, promises; never a bare question):
- Sell: "buy" and "counter" (reply.rs:1922-1963, :1834-1849); bring (reply.rs:2153-2170, coins 0 gift). Guarded: `guard_sales` allows only the selected quote (reply.rs:811-818).
- Lend: a borrow request (reply.rs:1523, :1968, :1990). A question form ("Do you know if I can borrow...?") keeps only Ask parts (`bind_questions` I:590-596), so it cannot cause Lend.
- Promise: to bring or give, recognised item only (reply.rs:1528-1531; speech.rs:3253-3268).
- Support: `road()` (reply.rs:2101, :2135) when an open project exists; records only Chat.supports.
- Leave: Farewell (reply.rs:1323); `LeaveMe` request (answers/requests.rs:216).
- Not causable by a typed line: Examine, handle Take/Put/Open/Close (player keys), capabilities, item operations except through the sale/gift routes, Store, Use, Consume, Felled, Mint, Sink, Init, all commitment kinds, Shock/Hit/Startle (Dev3 key only).

Typed questions and what the answer files can say (`crates/town/src/answers/`):
- Commerce: supply and price questions ("Who sells bread?", "Where can I buy food?": combine.rs; `Dialogue::CheckPrice`, `Payment`, reply.rs:38-46).
- Movement: routes and places (place.rs, `Dialogue::Route`); arrivals in the day account (day.rs:53-78, "Arrive" via memory `note_arrival`).
- Food: meals and sleep (own.rs, requests.rs; wording only).
- Incidents and gossip: quarrel, insult, attack (news.rs:213-221), fright, boar ruin, stores as food (news.rs:231).
- Speech and organization: challenge and claims (`Dialogue::Challenge`, `Dialogue::All`, reply.rs:67-70).
- Loans: only past loans through recall (recall.rs mentions Lend); the present request is guarded by `past_deal` (I:1025-1030).
- Work: trade and craft words (work.rs, fallback.rs; Mill, Saw, Harvest as trade words).
- Families the town does but nobody can ask about (no answer file names them): projects (Road, Project, Pledge, Support, lent tools and returns), gathering relief (Relief, Eased), shunning and attacks as events (Shunned, Attacked), strain and tidings (Strain, Tidings), coin accounts (Mint, Sink, Init, Import), spoilage (Spoil), felling and crafting (Felled, Made, Bake, Stew), examining (Examine). Grep of answers/ found no hit for these words; "Strain" and "Tidings" were a wrong note in an earlier draft and are not in answers/.

## 4. Differences between docs/overmind.md (lines 516-576) and the code

Named but missing or DEAD:
1. Perception row (overmind.md:538) "Looking and examining": Look exists (capabilities.rs:219); Examine is DEAD (handle.rs:48 variant, no constructor).
2. Belief row (overmind.md:550) names proposal operations "Belief, Doubt, Remember, Relate, Feel and Intend": `overmind::Op` (op.rs:31) has no Doubt, Feel or Intend; they exist only in lingua answer.rs:75, where all but Say are DEAD.
3. Avoidance row (overmind.md:548) "silence or hold proposals": mcl Silent and Hold have no live constructor (DEAD).
4. Loans row (overmind.md:544) "promise and commitment paths": commitment `SpokenKind::Promise` and `Loan` are DEAD (commitment.rs:407, :413); the live records are `Chat.promised` (speech.rs:509) and `Chat.loans` (speech.rs:499).
5. Speech row (overmind.md:547) "project support": `Deed::Support` records only `Chat.supports` (speech.rs:3188-3192; read by culture.rs:435); it pledges nothing in Projects.
6. Speech row "seek ... the board": no board goal; `errand::Goal` has Place and Person only (errand.rs:28).
7. Speech row "ask": no operation variant found (not established). "warn" = `leader::Decree::Warn` (leader.rs:178); "post" = `leader::Act::Publish` (leader.rs:302).
8. Civic row (overmind.md:546) "offer for a task ... counter, postponement, failure": chain `Counter`, `Postponed`, `Failed` exist (chain.rs:376-388); `Receiver::Trade` and `Person` are DEAD (leader.rs:33).

Existing but not named:
1. TroubleBegan and TroubleEnded (sim lib.rs:458, :580) are not named (overmind.md:549 names Incident, Shock, Hit, Startle, Attacked, Strain, Tidings, stores, Relief, Eased).
2. News (gossip, lib.rs:1508) is not named.
3. Ledger Init, Mint and Sink (ledger.rs:122; lib.rs:503-506; purse.rs:78-80) are not named; Spoiled and Import (overmind.md:540 names item operations only) are not named.
4. Leader Decree Tax, Hire, Order, Rule and Delegate (leader.rs:178) and Lapse CauseGone and Deadline (leader.rs:268, :272) are not named.
5. chain `Impossible` (chain.rs:26) and household `Route` (Bread, Rent, Sponsor, Promise; household.rs:15) are not named.
6. Overmind.md names "explicit item gifts" (overmind.md:543) but the route is `Deed::Sell` with coins 0 (reply.rs:2170), not `Op::Give`.

## 5. Confusion rows (Movement, Inventory, Loans) and one Production row

1. Movement: intended vs arrived. Intended: `Errand { goal, until }` (sim/src/errand.rs:37-40) in `Sim.errands`; a walk starts with `Happening::Departed` (lib.rs:1023). Arrived: `Happening::Arrived` (lib.rs:1035) only when `Sim.at_place[i]` is set (field at lib.rs:249, Vec<Option<PlaceId>>). Telling field: `at_place[i]` (Some = arrived), not `Errand.until`.
2. Inventory: held vs owned. Held: `Thing.at == At::Held(p)` (things.rs:211; enum At at :185, Held :195). Owned: `Thing.owner == Owner::Person(p)` (things.rs:215; enum Owner :200). Also two books: Holdings (overmind count, `world::items`) and Things (+ Ledger); whether they are synced is not established.
3. Loans and promises: promised vs done. Promised: `Chat.promised` / `Promised` (speech.rs:509), done by `Promised.delivered` (set only by `note_delivery`, speech/attention.rs:113-119, from an overmind Give) or by a ledger `Moved` entry with `delivered` (ledger.rs:133, :166; `Promised::fulfilled` speech.rs:532). Lent vs returned: `Loan` (speech.rs:499) has no returned field; "returned" is a snapshot `thing.at == Held(lender)` at settle time (speech.rs:3316), not an event.
4. Production (extra): made vs harvested. Craft writes `Entry::Made` (ledger.rs:373); grain harvest writes `Entry::Import` (living.rs:815); felling writes `Entry::Felled` (ledger.rs:399). A "made" claim needs Made; a harvest claim maps to Import.

## 6. Checks, limits and corrections

- Not established: validators and performers for handle Open and Close; the overmind Practise guard (apply.rs:375); the enclosing function of Tidings (lib.rs:1358); constructors of project Stall, Why and most State variants; Activity constructors other than Errand; chain Reported, Answered, Volunteered, Done; whether Holdings and Ledger are synced; the Dev3 key mapping (main.rs `f3`) and any gate upstream of game.rs:805.
- Corrections to earlier notes: Lapse::Withdrawn is at leader.rs:254 (not 272); `Strain`/`Tidings` have no hit in answers/ (the earlier "recall.rs" note was wrong).
- No build, no test run, no edit to golden/ or digests, no writes outside this file. Scratch scripts are in the scratchpad only.
