//! What the player knows of the people of the town. The player is a newcomer:
//! a person is "a stranger" until the player has learnt their name, and a name
//! heard without a face stays a name. Each thing known (the face, the name,
//! the trade) keeps how and when it was learnt, for the book's people section.

use crate::game::Game;
use kernel::PersonId;
use std::collections::BTreeMap;
use world::{Frame, Mode, Ref, World};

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

    /// What can be seen of a person without a name: their work, or nothing.
    pub fn describe(&self, who: PersonId) -> String {
        match self.get(who).and_then(|a| a.trade.as_ref()) {
            Some((_, word)) => format!("a {word}"),
            None => "a stranger".to_string(),
        }
    }

    /// The full name when the face is tied to it, else what can be seen.
    pub fn face_label(&self, world: &World, who: PersonId) -> String {
        match world.people.get(who.index()) {
            Some(p) if self.recognised(who) => p.name.clone(),
            _ => self.describe(who),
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
pub fn persons_of(f: &Frame) -> Vec<PersonId> {
    let mut refs = vec![f.agent, f.patient];
    if let Mode::Wants(r) = f.mode {
        refs.push(r);
    }
    refs.into_iter().filter_map(|r| if let Ref::Person(p) = r { Some(p) } else { None }).collect()
}

/// True when `word` stands in `text` as a word of its own.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic()).any(|w| w == word)
}

impl Game {
    /// Brings what the player knows up to date with what they see and hold:
    /// faces within reach, trades seen at work, names in the beliefs they were
    /// told, and every name on the board while it is read. Cheap; called each frame.
    pub(crate) fn refresh_known(&mut self) {
        let day = self.sim.now().day() as u32;
        let here = self.player_tile();
        for i in 0..self.player.index() {
            let who = PersonId(i as u32);
            if self.with_player(who) && self.tile_of(who).steps_to(here) <= FACE_REACH {
                self.known.met(who, day);
                self.see_trade(who, day);
            }
        }
        let told: Vec<(PersonId, How)> = self
            .soc
            .minds
            .beliefs(self.player)
            .iter()
            .filter(|b| matches!(b.evidence, world::Evidence::Told | world::Evidence::Hearsay))
            .flat_map(|b| persons_of(&b.claim).into_iter().map(move |p| (p, b.teller.map_or(How::Board, How::Told))))
            .filter(|(p, _)| p.index() < self.player.index())
            .collect();
        for (p, how) in told {
            self.known.hear_name(p, how, day);
        }
        if self.reading.is_some() {
            let texts: Vec<String> = self.board.notes.iter().map(|n| n.text.clone()).collect();
            for text in texts {
                self.hear_text(&text, How::Board, false);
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

    /// The player hears or reads `text`: each name in it becomes a name known.
    /// When `point` is set, the text is a telling that points out those who
    /// stand in sight, and their faces are tied to the names.
    pub(crate) fn hear_text(&mut self, text: &str, how: How, point: bool) {
        let day = self.sim.now().day() as u32;
        let here = self.player_tile();
        let world = self.sim.world();
        let firsts: Vec<&str> = world.people.iter().map(|p| p.name.split(' ').next().unwrap_or("")).collect();
        let mut found = Vec::new();
        for (i, p) in world.people.iter().enumerate() {
            let first = firsts[i];
            let unique = firsts.iter().filter(|f| **f == first).count() == 1;
            if has_word(text, first) && (unique || text.contains(&p.name)) {
                found.push(PersonId(i as u32));
            }
        }
        for who in found {
            if point && self.with_player(who) && self.tile_of(who).steps_to(here) <= POINT_REACH {
                self.known.introduce(who, how, day);
            } else {
                self.known.hear_name(who, how, day);
            }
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

    #[test]
    fn words_match_whole_words_only() {
        assert!(has_word("Edda said hello.", "Edda"));
        assert!(!has_word("Eddard said hello.", "Edda"));
    }
}
