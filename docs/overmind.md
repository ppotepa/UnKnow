# Overmind: the minds and the town

What exists and holds now in lane S. Language: [lingua.md](lingua.md). Profiles, options, scripts: [tools.md](tools.md). World and interface: [gameplay.md](gameplay.md). Switches are in `full` unless said otherwise.

## Scope

The Overmind is the town's distributed intelligence: each person is a mind and a node of a larger structure; the town has its own memory, mood and beliefs, and one leader who decides on what reaches them. World, person, leader, board and player may hold different accounts of one thing; none overwrites another (decision 37). Town, leader and person can be wrong.

The loop (decisions 41, 56): a happening is perceived, remembered as a claim, weighed against five drives, becomes an intent from a closed set, and is acted. Minds propose scores and words; the engine checks every outcome ([FOUNDATION](FOUNDATION.md#rules)). Learning uses only what happened in the sealed world (decision 26). The chronicle is always written (decision 33).

## Crates

Core crates are deterministic (integers, no hash-map iteration, no clock, no files). `overmind` cannot see the ledger; `town::purse` mirrors coins.

## Options and profiles

The game starts as `--profile full`, `uknown-headless` as `dev` (nothing on); decision 51, table in [tools.md](tools.md). `full` turns on the living world, organic speech with `--organic all`, `--affect on`, `--will net --learn bandit`, `--memory on`, `--nested on`, `--leader neurotic`, and in the game `--attention on`. What `full` leaves off: [tools.md](tools.md#profiles).

## Shared model

`mind` builds one `Topology` with ten modules (sensory to language) and 64 units (`Profile::P64`). Each person owns a `MindState` (activations, readout deltas, learner bookkeeping). Fixed point; weights are drawn from the seed unless a trained file is loaded.

## Anatomy of a mind

Identity, kin, years in town and likes: `world::Person`, `world::Bio` (not in the world hash). Perception: sight and hearing by distance and walls (`town::delivery`). Goals: `town::intent` (8 kinds), `town::request`, `town::norms`.

## Traits and needs

**Traits**, 0 to 100, 50 = no lean: openness, discipline, sociability, warmth, neuroticism, and curiosity, patience, risk, honesty, empathy, ambition, loyalty, suspicion, independence, gossip, need for control (`world::Character`, in the world hash). `town::weigh::shaped` moves lean per intent kind and weight per drive by at most `TRAIT_BOUND` (18) on any score. Patience and gossip set the bar of manner; honesty, suspicion and trust enter deceit; loyalty, empathy, ambition and independence set the answers to an order.

**Neuroticism** sets how hard an event hits (gain 40 to 100 percent) and how slowly calm returns (half-life 2 to 8 hours). `weigh::read_worse` lifts the safety press of an unclear threat one rung of `LADDER` in proportion to neuroticism above 50; `nervous` leans to Ask on an unclear claim and to Tell on a guess.

**Needs**: food, rest, warmth, safety, belonging, regard, curiosity, wealth, 0 to 100. `Needs` keeps tiredness and cold in hundredths, stepped each game hour. Tired leans to Nothing, poor to Request; `Motive::Body` makes a tired or cold person mutter.

## Feelings

`overmind::affect` holds one feeling state per person: 16 transient channels (several high at once, each decaying to a temperament baseline), mood (valence, control, arousal) and directed relations. The three tension axes (anxiety, irritability, suspicion) live in `sim` and project the channels; tension decays, jumps with events and spreads, and `Society::mood` weights it by standing.

Relation per ordered pair: familiarity, liking, trust always (`know::Minds::relation`; trust is kept per domain); with `--affect on` also respect, resentment, obligation, reliability, fear, hostility, dependency, shared events, last meeting (`AffectStore`, save format 2).

The affect-only parts move on their own events, each with its own decay: fear (Threat, Attack; half-life 4 hours), hostility (Insult, Theft, broken promise, Attack; 7 days), dependency (Gift, Provision; 1 day), shared events (+1 per social event, saturating), last meeting.

## Feelings in speech

Decision 41. In the code:

- **Willingness** (`town::reply`) rises with liking, dependency and shared events and falls with fear, hostility and resentment. **Patience** rises with liking and obligation and falls with hostility, resentment and fear; it moves the answer delay by up to 2 s, fear adds up to 4 s. **Cutting in** on a long line when readiness is low. An unwilling or heated listener answers an understood statement with a curt acknowledgement, never silence.
- **Grudge** (resentment 60+, hostility 50+, suspicion 60+) refuses requests, offers and proposals curtly; **heat** (anger or fear 60+) makes every answer curt.
- **Manner** (`reply::Mood::manner`): brevity counts causes at the bar (60, leaning with patience and gossip; hunger over 70 counts), at most 3; broken at anxiety 80+ or fear and anxiety both at the bar. `Said::mannered` words it ("Bread ready.", "I - I need bread.") for organic single-part replies; a calm speaker is byte-identical.

Missing: decisions that read respect or reliability; reveal, conceal, refuse and lie shaped by trust, liking, fear or shame (lies come only from `deceit`); cut-off speech; manner on self-started and multi-part lines.

## Relations

`overmind::standing`: a person stands high when many trust them, each weighed by their own standing. `overmind::groups` holds a group's mood, standing and cohesion; no run makes groups. `overmind::past` generates a small past from the seed so two people asked about a third differ; `overmind::taste` reads a gift through the receiver's belief about the giver's motive.

**Culture** (`town::culture`, `--culture on`): five expectations per person (help strangers, repay favours, politeness, risk on a stranger's word, working together), moved daily by what the person lived (helped, refused, joined, deserted, kept) and drifting back to the start. A locality's culture is the spread of its people's values, never stored. It weighs pledges, lending and the register of a reply; it claims nothing about real societies.

## Memory and belief

A claim is a message; holding an exact claim means holding every blurring of it; compatible fragments merge, keeping sources (`know`). Observed is kept apart from told, with teller, age and open conflicts. `believes_knows`: a person can hold that another knows. A found-out lie lowers liking and trust.

- **Fading**: weighty episodes never blur, others lose a role a day from day 3. Heard claims blur from day 4 and drop after 12; what concerns oneself or one's own people wears slowly; seen or done stays.
- **Rumours without a source** (`know::lore`, `--memory on`): a belief about to drop is kept when its worth (recalls, emotional weight) is high; teller erased, confidence 35 to 45; gone at the next drop unless recalled.
- **Belief about belief** (`know::nested`, `--nested on`): `note_chain` holds "A believes B believes C knows K" to depth 4, 32 chains per holder; `depth_limit(attention, busy)` bounds how deep a decision reads. A resident told whom to ask notes a chain; `context::ask_whom` asks who is believed to know, else who is believed to know someone who knows.
- **Overhearing** (`town::overhear`): a bystander keeps a clear line as `Hearsay`, 2 hops, 55 percent of the confidence; a blurred line keeps a partial claim; a faint name may be taken for a similar known name (how a rumour changes).
- Event memory in one format, conversation episodes and the daily account: [lingua.md](lingua.md).

## Decisions of a mind

| Decision | Where | Returns |
|---|---|---|
| What to do about a claim | `Life::weigh_claim`, `town::weigh`, `Minds::weigh` (39 inputs) | one or two intents of 8 kinds (tell, warn, avoid, ask, post, request, offer, nothing) by the rules; the net adds at most 20 points |
| Whether and how to answer | `reply::respond`, `Minds::speak_score` (12 inputs) | a speech plan (act, content, certainty, register), an optional deed (sell, lend, promise, support, leave), a delay; or silence |
| Starting a line | `town::motive` (motives: shortage, hunger, body, need heard, question, greeting), heads `mind::heads` (18 inputs; motive, topic, recipient, floor, inhibit) | a candidate, a hold of at most a minute, or silence; `town::scheduler` revalidates a line before it goes out |
| What follows an event | `overmind::rules::Rules::decide` over a `Situation` | up to 12 operations of 15 kinds (`overmind::op::Op`: say, tell, believe, relate, give, pay, take, wound ...) |

Rule-scored outside the minds: `request::weigh_taker`, `project::weigh_pledge`. A hungry person asks each person once a day, only those believed to hold bread; a shortage is asked once per lack until a new day or a changed lack; with nobody open the need is recorded unmet.

## The network

`--will rules|net|compare`. `net` adds up to 20 points to each option's rule score, adds to willingness and up to 2 s of delay, and scores who speaks and when. `compare` records where the net would differ and changes nothing. `town::minds::inputs` builds one vector of `LEN` = 138 (the 39, 12 and 18 old inputs at fixed places, then 69 order-free summaries of the context's records); only `--train-log` and tests read it.

Tests only: `Minds::decide_intents` (the net ranks the rules' options and the rules check it) and `Minds::point_speech` (heads point at context records).

`--learn bandit` (needs the net): small readout corrections from each person's outcomes. `mind-train` (integers only) trains the readout prior from `--train-log` output into `UKW 1` weights, per profile and seed. `--weights FILE` loads them; in play they changed some choices and no reward beyond noise (refused for another profile or seed and with `--record-run`; not in saves; the game has no such option).

## Learning and rewards

Read-only measures; in no hash.

- **Person** (`overmind::person_reward`, `--person-reward`, line `PREWARD`): thousandths per day; terms health, safety, needs, goals, relations, weighted by character (safety by neuroticism, goals by ambition, relations by sociability); an undetermined term is left out and the rest rescaled; less the cost of acting.
- **Town** (`overmind::reward`, `--state`, line `REWARD`): food 30, economy 20, safety 20, wellbeing 15, information 15 (share of measures the observer holds within tolerance of the truth); absent terms renormalised.

## Levels of detail

`town::attention` (`--attention on`): a resident's once-a-minute turn is taken by Chebyshev distance to the focus: within 12 tiles every look, within 30 every second, beyond every fourth, each on its own phase. An important event wakes anyone (told, reported to, a sale, promise or gift seen, a line heard, high tension, town in trouble). A skipped turn loses nothing: replies, walks and work run for all. In the game the focus follows the player; the headless run has none.

## Listening and focus

`town::listening` (`--organic listening`): each member of a talk has a level, 0 to 100, set when the talk opens and at each heard line. Target: the mean of patience, willingness and curiosity; plus interest in the line's concepts, liking and familiarity; plus 12 if addressed, minus 10 if not; minus 15 busy, 18 hungry (70+), 15 late, a fifth of anxiety, 15 for a line not understood; tired by 6 percent per line in a row (at most 8 lines). A later turn moves three fifths of the way to the target. The strongest cue counts, never a sum: a pressing need makes what eases it count, an unfinished exchange or a personally significant event can outweigh familiarity. Level 0 ignores the speaker; the level scales the confidence of what is kept; at 60 and up a listener holding a contrary belief (confidence 60+) may doubt aloud ("That's not what I heard."). Focus (`--organic focus`) is the talk's working memory (`Conv`): an answer concerns the request it closes, a change of subject leaves it open. Both change attention, never the truth of a claim or the authority to act.

## The town

- **Picture** (`overmind::picture`, `town::picture`): measures food, economy, trust, safety, wellbeing, 0 to 100. The true state is computed from the world; the believed state only from reports: confidence by evidence (own 95, witnessed 85, told 65, hearsay 40) less 10 a day, forgotten below 10. An unreported measure is absent, so a hidden shortage is absent from the leader's picture.
- **Collective** (`overmind::collective`, `--collective`): per measure a held value pulled toward the believed one; with no report its strength fades slowly, so the town keeps a belief for weeks and can hold a falsehood. Built from reports only.
- **Ledger** (`town::ledger`): the one account of coins and goods; every change an entry; recipes come from the `recipe` lines of `world/packs/core/game.txt` (`saw_planks`, `mill_grain`, `bake`, `craft_act.cook` at 0 to 3, packs append), identified by activity, and need inputs, a tool and labour; `reconcile` explains every quantity. **One purse** (`town::purse`): with the living world on, coins are the ledger's account; `Holdings::coins` mirrors it and `Life::one_purse` turns each change into entries (`Pay`, or `Mint`/`Sink` with `WHY_GAINED`/`WHY_LOST`, which no caller may produce). Prices: `overmind::trade`.
- **Projects** (`town::project`): a road from a measured detour need, staffed by pledges, built as checked terrain edits with real tools. **Commitments** (`town::commitment`): reservations settled fulfilled, breached or expired. **Norms** (`--organic norms`): duties bound in talk, ending done, broken or void. **Requests** (`town::request`): board wishes with a reward. A taker kills a beast by the player's strike rule.

## The leader

`--leader off|calm|neurotic`; `--leader-change DAY` hands the office to the next person with a trade and the other character. An ordinary resident with other information and actions. `overmind::leader::Leader` reads only `picture.believed(day)`.

- **Tasks**: cause, author, receiver, deed (Bring, Make, Repair, Find, Guard), budget, deadline, effects, state (Open, Taken, Done, Failed, Lapsed: CauseGone, Deadline, Withdrawn). A measure believed low with no live task gives one; it lapses when a report shows relief or at its deadline. A neurotic leader acts earlier.
- **Powers** (`Leader::govern`): post, task, hire, order, store, tax, repair, rule, warn, delegate. Tax rises (cap 10 percent) while food or economy is believed low and falls in plenty; a very low need warns; low safety or trust gives a rule; a day-old task is hired if the stores can pay; two live tasks delegate hiring. `town::treasury`: common stores are the ledger account `Account::Place(COMMON)`; each coin move is a `Pay` with `WHY_TAX`, `WHY_STORE` or `WHY_WAGE`.
- **Orders** (`town::orders`): the receiver answers accept, refuse (task reopens), bargain (wage + half if the stores can bear it), postpone (two days on) or impossible (leader fails the task), from their stand (willingness, trust, ability, load, hunger, character) through `acts::reply`.
- **A told shortage** (`chain::told_shortage`): daily, a held claim that a Food ware is gone or zero, `Evidence::Told` at 50 percent+ and at most 3 days old, becomes a Food report below the weight of the hungry-share report: one told line may start a task, never outweigh a measured shortage.

## Tasks and the chain

`town::chain::Chain::day` each morning: villagers report what the world shows (idle for lack of goods, hungry share; one `Told` report per measure); `Treasury::day` runs the leader; receivers answer each hire and order; a willing villager takes an open task (`Chain::take` also serves the player); a hand goes for goods and the world says done on landing. Delivery is real: `Living::transfer_goods` moves stackable goods from a home or farm that can spare them (never a shop, tavern, workshop, oven or tool) as one `Entry::Moved`; a task nobody can supply waits, then lapses. A Food `Bring` with no recorded lack carries the default lack (grain, first tavern, 8). `--chain on` makes the chain.

## Council

`overmind::council::Council` (`--council N`, 2 to 9): members each with a character and a picture (a report reaches about two in three), a chair whose character is the median. It sits every 3 days and votes decrees by majority (hires, orders and lending pass unopposed); a council of one equals that leader. An outvoted decree other than the tax is counted, not stopped.

## Talk and answers

The town side of talk; reader and realizer: [lingua.md](lingua.md).

- **`town::speech`** (`Chat`): conversations, routing by volume, distance and walls, `Conv` (last line, mentions, referents, open quotes; stale after 10 minutes), the reply path into `reply::respond`, then `Said::of` makes the MCL `Operation::Say`. Lines use the native `Say` builder; adapters are reached only through `lingua::english::speech`.
- **`town::answers`**: reply families dispatched from `respond_one` (organic only): identity and state, people, places, news, time and weather, requests with their causes of refusal (`requests`: working, hungry, late, leaving, stranger, needs coins, own work), talk about the talk, recall, habit, tasks, ways, opinion. Reserved residents (suspicion 65+) withhold age, kin and origin from those they do not know.
- **Never invented**: sex, birthplace, kin beyond the bios, tiredness beyond the hour, sadness and fear without the affect model. No deed exists for following, waiting, a bed or an asked-for coin, so such requests get a refusal with a real reason.
- **Acts** (`town::acts`): 24 acts with `start` and `reply` by stance; used by orders only.
- **`--organic LIST`** (`all` in `full`; `town::features`; off = byte for byte as before; a feature's state is saved and hashed only while on): `overhear`; `episodes` ("As I said", "You again."); `turns` (prompt, closing, afterthought, leave-taking, curt answer to a woken sleeper); `native-vocab`; `idiolect` (a resident's own openers, yes, no, thanks, farewell and hedges); `ladder` (who would know, a question back, then "I don't know."); `repair` ("What is a pen?"); `deceit` (deny, understate or put off; chance from honesty, scarcity, confidence kept, liking and trust; every lie a `Lied` record; found out by sight, it costs liking and trust); `presume` ("How do you know I have a pen?"); `infer` (`crates/town/data/infer.txt`: a state said of oneself leads to an offer). Language-side switches (`wide-memory`, `focus`, `listening`, `synonyms`, `memory`, `grammar`, `intent`, `canon`, `norms`, `learning`, `basis`, `worldgraph`, `peel`): [lingua.md](lingua.md).

## Methods and consequences

`town::methods`: two bounded, read-only searches over what one resident knows. `how` works backward from a goal to methods (buy an authorized lot, receive a gift, bake) and expands unmet prerequisites; `after` says what a supposed step would change (an undeclared effect is `Unknown`). They never write, reserve, offer or promise; a planning branch never becomes a memory; effects apply only through the real executor. Budgets are counts and an exhausted budget is its own result. "Unknown" differs from "known false"; time order never proves cause; a standing offer does not prove a past sale.

## Deeds and receipts

A planned reply carries ordered `Said` records, each keeping its plan and MCL operation together. A selected deed is checked against the live world even when the resident's stock belief is stale. Only the engine commits a deed; observation cannot authorize action.

- A speech deed consumes its source line for actor and addressee, even when rejected or suppressed. A receipt (`town::said_record`) records suppression, rejection or application apart from understanding and delivery; delivery never retries a deed.
- A prompt has an immutable deadline; a partly heard reply fills no role and leaves one bounded return; a topic change defers a question once, for at most five minutes.
- An operation is bound to session, source line, actor and addressee. A queued gift is `applied` only when the adapter reports the move. A loan keeps its owner. Invalid fragments and ties leave every live question open; several asked roles need an explicit answer.
- A sale checks the trade frame against live stock and balance and needs the exact reciprocal goods and price before the ledger settles atomically; unknown or extra terms are not executable. Only a sale carries a payment; a gift is only a movement.
- A fragment fills one unique compatible open role only after the rebound message validates. An accusation stays an attributed claim; suspicion does not establish a theft.

## Records and runs

- **Chronicle** (`chronicle`): one line per event with its causes. Not a save; `trace` reads it.
- **Run record** (`--record-run`, `--verify-run`): `TOWN-RUN-5` header, a `TOWN-CHOICE-2` row per choice, a `TOWN-SAID-1` row per reply and self-started line (context fingerprint, answer, manner, message bytes, wording, loss). Verify re-runs and names the first differing row.
- **Save** (`app-headless::save`, engine `headless-3`): seed, options, ordered inputs with times, state hash; resume replays. A `headless-2` save loads when the rebuilt domain matches it (only the native Steal entry differs).
- **Read-only options**: `--state`, `--collective`, `--person-reward`, `--train-log`, `--speech-metrics`, `--speech-log`, `--pairs`, `--integration WHO`; `bands.rs` checks a 100-day run.
- **Experiments**: `--plant-rumour`, `--plant-false`, `--remove-person` (needs `--living on`), `--no-talk`, `--memory-cap`, `--newcomer`, `--without goods`, `--swap-starts`.

## Dialogue lab

`uknown-headless dialogs` (`--suite`, `--compare`, `--sample` for blind exchanges, `--generate --intents` for the organic lab; usage in [tools.md](tools.md)). Code: `crates/app-headless/src/dialogs/`. Data: `fixtures/dialogs/` (suites, `intents.txt` with 61 intents each with an oracle, `*.expect.txt`).

A line goes through `Life::say` as in the game. The lab can override traits, mood and hunger and place bystanders (`bystander`, `whisper`, `between`); beliefs and vocabulary can be read, not set. Oracles read the world and never change it. Per intent: pass, dead (no answer, "I don't know.", "Come again?", a bare "No thanks."), repeated wording, variety across residents, initiative; the score weighs pass 0.5, not dead 0.2, the rest 0.1 each. `--verify` checks determinism.

## Experiments

Options built, no recorded run: `--plant-rumour`, `--plant-false`, `--remove-person`, `--no-talk`, `--memory-cap`, `--newcomer`. Recorded: a calm leader posts no task in a plain town (hashes equal); `--council N` acts as its median member on scripted reports; a neurotic leader gives about 12 tasks in 30 days, no figure beyond noise; `--without food`: hungry days 2 to 25 on every seed, loaves a third, requests three times as frequent; `--swap-starts`, `--leader-change`: culture off no effect, on localities differ. Missing: two towns.

## Measured state

Release `uknown-headless`, 30 people, living world, organic speech, one machine. Not repeated since the last repair wave.

| What | Setting | Result |
|---|---|---|
| Town alone, `dev` | 100 days, seeds 1 to 10 | hungry median 0 of 30, no hungry day, ledger balances 10 of 10; talks 49.2 a day (38.7 to 62.0), quarrels 9.1 (5.7 to 12.3), mood 33.9 % (25.4 to 40.8), loaves 1858 (1854 to 1867); the ranges are `bands.rs` |
| `full` against `dev` | 30 days, seeds 1 to 5 | hungry median 0 in both; requests 3 to 5 per mille of lines against 44 to 84 (the net); lines 3 to 8 % fewer with the bandit; talks and quarrels within 5 % |
| Net against rules | 30 days, seeds 1 to 5 | health holds in every arm; learning moves 10.7 % of decisions from the rules' (0.5 % without); net tick 1.6 times the rules' |
| Attention | 30 days, seeds 1 to 5 | 31 % of turns skipped; lines within 4 %, quarrels within 5 % but one seed |
| Organic oracle | seed 1, n 2000, `dev-talk` | 35.1 of 100, pass 25 %, dead 72 %; with `ladder` and `repair` 42.9, pass 31 %, dead 56 % |

Whether so few requests under the net is the game the owner wants is open (question h, FOUNDATION).

## Known gaps

- **Network**: weights are untrained in play (trained ones load only by `--weights`); only the readout trains; `decide_intents` and `point_speech` have no switch; the net does not touch the content or wording of speech.
- **Feelings in speech**: see above. The town never calls `Minds::feel`; the rumour `Book` (256 episodes per person with recall counts) is not wired.
- **Notation**: some lines still reach the `lingua` adapter (hand-built plans in `reply.rs`, `player_facts.rs`, `context.rs`); a heard Order or Comfort is not told apart in `reply.rs`.
- **Town**: no price series, cohesion measure or threat lists in the picture; collective belief acts on nothing; groups are not formed from play; reports come from the world, not real talk; Repair, Guard and Find have no world check; a refusal does not move the leader's trust.
- **Learning**: reward weights are first guesses. **Experiments**: six have no recorded run; no gate test for the 100-day run.
- **Talk**: the lab cannot set liking or hide the asker (tests do); residents carry few third-party claims; only sight finds a lie out; people questions ("Who is the mayor?") get no ladder rung; `Content` has no comparison field ("cheaper").
