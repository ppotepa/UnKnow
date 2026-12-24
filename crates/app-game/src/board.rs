//! The notice board on the square, as the player meets it: the town writes
//! it (see `town::board`), the player reads it one entry at a time. Also the
//! joins between the game and the town's social life: each happening, the
//! people's intents, and the morning go through `town::Life`, and what it
//! reports goes into the journal.

use crate::claims;
use crate::game::Game;
use chronicle::Kind;
use know::claim::Claim;
use kernel::{EventId, PersonId, PlaceId};
use sim::Timed;
use town::{Ctx, Report};
use world::Evidence;
#[cfg(test)]
use world::Gist;

pub use town::{nearest_place, Board, DEFAULT_SIZE, HIGH, MAX_SIZE};

impl Game {
    /// The claim code of an incident at a place. While the boar lives, a fright
    /// on a farm is the boar's doing, and the town says so.
    pub fn incident_code(&self, kind: sim::ShockKind, place: PlaceId) -> u8 {
        town::incident_code(&self.sim, kind, place)
    }

    /// The place a boar hunt is said to happen at: the farm nearest the lair.
    pub fn hunt_place(&self) -> PlaceId {
        town::hunt_place(self.sim.world(), &self.board)
    }

    /// The claim that the player killed the boar today: `claims::boar_kill` at the hunt's place.
    pub(crate) fn boar_kill_claim(&self) -> Claim {
        claims::boar_kill(self.player, self.hunt_place(), self.sim.now().day() as u32)
    }

    /// The frame that the player killed the boar today (the frame form of `boar_kill_claim`, for tests).
    #[cfg(test)]
    pub fn hunt_claim(&self) -> Gist {
        *self.boar_kill_claim().gist()
    }

    /// Writes what the town reported into the journal, now.
    pub(crate) fn write_town(&mut self, reports: &[Report]) {
        let told = self.speak_town(reports);
        // Coins paid to the player are told to them (payoff.rs); the payment itself was the town's.
        self.narrate_pay(reports);
        if self.journal.on && !reports.is_empty() {
            self.journal.at = self.sim.now();
            let trouble = self.sim.trouble().is_some();
            self.journal.write_reports(reports, trouble);
        }
        if self.observing {
            self.hear_town(told);
        }
        self.observe_group_reports(reports);
    }

    pub(crate) fn apply_group_reports(&mut self, reports: Vec<Report>) {
        self.write_town(&reports);
    }

    /// The morning: the snapshot, then the town's morning (memories wear, the
    /// farm hands see the fields, the board is written and read).
    pub(crate) fn morning(&mut self) {
        self.jot_snapshot();
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.morning(&mut cx);
        self.write_town(&reports);
        self.leader_morning();
    }

    /// The opening requests of a new town. Its first morning has run by the time the game is set up, so they are
    /// posted here, on that morning.
    pub(crate) fn post_opening(&mut self) {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.seed_opening(&mut cx);
        let reports = self.life.take();
        self.write_town(&reports);
    }

    /// Sets how many entries of each section the board shows.
    pub fn resize_board(&mut self, size: usize) {
        let was = self.board.size;
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.resize_board(size, &mut cx);
        if self.board.size != was {
            self.write_town(&reports);
        }
    }

    /// What the town makes of one happening; gives the frame told when two people talked.
    pub(crate) fn town_step(&mut self, timed: &Timed, event: Option<EventId>) -> Option<(PersonId, Claim)> {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let step = self.life.happening(timed, event, &mut cx);
        self.write_town(&step.reports);
        step.speaker.zip(step.told)
    }

    /// The people take the next step of their intents, and a beast a
    /// townsperson killed is dead in the wild too.
    pub(crate) fn town_tick(&mut self) {
        if self.life.group_player_present() {
            self.life.set_group_player_earshot(self.near_player(self.player));
        }
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.tick(&mut cx);
        self.write_town(&reports);
        // A resident who accepted the player's meat in talk: the cut changes hands as a gift does.
        // The order was only queued when the resident said thanks: the receipt turns Applied or Rejected here.
        for order in self.life.take_meat_orders() {
            let result = if order.giver == self.player {
                self.give_meat_checked(order.taker)
            } else {
                Err(town::speech::MeatRefusal::NotPlayer)
            };
            self.life.settle_meat_gift(order.id, result);
        }
        self.sync_beasts();
    }

    /// `a` passes on news to `b`, as when two people talk; `talk` is the event of the talk.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn pass_on_claim(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>) -> Option<Claim> {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let step = self.life.pass_on(a, b, talk, &mut cx);
        self.write_town(&step.reports);
        step.told
    }

    /// `pass_on_claim` as the frame told (the frame form, for tests).
    #[cfg(test)]
    pub(crate) fn pass_on(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>) -> Option<Gist> {
        self.pass_on_claim(a, b, talk).map(|c| *c.gist())
    }

    /// The player reads one entry: its claim goes into their mind and becomes a topic.
    pub fn read_note(&mut self, i: usize) {
        let now = self.sim.now();
        let Some(note) = self.board.notes.get_mut(i) else { return };
        note.read = true;
        let claim = note.claim.clone();
        let words = note.text.clone();
        let author = note.author;
        let backers = note.backers.clone();
        let how = crate::known::How::Board;
        for who in author.into_iter().chain(backers) { self.hear_name(who, how, false); }
        if let Some(claim) = &claim { self.hear_of(claim, how, false); }
        self.note_line_claim(crate::lines::Thread::Board, crate::lines::Source::Read, author, words, claim.as_ref());
        let about = claim.as_ref().map_or("-".to_string(), |c| self.said_claim(c));
        let cause = self.journal.cause();
        let id = self.board.notes[i].id;
        let read = self.jot(Kind::Read, &format!("you entry:e{id} about:{about}"), &[cause, self.board_event(i)]);
        let Some(claim) = claim else { return };
        if self.soc.minds.held(self.player, &claim).is_none() {
            let belief = claims::learned(&claim, 70, Evidence::Told, 1, now);
            self.soc.minds.learn_held(self.player, belief);
            self.jot_learnt_claim(self.player, &claim, &format!("from:board entry:e{id}"), &[read, self.board_event(i)]);
        }
    }
}
