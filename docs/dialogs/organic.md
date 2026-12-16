# Organic talk: the review of 2026-12-16 and its packets

The owner's request: talk must be organic. Every conversation has a context; every resident
remembers this conversation and the earlier ones; a line not whispered may be overheard, with
loss; each resident is someone and has a way of talking; a resident may lie; a request may be
challenged ("How do you know I have a pen?"); what a speaker says of their state leads to an
offer ("I am exhausted." is answered with where the inn is); a resident may speak twice in a row.

This file is the coordinator's review of the code and the packets that follow from it. The
measure of every packet is the dialogue lab (`uknown-headless dialogs`, `docs/dialogs/`).

## What the code does today (read on 2026-12-16)

| Area | Where | Today | Effect |
|---|---|---|---|
| Vocabulary | `town/src/speech.rs` `rare()`, `trade_words()`, `start_vocab()` | a native resident lacks the "rare" words (smith, make, open, meet, evening, week, fire ...) unless they are of its trade | a baker does not understand "smith": a large part of the unknown-word class of `docs/measures/gaps.md` |
| Concepts | `lingua/src/concepts.rs`, `english/lexicon.rs`, `world/src/things.rs` | 229 concepts, 182 lexicon entries, 22 kinds of thing | no pen, no cheese; few synonyms |
| Replies | `town/src/reply.rs` `respond_inner` | one match of about 40 hand-written arms; the rest falls to `dont_know` (any question) or a bare refusal (any request) | dead ends |
| Conversation memory | `speech.rs` `Conv`, `STALE` (10 minutes), `expire()` | `last`, 12 `mentions`, `refs`, open quotes; the record is dropped when the talk goes stale | no "we spoke yesterday", no "as I said" |
| Overhearing | `town/src/delivery.rs`, `speech.rs` `route()` | reach by volume, distance and walls; a whisper to someone reaches only them; words are lost as "..." | the sound is modelled |
| What a bystander keeps | `route()`: `hear_player` only when `attention && !blurred`; `motive.rs` `note_heard` | stock and price facts only; a blurred line gives nothing at all | the knowledge is not modelled |
| Telling in a group | `town/src/conversation.rs`, test `private_group_turn_reaches_only_its_addressee` | only the addressee learns the claim | the others stand there and learn nothing |
| Noise, hearing | `delivery.rs` `noise_at`, `sensitivity_of` | both always zero | no chance in what is heard |
| Lying | `reply.rs` `have()`, `price()`; `motive.rs` `CandKind::Withhold` | answers are true to the stock; `Withhold` is a name only | nobody hides, denies or puts off |
| Presupposition | none | nobody asks how the asker knows | "How do you know I have a pen?" has no place to arise |
| Inference from state | `reply.rs` `meet_wish`, `needs_rest`, `work_step`, `food_step` | "I'm tired and I need to rest", "I need work", "I need bread" | narrow wordings only |
| Turns | `reply.rs` `Turn` (up to `PARTS` plans), `speech.rs` `pending`, `follow_up` | one answer to one line; `follow_up` only credits a decision | no second line, no "Well?", no leave-taking by the resident |
| Style | `english/mod.rs` `Register` (4), `english/manner.rs` (3 forms), `speech.rs` `variants` (greeting, item word) | the same sentence from everyone | no idiolect |
| Repair | `speech.rs` `SHORT_LINES` (6 lines) | "Come again?" | never names the trouble |
| Facts of the world | `world/src/lib.rs` `Person.age`; `answers/own.rs` (no kin modelled) | age exists and is answered "I don't know." | empty answers about oneself |

## Rules for every packet below

1. **The switch.** Each feature reads its switch from `town::features::Organic` (`Life::organic()`,
   or `self.organic` inside `Chat`). With the switch off the behaviour is byte for byte as before,
   so every pin and golden that runs on `dev` stays. The `full` profile gives `--organic all`.
   Do not add an option to either binary and do not edit `profile.rs`, `features.rs` or the
   argument parsing of `app-game` and `app-headless`: the switches are already there.
2. **New module, thin hook.** Put the logic in the new module named in the packet. In a shared
   file (`speech.rs`, `reply.rs`, `motive.rs`) change only the functions the packet names, add
   few lines there, and move or reformat nothing.
3. **Truth.** Nothing is invented: every fact said comes from the world, from what the resident
   holds, or is a lie made on purpose by packet OG and marked as one.
4. **Determinism.** Fixed point only; chance only through `kernel::draw` with a salt of the
   packet's own; no clock, no hash map iteration.
5. **State.** What a feature keeps is saved and hashed (as `Chat` and `Life` do for their other
   state) only while its switch is on, so that the `dev` hashes do not move.
6. **Measure.** Add scenarios for the feature to a suite of its own under `docs/dialogs/`
   (`organic-<packet>.txt`), run the lab before and after with `--organic <name>` against
   `--organic none`, and put the transcripts' key lines in `docs/state/<packet>.md`.
7. **Pins.** `golden/profile-full.txt` moves when a feature is on in `full`: re-record it in the
   branch and say so; the coordinator records it again at the merge. No other pin may move.

## Packets

### OA: overhearing with loss (`overhear`)
New module `town/src/overhear.rs`. Hooks: `speech.rs` `route()` (the listener loop, where
`blurred` and `attention` are known), `delivery.rs` (`noise_at`, `sensitivity_of`),
`hear.rs` (`normalise`), `conversation.rs` (a telling in a group).
- A bystander who hears a line clearly keeps its claim as overheard: lower confidence than a
  telling, evidence that says it was overheard, the speaker as the source.
- A blurred line ("Bran stole ... from ...") gives a partial claim: the facets lost with the
  words are unknown (the ladder of `lingua::mcl::gist` has an unknown rung), confidence falls
  with the share of words lost. A name half heard may be taken for another known name that
  sounds alike, by a draw: this is how a rumour changes.
- `noise_at`: more people talking near the listener, and work going on, cost clarity.
  `sensitivity_of`: a fixed draw per person (some hear well, some badly), small.
- In a group, members who are not the addressee overhear the telling as above.
- A whisper to someone stays theirs alone, as today.
- Tests: clear overhearing keeps the claim with the lower confidence; a blurred one keeps a
  partial claim; a whisper keeps nothing for others; a group member learns from a telling; the
  same seed gives the same loss.

### OB: memory of conversations (`episodes`)
New module `town/src/episodes.rs`. Hooks: `speech.rs` where a `Conv` closes or goes stale
(`expire()`, the `closed` flag) and where a turn is said; `reply.rs` greeting arm only.
- When a conversation ends, each resident in it keeps an episode: with whom, the day and time,
  the place, the topics (from `mentions`), the questions asked of it and whether it answered,
  what was promised by either side, how it ended (farewell, walked away, refused, quarrel).
  A bounded list per pair, oldest dropped; an episode fades as beliefs do.
- Used when the same two meet again: the greeting knows them ("You again." / "Back so soon?" /
  a warm greeting by name), a question asked before is known as asked before ("As I said, ..."
  the same day; "You asked me that yesterday." later), an open promise is recalled ("You said
  you would bring bread.").
- The episode is offered to the reader's context when the talk reopens within the day: the
  `mentions` of the last episode are restored so that "the cheaper one" still resolves.
- Tests: an episode is kept at the end; the second greeting differs from the first; a repeated
  question is marked; a promise is recalled the next day; with the switch off nothing is kept.

### OC: turns (`turns`)
New module `town/src/turns.rs`. Hooks: `speech.rs` (`pending`, the tick that says due
replies, `settle_watches`), `motive.rs` (a candidate kind for going on).
- After a resident's question to the player goes unanswered for a short while, it goes on:
  a prompt ("Well?"), then a closing ("Never mind."), chosen by patience (traits, mood).
- An afterthought: a second line a few seconds after its own answer when it holds something
  more on the topic ("Oh, and the bakery opens at dawn.").
- A resident ends a talk itself when it must (work waiting, hunger, the hour, a grudge), with
  a reason: "I should get back to work." and it walks on.
- A topic interrupted by another line is returned to once ("Anyway, about the bread ...").
- A resident woken at night answers curtly ("Go away, I'm sleeping.") instead of silence, once.
- Tests for each, and that two residents never talk over one another (the floor's rules hold).

### OD: the speaker's language (`native-vocab`, `idiolect`)
New module `town/src/idiolect.rs`; `speech.rs` `rare()`, `start_vocab()` and the `variants`
block (`line_var`); the composer's side in `lingua/src/english/constructions/` and `speech.rs`
of lingua. Do not touch the reader (`read.rs`, `token.rs`, `analyze.rs`): another worker is there.
- `native-vocab`: a resident understands every word of the language; "unknown" is then about
  the thing ("I don't know of a smith here."), never the word. The learner's limits stay for
  the old mode and for the switch off.
- `idiolect`: from the seed and the person's traits, trade, age and mood: a favoured greeting
  and farewell, a word for yes and for no, a way to thank, fillers and openers ("Well,",
  "Aye,", "Mm."), how much it says (terse to talkative), hedging by certainty, words of its
  trade. More domains for `variants` than greeting and item word. The meaning (the MCL
  message) never changes; the reader reads every wording the composer can make (add them to
  the round-trip checks).
- Tests: two residents word the same message differently; one resident words it the same
  way each time unless its mood changes; every new wording reads back.

### OF: no dead ends (`ladder`, `repair`): after the answers worker merges
New module `town/src/answers/fallback.rs`. Hooks: `reply.rs` `respond_inner`, only the two
fallback arms (`Act::AskWh(_) | Act::AskIf => dont_know` and the unclear-line branch), and
`speech.rs` `SHORT_LINES`.
- The ladder for a question with no ready answer: (1) a partial answer from what the resident
  holds about the topic (`hear::recall_plan`, beliefs by concept); (2) who would know ("Ask
  the smith."), from trades and places; (3) a question back that narrows it; (4) only then
  "I don't know.", worded by character.
- Repair that names the trouble: an unknown word is asked about by the word ("A what?",
  "What is a pen?"), an unresolved reference by its kind ("Which one?"), a half-heard line by
  what was caught ("The bakery, you said?").

### OG: lying and challenge (`deceit`, `presume`): after the answers worker merges
New modules `town/src/deceit.rs`, `town/src/presume.rs`. Hooks: `reply.rs` `have()`,
`price()`, `unquoted()`; `admit.rs` (a lie is an intent of its own, never an accident);
`motive.rs` `CandKind::Withhold`.
- A resident may deny having a thing, understate it, or put the asker off, by honesty (a
  trait), liking and trust of the asker, how scarce the thing is, and whether it was told in
  confidence. Every lie is recorded as a lie in the run's record so that a check can tell a
  lie from a defect.
- A lie can be found out: the thing is seen on the shelf, another resident says otherwise;
  then trust falls as it does for the player's lies (`know`, `Heard::Refuted`).
- `presume`: a request or question that rests on something the asker had no way to know (a
  thing carried out of sight, a thing told to another in a whisper) is met with "How do you
  know ...?" or "Who told you?". What the asker could know comes from what was in sight, what
  this resident told them, and the chains of `--nested` (5S9).

### OH: inference from what is said (`infer`): after the answers worker merges
New module `town/src/infer.rs` with a data table. Hook: `reply.rs` `meet_wish` only.
- A table from a state the speaker says of themself to a need and an offer: tired, exhausted,
  sleepy: where to sleep; hungry, starving: where to eat or what is sold here; lost: the way;
  no coins: work to be had; cold, wet: shelter and fire; hurt, ill: who can help; new here:
  who is who. Each row gives the words (with their synonyms) and the answer builder to call.
- The offer is made from what the resident knows; with nothing to offer it sympathises.

## Not packets yet (ideas kept)
Reciprocity (you give your name, they give theirs and ask about you); confirming an order;
remarks on what is in sight (your axe, the hour, your running); conditions and counter-offers;
discretion (a whispered thing as a secret a gossip may still pass on); coldness for a day
after an insult and an apology that mends it.
