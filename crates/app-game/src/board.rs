//! The notice board on the square, as the player meets it: the town writes
//! it (see `town::board`), the player reads it one entry at a time. Also the
//! joins between the game and the town's social life: each happening, the
//! people's intents, and the morning go through `town::Life`, and what it
//! reports goes into the journal.

use crate::game::Game;
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId, Unit};
use sim::Timed;
use town::{Ctx, Report};
use world::social::deed;
use world::{beast, Belief, Evidence, Frame, Ref, Thing, Verb};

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

    /// The frame that the player killed the boar today.
    pub fn hunt_claim(&self) -> Frame {
        deed(Verb::Kill, self.player, Ref::Beast(beast::BOAR), Thing::None, self.hunt_place(), self.sim.now().day() as u32)
    }

    /// The opening hours of a store, as its board entry gives them.
    pub(crate) fn store_hours(&self, place: PlaceId) -> Option<(u8, u8)> {
        town::store_hours(self.sim.world(), &self.soc, place)
    }

    /// Writes what the town reported into the journal, now.
    pub(crate) fn write_town(&mut self, reports: &[Report]) {
        let told = self.speak_town(reports);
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
    pub(crate) fn town_step(&mut self, timed: &Timed, event: Option<EventId>) -> Option<(PersonId, Frame)> {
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
        self.sync_beasts();
    }

    /// `a` passes on news to `b`, as when two people talk; `talk` is the event of the talk.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn pass_on(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>) -> Option<Frame> {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let step = self.life.pass_on(a, b, talk, &mut cx);
        self.write_town(&step.reports);
        step.told
    }

    /// The player reads one entry: its claim goes into their mind and becomes a topic.
    pub fn read_note(&mut self, i: usize) {
        let now = self.sim.now();
        let Some(note) = self.board.notes.get_mut(i) else { return };
        note.read = true;
        let claim = note.claim;
        let words = note.text.clone();
        let author = note.author;
        let backers = note.backers.clone();
        let how = crate::known::How::Board;
        for who in author.into_iter().chain(backers) { self.hear_name(who, how, false); }
        if let Some(frame) = &claim { self.hear_claim(frame, how, false); }
        self.note_line(crate::lines::Thread::Board, crate::lines::Source::Read, author, words, claim);
        let about = claim.map_or("-".to_string(), |c| self.said(&c));
        let cause = self.journal.cause();
        let id = self.board.notes[i].id;
        let read = self.jot(Kind::Read, &format!("you entry:e{id} about:{about}"), &[cause, self.board_event(i)]);
        let Some(claim) = claim else { return };
        if self.soc.minds.holds(self.player, &claim).is_none() {
            let belief = Belief { claim, confidence: Unit::from_percent(70), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
            self.soc.minds.learn(self.player, belief);
            self.jot_learnt(self.player, &claim, &format!("from:board entry:e{id}"), &[read, self.board_event(i)]);
        }
    }
}
