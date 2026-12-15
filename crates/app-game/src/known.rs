//! What the player knows of the people of the town. The player is a newcomer:
//! a person is "a stranger" until the player has learnt their name, and a name
//! heard without a face stays a name. Each thing known (the face, the name,
//! the trade) keeps how and when it was learnt, for the book's people section.

use crate::game::Game;
use crate::reads;
use kernel::{Hash64, PersonId};
use know::claim::Claim;
use std::collections::BTreeMap;
use world::World;
#[cfg(test)]
use overmind::claim_of;
#[cfg(test)]
use world::Frame;

/// How near, in tiles, the player must be to take in a face.
const FACE_REACH: u32 = 3;
/// How near, in tiles, a person must be to a place of work to be seen at it.
const WORK_REACH: u32 = 4;
/// How near, in tiles, a person must stand for a telling to point them out.
const POINT_REACH: u32 = 6;

/// How something about a person was learnt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// With one's own eyes.
    Seen,
    /// By greeting them, and they gave it.
    Greeted,
    /// Told by a person, who may have pointed out who it is.
    Told(PersonId),
    /// Read on the notice board.
    Board,
    /// Overheard in someone's talk.
    Overheard,
}

impl How {
    /// The learning in a few words, for the book.
    pub fn words(self, names: &dyn Fn(PersonId) -> String) -> String {
        match self {
            How::Seen => "seen".to_string(),
            How::Greeted => "from a greeting".to_string(),
            How::Told(p) => format!("told by {}", names(p)),
            How::Board => "read on the board".to_string(),
            How::Overheard => "overheard".to_string(),
        }
    }
}

/// One thing known, with how and on what day it was learnt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fact {
    pub how: How,
    pub day: u32,
}

fn hash_fact(h: &mut Hash64, fact: Option<Fact>) {
    let Some(fact) = fact else { h.u8(0); return };
    match fact.how {
        How::Seen => { h.u8(1); }
        How::Greeted => { h.u8(2); }
        How::Told(who) => { h.u8(3).u32(who.0); }
        How::Board => { h.u8(4); }
        How::Overheard => { h.u8(5); }
    }
    h.u32(fact.day);
}

/// What the player knows of one person.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Acquaintance {
    /// The face has been met.
    pub face: Option<Fact>,
    /// The name has been learnt, with a face or without one.
    pub name: Option<Fact>,
    /// The trade, as seen at work, with the word for it.
    pub trade: Option<(Fact, String)>,
    /// The name is tied to the face: the person met is the person named.
    pub linked: bool,
}

/// Everyone the player knows something of.
#[derive(Clone, Default, Debug)]
pub struct Known {
    people: BTreeMap<PersonId, Acquaintance>,
}

impl Known {
    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.people.len() as u32);
        for (&who, a) in &self.people {
            h.u32(who.0).u8(u8::from(a.linked));
            hash_fact(h, a.face);
            hash_fact(h, a.name);
            hash_fact(h, a.trade.as_ref().map(|(fact, _)| *fact));
            if let Some((_, trade)) = &a.trade {
                h.u32(trade.len() as u32).bytes(trade.as_bytes());
            }
        }
    }

    /// What is known of one person, if anything.
    pub fn get(&self, who: PersonId) -> Option<&Acquaintance> {
        self.people.get(&who)
    }

    /// Everyone known of, in id order.
    pub fn listed(&self) -> impl Iterator<Item = (PersonId, &Acquaintance)> {
        self.people.iter().map(|(p, a)| (*p, a))
    }

    /// The name is known, whether or not the face is tied to it.
    pub fn named(&self, who: PersonId) -> bool {
        self.get(who).is_some_and(|a| a.name.is_some())
    }

    /// The person met in the flesh is known by name.
    pub fn recognised(&self, who: PersonId) -> bool {
        self.get(who).is_some_and(|a| a.linked)
    }

    /// The face is seen.
    pub fn met(&mut self, who: PersonId, day: u32) {
        let a = self.people.entry(who).or_default();
        a.face.get_or_insert(Fact { how: How::Seen, day });
    }

    /// A name is heard, with no face tied to it.
    pub fn hear_name(&mut self, who: PersonId, how: How, day: u32) {
        let a = self.people.entry(who).or_default();
        a.name.get_or_insert(Fact { how, day });
    }

    /// The name is learnt and tied to the face in front of the player.
    pub fn introduce(&mut self, who: PersonId, how: How, day: u32) {
        let a = self.people.entry(who).or_default();
        a.face.get_or_insert(Fact { how: How::Seen, day });
        a.name.get_or_insert(Fact { how, day });
        a.linked = true;
    }

    /// The trade is seen at work.
    pub fn trade_seen(&mut self, who: PersonId, word: &str, day: u32) {
        let a = self.people.entry(who).or_default();
        if a.trade.is_none() {
            a.trade = Some((Fact { how: How::Seen, day }, word.to_string()));
        }
    }

    /// What can be seen of a person without a name: their build, age, hair and
    /// colours, and their work once it was seen ("a grey-haired smith in purple").
    pub fn describe(&self, world: &World, who: PersonId) -> String {
        let trade = self.get(who).and_then(|a| a.trade.as_ref()).map(|(_, word)| word.as_str());
        match world.people.get(who.index()) {
            Some(p) => crate::looks::describe(p.look, p.age, trade),
            None => "a stranger".to_string(),
        }
    }

    /// The full name when the face is tied to it, else what can be seen.
    pub fn face_label(&self, world: &World, who: PersonId) -> String {
        match world.people.get(who.index()) {
            Some(p) if self.recognised(who) => p.name.clone(),
            _ => self.describe(world, who),
        }
    }

    /// The title of a person's menu: the name and trade when the name is tied to
    /// the face, else what can be seen.
    pub fn title(&self, world: &World, who: PersonId) -> String {
        let name = self.face_label(world, who);
        match self.get(who).and_then(|a| a.trade.as_ref()) {
            Some((_, trade)) if self.recognised(who) => format!("{name}, {trade}"),
            _ => name,
        }
    }

    /// The first name when the face is tied to it, else what can be seen.
    pub fn short_label(&self, world: &World, who: PersonId) -> String {
        let full = self.face_label(world, who);
        if self.recognised(who) { full.split(' ').next().unwrap_or(&full).to_string() } else { full }
    }
}

/// The people a frame is about.
#[cfg(test)]
pub fn persons_of(f: &Frame) -> Vec<PersonId> {
    crate::reads::persons_of(&claim_of(f))
}

impl Game {
    /// Learns faces within reach and trades seen at work. Speech and notices
    /// supply their own named references when heard or read.
    pub(crate) fn refresh_known(&mut self) {
        self.sync_known();
        if !self.observing { return; }
        let day = self.sim.now().day() as u32;
        let here = self.player_tile();
        for i in 0..self.player.index() {
            let who = PersonId(i as u32);
            if self.with_player(who) && self.tile_of(who).steps_to(here) <= FACE_REACH {
                self.known.met(who, day);
                self.see_trade(who, day);
            }
        }
    }

    /// Notes the trade of a person seen at work: in their workplace, or near its door.
    fn see_trade(&mut self, who: PersonId, day: u32) {
        let body = &self.sim.bodies()[who.index()];
        if body.activity != world::Activity::Work {
            return;
        }
        let person = self.sim.world().person(who);
        let at_work = match body.inside {
            Some(place) => place == person.work,
            None => self.sim.world().place(person.work).entry.steps_to(self.tile_of(who)) <= WORK_REACH,
        };
        if at_work {
            let word = if body.inside.is_some() && self.is_keeper(who) { "keeper".to_string() } else { person.trade.clone() };
            self.known.trade_seen(who, &word, day);
        }
    }

    /// The player hears or reads an explicit name. A telling that points out
    /// someone nearby also ties their face to the name.
    pub(crate) fn hear_name(&mut self, who: PersonId, how: How, point: bool) {
        if !self.observing || who.index() >= self.player.index() { return; }
        let day = self.sim.now().day() as u32;
        if point && self.with_player(who) && self.tile_of(who).steps_to(self.player_tile()) <= POINT_REACH {
            self.known.introduce(who, how, day);
        } else {
            self.known.hear_name(who, how, day);
        }
    }

    #[cfg(test)]
    pub(crate) fn hear_claim(&mut self, claim: &Frame, how: How, point: bool) {
        self.hear_of(&claim_of(claim), how, point);
    }

    /// `hear_claim` on a claim.
    pub(crate) fn hear_of(&mut self, claim: &Claim, how: How, point: bool) {
        for who in reads::persons_of(claim) {
            self.hear_name(who, how, point);
        }
    }

    /// Direct participants are addressed by pronouns in speech.
    #[cfg(test)]
    pub(crate) fn hear_spoken_claim(&mut self, claim: &Frame, speaker: PersonId, listener: PersonId, how: How, point: bool) {
        self.hear_spoken_of(&claim_of(claim), speaker, listener, how, point);
    }

    /// `hear_spoken_claim` on a claim.
    pub(crate) fn hear_spoken_of(&mut self, claim: &Claim, speaker: PersonId, listener: PersonId, how: How, point: bool) {
        for who in reads::persons_of(claim).into_iter().filter(|&p| p != speaker && p != listener) {
            self.hear_name(who, how, point);
        }
    }

    /// The player has greeted `who`. Someone who has never met the player and
    /// is wary of them keeps their name back; anyone else gives it.
    pub(crate) fn after_greeting(&mut self, who: PersonId) {
        let relation = self.soc.minds.relation(who, self.player);
        let wary = self.sim.tension(who).suspicion.0 >= kernel::Unit::from_percent(55).0 || relation.liking <= -20;
        let known_before = self.known.recognised(who);
        if (relation.familiarity > 3 || !wary) && !known_before {
            let day = self.sim.now().day() as u32;
            self.known.introduce(who, How::Greeted, day);
        } else if !known_before {
            self.known.met(who, self.sim.now().day() as u32);
            if let Some(c) = self.conv.as_mut() {
                c.said = "(They keep their name to themselves.)".to_string();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_without_a_face_is_not_recognised() {
        let mut k = Known::default();
        k.hear_name(PersonId(2), How::Overheard, 1);
        assert!(k.named(PersonId(2)) && !k.recognised(PersonId(2)));
        k.introduce(PersonId(2), How::Greeted, 2);
        assert!(k.recognised(PersonId(2)));
        assert_eq!(k.get(PersonId(2)).unwrap().name.unwrap().how, How::Overheard);
    }

    /// 40 claims, each naming a few people, some also wanted by one.
    fn forty() -> Vec<world::Frame> {
        use world::{Mode, Ref, Verb};
        (0..40u32)
            .map(|i| {
                let (a, b) = (PersonId(i % 7), PersonId((i * 3 + 1) % 9));
                let f = world::Frame::new(if i % 2 == 0 { Verb::Attack } else { Verb::Give }).agent(Ref::Person(a)).patient(Ref::Person(b));
                if i % 5 == 0 { f.mode(Mode::Wants(Ref::Person(PersonId(i % 11)))) } else { f }
            })
            .collect()
    }

    fn known_hash(g: &Game) -> u64 {
        let mut h = Hash64::new();
        g.known.hash_into(&mut h);
        h.finish()
    }

    #[test]
    fn hear_of_equals_hear_claim_over_40_claims() {
        let params = world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() };
        let (mut a, mut b) = (Game::new(&params, 32), Game::new(&params, 32));
        a.observing = true;
        b.observing = true;
        for (i, f) in forty().iter().enumerate() {
            let how = if i % 2 == 0 { How::Board } else { How::Overheard };
            let point = i % 3 == 0;
            a.hear_claim(f, how, point);
            b.hear_of(&claim_of(f), how, point);
            assert_eq!(known_hash(&a), known_hash(&b), "claim {i}");
            let (s, l) = (PersonId(i as u32 % 5), PersonId(i as u32 % 4 + 1));
            a.hear_spoken_claim(f, s, l, how, point);
            b.hear_spoken_of(&claim_of(f), s, l, how, point);
            assert_eq!(known_hash(&a), known_hash(&b), "spoken {i}");
        }
        assert!(a.known.listed().count() > 3);
    }

    #[test]
    fn the_frame_form_of_persons_of_equals_the_reader() {
        for f in forty() {
            assert_eq!(persons_of(&f), crate::reads::persons_of(&claim_of(&f)));
        }
    }
}
