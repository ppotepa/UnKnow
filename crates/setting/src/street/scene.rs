//! The street as a scene of the setting: what the game says of it, its picture, and what a point of the picture shows.

use super::glass::corner;
use super::maker::{Answer, Wish};
use super::stand::What;
use super::turning::Seen;
use super::view::{each, holds, meet, wider, Id};
use super::{land, meeting, Street, DOOR, OPEN, OURS, SWAY, THING};
use crate::{Lies, Lying, Moment, Part, Pick, Scene, Spot, Work};
use solid::{Marks, World, V3};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// All that the picture of a frame hangs on, for one size: while it is the same, the last picture is given again.
#[derive(PartialEq)]
pub struct Look {
    /// The first point of the view and of the screen.
    first: [i64; 2],
    corner: [i64; 2],
    laying: u64,
    lights: u64,
    /// Which world of those who move (`Movers::count`), and who is marked.
    movers: u64,
    marked: Vec<u32>,
    /// What is under the leaves round the watcher, by its address.
    bares: Vec<(Id, usize)>,
    /// The step of the wind, where there are leaves to move.
    sway: Option<i64>,
}

impl Scene for Street {
    fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        if self.ways.as_ref().map_or([0; 2], |s| [s.full.measure.w, s.full.measure.h]) == [w, h] {
            return;
        }
        self.sized(w, h);
        self.begin();
        self.frame = vec![0; w * h];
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
            self.change(at, THING, true);
        }
        self.things = Arc::new(things);
        self.changes.commit();
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        let Part::Door { place, level: 0, .. } = part else { return };
        // a door that moves for the first time leaves the still picture, and one that is shut again goes back to it; in
        // between only the live one changes
        let turned = if open <= 0.0 { self.movers.parts.remove(&part).is_some() } else { self.movers.parts.insert(part, (open, burning)).is_none() };
        if turned {
            self.moved = Arc::new(self.movers.parts.keys().copied().collect());
            if let Some(entry) = self.town.place(place).map(|p| p.entry) {
                self.change(land::middle(&self.town, entry), DOOR, true);
                self.changes.commit();
            }
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        self.plan.present = true;
        self.stand(eye, moment);
        false
    }
    fn leave(&mut self) {
        self.meeting.end();
        if std::mem::take(&mut self.plan.present) {
            (self.plan.key, self.drawn, self.next) = (None, None, None);
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        if !self.plan.present {
            self.stand(eye, moment);
        }
    }
    fn ready(&self) -> f64 {
        let (Some(m), Some(key), Some(glass)) = (&self.measure, &self.plan.key, &self.glass) else { return 0.0 };
        if let Some(done) = self.on_its_way() {
            return done * 0.9;
        }
        let view = m.pieces(m.seen(self.plan.now));
        let done = glass.among(view).filter(|p| self.plan.fresh(&self.changes, p)).count() as f64 / each(view).count() as f64;
        let light = glass.shine.as_ref().is_some_and(|s| s.key == *key && s.measure == *m && holds(&s.points, &m.points(view)));
        let whole = done * 0.95 + if light { 0.05 } else { 0.0 };
        if self.awaits() { whole.min(0.99) } else { whole }
    }
    fn mark(&mut self, who: &[u32]) {
        self.movers.marked = who.to_vec();
    }
    fn take(&mut self, hurry: bool) {
        let plan = &mut self.plan;
        // a new frame: more of what lies outside the picture may be laid
        plan.outside = 0;
        for answer in plan.answers.try_iter() {
            plan.got += 1;
            match answer {
                Answer::Piece(p) => {
                    // one drawn for another size or turn, or later than a newer one
                    if let Some(next) = self.next.as_mut().filter(|n| n.seen.measure == p.measure) {
                        next.pieces.insert(p.id, p);
                    } else if self.measure == Some(p.measure) && p.version >= self.changes.oldest {
                        plan.pieces.insert(p.id, p);
                    }
                }
                Answer::Bare(b) => {
                    if self.measure == Some(b.measure) && b.version >= self.changes.oldest {
                        plan.bares.insert(b.id, b);
                    }
                }
                Answer::Light(shine) => {
                    if let Some(glass) = self.glass.as_mut().filter(|_| shine.version >= self.changes.oldest) {
                        glass.hold();
                        glass.light(shine);
                    }
                }
            }
        }
        if let Some(m) = self.measure {
            let keep = wider(plan.round, 1);
            plan.pieces.retain(|id, _| meet(&keep, &[id[0], id[1], id[0], id[1]]));
            let near = wider(plan.open(&m), 1);
            plan.bares.retain(|id, _| meet(&near, &[id[0], id[1], id[0], id[1]]));
        }
        self.arrive();
        self.tend();
        // while nobody watches nothing changes little by little; a watcher who is shown the dark draws nothing, and
        // the pieces are laid here all the same, or the first picture would never be whole
        self.settle(hurry || !self.plan.present, true);
    }
    fn waits(&self) -> bool {
        if self.plan.present {
            return !self.movers.marked.is_empty() && self.measure.is_some_and(|m| self.plan.shut(&m, &self.changes).next().is_some());
        }
        self.plan.key.is_some() && self.ready() < 1.0
    }
    fn wish(&mut self) -> Option<Work> {
        let (m, key) = (self.measure?, self.plan.key?);
        let version = self.changes.version;
        let turning = self.turning();
        let round = turning.is_some().then_some(self.eye);
        let (seen, jobs) = turning.unwrap_or_else(|| {
            let jobs = self.plan.jobs(&m, &key, &self.changes, self.glass.as_deref(), !self.movers.marked.is_empty());
            (Seen { measure: m, styles: self.worn.clone() }, jobs)
        });
        let asked = Some((key, version, self.plan.got, seen.measure, jobs.clone()));
        if self.plan.asked == asked {
            return None;
        }
        self.plan.asked = asked;
        let wish = Wish { town: self.town.clone(), painted: self.painted.clone(), got: self.plan.got, measure: seen.measure, styles: seen.styles, round, threads: crate::shared(self.threads)[0], key, version, things: self.things.clone(), moved: self.moved.clone(), detail: self.detail, jobs };
        Some(Work::Street(Arc::new(wish)))
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) {
        let t = Instant::now();
        self.settle(false, false);
        // who is on the street now: the picture of a talk is made with their colours
        self.meeting.folk = folk.clone();
        if self.draw_met(folk.clone(), clock, threads) {
            (self.drawn, self.live) = (Some(self.plan.now), [t.elapsed().as_secs_f64() * 1000.0, 0.0]);
            return;
        }
        self.drawn = Some(self.plan.now);
        let (Some(m), Some(mut glass)) = (self.measure, self.glass.take()) else {
            self.frame.fill(0);
            return;
        };
        glass.aim(&m, self.plan.now);
        let view = m.pieces(m.seen(self.plan.now));
        let movers = self.movers.gather(&glass, view, folk, clock);
        let mut bares = Vec::new();
        for id in each(self.plan.open(&m)) {
            // a crown that has changed since is not opened
            let bare = glass.laid.get(&id).and_then(|p| self.plan.bare(&self.changes, p)).map(|b| b.under.clone());
            bares.push((id, bare.as_ref().map_or(0, |b| Arc::as_ptr(b) as usize)));
            glass.view.lay_bare(corner(&m, id), bare);
        }
        // the wind moves the leaves in steps
        let step = (clock * SWAY).floor();
        let sway = glass.among(view).any(|p| p.leafy).then_some(step as i64);
        let look = Look { first: glass.first, corner: m.corner(self.plan.now), laying: glass.laying, lights: glass.lights, movers: self.movers.count, marked: self.movers.marked.clone(), bares, sway };
        if self.kept.as_ref() == Some(&look) {
            self.live = [t.elapsed().as_secs_f64() * 1000.0, 0.0];
            self.glass = Some(glass);
            return;
        }
        self.kept = Some(look);
        self.live_draws += 1;
        // those who move are drawn anew
        glass.release();
        glass.view.marks = Marks { who: self.movers.marked.iter().map(|&who| (who as i32, false)).collect(), open: OPEN, walls: Arc::default() };
        glass.view.threads(threads).draw_live(Some(movers), step / SWAY);
        self.live[0] = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        glass.view.compose_part_words(glass.from(&m, m.corner(self.plan.now)), [m.w, m.h], &mut self.frame, m.w);
        self.live[1] = t.elapsed().as_secs_f64() * 1000.0;
        self.glass = Some(glass);
    }
    fn words(&self) -> &[u32] {
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        if let Some(frame) = self.met() {
            return frame.see(p);
        }
        let (_, m, corner) = self.last()?;
        let s = m.lens().see(p)?;
        let q = [0, 1].map(|n| s[n] * m.point as f64 - corner[n] as f64);
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] < m.w as f64 && q[1] < m.h as f64).then_some(q)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        if let Some(frame) = self.met() {
            return meeting::pick(&frame, x, y);
        }
        let (glass, m, corner) = self.last()?;
        if !(x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64) {
            return None;
        }
        let at = [x, y].map(|v| v.floor() as i64);
        let (what, flat) = match glass.mover(m, corner, at) {
            Some(thing) if thing < OURS => return u32::try_from(thing).ok().map(Pick::Person),
            Some(thing) => (self.movers.our(thing), false),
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
    fn runs(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        self.met().map_or_else(|| self.runs_on(picks), |frame| meeting::runs(&frame, picks))
    }
    fn toward(&self, p: V3) -> Option<[f64; 2]> {
        self.met().map_or_else(|| self.toward_on(p), |frame| Some(frame.toward(p)))
    }
    fn level_at(&self, at: [f64; 2], up: f64) -> Option<(V3, f64)> {
        self.met().map_or_else(|| self.level_on(at, up), |frame| frame.level_at(at[0], at[1], up))
    }
    fn before(&self, at: [f64; 2], board: V3) -> bool {
        self.met().map_or_else(|| self.before_on(at, board), |frame| frame.before(at[0], at[1], board))
    }
    fn extent(&self, pick: &Pick) -> Option<[V3; 2]> {
        self.met().map_or_else(|| self.extent_on(pick), |frame| meeting::extent(&frame, pick))
    }
    fn through_eyes(&self) -> bool {
        self.meets()
    }
}
