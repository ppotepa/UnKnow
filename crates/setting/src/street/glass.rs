//! What the street is seen through: a view as large as the screen, moved by whole points over the pieces that are laid
//! under it. What moves is drawn over them in the light that falls there.

use super::piece::{Key, Piece, Shown};
use super::view::{each, Centre, Id, Ids, Measure, Points};
use solid::layer::P0;
use solid::{Palette, Sight, Styles, View, World, V3};
use std::collections::HashMap;
use std::sync::Arc;

/// How strong the wind is.
const WIND: f64 = 0.5;
/// So many lamps light somebody point by point, the others are one soft sum (`View::few`): as in the rooms.
const FEW: usize = 3;
/// So many points of the picture lie round the screen, so that edges and corners are whole.
const ROUND: i64 = 4;

/// The light that falls on what moves in a part of the street.
pub struct Shine {
    pub sight: Sight,
    pub palette: Option<Palette>,
    pub key: Key,
    pub version: u64,
    /// The points of the whole picture that it is good for, and the measure they are told in.
    pub points: Points,
    pub measure: Measure,
}
impl Shine {
    /// About how many bytes its maps take.
    pub fn bytes(&self) -> usize {
        let s = &self.sight;
        let lamps = s.lamps.iter().flat_map(|l| &l.maps);
        [&s.sun_map, &s.sky_map].into_iter().chain(lamps).map(|m| m.key.len() * 4).sum()
    }
}

/// The view with the pieces under it.
pub struct Glass {
    pub view: View,
    /// The first point of the whole picture that the view shows.
    pub first: [i64; 2],
    /// The pieces that lie there.
    pub laid: HashMap<Id, Arc<Piece>>,
    /// The light, once there is one.
    pub shine: Option<Box<Shine>>,
    /// Counts the pieces laid and let go, and the lights: the picture hangs on both.
    pub laying: u64,
    pub lights: u64,
    /// Those who moved in the last picture, and the numbers at its finer points: kept when laying a piece or another
    /// light has taken them out of the view before the next picture.
    held: Option<Arc<World>>,
    held_numbers: Vec<i32>,
}
impl Glass {
    /// An empty one.
    pub fn new(m: &Measure, styles: &Styles) -> Glass {
        let four = |v: usize| (v as i64 + 1 + 2 * ROUND + 6) / 4 * 4 - 1;
        let [w, h] = m.full();
        let mut view = View::new(0, 0);
        view.wind = WIND;
        view.few = Some(FEW);
        view.pane(&m.window([0, 0, four(w), four(h)]), m.full(), styles);
        Glass { view, first: [0; 2], laid: HashMap::new(), shine: None, laying: 0, lights: 0, held: None, held_numbers: Vec::new() }
    }
    /// Keeps those who move for the questions about the last picture: call it before anything that takes them out of
    /// the view.
    pub fn hold(&mut self) {
        if let (None, Some(movers)) = (&self.held, &self.view.sight.movers) {
            self.held_numbers.clone_from(&self.view.live.ids);
            self.held = Some(movers.clone());
        }
    }
    /// The next picture is drawn: what was kept is of no use any more.
    pub fn release(&mut self) {
        self.held = None;
    }
    /// Those who move in the last picture.
    pub fn moving(&self) -> Option<&World> {
        self.held.as_deref().or(self.view.sight.movers.as_deref())
    }
    /// The numbers at the finer points of the last picture.
    pub fn numbers(&self) -> &[i32] {
        if self.held.is_some() {
            &self.held_numbers
        } else {
            &self.view.live.ids
        }
    }
    /// Looks at a centre.
    pub fn aim(&mut self, m: &Measure, at: Centre) {
        let seen = m.seen(at);
        self.first = [0, 1].map(|n| (seen[n] - ROUND).div_euclid(4) * 4);
        self.view.aim(self.first);
    }
    /// Lays a piece, over the one that lay there.
    pub fn lay(&mut self, m: &Measure, piece: &Arc<Piece>) {
        self.view.lay(corner(m, piece.id), &piece.cut);
        self.laid.insert(piece.id, piece.clone());
        self.laying += 1;
    }
    /// Lets all pieces go but these.
    pub fn keep(&mut self, m: &Measure, ids: &Ids) {
        let on = |id: &Id| id[0] >= ids[0] && id[1] >= ids[1] && id[0] <= ids[2] && id[1] <= ids[3];
        if self.laid.keys().any(|id| !on(id)) {
            self.laid.retain(|id, _| on(id));
            self.view.lift(|at| on(&at.map(|v| v.div_euclid(m.side) as i32)));
            self.laying += 1;
        }
    }
    /// Another light falls on what moves.
    pub fn light(&mut self, shine: Box<Shine>) {
        self.view.shine(shine.sight.clone(), shine.palette.clone());
        self.shine = Some(shine);
        self.lights += 1;
    }
    /// The pieces that lie among these.
    pub fn among<'a>(&'a self, ids: Ids) -> impl Iterator<Item = &'a Arc<Piece>> + 'a {
        each(ids).filter_map(|id| self.laid.get(&id))
    }
    /// What stands still at a point of the whole picture.
    pub fn thing(&self, m: &Measure, [x, y]: [i64; 2]) -> Option<Shown> {
        let piece = self.laid.get(&[x.div_euclid(m.side) as i32, y.div_euclid(m.side) as i32])?;
        let at = piece.at[(y.rem_euclid(m.side) * m.side + x.rem_euclid(m.side)) as usize];
        piece.shown.get(usize::from(at)).copied()
    }
    /// The finer point of the view under a point of the screen whose first one is `corner`.
    pub fn finer(&self, m: &Measure, corner: [i64; 2], [x, y]: [i64; 2]) -> Option<(usize, usize)> {
        let of = |v: i64, first: i64| ((2 * v + 1) * m.fine as i64).div_euclid(2 * m.point) - first * m.fine as i64;
        let (x, y) = (usize::try_from(of(x + corner[0], self.first[0])).ok()?, usize::try_from(of(y + corner[1], self.first[1])).ok()?);
        (x < self.view.live.w && y < self.view.live.h).then_some((x, y))
    }
    /// The number among those who move of whoever is at a point of the screen.
    pub fn mover(&self, m: &Measure, corner: [i64; 2], at: [i64; 2]) -> Option<i32> {
        let (x, y) = self.finer(m, corner, at)?;
        let t = usize::try_from(self.numbers()[y * self.view.live.w + x] - P0).ok()?;
        let movers = self.moving()?;
        movers.lumps.iter().find(|l| t >= l.t0 && t < l.t1).map(|l| l.thing)
    }
    /// The place of the world at a point of the screen.
    pub fn place(&self, m: &Measure, corner: [i64; 2], at: [f64; 2]) -> Option<V3> {
        let (x, y) = self.finer(m, corner, at.map(|v| v.floor() as i64))?;
        let key = self.view.nearest(x, y)?;
        let on = |n: usize| ((at[n] + corner[n] as f64) / m.point as f64 - self.first[n] as f64) * m.fine as f64;
        Some(self.view.live.t.place(on(0), on(1), f64::from(key)))
    }
    /// The first point of the screen in the view, for a screen whose first one is `corner`.
    pub fn from(&self, m: &Measure, corner: [i64; 2]) -> [usize; 2] {
        [0, 1].map(|n| (corner[n] - self.first[n] * m.point).max(0) as usize)
    }
    /// About how many bytes it takes, its pieces not counted.
    pub fn bytes(&self) -> usize {
        self.view.bytes() + self.held_numbers.len() * 4 + self.shine.as_ref().map_or(0, |s| s.bytes())
    }
}
/// The first point of a piece.
pub fn corner(m: &Measure, id: Id) -> [i64; 2] {
    id.map(|v| i64::from(v) * m.side)
}
