//! Which pieces of the street are wanted: round the watcher and where they walk to, what to draw of them first, and the
//! laying of those that have come.

use super::changes::Changes;
use super::glass::Glass;
use super::maker::{Answer, Bare, Job};
use super::piece::{Key, Piece};
use super::view::{each, holds, meet, wider, Centre, Id, Ids, Measure};
use super::{AHEAD, LEFT, OPEN, RING, WAVE};
use crate::Moment;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;

/// What the last wish was made of: the light, the changes, the answers heard and what to draw.
type Asked = (Key, u64, u64, Measure, Vec<Job>);
/// So many pieces outside the picture are laid in a frame: laying one takes a few milliseconds.
const OUTSIDE: usize = 2;

/// Where the watcher is, the pieces to have and those that have come.
pub struct Scheduler {
    pub now: Centre,
    /// Where the watcher walks to: the signs of across and down, from a place a little way back.
    heading: [i64; 2],
    from: Centre,
    pub key: Option<Key>,
    /// The key it was last: a change while the watcher is indoors is recorded by its place with it.
    pub last: Option<Key>,
    pub present: bool,
    /// The pieces to have, and those that have come.
    pub round: Ids,
    pub pieces: HashMap<Id, Arc<Piece>>,
    /// What is under the leaves round the watcher.
    pub bares: HashMap<Id, Bare>,
    pub answers: Receiver<Answer>,
    pub got: u64,
    pub asked: Option<Asked>,
    /// When a piece last changed its light.
    turned: Instant,
    /// The pieces outside the picture that were laid in this frame.
    pub outside: usize,
}
impl Scheduler {
    pub fn new(answers: Receiver<Answer>) -> Scheduler {
        Scheduler { now: [0; 2], heading: [0; 2], from: [0; 2], key: None, last: None, present: false, round: [0; 4], pieces: HashMap::new(), bares: HashMap::new(), answers, got: 0, asked: None, turned: Instant::now(), outside: 0 }
    }
    /// Another view of the street begins, with these pieces.
    pub fn anew(&mut self, pieces: HashMap<Id, Arc<Piece>>) {
        self.pieces = pieces;
        self.bares.clear();
        (self.asked, self.round, self.heading) = (None, [0; 4], [0; 2]);
    }
    fn key_of(moment: &Moment) -> Key {
        Key { quarter: (moment.hour.rem_euclid(24.0) * 4.0).floor() as i64, weather: moment.weather, season: moment.season }
    }
    /// It is this moment where the watcher is, or will be.
    pub fn at(&mut self, moment: &Moment) {
        self.key = Some(Scheduler::key_of(moment));
        self.last = self.key;
    }
    /// The watcher looks at this centre.
    pub fn walk(&mut self, m: &Measure, to: Centre) {
        self.now = to;
        let off = [0, 1].map(|n| self.now[n] - self.from[n]);
        let far = off[0].abs().max(off[1].abs());
        if far >= 24 {
            self.heading = off.map(|v| if far < 600 && v.abs() * 2 >= far { v.signum() } else { 0 });
            self.from = self.now;
        }
        self.surround(m);
    }
    /// Chooses the pieces to have, when those chosen before end too near.
    pub fn surround(&mut self, m: &Measure) {
        let (view, [x, y]) = (m.pieces(m.seen(self.now)), self.heading.map(|v| v as i32));
        let ahead = |by: i32| {
            let [x0, y0, x1, y1] = wider(view, RING);
            [x0 + by * x.min(0), y0 + by * y.min(0), x1 + by * x.max(0), y1 + by * y.max(0)]
        };
        if !holds(&self.round, &ahead(LEFT)) {
            self.round = ahead(AHEAD);
        }
    }
    /// Whether a piece shows the street as it is now, in the present light.
    pub fn fresh(&self, changes: &Changes, p: &Piece) -> bool {
        Some(p.key) == self.key && changes.knows(p.id, p.version)
    }
    /// What is under the leaves of a piece as it is shown: drawn in the same light, with nothing changed in between.
    /// What has changed since both were drawn does not matter, for the piece still shows it.
    pub fn bare(&self, changes: &Changes, p: &Piece) -> Option<&Bare> {
        self.bares.get(&p.id).filter(|b| b.key == p.key && changes.same(p.id, b.version.min(p.version), b.version.max(p.version)))
    }
    /// The pieces that show the ground round the watcher where leaves could hide it.
    pub fn open(&self, m: &Measure) -> Ids {
        let ([x, y], r) = ([self.now[0], self.now[1]], [OPEN * m.across, OPEN * m.across].map(|v| v as i64));
        // the middle of the body stands a metre over the ground
        let y = y - m.down as i64;
        m.pieces([x - r[0], y - r[1], x + r[0], y + r[1]].map(|v| v.div_euclid(m.point)))
    }
    /// The pieces round the watcher whose leaves cannot be opened yet: what is under them is still to be drawn.
    pub fn shut<'a>(&'a self, m: &Measure, changes: &'a Changes) -> impl Iterator<Item = Id> + 'a {
        let covered = |id: &Id| self.pieces.get(id).is_some_and(|p| p.leafy && self.fresh(changes, p) && self.bare(changes, p).is_none());
        each(self.open(m)).filter(covered)
    }
    /// What should be drawn now, the first thing first. `marked`: somebody shall not be lost from sight.
    pub fn jobs(&self, m: &Measure, key: &Key, changes: &Changes, glass: Option<&Glass>, marked: bool) -> Vec<Job> {
        let seen = m.seen(self.now);
        let (view, round) = (m.pieces(seen), self.round);
        let mid = [(seen[0] + seen[2]) / 2 + self.heading[0] * m.side, (seen[1] + seen[3]) / 2 + self.heading[1] * m.side];
        let far = |id: &Id| {
            let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
            off[0] * off[0] + off[1] * off[1]
        };
        let mut order: Vec<Id> = each(round).collect();
        order.sort_by_key(far);
        let near = |id: &Id| meet(&view, &[id[0], id[1], id[0], id[1]]);
        let of = |on: bool, is: &dyn Fn(Option<&Arc<Piece>>) -> bool| -> Vec<Job> { order.iter().filter(|id| near(id) == on && is(self.pieces.get(*id))).map(|id| Job::Piece(*id)).collect() };
        let new = |p: Option<&Arc<Piece>>| p.is_none();
        // something stands otherwise there
        let changed = |p: Option<&Arc<Piece>>| p.is_some_and(|p| !changes.knows(p.id, p.version));
        let dim = |p: Option<&Arc<Piece>>| p.is_some_and(|p| changes.knows(p.id, p.version) && Some(p.key) != self.key);
        let shine = glass.and_then(|g| g.shine.as_ref());
        let covers = |ids: Ids| shine.is_some_and(|s| s.measure == *m && holds(&s.points, &m.points(ids)));
        let light = |on: bool| on.then_some(Job::Light(round));

        // what will come into view soon is wanted more than the light of what is there
        let mut jobs = of(true, &new);
        jobs.extend(of(true, &changed));
        jobs.extend(light(!covers(view)));
        if marked {
            jobs.extend(self.shut(m, changes).map(Job::Bare));
        }
        jobs.extend(of(false, &new));
        jobs.extend(light(covers(view) && !covers(round)));
        let stale = of(true, &dim);
        // the light of what moves follows when the pieces have changed
        jobs.extend(light(covers(round) && stale.is_empty() && shine.is_some_and(|s| s.key != *key || s.version < changes.shaded)));
        jobs.extend(stale);
        jobs.extend(of(false, &changed));
        jobs.extend(of(false, &dim));
        jobs
    }
    /// Lays the pieces that have come: in the picture new ones and changed ones at once, those that differ by their
    /// light one after another; outside it the nearest first, a few in a frame. `hurry`: all of them. `keep`: nothing is drawn after this, so those who moved are kept for the
    /// questions about the last picture.
    pub fn settle(&mut self, m: &Measure, glass: &mut Glass, changes: &Changes, hurry: bool, keep: bool) {
        glass.keep(m, &wider(self.round, 1));
        let seen = m.seen(self.now);
        let view = m.pieces(seen);
        let mid = [(seen[0] + seen[2]) / 2, (seen[1] + seen[3]) / 2];
        let many = each(view).count();
        let lay = |glass: &mut Glass, piece: &Arc<Piece>| {
            if keep {
                glass.hold();
            }
            glass.lay(m, piece);
        };
        let mut wave: Vec<(i64, Arc<Piece>)> = Vec::new();
        let mut later: Vec<(i64, Arc<Piece>)> = Vec::new();
        for (id, new) in &self.pieces {
            let jump = match glass.laid.get(id) {
                Some(old) if Arc::ptr_eq(old, new) => continue,
                Some(old) => changes.knows(old.id, old.version) && old.key.quarter.abs_diff(new.key.quarter) <= 4 && old.key.season == new.key.season,
                None => false,
            };
            let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
            let far = off[0] * off[0] + off[1] * off[1];
            if hurry {
                lay(glass, new);
            } else if !meet(&view, &[id[0], id[1], id[0], id[1]]) {
                later.push((far, new.clone()));
            } else if jump {
                wave.push((far, new.clone()));
            } else {
                lay(glass, new);
            }
        }
        later.sort_by_key(|w| (w.0, w.1.id));
        for (_, piece) in later.into_iter().take(OUTSIDE.saturating_sub(self.outside)) {
            lay(glass, &piece);
            self.outside += 1;
        }
        if let Some((_, piece)) = wave.into_iter().min_by_key(|w| (w.0, w.1.id)) {
            if self.turned.elapsed().as_secs_f64() >= WAVE / many as f64 {
                lay(glass, &piece);
                self.turned = Instant::now();
            }
        }
    }
}
