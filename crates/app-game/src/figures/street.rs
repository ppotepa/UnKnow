//! A person in the world: which picture of them this frame shows, and how it is drawn on the ground.
//!
//! What is remembered of a person from frame to frame is kept by the drawing alone; the game does not know of it. The
//! ground they passed moves the legs, so that a foot stays where it stands; they turn by eighths; and from one thing they do
//! to another they pass over instead of jumping.

use super::{action_of, cached, carrying_of, is_kept, seed_of};
use crate::game::Game;
use art::people::{Action, Person};
use art::Cell;
use faces::{After, Moment, Pace, Stance};
use kernel::PersonId;
use present::canvas::Canvas;
use present::palette as pal;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// One figure to draw: who, the seed of their details, and how they stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Dress {
    pub who: Person,
    pub seed: u64,
    pub stance: Stance,
}

impl Dress {
    pub(super) fn key(&self, t: i32) -> String {
        format!("figure {} {t} {:?} {:?}", self.seed, self.stance, self.who)
    }
}

/// The way a body faces in eighths of a turn.
pub(crate) fn turn_of(f: sim::Facing) -> u8 {
    match f {
        sim::Facing::Down => 0,
        sim::Facing::Right => 2,
        sim::Facing::Up => 4,
        sim::Facing::Left => 6,
    }
}

/// Steps of the game that an eighth of a turn takes.
const TURN: u64 = 3;
/// Who was out of sight for more steps than this begins anew.
const GAP: u64 = 30;
/// New figures drawn in one frame, a few milliseconds each and more at a large tile. The others keep their last picture and
/// come first in the next one.
fn fresh(tile: i32) -> usize {
    if tile > 40 { 2 } else { 4 }
}

/// What a person does in this frame.
#[derive(Clone, Copy)]
pub(super) struct Sight {
    pub at: u64,
    pub feet: (i32, i32),
    pub tile: i32,
    pub turn: u8,
    pub indoors: bool,
    pub action: Action,
}

/// The way over from what a person did before.
#[derive(Clone, Copy)]
struct Over {
    was: Moment,
    began: u64,
    length: u64,
}

impl Over {
    /// How much of it is done, in sixteenths.
    fn share(&self, at: u64) -> u64 {
        (at - self.began) * 16 / self.length.max(1)
    }
}

/// What the drawing remembers of a person.
#[derive(Clone, Copy)]
pub(super) struct Track {
    last: Sight,
    turned: u64,
    since: u64,
    pace: Pace,
    /// 256ths of a tile.
    ground: u64,
    over: Option<Over>,
    shown: Option<(Dress, u64)>,
    /// The picture was not kept yet, so it had to be drawn or to wait.
    wanted: bool,
}

/// The ground between two places, in 256ths of a tile.
fn way(from: (i32, i32), to: (i32, i32), tile: i32) -> u64 {
    let of = |a: i32, b: i32| (i64::from(b - a) * 256 / i64::from(tile.max(1))).unsigned_abs();
    (of(from.0, to.0).pow(2) + of(from.1, to.1).pow(2)).isqrt()
}

impl Track {
    pub(super) fn new(who: &Person, seed: u64, now: Sight) -> Track {
        // The place gives the first step, so that a frame does not depend on when the person came into sight.
        let ground = way((0, 0), now.feet, now.tile) + seed * 97;
        Track { last: now, turned: now.at, since: now.at, pace: faces::pace(who, seed, now.action), ground, over: None, shown: None, wanted: false }
    }

    fn moment(&self, seed: u64, at: u64) -> Moment {
        let steps = match self.pace {
            Pace::Clock { after: After::Stay, .. } => at - self.since,
            // people are out of step with each other
            _ => at + seed * 37,
        };
        Moment { action: self.last.action, picture: self.pace.picture(steps, self.ground) }
    }

    /// Goes on to this frame, and tells how the person stands in it.
    pub(super) fn follow(&mut self, who: &Person, seed: u64, now: Sight) -> Stance {
        let passed = way(self.last.feet, now.feet, now.tile);
        let fresh = now.at < self.last.at || now.at - self.last.at > GAP || now.tile != self.last.tile || passed > 256;
        if fresh {
            *self = Track::new(who, seed, now);
        }
        let last = self.last;
        if now.action != last.action {
            let was = self.moment(seed, last.at);
            let length = faces::passing(who, seed, last.action, now.action);
            let running = self.over.map(|over| (over.was, over.share(last.at))).filter(|(_, share)| *share < 16);
            self.over = Some(match running {
                // back to what they were just leaving: the same way backward
                Some((old, share)) if old.action == now.action => Over { was, began: now.at.saturating_sub((16 - share) * length / 16), length },
                Some((old, share)) if share < 8 => Over { was: old, began: now.at, length },
                _ => Over { was, began: now.at, length },
            });
            self.pace = faces::pace(who, seed, now.action);
            self.since = now.at;
        }
        let mut turn = last.turn;
        if turn != now.turn && now.at >= self.turned + TURN {
            turn = if (now.turn + 8 - turn) % 8 <= 4 { (turn + 1) % 8 } else { (turn + 7) % 8 };
            self.turned = now.at;
        }
        if !fresh {
            self.ground += passed;
        }
        self.last = Sight { turn, ..now };
        self.over = self.over.filter(|over| over.share(now.at) < 16);
        let from = self.over.map(|over| (over.was, over.share(now.at) as u8));
        Stance { turn, indoors: now.indoors, now: self.moment(seed, now.at), from }
    }
}

/// What is remembered of the people in sight, and whose turn it is to be drawn anew in the present frame.
#[derive(Default)]
struct Folk {
    tracks: BTreeMap<u32, Track>,
    at: u64,
    turns: Vec<u32>,
    free: usize,
}

impl Folk {
    /// A new frame: the turns go to those who wanted a new picture in the last one, the longest waiting first.
    fn frame(&mut self, at: u64, tile: i32) {
        if self.at == at {
            return;
        }
        let mut waiting: Vec<(u64, u32)> = self.tracks.iter().filter(|(_, t)| t.wanted && t.last.at == self.at).map(|(&who, t)| (t.shown.map_or(0, |s| s.1), who)).collect();
        waiting.sort_unstable();
        self.turns = waiting.into_iter().take(fresh(tile)).map(|(_, who)| who).collect();
        self.free = fresh(tile) - self.turns.len();
        self.at = at;
    }
}

thread_local! {
    static FOLK: RefCell<Folk> = RefCell::new(Folk::default());
}

/// The figure of a person in the world in this frame, with the feet at world pixel `feet`.
pub(crate) fn dress(g: &Game, who: PersonId, facing: sim::Facing, moving: bool, feet: (i32, i32)) -> Dress {
    let action = action_of(g, who, moving);
    let (person, seed) = (clad(g, who, action), seed_of(who));
    let now = Sight { at: g.anim, feet, tile: g.tile, turn: turn_of(facing), indoors: g.room.is_some(), action };
    FOLK.with(|folk| {
        let mut folk = folk.borrow_mut();
        folk.frame(g.anim, g.tile);
        let Folk { tracks, turns, free, .. } = &mut *folk;
        let track = tracks.entry(who.0).or_insert_with(|| Track::new(&person, seed, now));
        let dress = Dress { who: person, seed, stance: track.follow(&person, seed, now) };
        track.wanted = !is_kept(&dress.key(g.tile));
        // Only the pose may wait: a change of what is worn or held shows at once.
        if let Some((old, _)) = track.shown.filter(|(old, _)| track.wanted && old.who == person && !turns.contains(&who.0)) {
            if *free == 0 {
                return old;
            }
            *free -= 1;
        }
        track.shown = Some((dress, g.anim));
        dress
    })
}

/// A person as they are, with what they carry.
fn clad(g: &Game, who: PersonId, action: Action) -> Person {
    Person { carrying: carrying_of(g, who) && !action.lying(), ..super::of(g, who) }
}

/// The figure of a person in one picture of an action, whatever the game says they do.
#[cfg(test)]
pub(crate) fn dress_for(g: &Game, who: PersonId, facing: sim::Facing, action: Action, picture: u16) -> Dress {
    let stance = Stance { indoors: g.room.is_some(), now: Moment { action, picture }, ..Stance::at(turn_of(facing), action) };
    Dress { who: clad(g, who, action), seed: seed_of(who), stance }
}

/// The pixel box (x, y, w, h) that a figure of tile size `t` with its feet at (x, y) can cover.
pub(crate) fn bounds(x: i32, y: i32, t: i32) -> (i32, i32, i32, i32) {
    let ((w, h), foot) = faces::room(t);
    (x - foot.0, y - foot.1, w, h)
}

/// Draws a figure with the middle of its feet at (x, y), in a world whose tiles are `t` pixels wide.
pub(crate) fn draw(c: &mut Canvas, x: i32, y: i32, t: i32, d: &Dress) {
    with_cell(d, t, |cell, foot| {
        let (left, top) = (x - foot.0, y - foot.1);
        if d.stance.now.action.lying() && d.stance.from.is_none() {
            shade(c, (left + cell.w / 2, top + cell.h / 2 + 1), (cell.w / 2 + 1, cell.h / 2 + 1));
        } else {
            shade(c, (x, y), ((18 * t / 64).min(cell.h * 2 / 9).max(2), (3 * t / 64).max(1)));
        }
        c.blit(left, top, cell.w as usize, &cell.px, |v| v != art::CLEAR);
    });
}

/// The ground under a body takes one step darker, whatever it is.
fn shade(c: &mut Canvas, (x, y): (i32, i32), (rx, ry): (i32, i32)) {
    for j in -ry..=ry {
        for i in -rx..=rx {
            if i * i * ry * ry + j * j * rx * rx <= rx * rx * ry * ry {
                if let Some(v) = c.at(x + i, y + j).map(pal::in_shadow) {
                    c.pixel(x + i, y + j, v);
                }
            }
        }
    }
}

/// Runs `f` on the cell of a figure drawn at tile size `t`, and on its foot in that cell: the same cell
/// `draw` blits, drawn once and kept.
pub(crate) fn with_cell<R>(d: &Dress, t: i32, f: impl FnOnce(&Cell, (i32, i32)) -> R) -> R {
    cached(d, t, |drawn| f(&drawn.cell, drawn.foot))
}

#[cfg(test)]
#[path = "street_tests.rs"]
mod tests;
