//! People drawn by the `faces` crate: the figure in the world (`street`), and the portraits on the card, on the You page,
//! on the board and in the chat.
//!
//! What a person looks like is their `signature`; a change of it shows at once in every picture. Pictures are kept in a
//! store of its own (`cached`): one figure is drawn once for a description, a stance and a size.

mod signature;
mod street;

pub(crate) use signature::of;
#[cfg(test)]
pub(crate) use signature::person_of;
#[cfg(test)]
pub(crate) use street::dress_for;
pub(crate) use street::{bounds, draw, dress, with_cell, Dress};

use art::people::{Action, Bearing, Mood, Person};
use art::Cell;
use faces::{Drawn, Mode, Motion, Shot};
use kernel::PersonId;
use pane::model::Portrait;
use std::cell::RefCell;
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

/// How many pictures the cache keeps before it drops the older half: a person who stands goes through some eighty.
const CACHE_LIMIT: usize = 8192;

thread_local! {
    /// The drawn figures and portraits, kept by the drawing alone: the game does not know of them.
    static CACHE: RefCell<Store> = RefCell::new(Store::default());
}

/// The drawn pictures by their key text, each with the age of its last use, and how many draws made them.
#[derive(Default)]
struct Store {
    cells: std::collections::BTreeMap<String, (u64, Drawn)>,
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

/// Runs `f` on a figure at tile size `t`, drawn once and kept.
fn cached<R>(d: &Dress, t: i32, f: impl FnOnce(&Drawn) -> R) -> R {
    kept(d.key(t), || faces::figure(&d.who, d.seed, &d.stance, t), f)
}

fn is_kept(text: &str) -> bool {
    CACHE.with(|c| c.borrow().cells.contains_key(text))
}

/// Runs `f` on the picture kept under `text`, drawn with `draw` when it is not there.
fn kept<R>(text: String, draw: impl FnOnce() -> Drawn, f: impl FnOnce(&Drawn) -> R) -> R {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.next += 1;
        let age = c.next;
        if !c.cells.contains_key(&text) {
            if c.cells.len() >= CACHE_LIMIT {
                crate::view::sprites::evict_half(&mut c.cells);
            }
            let cell = draw();
            c.draws += 1;
            c.cells.insert(text.clone(), (age, cell));
        }
        c.cells.get_mut(&text).expect("the picture was just kept").0 = age;
        f(&c.cells[&text].1)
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
    let text = format!("{mode:?} {shot:?} {seed} {w}x{h} {motion:?} {who:?}");
    let draw = || {
        let mut cell = Cell::new(w, h);
        cell.px = faces::portrait(mode, &who, seed, shot, w, h, motion);
        Drawn { cell, foot: (0, 0) }
    };
    kept(text, draw, |drawn| Portrait { w, px: drawn.cell.px.clone(), clear: art::CLEAR })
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

/// Writes the player's street and card without and with a knife in hand, as BMP files, to the folder
/// named by the environment variable `PICS` (`cargo test -p app-game --release knife_pictures -- --ignored`).
#[cfg(test)]
#[test]
#[ignore]
fn knife_pictures() {
    let dir = std::env::var("PICS").expect("PICS names the folder");
    let mut g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    for (w, h) in [(960usize, 540usize), (640, 480)] {
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w as i32, h as i32).unwrap();
        use world::items::Item;
        for (name, item) in [("bare", None), ("knife", Some(Item::Knife)), ("jerkin", Some(Item::Jerkin))] {
            let goods = &mut g.soc.goods[g.player.index()];
            (goods.wielded, goods.worn) = match item {
                Some(Item::Jerkin) => (Some(Item::Knife), item),
                _ => (item, None),
            };
            let mut frame = platform::Frame::new(w, h);
            present::palette::apply(&present::palette::PALETTES[0], &mut frame);
            crate::view::frame(&mut frame, &mut g);
            std::fs::write(format!("{dir}/player-{name}-{w}x{h}.bmp"), crate::shot::bmp(&frame)).unwrap();
            // The card's picture of the player, four times the size, on its own.
            let card = card(g.portraits, &of(&g, g.player), seed_of(g.player), Motion::default());
            let mut small = platform::Frame::new(CARD.0 as usize * 4, CARD.1 as usize * 4);
            present::palette::apply(&present::palette::PALETTES[0], &mut small);
            for (i, &p) in card.px.iter().enumerate() {
                let (x, y) = (i as i32 % CARD.0, i as i32 / CARD.0);
                present::Canvas::new(&mut small).fill(x * 4, y * 4, 4, 4, p);
            }
            std::fs::write(format!("{dir}/card-{name}-{w}x{h}.bmp"), crate::shot::bmp(&small)).unwrap();
        }
    }
}
