//! The street as a scene of the setting: what the game says of it, its picture, and what a point of the picture shows.

use super::glass::{corner, Glass};
use super::maker::{Answer, Wish};
use super::stand::What;
use super::view::{each, holds, meet, wider, Id, Measure};
use super::{is, land, Street, DOOR, OPEN, OURS, THING};
use crate::{Lies, Lying, Moment, Part, Pick, Scene, Spot, Work};
use solid::layer::P0;
use solid::{Marks, World, V3};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

impl Scene for Street {
    fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        let measure = (w * h > 0).then(|| Measure::of(land::tile_m(&self.town), &self.styles.still, w, h));
        if measure == self.measure {
            return;
        }
        (self.measure, self.asked, self.round) = (measure, None, [0; 4]);
        self.surround();
        self.pieces.clear();
        self.bares.clear();
        self.glass = measure.map(|m| Box::new(Glass::new(&m, &self.styles)));
        self.drawn = None;
        // what was drawn for the size before is not taken
        self.version += 1;
        self.oldest = self.version;
        self.changes.clear();
        self.frame = [0, 0, 0, 255].repeat(w * h);
    }
    fn lay(&mut self, things: &[Lying]) {
        let street = |l: &&Lying| matches!(l.lies, Lies::Tile(_) | Lies::OnThing(_) | Lies::Floor(Spot { floor: crate::Floor::Out, .. }));
        let things: Vec<Lying> = things.iter().filter(street).cloned().collect();
        if things == *self.things {
            return;
        }
        // where a thing has gone from or come to
        type Known = BTreeMap<u32, (Lying, Option<[f64; 2]>)>;
        let known = |all: &[Lying]| -> Known { all.iter().map(|t| (t.id, (t.clone(), self.lies(all, t)))).collect() };
        let (old, new) = (known(&self.things), known(&things));
        let other = |a: &Known, b: &Known| -> Vec<[f64; 2]> { b.iter().filter(|&(id, t)| a.get(id) != Some(t)).filter_map(|(_, t)| t.1).collect() };
        for at in other(&old, &new).into_iter().chain(other(&new, &old)) {
            self.change(at, THING);
        }
        self.things = Arc::new(things);
        self.changed();
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        let Part::Door { place, level: 0, .. } = part else { return };
        if open <= 0.0 && !self.parts.contains_key(&part) {
            return;
        }
        // a door that moves for the first time leaves the still picture; after that only the live one changes
        if self.parts.insert(part, (open, burning)).is_none() {
            self.moved = Arc::new(self.parts.keys().copied().collect());
            if let Some(entry) = self.town.place(place).map(|p| p.entry) {
                self.change(land::middle(&self.town, entry), DOOR);
                self.changed();
            }
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        self.present = true;
        self.stand(eye, moment);
        false
    }
    fn leave(&mut self) {
        if std::mem::take(&mut self.present) {
            (self.key, self.drawn) = (None, None);
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        if !self.present {
            self.stand(eye, moment);
        }
    }
    fn ready(&self) -> f64 {
        let (Some(m), Some(key), Some(glass)) = (&self.measure, &self.key, &self.glass) else { return 0.0 };
        let view = m.pieces(m.seen(self.now));
        let done = glass.among(view).filter(|p| self.fresh(p)).count() as f64 / each(view).count() as f64;
        let light = glass.shine.as_ref().is_some_and(|s| s.key == *key && holds(&s.points, &m.points(view)));
        done * 0.95 + if light { 0.05 } else { 0.0 }
    }
    fn mark(&mut self, who: &[u32]) {
        self.marked = who.to_vec();
    }
    fn take(&mut self, hurry: bool) {
        for answer in self.answers.try_iter() {
            self.got += 1;
            match answer {
                Answer::Piece(p) => {
                    // one drawn for another size, or later than a newer one
                    let side = self.measure.map_or(0, |m| m.side as usize);
                    if p.cut.cols == side && p.version >= self.oldest {
                        self.pieces.insert(p.id, p);
                    }
                }
                Answer::Bare(b) => {
                    if b.version >= self.oldest {
                        self.bares.insert(b.id, b);
                    }
                }
                Answer::Light(shine) => {
                    if let Some(glass) = self.glass.as_mut().filter(|_| shine.version >= self.oldest) {
                        glass.light(shine);
                    }
                }
            }
        }
        if let Some(m) = self.measure {
            let keep = wider(self.round, 1);
            self.pieces.retain(|id, _| meet(&keep, &[id[0], id[1], id[0], id[1]]));
            let near = wider(self.open(&m), 1);
            self.bares.retain(|id, _| meet(&near, &[id[0], id[1], id[0], id[1]]));
        }
        // while nobody watches nothing changes little by little
        if hurry || !self.present {
            self.settle(true);
        }
    }
    fn waits(&self) -> bool {
        !self.present && self.key.is_some() && self.ready() < 1.0
    }
    fn wish(&mut self) -> Option<Work> {
        let (m, key) = (self.measure?, self.key?);
        let jobs = self.jobs(&m, &key);
        let asked = Some((key, self.version, self.got, jobs.clone()));
        if self.asked == asked {
            return None;
        }
        self.asked = asked;
        let wish = Wish { town: self.town.clone(), got: self.got, measure: m, styles: self.styles.clone(), threads: crate::shared(self.threads)[0], key, version: self.version, things: self.things.clone(), moved: self.moved.clone(), detail: self.detail, jobs };
        Some(Work::Street(Arc::new(wish)))
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) -> &[u8] {
        let t = Instant::now();
        self.settle(false);
        self.drawn = Some(self.now);
        let (Some(m), Some(mut glass)) = (self.measure, self.glass.take()) else {
            self.frame.as_chunks_mut::<4>().0.fill([0, 0, 0, 255]);
            return &self.frame;
        };
        glass.aim(&m, self.now);
        let movers = self.movers(&m, &glass, folk, clock);
        for id in each(self.open(&m)) {
            // a crown that has changed since is not opened
            let bare = glass.laid.get(&id).and_then(|p| self.bare(p));
            glass.view.lay_bare(corner(&m, id), bare.map(|b| b.under.clone()));
        }
        glass.view.marks = Marks { who: self.marked.iter().map(|&who| (who as i32, false)).collect(), open: OPEN, walls: Arc::default() };
        glass.view.threads(threads).draw_live(Some(movers), clock);
        self.live[0] = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        glass.view.compose_part(glass.from(&m, m.corner(self.now)), [m.w, m.h], &mut self.frame);
        self.live[1] = t.elapsed().as_secs_f64() * 1000.0;
        self.glass = Some(glass);
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        let (_, m, corner) = self.last()?;
        let s = m.lens().see(p)?;
        let q = [0, 1].map(|n| s[n] * m.point as f64 - corner[n] as f64);
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] < m.w as f64 && q[1] < m.h as f64).then_some(q)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        let (glass, m, corner) = self.last()?;
        if !(x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64) {
            return None;
        }
        let at = [x, y].map(|v| v.floor() as i64);
        let (what, flat) = match glass.mover(m, corner, at) {
            Some(thing) if thing < OURS => return u32::try_from(thing).ok().map(Pick::Person),
            Some(thing) => (self.our(thing), false),
            None => glass.thing(m, [0, 1].map(|n| (at[n] + corner[n]).div_euclid(m.point))).map_or((None, true), |(what, flat)| (Some(what), flat)),
        };
        Some(match what {
            Some(What::Thing(id)) => Pick::Thing(id),
            Some(What::Door { place, opening }) => Pick::Door { place, level: 0, opening },
            Some(What::Tile(p)) if !flat => Pick::Tile(p),
            _ => {
                let (place, t) = (glass.place(m, corner, [x, y])?, land::tile_m(&self.town));
                Pick::Tile(world::Pos::new((place[0] / t).floor() as i32, (place[2] / t).floor() as i32))
            }
        })
    }
    fn runs(&self, pick: &Pick) -> Vec<(u32, u32, u32)> {
        let Some((glass, m, corner)) = self.last() else { return Vec::new() };
        // the triangles of those who move that are meant, and in each piece the numbers that are
        let movers = glass.view.sight.movers.as_ref().map_or(&[][..], |w| &w.lumps);
        let meant = |thing: i32| if thing < OURS { u32::try_from(thing).is_ok_and(|id| *pick == Pick::Person(id)) } else { self.our(thing).is_some_and(|w| is(w, pick)) };
        let spans: Vec<(i32, i32)> = movers.iter().filter(|l| meant(l.thing)).map(|l| (P0 + l.t0 as i32, P0 + l.t1 as i32)).collect();
        let numbers: HashMap<Id, Vec<u16>> = glass.laid.iter().map(|(id, p)| (*id, (0..p.shown.len()).filter(|n| is(p.shown[*n].0, pick)).map(|n| n as u16).collect::<Vec<_>>())).filter(|(_, n)| !n.is_empty()).collect();
        let mut out = Vec::new();
        if spans.is_empty() && numbers.is_empty() {
            return out;
        }
        let ids = &glass.view.live;
        for y in 0..m.h {
            let mut from: Option<usize> = None;
            for x in 0..=m.w {
                let on = x < m.w
                    && glass.finer(m, corner, [x as i64, y as i64]).is_some_and(|(a, b)| {
                        let id = ids.ids[b * ids.w + a];
                        if id >= P0 {
                            return spans.iter().any(|(a, b)| id >= *a && id < *b);
                        }
                        let [px, py] = [(x as i64 + corner[0]).div_euclid(m.point), (y as i64 + corner[1]).div_euclid(m.point)];
                        let id = [px.div_euclid(m.side) as i32, py.div_euclid(m.side) as i32];
                        !numbers.is_empty() && numbers.get(&id).is_some_and(|n| n.contains(&glass.laid[&id].at[(py.rem_euclid(m.side) * m.side + px.rem_euclid(m.side)) as usize]))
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
}
