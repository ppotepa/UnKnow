//! A finished piece of the street's still picture, and the canvas it is laid on: a view a little larger than the screen,
//! over which what moves is drawn.

use super::build::Lively;
use super::reach::shown_on;
use super::stand::What;
use super::view::{each, holds, Id, Measure, Points};
use crate::Season;
use solid::layer::P0;
use solid::{Cutting, Palette, Sight, Styles, View, Weather, World, V3};
use std::collections::HashMap;
use std::sync::Arc;

/// How strong the wind is.
const WIND: f64 = 0.5;

/// The light that a piece is drawn for: a quarter of an hour, the weather and the season.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub quarter: i64,
    pub weather: Weather,
    pub season: Season,
}
impl Key {
    /// The hour it stands for.
    pub fn hour(&self) -> f64 {
        self.quarter as f64 / 4.0
    }
    /// What the renderer takes of it.
    pub fn light(&self) -> solid::Moment {
        solid::Moment { hour: self.hour(), weather: self.weather, haze: 1.0 }
    }
}

/// What a point of a piece shows: the thing, and whether it is walked over.
pub type Shown = (What, bool);

/// A finished piece.
pub struct Piece {
    pub id: Id,
    pub key: Key,
    /// How much of what changed in the street it knows of.
    pub version: u64,
    pub cut: Cutting,
    /// What stands in it, and for each point a number in this list; past its end for the bare ground.
    pub shown: Vec<Shown>,
    pub at: Vec<u16>,
    /// What is missing in it, since it is drawn with the people: a canvas without them must not show this piece.
    pub without: Vec<What>,
    /// The things of the world it was cut from, with their boxes.
    pub lively: Arc<Lively>,
}
impl Piece {
    /// A piece cut out of the picture of a world; `ground`: the ground it shows.
    pub fn of(id: Id, key: Key, version: u64, cut: Cutting, ground: [f64; 4], world: &World, lively: &Arc<Lively>) -> Piece {
        let without = lively.live.iter().filter(|(_, b)| shown_on(&ground, b)).map(|(w, _)| *w).collect();
        let (mut shown, mut at) = (Vec::new(), Vec::with_capacity(cut.lumps.len()));
        let mut known: HashMap<i32, u16> = HashMap::new();
        for lump in &cut.lumps {
            at.push(*known.entry(*lump).or_insert_with(|| {
                let lump = usize::try_from(*lump).ok().map(|n| &world.lumps[n]);
                let what = lump.and_then(|l| Some((*lively.whats.get(usize::try_from(l.thing).ok()?)?, l.ground)));
                what.map_or(u16::MAX, |w| {
                    shown.push(w);
                    (shown.len() - 1) as u16
                })
            }));
        }
        Piece { id, key, version, cut, shown, at, without, lively: lively.clone() }
    }
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        self.cut.bytes() + self.at.len() * 2
    }
}

/// The pieces laid together, with what moves over them.
pub struct Canvas {
    pub view: View,
    /// The points of the whole picture it covers.
    pub points: Points,
    /// The light that falls on what moves.
    pub key: Key,
    pub version: u64,
    pub lively: Arc<Lively>,
    /// The pieces that lie on it.
    pub laid: HashMap<Id, Arc<Piece>>,
}
/// What a canvas is made with beside its pieces.
pub struct Ground<'a> {
    pub measure: &'a Measure,
    pub styles: &'a Styles,
    pub palette: Option<Palette>,
    pub sight: Sight,
    pub threads: usize,
}
impl Canvas {
    /// An empty canvas; `view` is used again.
    pub fn new(mut view: View, points: Points, key: Key, version: u64, lively: Arc<Lively>, ground: Ground) -> Canvas {
        let (m, live) = (ground.measure, ground.measure.window(points));
        let still = solid::Window { fine: 1, ..live.clone() };
        view.threads(ground.threads).wind = WIND;
        view.backdrop([&still, &live], m.full(), ground.styles, ground.palette, ground.sight);
        Canvas { view, points, key, version, lively, laid: HashMap::new() }
    }
    /// Lays a piece, over the one that lay there.
    pub fn lay(&mut self, m: &Measure, piece: &Arc<Piece>) {
        let [x, y, ..] = m.points([piece.id[0], piece.id[1], piece.id[0], piece.id[1]]);
        self.view.paste([x - self.points[0], y - self.points[1]], &piece.cut);
        self.laid.insert(piece.id, piece.clone());
    }
    /// Whether all that is missing in a piece is drawn on this canvas.
    pub fn suits(&self, piece: &Piece) -> bool {
        piece.without.iter().all(|w| self.lively.live.iter().any(|(l, _)| l == w))
    }
    /// The pieces that it has room for.
    pub fn room(&self, m: &Measure) -> impl Iterator<Item = Id> {
        each(m.pieces(self.points))
    }
    /// Whether it covers these points.
    pub fn covers(&self, points: &Points) -> bool {
        holds(&self.points, points)
    }
    /// What stands still at a point of the whole picture.
    pub fn thing(&self, m: &Measure, [x, y]: [i64; 2]) -> Option<Shown> {
        let piece = self.laid.get(&[x.div_euclid(m.side) as i32, y.div_euclid(m.side) as i32])?;
        let at = piece.at[(y.rem_euclid(m.side) * m.side + x.rem_euclid(m.side)) as usize];
        piece.shown.get(usize::from(at)).copied()
    }
    /// The finer point of the live layer under a point of the screen whose first one is `corner`.
    pub fn finer(&self, m: &Measure, corner: [i64; 2], [x, y]: [i64; 2]) -> Option<(usize, usize)> {
        let of = |v: i64, first: i64| ((2 * v + 1) * m.fine as i64).div_euclid(2 * m.point) - first * m.fine as i64;
        let (x, y) = (usize::try_from(of(x + corner[0], self.points[0])).ok()?, usize::try_from(of(y + corner[1], self.points[1])).ok()?);
        (x < self.view.live.w && y < self.view.live.h).then_some((x, y))
    }
    /// The number among those who move of whoever is at a point of the screen.
    pub fn mover(&self, m: &Measure, corner: [i64; 2], at: [i64; 2]) -> Option<i32> {
        let (x, y) = self.finer(m, corner, at)?;
        let t = usize::try_from(self.view.live.ids[y * self.view.live.w + x] - P0).ok()?;
        let movers = self.view.sight.movers.as_ref()?;
        movers.lumps.iter().find(|l| t >= l.t0 && t < l.t1).map(|l| l.thing)
    }
    /// The place of the world at a point of the screen.
    pub fn place(&self, m: &Measure, corner: [i64; 2], at: [f64; 2]) -> Option<V3> {
        let l = &self.view.live;
        let (x, y) = self.finer(m, corner, at.map(|v| v.floor() as i64))?;
        let key = l.key[y * l.w + x];
        let on = |v: f64, corner: i64, first: i64| ((v + corner as f64) / m.point as f64 - first as f64) * m.fine as f64;
        (key > -1e8).then(|| l.t.place(on(at[0], corner[0], self.points[0]), on(at[1], corner[1], self.points[1]), f64::from(key)))
    }
    /// About how many bytes it takes; its pieces and the maps, which the world it was made from shares, not counted.
    pub fn bytes(&self) -> usize {
        self.view.bytes()[0]
    }
}
