//! What the last picture of the street answers beside `see` and `pick`: where things are on it, and what lies before what.
//! The still things are asked of the pieces that lie on the canvas, those who move of the view that drew them.

use super::piece::{Canvas, Shown};
use super::stand::What;
use super::view::Id;
use super::{Street, OURS};
use crate::frame::{level, nearer};
use crate::Pick;
use solid::layer::P0;
use solid::V3;
use std::collections::HashMap;

/// Whether a thing of the street is what was picked.
fn is(what: What, pick: &Pick) -> bool {
    match (what, pick) {
        (What::Tile(a), Pick::Tile(b)) => a == *b,
        (What::Thing(a), Pick::Thing(b)) => a == *b,
        (What::Door { place, opening }, Pick::Door { place: p, level: 0, opening: o }) => place == *p && opening == *o,
        _ => false,
    }
}
/// Whether a number among those who move is what was picked.
fn moves(canvas: &Canvas, thing: i32, pick: &Pick) -> bool {
    if thing < OURS {
        return u32::try_from(thing).is_ok_and(|id| *pick == Pick::Person(id));
    }
    Street::ours(canvas, thing).is_some_and(|w| is(w, pick))
}

impl Street {
    /// The points of the screen that show one of these, as runs.
    pub(super) fn runs_on(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        let Some((canvas, m, corner)) = self.last() else { return Vec::new() };
        // the triangles of those who move that are meant, and in each piece the numbers that are
        let movers = canvas.view.sight.movers.as_ref().map_or(&[][..], |w| &w.lumps);
        let meant = |thing: i32| picks.iter().any(|pick| moves(canvas, thing, pick));
        let spans: Vec<(i32, i32)> = movers.iter().filter(|l| meant(l.thing)).map(|l| (P0 + l.t0 as i32, P0 + l.t1 as i32)).collect();
        let wanted = |s: &Shown| picks.iter().any(|pick| is(s.0, pick));
        let numbers = |shown: &[Shown]| (0..shown.len()).filter(|n| wanted(&shown[*n])).map(|n| n as u16).collect::<Vec<_>>();
        let numbers: HashMap<Id, Vec<u16>> = canvas.laid.iter().map(|(id, p)| (*id, numbers(&p.shown))).filter(|(_, n)| !n.is_empty()).collect();
        let mut out = Vec::new();
        if spans.is_empty() && numbers.is_empty() {
            return out;
        }
        let ids = &canvas.view.live;
        for y in 0..m.h {
            let mut from: Option<usize> = None;
            for x in 0..=m.w {
                let on = x < m.w
                    && canvas.finer(m, corner, [x as i64, y as i64]).is_some_and(|(a, b)| {
                        let id = ids.ids[b * ids.w + a];
                        if id >= P0 {
                            return spans.iter().any(|(a, b)| id >= *a && id < *b);
                        }
                        let [px, py] = [(x as i64 + corner[0]).div_euclid(m.point), (y as i64 + corner[1]).div_euclid(m.point)];
                        let id = [px.div_euclid(m.side) as i32, py.div_euclid(m.side) as i32];
                        !numbers.is_empty() && numbers.get(&id).is_some_and(|n| n.contains(&canvas.laid[&id].at[(py.rem_euclid(m.side) * m.side + px.rem_euclid(m.side)) as usize]))
                    });
                match (on, from) {
                    (true, None) => from = Some(x),
                    (false, Some(a)) => {
                        out.push((y as u32, a as u32, x as u32 - 1));
                        from = None;
                    }
                    _ => {}
                }
            }
        }
        out
    }
    /// Where a place is on the screen, or would be beside it.
    pub(super) fn toward_on(&self, p: V3) -> Option<[f64; 2]> {
        let (_, m, corner) = self.last()?;
        let s = m.lens().see(p)?;
        Some([0, 1].map(|n| s[n] * m.point as f64 - corner[n] as f64))
    }
    /// The place at a height in the line of sight through a point of the screen, and how far over it is what is seen.
    pub(super) fn level_on(&self, at: [f64; 2], up: f64) -> Option<(V3, f64)> {
        let (canvas, m, corner) = self.last()?;
        let [x, y] = [0, 1].map(|n| (at[n] + corner[n] as f64) / m.point as f64);
        let place = level(&m.lens(), x, y, up)?;
        let on = at.map(|v| v.floor() as i64);
        let over = match canvas.place(m, corner, at) {
            Some(seen) if canvas.mover(m, corner, on).is_none() => match canvas.thing(m, [0, 1].map(|n| (on[n] + corner[n]).div_euclid(m.point))) {
                Some((_, false)) => seen[1] - up,
                _ => 0.0,
            },
            _ => f64::INFINITY,
        };
        Some((place, over))
    }
    /// Whether what a point of the screen shows stands nearer than an upright board at a place.
    pub(super) fn before_on(&self, at: [f64; 2], board: V3) -> bool {
        self.last().is_some_and(|(canvas, m, corner)| canvas.place(m, corner, at).is_some_and(|p| nearer(&m.lens(), p, board)))
    }
    /// The box round the solids that show this. A piece on the canvas may know of a newer change than the canvas, so it
    /// is asked first; the canvas knows also what stands hidden.
    pub(super) fn extent_on(&self, pick: &Pick) -> Option<[V3; 2]> {
        let (canvas, ..) = self.last()?;
        let shown = canvas.laid.values().filter(|p| p.shown.iter().any(|s| is(s.0, pick)));
        let lively = shown.max_by_key(|p| p.version).map_or(&canvas.lively, |p| &p.lively);
        let still = lively.whats.iter().zip(&lively.boxes).filter(|(w, _)| is(**w, pick)).map(|(_, b)| [b.lo, b.hi]);
        let movers = canvas.view.sight.movers.iter().flat_map(|w| &w.lumps).filter(|l| moves(canvas, l.thing, pick)).map(|l| [l.lo, l.hi]);
        still.chain(movers).filter(|b| b[0][0] <= b[1][0]).reduce(|a, b| [std::array::from_fn(|i| a[0][i].min(b[0][i])), std::array::from_fn(|i| a[1][i].max(b[1][i]))])
    }
}
