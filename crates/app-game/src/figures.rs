//! People drawn by the `faces` crate: the figures in the world (`folk`), and the portraits on the card, on the You page,
//! on the board and in the chat.
//!
//! What a person looks like is their `signature`; a change of it shows at once in every picture. Portraits are kept in a
//! store of their own (`kept`): one is drawn once for a description and a size.

mod folk;
mod signature;

pub(crate) use signature::of;
#[cfg(test)]
pub(crate) use signature::person_of;
pub(crate) use folk::Folk;

use art::people::{Action, Bearing, Mood, Person};
use art::Cell;
use faces::{Drawn, Mode, Motion, Shot};
use kernel::PersonId;
use pane::model::Portrait;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::mem::discriminant;
use world::Expression;

/// The art crate's expression for a face of the game: a content face smiles, a worried one shows
/// surprise (brows up, mouth open), an angry one frowns, and a wary one is wary.
pub(crate) fn mood_of(e: Expression) -> Mood {
    match e {
        Expression::Content => Mood::Smile,
        Expression::Neutral => Mood::Neutral,
        Expression::Worried => Mood::Surprise,
        Expression::Angry => Mood::Frown,
        Expression::Wary => Mood::Wary,
    }
}

/// What a person does with their body now, from the game's own state (6G1): the walk or run of a
/// body that moves, a word spoken or heard (the hearing's talks, the open conversation), the swing of
/// the axe after a felling, the trade's work at the place of work; everything else stands. `moving`
/// is whether the person walks in this frame.
pub(crate) fn action_of(g: &crate::game::Game, who: PersonId, moving: bool) -> Action {
    // A body with no health lies dead; one nearly spent stands dazed (6G4).
    let health = g.soc.health[who.index()];
    if health == 0 {
        return Action::Death;
    }
    if moving {
        return if who == g.player && g.running { Action::Run } else { Action::Walk };
    }
    if who == g.player {
        let blow = g.struck.filter(|&(_, _, at)| g.anim >= at).map(|(_, b, at)| (b, g.anim - at));
        // The swing first; a beast that gored the player throws them back after it.
        return if blow.is_some_and(|(_, since)| since < SWING) {
            Action::Attack
        } else if blow.is_some_and(|(b, since)| since < BLOW && matches!(b, overmind::Blow::Wounded(_))) {
            // Armour worn braces against the gore (defend); bare, the body is thrown back (hit).
            if g.soc.goods[who.index()].worn.is_some_and(|a| a.effect().guard > 0) { Action::Defend } else { Action::Hit }
        } else if health <= STUNNED_BELOW {
            Action::Stunned
        } else if g.anim < g.swing_until {
            Action::Chop
        } else if g.conv.is_some() {
            Action::Listen
        } else {
            Action::Idle
        };
    }
    if g.conv.as_ref().is_some_and(|c| c.who == who) {
        return Action::Talk;
    }
    let mut action = None;
    for (_, t) in g.visible_talks() {
        if t.speaker == who {
            action = Some(Action::Talk);
            break;
        }
        if t.other == who {
            action = Some(Action::Listen);
        }
    }
    action.unwrap_or_else(|| {
        if health <= STUNNED_BELOW {
            return Action::Stunned;
        }
        let body = &g.sim.bodies()[who.index()];
        match body.activity {
            world::Activity::Work => work_action(&g.sim.world().person(who).trade),
            world::Activity::Sleep => Action::Sleep,
            _ => Action::Idle,
        }
    })
}

/// Frames of the player's swing at a beast, and of the whole blow with what it did (the hit taken after it).
const SWING: u64 = 14;
const BLOW: u64 = 40;

/// A standing body with this much health or less is dazed.
const STUNNED_BELOW: u8 = 8;

/// The motion of a trade at its work: the smith's and cooper's hammer, the carpenter's saw, the tailor's and weaver's
/// needle, the farmer's hoe, the hands at the board of the rest of the trades that make or keep; none for those who only watch.
pub(crate) fn work_action(trade: &str) -> Action {
    match trade {
        "smith" | "cooper" => Action::Hammer,
        "carpenter" => Action::Saw,
        "tailor" | "weaver" => Action::Sew,
        "farmer" => Action::Dig,
        "newcomer" | "warden" | "acolyte" => Action::Idle,
        _ => Action::Tend,
    }
}

/// Whether a person carries a load on the back: wood, planks, grain or flour.
pub(crate) fn carrying_of(g: &crate::game::Game, who: PersonId) -> bool {
    use world::things::Kind;
    g.life.living().is_some_and(|l| l.things.held_by(who).into_iter().any(|id| l.things.get(id).is_some_and(|t| matches!(t.kind, Kind::Wood | Kind::Plank | Kind::Grain | Kind::Flour))))
}

/// The seed a person's small details are drawn from.
pub(crate) fn seed_of(who: PersonId) -> u64 {
    who.0 as u64 + 1
}

/// How many pictures the cache keeps before it drops the older half: a face that blinks and speaks goes through some.
const CACHE_LIMIT: usize = 8192;

thread_local! {
    /// The drawn portraits, kept by the drawing alone: the game does not know of them.
    static CACHE: RefCell<Store> = RefCell::new(Store::default());
}

/// What one portrait is drawn from. Made and compared without allocating: it is asked for every frame.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    mode: Mode,
    shot: Shot,
    seed: u64,
    w: i32,
    h: i32,
    motion: Motion,
    who: Person,
}

/// The fields that most often differ; equal keys agree in them, and `Eq` compares all.
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let (who, motion) = (&self.who, &self.motion);
        (self.seed, self.w, self.h, motion.lids, motion.gaze, motion.nod).hash(state);
        (discriminant(&motion.mouth), discriminant(&who.mood), discriminant(&who.held)).hash(state);
        (who.skin, who.hair, who.cloth, who.years).hash(state);
    }
}

/// The drawn pictures by their keys, each with the age of its last use, and how many draws made them.
#[derive(Default)]
struct Store {
    cells: HashMap<Key, (u64, Drawn)>,
    next: u64,
    draws: usize,
}

impl Store {
    #[cfg(test)] fn len(&self) -> usize {
        self.cells.len()
    }

    #[cfg(test)]
    fn draws(&self) -> usize {
        self.draws
    }
}

/// Drops the older half of a cache by the age of its last use, so that what is in use stays.
pub(crate) fn evict_half<K: Ord, V>(cells: &mut std::collections::BTreeMap<K, (u64, V)>) {
    let mut ages: Vec<u64> = cells.values().map(|v| v.0).collect();
    ages.sort_unstable();
    let cut = ages[ages.len() / 2];
    cells.retain(|_, v| v.0 >= cut);
}

/// Runs `f` on the picture kept under `key`, drawn with `draw` when it is not there.
fn kept<R>(key: Key, draw: impl FnOnce() -> Drawn, f: impl FnOnce(&Drawn) -> R) -> R {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.next += 1;
        let age = c.next;
        if let Some(found) = c.cells.get_mut(&key) {
            found.0 = age;
            return f(&found.1);
        }
        if c.cells.len() >= CACHE_LIMIT {
            // Drop the older half by the age of the last use, so that what is in use stays.
            let mut ages: Vec<u64> = c.cells.values().map(|v| v.0).collect();
            ages.sort_unstable();
            let cut = ages[ages.len() / 2];
            c.cells.retain(|_, v| v.0 >= cut);
        }
        let cell = draw();
        c.draws += 1;
        f(&c.cells.entry(key).or_insert((age, cell)).1)
    })
}

/// How many cells the cache holds and how many draws made them, for tests.
#[cfg(test)]
pub(crate) fn cache_state() -> (usize, usize) {
    CACHE.with(|c| (c.borrow().len(), c.borrow().draws()))
}

/// The size of the card's picture.
pub(crate) const CARD: (i32, i32) = (42, 60);

/// A portrait of the `faces` crate, drawn once for a look and a size. What a portrait does not show (a load
/// carried, the feet, the bearing) is left out of its key.
fn portrait(mode: Mode, who: &Person, seed: u64, shot: Shot, w: i32, h: i32, motion: Motion) -> Portrait {
    let who = Person { carrying: false, barefoot: false, bearing: Bearing::Plain, ..*who };
    let key = Key { mode, shot, seed, w, h, motion, who };
    let draw = || {
        let mut cell = Cell::new(w, h);
        cell.px = faces::portrait(mode, &who, seed, shot, w, h, motion);
        Drawn { cell, foot: (0, 0) }
    };
    kept(key, draw, |drawn| Portrait { w, px: drawn.cell.px.clone(), clear: art::CLEAR })
}

/// What a person's face does in this frame: it blinks and looks aside, the mouth follows the words of the newest line
/// they said while it lasts, and the eyes of one who sleeps or lies dead are shut.
pub(crate) fn motion_of(g: &crate::game::Game, who: PersonId) -> Motion {
    let asleep = who != g.player && g.sim.bodies()[who.index()].activity == world::Activity::Sleep;
    if asleep || g.soc.health[who.index()] == 0 {
        return Motion { lids: 2, ..Motion::default() };
    }
    g.side.with_voice(who, |said| Motion::at(seed_of(who), g.anim, said))
}

/// The card's picture of a person: head and shoulders with what they wear and hold and what their face shows.
pub(crate) fn card(mode: Mode, who: &Person, seed: u64, motion: Motion) -> Portrait {
    portrait(mode, who, seed, Shot::Bust, CARD.0, CARD.1, motion)
}

/// The face of a person, `side` pixels square: 10 in the chat, larger on the notice board. It keeps still.
pub(crate) fn chip(mode: Mode, who: &Person, seed: u64, side: i32) -> Portrait {
    portrait(mode, who, seed, Shot::Face, side, side, Motion::default())
}

/// The bust of a person, `size` pixels square (48, 72, 96).
pub(crate) fn bust(mode: Mode, who: &Person, seed: u64, size: i32, motion: Motion) -> Portrait {
    portrait(mode, who, seed, Shot::Bust, size, size, motion)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod key_tests {
    use super::*;

    #[test]
    fn a_portrait_asked_again_is_not_drawn_again_and_another_look_is() {
        let who = Person::from_seed(3);
        let draw = |who: &Person| (chip(Mode::Flat, who, 3, 10), cache_state().1);
        let (first, one) = draw(&who);
        assert_eq!(draw(&who), (first, one));
        // A field the hash leaves out still tells two looks apart.
        assert_eq!(draw(&Person { nose: (who.nose + 1) % 4, ..who }).1, one + 1);
    }
}
