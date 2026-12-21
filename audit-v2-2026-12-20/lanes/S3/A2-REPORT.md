# S3 A2 - route map with call evidence (Phase 1, read-only)

Repo HEAD 39e1cff. Nothing built, run or tested. Call evidence = CodeGraph `codegraph_explore` (MCP) for Picture::take / Leader::hear / Chain::new / TownCouncil, and the CodeGraph CLI (`rtk proxy codegraph callers <sym>`) for the other caller lists. Fallback: the CLI is the documented fallback; tests are listed but not counted as production callers. Tags: [code] read in source, [cg] CodeGraph caller list, [inferred], UNKNOWN. Class: ACTIVE (changes a decision/outcome), DIAG (observer only), COMPAT (kept for old paths), DEAD (no non-test caller).

## 1. The chain reads no chat - CONFIRMED [cg][code]
Writers of the leader's `Picture` (only `Picture::take`, overmind/picture.rs:158; 12 callers listed by CG):
| writer | evidence |
|---|---|
| `read_board` town/picture.rs:122-126 -> `board_reports` :97 | reads only `Source::Town` notices (Stores->Food, Quiet/Quarrel/Fact->Safety). `Notice::Talk` and resident posts ignored (:102,:111). `board_reports` has 1 caller (read_board). `read_board` callers: app-headless/main.rs (state watch), town/leader.rs (`Leadership::step`, :51) |
| `Leader::hear` overmind/leader.rs:199 | 8 callers: `Leadership::report` town/leader.rs:45, `Council::hear` overmind/council.rs:56, 5 tests |
| `Leadership::report` town/leader.rs:44 | 5 callers: `Chain::reports` chain.rs:207,213 (production), `TownCouncil::report` council.rs:35 (DEAD path), `treasury.rs run` :190 (test helper run), 2 tests |
| `Chain::reports` chain.rs:172 | 1 production caller `Chain::day` chain.rs:240; builds from `LivingReport` (idle_for_lack, hungry share>=20%) = Food, Economy, evidence Told |
No writer takes chat text, a `Chat` reply, `hear.rs` or `Notice::Talk`. => A typed line cannot reach the leader's Picture. Only two physical routes: LivingReport (ledger/hunger) and Town board notices (sim store pool, quiet/quarrel/fact). Trust and Wellbeing measures have no producer on the path [code].

## 2. Chain::new / enable_leader - CONFIRMED, comment stale [cg]
- `Chain::new` chain.rs:119: 3 production-or-test callers: app-headless/main.rs:402 (`Town::enable_leader`), app-game/src/tasks.rs:49 (`Game::enable_leader`), chain.rs:428 (`run`, test sim).
- headless `enable_leader` callers (5): save.rs `configure`, dialogs/mod.rs:77, chatlab/session.rs:435-437, stage.rs (test) ; game: app-game/main.rs (3 sites incl. :547).
- Stale comments: chain.rs:7-9, game/tasks.rs:4-9, town/leader.rs:3-4, town/council.rs:3-4 say it is off in game/headless. Code says: on under `full` in both. [code]

## 3. Mechanism table (producer -> consumer -> class)
| mechanism | producer | consumer / reach | class |
|---|---|---|---|
| Leadership+Chain | Chain::day chain.rs:239 (callers: app-game tasks.rs:61 leader_morning, headless leader_run.rs:115 morning, test) | board tasks -> `Life::show_tasks` lib.rs:564 (4 callers) -> chat answers/tasks.rs | ACTIVE in game (`full`) and headless (`--leader`) |
| Leader::act / govern | town/leader.rs:52 (step), treasury.rs:117 (day) | board posts, tax | ACTIVE |
| Chain::answer chain.rs:150 | called only from `Chain::day` :270 (+1 test) | villager take-up by character traits + hunger, not Minds | ACTIVE; NOT mind-driven |
| Council (overmind) | `CouncilRun::new` leader_run.rs:80, 1 caller save.rs:146 `configure`; `Council::hear_some` called from leader_run.rs:124 | tax only; decree votes are counters | ACTIVE (headless `--council`), game: none |
| TownCouncil town/council.rs:14 | `TownCouncil::new` 1 caller: its own `run` (council.rs:77, test helper) | none | DEAD in production |
| Minds::weigh_in minds.rs:545 | callers: `weigh` minds.rs:491, `Life::weigh` lib.rs:1053 | rule score + clamped net points. ACTIVE when mode=Net (`heads_decide`) | ACTIVE only with `--will net` |
| head_scores minds.rs:728 | caller `resident_turn` motive.rs:1439 (+2 tests) | acting=full only if heads_decide | ACTIVE (Net), DIAG otherwise (Compare counters) |
| speak_decision minds.rs:688 | `speak_score` :684 (0 callers = DEAD), `engage` speech.rs:2555 | willingness/delay points, Net only | ACTIVE (Net) |
| Minds::observe/credit minds.rs:626 | 8 callers: credit :1069, credit_now :1076, settle_watches speech.rs:2671, follow_up speech.rs:2650, tests | bandit/predict learning (`--learn bandit`) | ACTIVE learning (changes weights), outputs follow only in Net |
| decide_intents minds.rs:518 | tests only (3 listed, all inputs.rs/minds.rs tests) | - | DEAD in production |
| point_speech minds/speech.rs:162 | 1 caller: test run_pointing | - | DEAD in production |
| context::decide fingerprint (`last_print`) | motive.rs ~:1419 | not read ("the decision does not read it yet (3S6)") | DIAG |
| `--weights FILE` | headless run_setup.rs:16-21 | needs `--will net|compare`; absent from app-game; off in every profile | ACTIVE (headless only) |
| StateWatch/--state, collective, reward, train-log, predict-log, speech-metrics, pairs, events, timing, integration | observers | write logs | DIAG (treated as DIAG by [inferred]; each is only read for output) |
| Society::exchange / Rules.decide/react | menu talk only (app-game/converse.rs:367,733,739) | player's menu | ACTIVE for menu talk; not typed NPC talk |
| Life::set_lab (22 callers) | tests, dialogs/play.rs:642 setup | lab traces | DIAG [inferred] |

## 4. Reachability: game client vs headless
- Game, `full` default (app-game/main.rs:315, not `--demo`): leader chain ON, will net ON, learn bandit ON, nested, memory, affect, organic all, attention. No `--weights`, no council. [code]
- Headless default `dev`: nothing on (affect defaults on in both when absent). `--leader`, `--council 2..9`, `--weights` headless-only [code].
- Impossible/ineffective combinations: `--weights` without will net|compare; `--weights` with `--record-run`; `--council` outside headless; leader `calm|neurotic|off` (game accepts only those, tasks.rs:36-44).
- Proof of what a session had: argv + expanded profile (town/profile.rs); `--record-run` header; `--save-at` option lines; chat-lab `/settings` (shows seed, profile, time, place, leader, 23 switches only - not will/learn/affect/memory/nested) [code from CONTEXT §5].

## 5. Setters absent from the lab (need copy patch, Phase 2 only)
trust: `know::Minds::adjust(from,to,familiarity,liking,trust)` know/lib.rs:266 exists -> patch = new `/trust` lab command [cg]. known liar: no setter [UNKNOWN beyond deceit.rs log]. mind mask: `mind::Mask` (mask.rs) exists, no flag. NPC sleep: only `sim::set_tension` (sim lib.rs:564) found; no activity setter found [UNKNOWN, searched `set_activity|put_to_sleep`: none]. direct Report: `Leadership::report` public (town/leader.rs:44). Sim store pool: `Sim::add_stores` sim lib.rs:591 (callers: app-game wild.rs:318 + sim tests). hunger: `Living::set_hunger` living.rs:426 (already behind `/hunger`).

## 6. Counts
Claims in §1-§3 table rows: 33. Evidence by CodeGraph CLI/MCP: 27; by Read from earlier CONTEXT work: 6. Symbols whose callers were queried: 36 (denominator: 36 asked, 35 resolved; `Weights::parse` not found - not a symbol, the weights loader name is UNKNOWN). Test-only callers are noted but not counted as production.

## 7. Not checked
Dynamic dispatch hops, macro callers (CG may miss), `app-game` probe feature paths, whether lingua reads "next week"/"end of year", the actual weights loader symbol, any runtime behaviour.
