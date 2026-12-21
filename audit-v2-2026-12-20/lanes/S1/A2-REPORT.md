# S1 Phase 1 report (A2): world route map, metadata matrix, class C list, export finding

Repository `E:\Git\uknown-lingua`, HEAD `39e1cff`. Working tree checked clean for `world/`, `docs/`, `crates/` with `git diff --quiet HEAD` before any file was read. Nothing built, compiled, tested or run. No copy made. Nothing in the repository edited.

Tags: [code] read at the cited line in this phase; [docs] stated in a document; [inferred] reading, not run; UNVERIFIED / UNKNOWN as usual. Line numbers were re-checked for the lines quoted in this report; other line numbers come from `lanes/S1/CONTEXT.md` and are marked there.

Helper scripts (read-only on repo data, write only under `lanes/S1/`): `lanes/S1/scripts/build_matrix.py` (re-derives frames, defaults, parents, source lines and views from `world/packs/core/frames.txt`, `world/packs/core/concepts/80-activities.txt`, `world/packs/demo/concepts/glass-and-ferry.txt`, `docs/mcl-legend.tsv`, and greps `crates/*/src` non-test files), and `lanes/S1/scripts/write_bindings.py`. Raw output: `lanes/S1/scripts/matrix_raw.json`. Note: `build_matrix.py` contains one dead line (an empty csv read); harmless.

---

## 1. Route table, world rows (audit §3)

P = producer, C = consumer. Class: **active** (changes what the player sees or what the world does), **diagnostic** (observation or test only), **compat** (older path kept beside the active one), **dead / test-only**.

| # | Route | Producer | Consumer, with call evidence | Class |
|---|---|---|---|---|
| R1 | Frames to graph (compile) | `worldgraph/build.rs:22-58` reads `world/**`, checks with file:line errors; `source.rs:406-409` orders core first | `worldgraph::graph()` (all packs incl. `packs/demo`), `lib.rs:70-72` [code, CONTEXT §1.1] | active (data) |
| R2 | Contract view: role of the asker in a frame | `worldgraph/src/frames.rs:113-124` `contract_view` (6 callers) | `town/src/answers/frames_q.rs:283` (production, in `answer`, line 255) and `frames.rs:128` | active (read side only) |
| R3 | Contract premises (`requires`) evaluated at run time | `worldgraph/src/source.rs` predicates (closed macro, `source.rs:154-200` [CONTEXT]) | **only** `town/src/speech.rs:704-723` `sale_contract`, `frame("trade")` (`speech.rs:704`), `contract.evaluate` at `speech.rs:706`. Grep for `.evaluate(` in `crates/` finds no other frame contract | active for `trade` only |
| R4 | Who does X (`Work::Who`) | `frames_q.rs:81-113` `from_message`, `from_text` `:149-177` | `town/src/reply.rs:2300-2305`, `speech.rs:2610-2612`, plan at `speech.rs:2801` | active |
| R5 | What does X need (`Work::Needs`) | `frames_q.rs` `recipe_message`/`recipe_plan` `:223-247,321-332`; graph fallback `:276-279` | same as R4 | active (Recipe path) and active (graph fallback) |
| R6 | What do I need to sell/buy/barter/haggle (`Work::TradeNeeds`) | `frames_q.rs:94-108` (`from_message`), `:159-172` (`from_text`); roles `:281-295` | same as R4 | active, partial: consent lines dropped (only `Condition::Owns` read, `frames_q.rs:284-293`); haggle returns `None` (no `owns`) |
| R7 | Where does X come from (`Work::Origin`) | `frames_q.rs:` `Come` arm `:89-110` | same as R4 | active |
| R8 | Graph sentences: `needs_line`, `who_line`, `gain_line`, `frame_qa`, `quest` | `worldgraph/src/frames.rs:104-107, 150, 182, 188, 214` | `frame_qa`: `tests/golden.rs:173`, `examples/golden_dump.rs:48`; `who_line`, `gain_line`: `frames.rs:105-107` and `tests/packs.rs:379,382`; `quest`: `tests/golden.rs:178` only. **No production caller** (grep and CodeGraph blast radius) | diagnostic / dead for play |
| R9 | `Graph::ask` (question-pattern table with "what do you need to") | `worldgraph/src/links.rs:150-156` | no production caller; `town` `ask` (`place.rs` tests) is the Town method, not this one | dead / test-only |
| R10 | Deed `Sell` (personal lot) | `reply.rs:2633,2747,2749` | `Ledger::sell` -> `transfer` `ledger.rs:447-496`; seller `reply.rs:800-808`; checks `NotYours`, `TooFew`, `Funds` [CONTEXT §1.3]; authorization `sale_contract` `speech.rs:702-723`; delivery `speech.rs:2986-3134` | active; rules hard-coded (class C) |
| R11 | Deed `Sell` (workplace lot) | same | `reply.rs:864-886` `sell_from_place`; coins to `Account::Place` | active |
| R12 | Deed `Gift` | `reply.rs:2957` | `Ledger::gift` `ledger.rs:455-457`; authorization needs understood `Bring` request `speech.rs:3084-3090`; `in_stock` | active |
| R13 | Deed `Lend` (borrow) | `reply.rs:2777` | `handle::act(Give)` `speech.rs:4080-4102` moves `At::Held` only; `Loan` push, return checked by `settle_days` `speech.rs:4162-4179`. No `Deed::Return` | active |
| R14 | Deed `Promise` | `reply.rs:2253-2261` | `apply` `speech.rs:4103-4122`; `Promised` only for Bring/Give with a thing kind; kept/broken at `speech.rs:647-653` | active |
| R15 | Deed `TakeMeat` | `reply.rs:1910-1915` (asker carries meat) | queue `speech.rs:4013-4016`; game consumer `app-game/board.rs:100-107`, `wild.rs:245-253`; `settle_meat` `speech.rs:1569-1593` | active, **game only**: `Life::take_meat_orders` has no caller in `app-headless` [CONTEXT §0.4] |
| R16 | `TakeUp` / `Accept` | `answers/takeup.rs` | `Chat.taken_up` consumed in `Life::tick` `town/lib.rs:653-672`; `settle_terms` `speech.rs:1505-1526` | active (headless works) |
| R17 | Ways and suppositions | `answers/ways.rs`, `methods/{mod,how,after}.rs` | read-only; enums `methods/mod.rs:49-120`; `how.rs` names `Recipe::info`, `Deed::Sell/Gift/Lend` | active (reads only); no binding to frames or activities |
| R18 | Worldgraph `Recipe`-free production path for bake/mill/saw/stew | `ledger.rs:31-92` `enum Recipe`, `ALL` at `:54` | `Ledger::make` `:312-314` (oven check), `living.rs:1106` (`cook_once` passes oven `true`) [CONTEXT] | active; hand-written (class C) |
| R19 | `TRADES` (who has a trade) | `world/src/social.rs:45-48` (16 strings; no baker, no miller) | `living.rs` trade assignment; `frames_q.rs:250-252` `resident` matches `trade_entry` | active; closed list (class C) |
| R20 | Metadata export (dump of the loaded world) | none complete; see §4 | `golden/frames.tsv` (core only) | diagnostic |

Frame contracts evaluated at run time: **only `trade`** (R3). `owe`, `pay`, `lend`, `give`, `steal`, `deliver`, `hire`, `make` contracts are read by no production evaluator [code: grep for `.evaluate(` and `.contract.` outside worldgraph; CONTEXT §0.2].

Where the checks sit, by deed [CONTEXT §1.3, verified for the cited lines]: requirements, knowledge and authorization for **sale** are `speech.rs:3082-3109` plus `sale_contract` (roles hard-coded, see §2 C-3); for **gift** the request `Bring` and stock (`speech.rs:3084-3090`); for **loan** only `Binding::Lender` and `handle::act(Give)` (no contract, no coin, owner unchanged); for **meat** `wild.rs:245-253` in `app-game` only. Cost: sale moves coins through `Ledger::sell`; gift none; loan none; meat none.

---

## 2. Class C list (hand-written Rust deciding recognition or effect by concept, frame, activity or text)

Ranked by how many data constructions each one gates (count from `bindings.tsv` and frame data; provisional where marked).

| Rank | Item | file:line | What it decides | Constructions gated |
|---|---|---|---|---|
| C-1 | `enum Recipe {Saw, Mill, Bake, Stew}`, `ALL` | `crates/town/src/ledger.rs:31-92` (`ALL` `:54`) | what can be made, its inputs, outputs, tool; saved as index `:89-91` | every production activity: bake, mill_grain (kit EXECUTE C); `frames_q::recipe_of` `:206-210` maps output `Kind` to `Recipe`; the 22 `Kind`s in `ledger.rs:95-118` are also closed |
| C-2 | Oven special case | `ledger.rs:312-314` (`Bake && !has_oven` -> `No::NoTool`) | refusal of bake; oven is not a data role | bake; M01 |
| C-3 | `sale_contract` hard-coded role names and roles | `crates/town/src/speech.rs:702-723`: `frame("trade")` `:704`; `("buyer","price")`, `("seller","theme")`, `"buyer"`, `"seller"`, `"theme"`, `"price"` `:707-722`; seller consent hard-coded `Some(true)` `:714`; final `accepted && stock && funds == Some(true) && effects.len() == 2` `:720-723` | whether a sale executes | sell, buy; all trade-frame premises; any future trade frame change does not reach authorization unless these names exist |
| C-4 | `TRADES` closed list | `crates/world/src/social.rs:45-48` | which professions exist; `baker`/`miller` cannot be created from data (CONTEXT §0.5) | every profession-bearing activity (kit `agent: baker`, `miller`, `brewer`, `potter`... 16 trades only) |
| C-5 | Legend-name matches in the work answers | `crates/town/src/answers/frames_q.rs:89-110` (`name_of` = "Make" / "Come" / "Need"), `:259` (`a.0 == "make"`), `:288` (`role.name == "theme"`) | which question becomes Who / Origin / Needs / TradeNeeds | 21 `make`-frame rows and 3 `trade`-frame rows in the kit (QUERY C, provisional) |
| C-6 | Other legend-name matches across answers | `answers/combine.rs:246,313,378,396,472,581,658,888`; `answers/recall.rs:168,172,266,459,509,1047`; `answers/social.rs:46,142`; `answers/going.rs:53,250`; `answers/day.rs:32,210`; `answers/conflict.rs:138`; `answers/buying.rs:54`; `town/happen.rs:163`; `speech/interpret.rs:19,28,340` [CONTEXT §2.3, not re-read line by line] | recognition by concept name | not counted; UNVERIFIED per row |
| C-7 | `Concept` enum matches in reply and interpretation | `speech.rs:3089,3101-3102`; `reply.rs:2200-2261`; `speech/interpret.rs:150-195`; `answers/takeup.rs:56-70` [CONTEXT] | which act/deed a line becomes | every deed (R10-R16) |
| C-8 | `Deed` enum (closed) | `crates/town/src/reply.rs:29-44` | what the engine can execute: Sell, Gift, Lend, Promise, Support, Leave, TakeUp, Accept, TakeMeat, Named. No Pay, Owe, Steal, Return | execute: only 6 kit rows can change the world (see matrix) |
| C-9 | Closed predicate and relation vocabulary | `crates/worldgraph/src/source.rs:154-200` (`predicates!`) | which `requires`/`predicts` a frame may state; a new one needs Rust | all 40 frames' premises |
| C-10 | Town method enums | `crates/town/src/methods/mod.rs:49-120` (`Goal`, `What`, `Why`, `Route`, `Method`, `Search`); `how.rs` | ways and suppositions; no binding to frames | plan column for every row |
| C-11 | Frame names as strings in worldgraph | `crates/worldgraph/src/frames.rs:215` (`quest`: `"hunt"`, `"fight"`); `frames.rs:136,195` (`"price"`) | notice text; "a means of payment" wording | diagnostic only |
| C-12 | Role-name literals in worldgraph needs text | `crates/worldgraph/src/frames.rs:155` (`target`, `result`, `theme`, `coin`, `material`), `:160` (`employer`), `:164` (`coin`) | "You'll want ..." wording | diagnostic only |
| C-13 | Hand-written construction table in Rust | `crates/lingua/src/english/b2c1.rs` (lines such as `:103,105,143,196,235,240,254`: `l(set, function, construction, text, act, pred, meaning, reply)`); `b2c1_reserved.rs:10` | sentence -> act, predicate and meaning strings, outside data files | smalltalk, place, trade, news lines. **Whether the reader consumes these at run time: UNVERIFIED** |
| C-14 | Worldgraph's own question pattern | `crates/worldgraph/src/links.rs:156` (`"what","do","you"...,"need","to"`) | question recognition in `ask` | test-only (R9) |
| C-15 | Occupation literals | `crates/town/src/living.rs:965-967` (`"carpenter"`), `:1105-1117` (ovens) [CONTEXT] | who may do repair; who has an oven | repair (carpenter); bake |

Note on C-1 and C-4: these two gate production answers and effects. They are what makes "a new profession with its service" (audit extension 2) and "an alternative recipe" (extension 5) impossible from data alone. Expected in Phase 2: extension 2 fails at `TRADES`; extension 5 fails at `Recipe`.

---

## 3. Metadata matrix (audit §5) and kit re-derivation

File: `lanes/S1/matrix/bindings.tsv`, 140 rows (140 of 140 done), kit order (alphabetical, checked by script).

**Stale columns, re-derived from HEAD (`build_matrix.py`):** 4 rows differ from the kit, all in the `trade_act` family of loans and debts:

| row | kit (matrix) | HEAD | evidence |
|---|---|---|---|
| pay | frame `give`, default `theme: coin`, views empty | frame `pay`, `coin: coin`, view `pay:payer` | `80-activities.txt:444-447`; `frames.txt:144-151` (`view pay payer` `:148`) |
| lend | frame `give`, `giver: moneylender`, `theme: coin`, views `Lend` | frame `lend`, `lender: moneylender`, `coin: coin`, `opposite: borrow`; views `lend:lender`, `borrow:borrower` | `80-activities.txt:449-455`; `frames.txt:154-163` |
| borrow | frame `give`, `receiver: debtor`, `theme: coin` | frame `lend`, `borrower: debtor`, `coin: coin` | `80-activities.txt:456-461`; `frames.txt:158-159` |
| owe | frame `give`, `theme: coin`, legend `Owe` | frame `owe`, `coin: coin`; frame roles `debtor`, `coin` only, no creditor | `80-activities.txt:462-465`; `frames.txt:138-141` |

Not stale (the packet expected `steal` to differ): `steal` frame `steal`, `theme: purse`, parent `conflict_act`, source line 788 agree with HEAD. Its legend `Steal` agrees with the TSV (`docs/mcl-legend.tsv`, signature `agent theme source`), and HEAD has no `view` line for it. So steal is **not** stale in the kit; what is missing for steal is execution (§3 below).

The B06 clash [CONTEXT §8.3] stands: TSV `Owe` signature is `agent recipient|patient [theme amount]`, frame `owe` has no creditor role.

Also: all 140 kit `source` line numbers agree with HEAD for the first top-level occurrence of the name; 159 names exist in HEAD files, including 19 category and demo names that are not kit rows.

**READ / REALIZE:** 140 UNVERIFIED each. Reading and wording need Phase 2 runs (`/parse`, `/why worded_text`).

**QUERY:** C for 24 rows (21 `make`-frame rows, and the 3 `trade`-frame rows `buy`, `sell`, `levy_tax`), provisional from the code path (C-5, `frames_q.rs:89-110, 284-293`); UNVERIFIED for 116.

**PLAN:** C for `bake`, `mill_grain` (Recipe, C-1); D for 96 rows, **provisional**: no quoted name in production outside the reader and the dialogue oracle (grep rule, stated in the evidence column); UNVERIFIED for 42.

**EXECUTE:** C for `bake`, `mill_grain` (C-1, C-2), `sell`, `buy` (C-3, C-8), `lend`, `borrow` (`speech.rs:4080-4102`, C-8); D for `pay`, `owe`, `steal` (no Deed variant; predicts consumed by no production code, `speech.rs:706` only) and 94 others provisional by the grep rule; UNVERIFIED for 37 rows that have quoted production hits outside the reader that I did not trace.

**OBSERVE:** D for 97 rows with EXECUTE D (nothing to observe); UNVERIFIED for 43. Observation fields exist (`/why deeds`, `change`, `counterpart`, `obligations`, [CONTEXT §4.1]) but none was run.

Class A is **not assigned anywhere**: the §5 criterion for A is verified by experiment (Phase 2 extensions), so no cell can be A from reading. Class B is not assigned for the same reason. D rows are provisional: "declared, no confirmed execution" is what the grep shows; confirmation needs a Phase 2 run.

---

## 4. Metadata export finding

- **No complete export exists.** The closest are `crates/worldgraph/tests/golden/frames.tsv` (140 lines; written by `examples/golden_dump.rs`, core pack only, `load(Some(&["core"]))`) and `golden/describe.tsv` (989 lines). Neither prints frame `requires`, `predicts` or `view`, `gives` rules, words with forms, relations, or `was:` aliases [CONTEXT §2.1].
- **Golden count is stale.** `crates/worldgraph/tests/golden.rs:19` asserts `g.frames.len() == 37`. `world/packs/core/frames.txt` has **40** `frame` lines (`grep -c '^frame '` = 40). The golden test will fail on `SHA_ref` as it stands: a measured fact to record, not repair.
- **Smallest copy patch for a full dump** (needs the lead's go-ahead for a copy, COMMON §2): one new example file, e.g. `crates/worldgraph/examples/dump_world.rs` (about 50 lines), that calls `worldgraph::graph()` (`lib.rs:70`, all packs) and prints nodes, frames (roles, requires, predicts, views), activities (parent, frame, roles), and legend mapping, in a stable order. No change to `town` and no hash change. Run it with `cargo run -p worldgraph --example dump_world` in the copy's own target. **Not run.** Until it exists, the export comparison for §5 cannot be made from the repository alone.

---

## 5. Limits and not checked

- Verified by grep and re-read in this phase: R2-R5 callers, C-1 to C-4, C-8, `golden.rs:19`, frame count 40, `sale_contract` lines, `TRADES`, `recipe_of`, `Ledger::make`. Taken from `CONTEXT.md` with line numbers and not re-read: R6-R9 detail, R10-R17 detail, C-6, C-7, C-10, C-12, C-15.
- `legend::name_of` production sites beyond those listed were not enumerated individually.
- CodeGraph `codegraph_explore` was used once (worldgraph builder callers and blast radius). Its output was trimmed for `habit.rs`; `habit.rs:405-415` was taken from its shown text only. Other callers were checked with Grep.
- No Phase 2 run: READ, REALIZE, OBSERVE and most EXECUTE/PLAN cells are UNVERIFIED or provisional.
- Extensions and case files (M, B, T) not touched: Phase 2.
- The kit's own checkers and `inventory.py` were not run (COMMON §3).

## 6. Objections

- The packet's expectation that `steal` differs from HEAD is not borne out; I report it as not stale.
- `lanes/S1/CONTEXT.md §8.2` says execute "yes" for five rows; the matrix counts six C rows (bake, mill_grain, sell, buy, lend, borrow). Borrow was added because `reply.rs:2777` sends borrow through the same Give path.
- The class D rule (no quoted production name) is weak: an activity can run through a frame or enum without its name appearing as a string. Phase 2 must confirm each D.

## 7. Next node

This report unblocks the Phase 2 wait at G-GO (`lead: "GO phase 2"`). Before Phase 2 needs: `manifest/criteria.json` (not read), `ref` binaries (not present), the `dump_world` copy patch (§4), and a decision on whether `b2c1.rs` tables (C-13) are consumed at run time.
