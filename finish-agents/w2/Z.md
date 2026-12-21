# Worker Z: the posted requests

Your worktree holds an uncommitted draft in `crates/town/src/answers/news.rs` (`request_work`): keep it and finish it in Z1.

## Wave 1, in this order
**Z1 (small).** `request_work` (~280): for a request to kill the boar say "Someone should kill the boar for 13 coins.", for any other "The town needs help for N coins.". The test in
`mod tests` of that file expects the first text. Commit.

**Z2 taking up by speech (lingua.md 22.14, decision 274). The core of the whole job.**
1. `request.rs`: `Life::answer` (~229) and `weigh_taker` (~210) read only the requests, the seed, `sim` and `soc`. Make their bodies free functions over those
   (`pub(crate) fn decide(requests: &[Request], seed: u64, sim: &Sim, soc: &Society, with, taker, id, ask) -> (Answer, u16)`); the methods call them.
   Split `take_up` (~251) in two: decide, then `pub(crate) fn record_terms(&mut self, taker, with, id, ask, answer, reward, cause, cx)`. The menu
   (`app-game/src/request.rs:82`), the board (`board_screen.rs:230`), `act.rs:250`, `pin.rs:257` and `tests.rs:376` keep calling `take_up` and get the same result.
2. New `answers/takeup.rs`: `Ask { me, asker, now, reg, g, tr }`, `asks(act, &Content) -> bool`, `reply(..) -> Option<(SpeechPlan, Option<Deed>)>`.
   For `Act::Promise | Act::Offer` with the speaker as agent, not negated, verb `Kill` (or `Hunt`) and a beast as the patient or thing. Match against `g.requests`
   (`Ground::requests`): `open()`, `backs(me)`, same verb and patient as `want.gist()`, `may_offer(asker, today)`. `ask` = the coins said, else `reward()`.
   "I can do it for 15 coins." (`Do` with a pronoun) matches only if `me` backs exactly one open request AND `tr.last_question`/the focus of this talk was that request.
   No match, or more than one: a question that names what is open, never Agree.
3. Arm in `respond_one` (`reply.rs`, the `match utt.act` at ~1599) as its FIRST arm, before the grudge refusal at ~1602 and before `bid_for`:
   `Act::Promise | Act::Offer if player && answers::takeup::asks(utt.act, c?)`. A hostile backer still declines: the weighing decides it.
4. Words: Agree "Good. I will pay you 13 coins."; Counter "I can pay 14 coins."; Decline with its reason ("I do not trust you.", "Someone else does it."); `may_offer` false "You asked me today.".
5. `enum Deed` (~29) gains `TakeUp { id: u32, ask: u16, answer: Answer, reward: u16 }` and `Accept { id: u32 }`. `Chat::apply` (`speech.rs` ~3356) only puts them in a queue
   `taken_up: Vec<(PersonId, PersonId, Deed)>`; `lib.rs` `chat_tick` (~612, next to the `take_gone()` loop) drains it and calls `record_terms` / `accept` (~267). One draw only:
   the answer that was said is the one written. A bare "yes" while my Counter to this asker is the last terms of an open request gives `Deed::Accept` (arm `Act::Accept` ~1784, before `buy`).
   `describe_deed` in `crates/app-headless/src/chatlab/session.rs` matches every `Deed`: add the two arms (agreed exception to the zones).
6. In the same `lib.rs` place add a second queue for worker O: `Chat::note_bond(from, to, familiarity: i16, liking: i16, trust: i16)`, drained with
   `cx.soc.minds.adjust(from, to, ..)`. Only the plumbing and one test; O uses it in wave 2.
7. Tests (pattern: `hear.rs` tests `counter` ~857, `stand_by` ~886, `say_to` ~904; world `Params { seed, size: 44, people: 16, ..Default::default() }` posts a boar request in the first hour):
   agreed; countered then "yes"; a resident who backs nothing; no open request; "If I kill the boar, will you pay me?" and "Tom said he will kill the boar." take up nothing; the same terms as the menu's `take_up` on a twin town.

**Z3 the author knows the request.**
1. `post_request` (~172): the author, and each backer at `backers.push`, gets a memory record "I posted a notice" (`Mem`, verb `Post`, `Kind::Deed`, `Ev::Did`; no new enum variant) and the belief by `minds.learn_held` with
   `Evidence::Own`, as `remember_terms` (~292) does. Only when `self.chat.organic().intent` is on: off, no hash moves.
2. `work_step` (`reply.rs` ~2607) and the news arm (~1684): first `answers::news::request_work` (me, a backer), then, when another resident known to `me` backs an open request, "Alta needs help." with that name (`person_arg`), then `needs_a_hand` as today.
3. Answers for the two readings R makes: `AskIf Post agent:Addressee thing:Notice` -> "Yes. Someone should kill the boar for 13 coins." or "No, I did not."; `AskWh(What) Be agent:Reward thing:Asked` -> "The reward is 13 coins."
   from `Request::reward()` of the request in talk, else of the only one `me` backs, else "I don't know.". Until R is merged, build the `Content` by hand in the test.

End of wave: `cargo test -p town` and `cargo test -p app-game` once each.

## Wave 2 (only when told)
**Z4 the deed reported.** First a diagnostic test in `crates/town/tests/request_told.rs`: world 44/16, taken up and agreed, `Life::say` "I killed the boar.", ticks; assert one after the other that the claim is held (`claims::does` ~183), that
`settle_inner` (~319) gives `Act::Done`, that the coins moved. Find the first that fails and mend that place. Then in `react` (~2655), before `understood`: to a taker who reports the deed "Thank you. I will pay you 13 coins."; when the
listener holds the contrary (`claims::belies_kill` ~192) the doubt of `listening.rs` `doubt_reply` (~452). `found_out` still catches the lie. From one who took up nothing: the thanks without a sum.

**Z5 the meat.** "Do you want the meat?" and "You can have the meat." from a player who carries boar meat lead to `Game::give_meat` (`app-game/src/wild.rs` ~240) through a deed. Test in app-game.

**Z6 the thread.** `turns.rs`: a statement about the thing just asked closes the expectation: no "Well?" and "Never mind." after an answer (`turns_tests.rs:111` pins the silent case, keep it). `leaving_with_listening` (~157): no `Busy`, `Bored` or `Work`
leaving while terms of a request between the two are open or were spoken of in the last three lines.

## Wave 3 (only when told)
**Z7 one query.** `answers/query.rs` `ask(g, tr, me, question) -> Vec<Found>` over `minds.held_of`, the memory's recall, the episodes, what the player said (`PlayerFacts::of`) and `g.requests`; only as the arm before `no_answer` (~1836).
