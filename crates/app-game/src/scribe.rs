//! Writing into the journal what the town reports and what people learn and
//! tell, with the causes each line names. Both the game and the headless
//! runner include this file, so a run without a window writes the same lines.

use crate::journal::Journal;
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId};
use know::claim::Claim;
use know::{Heard, Told};
use overmind::{claim_of, spell_claim};
use town::{Cause, Report, What};
use world::items::Item;
use world::{About, Feeling, Frame, Ref, Verb};

/// The chronicle's names: short names for people ("you" for the player),
/// `p3` for places, and the game's words for kinds, beasts, items and feelings.
pub struct LogNames<'a> {
    pub journal: &'a Journal,
}

impl world::Names for LogNames<'_> {
    fn person(&self, id: PersonId) -> String {
        self.journal.name(id)
    }
    fn place(&self, id: PlaceId) -> String {
        format!("p{}", id.0)
    }
    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }
    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }
    fn item(&self, i: u8) -> String {
        Item::ALL.get(i as usize).map_or("thing", |t| t.name()).to_string()
    }
    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().to_string()
    }
}

/// How a listener took a telling, in one word.
pub fn heard_word(h: Heard) -> &'static str {
    match h {
        Heard::New => "new",
        Heard::Known => "known",
        Heard::Doubted => "doubted",
        Heard::Refuted { .. } => "refuted",
    }
}

impl Journal {
    /// A frame in the operations' spelling, with the chronicle's names.
    pub fn said(&self, c: &Frame) -> String {
        self.said_claim(&claim_of(c))
    }

    /// A claim in the operations' spelling, with the chronicle's names.
    pub fn said_claim(&self, c: &Claim) -> String {
        spell_claim(c, &LogNames { journal: self })
    }

    /// Writes a batch of the town's reports, in order, at the journal's time.
    /// `trouble` says whether the town's trouble lasts now.
    pub fn write_reports(&mut self, list: &[Report], trouble: bool) {
        if !self.on {
            return;
        }
        for r in list {
            if let Some(id) = self.write_report(r, trouble) {
                self.marks.push((r.mark, id));
            }
        }
    }

    /// The event a cause names, when the chronicle knows it.
    fn resolve(&self, c: Cause, trouble: bool) -> Option<EventId> {
        match c {
            Cause::None => None,
            Cause::Event(id) => Some(id),
            Cause::Mark(m) => self.marks.binary_search_by_key(&m, |e| e.0).ok().map(|i| self.marks[i].1),
            Cause::Source(who, _) => self.source_claim(who, &c.claim()?),
            Cause::Claim(_) => self.claim_cause_claim(&c.claim()?, trouble),
            Cause::Snap => self.snap,
            Cause::Trouble => self.trouble.or(self.snap),
            Cause::Board(id) => self.entry_event(id),
            Cause::Talk(who) => self.talked(who),
        }
    }

    fn write_report(&mut self, r: &Report, trouble: bool) -> Option<EventId> {
        let causes = [self.resolve(r.because[0], trouble), self.resolve(r.because[1], trouble)];
        let n = |j: &Journal, p: PersonId| j.name(p);
        let names = LogNames { journal: self };
        // The claim a report is about and the fuller one it merged into, read once.
        let claim = r.claim();
        let whole = r.what.whole();
        let own = || claim.as_ref().expect("a report of this kind carries a claim");
        match &r.what {
            What::Learnt { who, how, .. } => self.learnt_claim(*who, own(), whole.as_ref(), how, r.place, &causes),
            What::Seen { who, new, .. } => {
                let took = own();
                let text = format!("{} {}{}", n(self, *who), self.said_claim(took), if *new { "" } else { " knew" });
                let id = self.push(Kind::Seen, r.place, &text, &causes);
                if *new {
                    self.set_source_claim(*who, took, id);
                }
                id
            }
            What::Tale { from, to, origin, words } => {
                let text = format!("TALE {} {} origin:{} {}", n(self, *from), n(self, *to), n(self, *origin), crate::journal::quoted(words));
                self.push(Kind::Op, r.place, &text, &causes)
            }
            What::Paper { from, to, told, .. } => self.tell_claim(*from, *to, own(), *told, None, r.place, causes),
            What::Told { from, to, told, .. } => self.tell_claim(*from, *to, own(), *told, whole.as_ref(), r.place, causes),
            What::Rumour { by, before, after, .. } => self.rumour_claim(own(), *by, *before, *after, causes[0]),
            What::Op { op, before, after } => {
                let text = format!("{} [{before}>{after}]", op.spell(&names));
                self.push(Kind::Op, r.place, &text, &causes)
            }
            What::Faded { who, .. } => {
                let now_word = whole.as_ref().map_or("-".to_string(), |f| self.said_claim(f));
                let text = format!("{} {now_word} was:{}", n(self, *who), self.said_claim(own()));
                let id = self.push(Kind::Faded, None, &text, &causes);
                if let Some(f) = &whole {
                    self.set_source_claim(*who, f, id);
                }
                id
            }
            What::Entry { id, section, author, backers, reward, text, .. } => {
                let about = claim.as_ref().map_or("-".to_string(), |c| self.said_claim(c));
                let by = author.map_or(String::new(), |a| format!(" by:{}", n(self, a)));
                let with = if backers.is_empty() { String::new() } else { format!(" with:{}", backers.iter().map(|&b| n(self, b)).collect::<Vec<_>>().join(",")) };
                let pay = if *reward > 0 { format!(" reward:{reward}") } else { String::new() };
                let line = format!("e{id} {} about:{about}{by}{with}{pay} says:{text}", section.word());
                let cause = if causes[0].is_none() && claim.is_none() { [self.snap, None] } else { causes };
                let event = self.push(Kind::Board, r.place, &line, &cause);
                if let Some(e) = event {
                    self.board.push((*id, e));
                }
                event
            }
            What::Down { id, why } => self.push(Kind::Board, r.place, &format!("down e{id} why:{why}"), &causes),
            What::Deed { who, text, .. } => {
                let id = self.push(Kind::Deed, r.place, &format!("{} {text}", n(self, *who)), &causes);
                if let (Some(c), Some(e)) = (&claim, id) {
                    self.deeds.push((*c.view(), e));
                    self.set_source_claim(*who, c, id);
                }
                id
            }
            What::Read { who, entries } => self.push(Kind::Read, r.place, &format!("{} entries:{entries}", n(self, *who)), &causes),
            What::Intent { who, intent, score, drive } => {
                let text = format!("{} {} score:{score} drive:{}", n(self, *who), intent.spell(&names), drive.word());
                self.push(Kind::Intent, r.place, &text, &causes)
            }
            What::Group(event) => self.push(Kind::Op, r.place, &event.to_string(), &causes),
            What::GroupTold { from, to, told, .. } => self.tell_claim(*from, *to, own(), *told, None, r.place, causes),
            What::Waited { who, with, waited, why } => {
                let text = format!("TALK_LEFT {} {} why:{} waited:{waited}", n(self, *who), n(self, *with), why.word());
                self.push(Kind::Op, r.place, &text, &causes)
            }
            What::Act(act) => {
                let text = act.spell(&names);
                let id = self.push(Kind::Op, r.place, &text, &causes);
                if let (town::Act::Avoid { who, place, .. }, Some(e)) = (act, id) {
                    self.avoids.push((*who, *place, e));
                }
                id
            }
        }
    }

    /// A person gained a belief; the event is noted as where they got it, and
    /// as where they got the fuller frame it merged into.
    pub fn learnt(&mut self, who: PersonId, claim: &Frame, whole: Option<Frame>, how: &str, place: Option<PlaceId>, causes: &[Option<EventId>]) -> Option<EventId> {
        self.learnt_claim(who, &claim_of(claim), whole.as_ref().map(claim_of).as_ref(), how, place, causes)
    }

    /// `learnt`, on claims.
    pub fn learnt_claim(&mut self, who: PersonId, claim: &Claim, whole: Option<&Claim>, how: &str, place: Option<PlaceId>, causes: &[Option<EventId>]) -> Option<EventId> {
        let text = format!("{} {} {how}", self.name(who), self.said_claim(claim));
        let id = self.push(Kind::Learnt, place, &text, causes);
        self.set_source_claim(who, claim, id);
        if let Some(w) = whole.filter(|w| *w != claim) {
            self.set_source_claim(who, w, id);
        }
        id
    }

    /// One person tells another a claim outside the player's talks; `told` is
    /// how the listener took it, `whole` the fuller frame it merged into.
    #[allow(clippy::too_many_arguments)]
    pub fn tell(&mut self, teller: PersonId, listener: PersonId, claim: &Frame, told: Told, whole: Option<Frame>, place: Option<PlaceId>, causes: [Option<EventId>; 2]) -> Option<EventId> {
        self.tell_claim(teller, listener, &claim_of(claim), told, whole.as_ref().map(claim_of).as_ref(), place, causes)
    }

    /// `tell`, on claims. What was said is kept as the frame the telling was written with.
    #[allow(clippy::too_many_arguments)]
    pub fn tell_claim(&mut self, teller: PersonId, listener: PersonId, claim: &Claim, told: Told, whole: Option<&Claim>, place: Option<PlaceId>, causes: [Option<EventId>; 2]) -> Option<EventId> {
        let said = self.spoken.iter().position(|s| s.0 == teller && s.1 == listener && s.2 == *claim.view()).map_or(String::new(), |i| crate::journal::quoted(&self.spoken.remove(i).3));
        let text = format!("{} {} tell plain {} heard:{}{said}", self.name(teller), self.name(listener), self.said_claim(claim), heard_word(told.heard));
        let source = causes[1].or_else(|| self.source_claim(teller, claim));
        let id = self.push(Kind::Move, place, &text, &[causes[0], source]);
        match told.heard {
            Heard::Refuted { liar } => {
                // `Told.contradicted` is a belief of `know`, which holds a frame: a door.
                let held = told.contradicted.map(|b| claim_of(&b.claim));
                self.refuted_claim(listener, claim, liar, held.as_ref(), place, id);
            }
            _ if told.new_belief => {
                let how = format!("from:{}{}", self.name(teller), if told.heard == Heard::Doubted { " doubted" } else { "" });
                self.learnt_claim(listener, claim, whole, &how, place, &[id]);
            }
            _ => {}
        }
        id
    }

    /// `who` found `claim` false, knowing `held`; `liar` is who they blame.
    #[allow(clippy::too_many_arguments)]
    pub fn refuted(&mut self, who: PersonId, claim: &Frame, liar: PersonId, held: Option<Frame>, place: Option<PlaceId>, cause: Option<EventId>) -> Option<EventId> {
        self.refuted_claim(who, &claim_of(claim), liar, held.as_ref().map(claim_of).as_ref(), place, cause)
    }

    /// `refuted`, on claims.
    #[allow(clippy::too_many_arguments)]
    pub fn refuted_claim(&mut self, who: PersonId, claim: &Claim, liar: PersonId, held: Option<&Claim>, place: Option<PlaceId>, cause: Option<EventId>) -> Option<EventId> {
        let held_word = held.map_or("-".to_string(), |h| self.said_claim(h));
        let text = format!("{} {} liar:{} held:{}", self.name(who), self.said_claim(claim), self.name(liar), held_word);
        let source = held.and_then(|h| self.source_claim(who, h));
        self.push(Kind::Refuted, place, &text, &[cause, source])
    }

    /// A claim's strength in the town's talk moved outside any decision.
    pub fn rumour(&mut self, claim: &Frame, by: i8, before: u8, after: u8, cause: Option<EventId>) -> Option<EventId> {
        self.rumour_claim(&claim_of(claim), by, before, after, cause)
    }

    /// `rumour`, on a claim.
    pub fn rumour_claim(&mut self, claim: &Claim, by: i8, before: u8, after: u8, cause: Option<EventId>) -> Option<EventId> {
        let text = format!("RUMOUR {} {by:+} [{before}>{after}]", self.said_claim(claim));
        self.push(Kind::Op, None, &text, &[cause])
    }

    /// The event that reported a deed of this run, if it was one, the whole
    /// of it or a blurred part.
    pub fn deed_event(&self, claim: &Frame) -> Option<EventId> {
        self.deed_event_claim(&claim_of(claim))
    }

    /// `deed_event`, on a claim. The deeds are stored as frames, so the claim is read by its view.
    pub fn deed_event_claim(&self, claim: &Claim) -> Option<EventId> {
        let f = claim.view();
        self.deeds.iter().rev().find(|(c, _)| c == f || c.covers(f)).map(|&(_, e)| e)
    }

    /// The event a claim on the board reports: the deed, the incident or the
    /// quarrel of this run, the trouble, whoever first learnt it, or this
    /// morning's snapshot for what the town has long said.
    pub fn claim_cause(&self, c: &Frame, trouble: bool) -> Option<EventId> {
        self.claim_cause_claim(&claim_of(c), trouble)
    }

    /// `claim_cause`, on a claim: the reads of the view (the feeling, who did it and to whom, a
    /// beast ruining the fields) stay here, in one of the files that name the frame.
    pub fn claim_cause_claim(&self, claim: &Claim, trouble: bool) -> Option<EventId> {
        if let Some(e) = self.deed_event_claim(claim) {
            return Some(e);
        }
        let c = claim.view();
        if let Some(&(_, e)) = self.incidents.iter().rev().find(|(i, _)| i == c) {
            return Some(e);
        }
        if let (Some(Feeling::Contempt), Some(who), Some(toward)) = (c.feeling(), c.doer(), c.done_to()) {
            if let Some(&(_, e)) = self.quarrels.iter().rev().find(|(q, _)| *q == (who, toward)) {
                return Some(e);
            }
        }
        if c.verb == Verb::Ruin && matches!(c.agent, Ref::Beast(_)) && self.trouble.is_some() && trouble {
            return self.trouble;
        }
        self.anyone_source_claim(claim).or(self.snap)
    }

    /// The event that put up a board entry, by its id.
    pub fn entry_event(&self, id: u32) -> Option<EventId> {
        self.board.binary_search_by_key(&id, |e| e.0).ok().map(|i| self.board[i].1)
    }

    /// The event of the player's latest line in a talk with a person, if this run has one.
    pub fn talked(&self, who: PersonId) -> Option<EventId> {
        self.talks.iter().rev().find(|t| t.0 == who).map(|t| t.1)
    }

    /// The event of the latest intent of a person to avoid a place.
    pub fn avoided(&self, who: PersonId, place: PlaceId) -> Option<EventId> {
        self.avoids.iter().rev().find(|a| a.0 == who && a.1 == place).map(|a| a.2)
    }
}
