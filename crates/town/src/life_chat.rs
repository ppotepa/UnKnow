//! The town's side of the living chat: who stands where, what is said and heard, the lab's taps and the tick of replies. Split out of `lib.rs` (card A03).

use super::*;

/// What settling a deal confirmed in the trade window came to (`Life::settle_confirmed`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Confirmed {
    /// The outcome on the one receipt of the deal.
    pub outcome: speech::DeedOutcome,
    /// False when the deal had been settled already: nothing was done this time.
    pub fresh: bool,
    /// The thing that changed hands, if any.
    pub sold: Option<world::things::ThingId>,
}

impl Life {
    /// Everyone who has a body: the townsfolk, then the visitors.
    pub(crate) fn chat_stands(&self, sim: &Sim) -> Vec<handle::Stand> {
        let mut v = speech::resident_stands(sim);
        for p in self.chat.overheard.placed() {
            if let Some(s) = v.get_mut(p.who.index()) {
                *s = *p;
            }
        }
        v.extend_from_slice(self.chat.visitors());
        v
    }

    /// Sets where some residents stand, over their bodies (the dialogue lab's bystanders; empty to end it).
    pub fn place_residents(&mut self, stands: Vec<handle::Stand>) {
        self.chat.overheard.place(stands);
    }

    /// What residents overheard, the last of it (packet OA).
    pub fn overheard(&self) -> &[overhear::Entry] {
        self.chat.overheard.entries()
    }

    /// Someone says a line of free English into space. It is delivered to each
    /// listener by distance, rooms and attention; replies come later, from `tick`.
    pub fn say(&mut self, u: speech::Utter, cx: &mut Ctx) -> Vec<speech::Delivery> {
        self.one_purse(cx.soc);
        let out = self.say_inner(u, cx);
        self.one_purse(cx.soc);
        out
    }

    pub(crate) fn say_inner(&mut self, u: speech::Utter, cx: &mut Ctx) -> Vec<speech::Delivery> {
        if self.chat.organic().wide_memory && !self.wide_seeded {
            lore_seed::seed_residents(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.wide_seeded = true;
        }
        if self.chat.organic().canon && !self.canon_seeded {
            lore_seed::seed_canon(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.canon_seeded = true;
        }
        let now = cx.sim.now();
        let g = speech::Ground { sim: &*cx.sim, soc: &*cx.soc, needs: self.needs.as_ref(), living: self.living.as_ref(), projects: &self.projects, stands: self.chat_stands(cx.sim), quote: None, requests: &self.requests };
        self.chat.set_mode(self.speech_mode);
        let out = self.chat.say_with(u, now, &g, self.minds.as_mut());
        // What the listeners took in from a line of the player is kept by their memory (lingua.md 13.7).
        for (who, heard) in self.chat.take_heard() {
            self.owned_up(who, &heard.held, cx);
            hear::take_in_heard(&mut cx.soc.minds, who, heard, now);
        }
        // The same teller of the same claim, now surer: the source is replaced (heard again it would add nothing).
        for (who, mut surer) in self.chat.take_surer() {
            surer.held.acquired = now;
            cx.soc.minds.learn_held(who, surer.held);
        }
        // Felt before the reply is decided, which happens on a later tick.
        for f in self.chat.take_slights() {
            let place = self.place_of(f.who, cx.sim);
            if let Some(claim) = crate::slight::apply(cx, &f, place) {
                self.weigh(f.who, &claim, cx);
            }
        }
        for (who, teller) in self.chat.take_withdrawn() {
            cx.soc.minds.withdraw_last(who, teller, now);
        }
        for (who, held) in self.chat.overheard.take_waiting() {
            cx.soc.minds.hear_held(who, held, now);
        }
        out
    }

    /// Settles a sale the player confirmed in the trade window through the same settlement as a sale said in a line, under
    /// one receipt for `key` (`Chat::settle_confirmed`; the key `(trigger, seller, buyer)` must be new for each deal, and the price must stand open for this pair, lot, count and sum; the sale retires it): a second call with the same key does nothing and says so
    /// (`fresh` false). The purse is kept whole before and after, as for a line.
    pub fn settle_confirmed(&mut self, deed: &reply::Deed, key: speech::OrderId, cx: &mut Ctx) -> Confirmed {
        self.one_purse(cx.soc);
        let stands = self.chat_stands(cx.sim);
        self.chat.set_mode(self.speech_mode);
        let mut gm = speech::GroundMut { sim: &*cx.sim, soc: &*cx.soc, needs: self.needs.as_ref(), living: self.living.as_mut(), projects: &self.projects, requests: &self.requests, stands, minds: self.minds.as_mut() };
        let settled = self.chat.settle_confirmed(deed, key, &mut gm);
        self.one_purse(cx.soc);
        Confirmed { outcome: settled.outcome, fresh: settled.fresh, sold: settled.sold }
    }

    /// Sets who stands among the townsfolk without being one of them (the
    /// player, a scripted visitor), each new one with coins to spend when the
    /// living world is on.
    pub fn set_visitors(&mut self, visitors: Vec<handle::Stand>, coins: u32) {
        if let Some(l) = self.living.as_mut() {
            for v in &visitors {
                if !self.chat.visitors().iter().any(|o| o.who == v.who) {
                    let a = ledger::Account::Person(v.who);
                    if !l.adopted {
                        l.ledger.open(a, coins);
                    } else if l.ledger.coins(a) < coins {
                        // One purse: a visitor already in the ledger is topped up, not given a second purse.
                        l.ledger.mint(a, coins - l.ledger.coins(a), purse::WHY_VISITOR);
                    }
                }
            }
        }
        self.chat.set_visitors(visitors);
    }

    /// The dialogue lab: keeps what the reader got for each line (`dialogs`), or stops; in no hash.
    pub fn set_lab(&mut self, on: bool) {
        self.chat.set_lab(on);
    }

    /// The reads kept since the last call; drained.
    pub fn take_lab(&mut self) -> Vec<speech::ReadTrace> {
        self.chat.take_lab()
    }

    /// The chosen operations since the last call, including suppressed ones.
    pub fn take_deed_trace(&mut self) -> Vec<speech::DeedTrace> {
        self.chat.take_deed_trace()
    }

    /// Configure answer families for the dialogue lab and collect their planning outcomes.
    pub fn set_family_modes(&mut self, modes: speech::FamilyModes) {
        self.chat.set_family_modes(modes);
    }

    /// Drain the lab's answer-family planning evidence.
    pub fn take_family_trace(&mut self) -> Vec<speech::FamilyTrace> {
        self.chat.take_family_trace()
    }

    /// The stages the pipeline made of the last reply (`trace.rs`); drained, and only with the lab and the family trace on.
    pub fn take_trace(&mut self) -> Option<trace::Trace> {
        self.chat.take_trace()
    }

    /// The stages observed for one addressed line and its intended respondent.
    pub fn take_trace_for(&mut self, line: u64, listener: PersonId, speaker: PersonId) -> Option<trace::Trace> {
        self.chat.take_trace_for(line, listener, speaker)
    }

    /// The observed result of conversational binding for one line.
    pub fn take_binding_for(&mut self, line: u64, listener: PersonId, speaker: PersonId) -> Option<String> {
        self.chat.take_binding_for(line, listener, speaker)
    }

    /// Shows the residents' talk the leader's tasks as they stand; call it when they change.
    pub fn show_tasks(&mut self, chain: &chain::Chain) {
        self.chat.show_chain(chain);
    }

    /// Shows the residents' talk the work the town offers (`opportunity::listed`); call it before a line is heard.
    pub fn show_offers(&mut self, offers: Vec<opportunity::Opportunity>) {
        self.chat.set_offers(offers);
    }

    /// The chat, for reading what it counts.
    pub fn chat(&self) -> &speech::Chat {
        &self.chat
    }

    /// Tells the speech whose names the player has learnt: a resident names no one else.
    pub fn set_known_names(&mut self, who: Vec<u32>) {
        self.chat.set_known_names(who);
    }

    /// Whether `me` has turned away from `visitor`: no talk and no sale until the next day or an apology.
    pub fn shuns(&self, me: PersonId, visitor: PersonId, now: GameTime) -> bool {
        self.chat.shuns(me, visitor, now)
    }

    /// A fresh id for a line someone is about to say.
    pub fn next_line_id(&mut self) -> u64 {
        self.chat.fresh_id()
    }

    /// The cuts of meat a resident accepted in talk since the last call: (giver, taker). The orders stay `Queued`;
    /// the game takes them with `take_meat_orders` and settles each with `settle_meat_gift`.
    pub fn take_meat_gifts(&mut self) -> Vec<(PersonId, PersonId)> {
        self.chat.take_meat()
    }

    /// Replies spoken since the last call, with who heard them.
    pub fn take_speech(&mut self) -> Vec<(speech::Spoken, Vec<speech::Delivery>)> {
        self.chat.take_outbox()
    }

    /// Packet OG: lies the asker has now seen through cost the liar trust, as the player's lies do (`know`'s `found_out`).
    pub(crate) fn find_out_lies(&mut self, cx: &mut Ctx) {
        if self.chat.lies().iter().all(|l| l.found.is_some()) {
            return;
        }
        let now = cx.sim.now();
        let stands = self.chat_stands(cx.sim);
        let found = {
            let g = speech::Ground { sim: &*cx.sim, soc: &*cx.soc, needs: self.needs.as_ref(), living: self.living.as_ref(), projects: &self.projects, stands, quote: None, requests: &self.requests };
            deceit::find_out(self.chat.lies_mut(), &g, now)
        };
        for (asker, liar) in found {
            let _ = crate::slight::apply(cx, &crate::slight::Felt { who: asker, by: liar, kind: crate::slight::Kind::LieFound }, None);
            if self.chat.organic().canon {
                cx.soc.minds.discredit(asker, liar, 500, now);
            }
        }
    }

    /// The lies residents have told (packet OG), oldest first; empty with `deceit` off.
    pub fn lies(&self) -> &[deceit::Lied] {
        self.chat.lies()
    }

    /// A resident who said it should go (work, home, the inn) lets the talk go and walks there,
    /// unless it avoids that place: then it stays on its routine and the talk still ends.
    pub(crate) fn go_back(&mut self, who: PersonId, why: lingua::response::Leaving, cx: &mut Ctx) {
        let Some(place) = turns::destination(cx.sim.world(), who, why) else { return };
        if self.wait.is_some_and(|w| w.who == who) {
            self.end_talk(cx);
        }
        if !cx.sim.avoids(who, place) {
            cx.sim.send(who, Goal::Place(place), cx.sim.now().plus(turns::ERRAND_FOR));
        }
    }

    /// Lets the replies whose time has come be spoken, and the days' promises settled.
    pub(crate) fn chat_tick(&mut self, cx: &mut Ctx) {
        if self.chat.organic().deceit {
            self.find_out_lies(cx);
        }
        let now = cx.sim.now();
        // Bonds a reply moved are written at once, spoken or not.
        for (from, to, familiarity, liking, trust) in self.chat.take_bonds() {
            cx.soc.minds.adjust(from, to, familiarity, liking, trust);
        }
        if !self.chat.used() || !self.chat.due(now) {
            return;
        }
        let stands = self.chat_stands(cx.sim);
        let before = self.chat.counters();
        let mut gm = speech::GroundMut { sim: &*cx.sim, soc: &*cx.soc, needs: self.needs.as_ref(), living: self.living.as_mut(), projects: &self.projects, requests: &self.requests, stands, minds: self.minds.as_mut() };
        let spoken = self.chat.tick(now, &mut gm);
        // Packet OP: a resident who said "I should get back to work." goes there (the talk lets it go).
        for (who, why) in self.chat.take_gone() {
            self.go_back(who, why, cx);
        }
        // Terms of a request said in talk are written as the menu writes them, with the answer that was said.
        // Each order was left `Queued` by the talk; what became of it is reported to the receipt (Applied or Rejected).
        for (order, taker, with, deed) in self.chat.take_taken_up() {
            let done = match deed {
                reply::Deed::TakeUp { id, ask, answer, reward } => {
                    let written = self.record_terms(taker, with, id, ask, answer, reward, Cause::None, cx);
                    if written {
                        self.bind_terms(taker, with, id, cx);
                    }
                    written
                }
                reply::Deed::Accept { id } => {
                    let accepted = self.accept_from(taker, Some(with), id, Cause::None, cx);
                    if accepted {
                        self.bind_terms(taker, with, id, cx);
                    }
                    accepted
                }
                reply::Deed::TakeOffer { id } => self.accept_spoken(opportunity::OpportunityId(id), taker, now).is_ok(),
                _ => false,
            };
            self.chat.settle_terms(order, done);
        }
        for (who, held) in self.chat.overheard.take_waiting() {
            cx.soc.minds.hear_held(who, held, now);
        }
        if let Some(c) = self.culture.as_mut() {
            let soc = &*cx.soc;
            c.feed_chat(&spoken.iter().map(|s| s.0.clone()).collect::<Vec<_>>(), before, self.chat.counters(), now.day() as u32, &|a, b| soc.minds.relation(a, b).familiarity >= culture::KNOWN);
        }
    }
}
