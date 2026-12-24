//! What a finished picture can be asked: which thing a point shows, where a place of the world is, and all the points
//! of a thing. It keeps its own copy of what it needs, so the view may go on to the next picture.

use solid::{Lens, View, World, V3};
use std::sync::Arc;

/// What stands at a point of a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// The number the thing was taken into its world with; -1 for none.
    pub thing: i32,
    /// The part of it that lives by itself, empty for none.
    pub part: String,
    /// It belongs to the world of what moves.
    pub moving: bool,
    /// It is ground.
    pub ground: bool,
    /// The place of the world that is seen there.
    pub place: V3,
}

/// A picture that was shown, for questions.
pub struct Frame {
    w: usize,
    h: usize,
    /// For each point of the screen the number of its triangle, -1 for none, and its key in the lens.
    ids: Vec<i32>,
    keys: Vec<f32>,
    /// Finer points to a point of the screen.
    fine: f64,
    lens: Lens,
    still: Arc<World>,
    movers: Option<Arc<World>>,
}
impl Frame {
    /// What the view shows now, with those who move in it.
    pub fn of(view: &View) -> Frame {
        let b = &view.live;
        let fine = b.q as f64 / b.point.max(1) as f64;
        let on = |v: usize, most: usize| (((v as f64 + 0.5) * fine) as usize).min(most.saturating_sub(1));
        let (mut ids, mut keys) = (Vec::with_capacity(view.bw * view.bh), Vec::with_capacity(view.bw * view.bh));
        if !b.ids.is_empty() {
            for y in 0..view.bh {
                let row = on(y, b.h) * b.w;
                for x in 0..view.bw {
                    let o = row + on(x, b.w);
                    ids.push(b.ids[o]);
                    keys.push(b.key[o]);
                }
            }
        }
        Frame { w: view.bw, h: view.bh, ids, keys, fine, lens: b.t.clone(), still: view.sight.world.clone(), movers: view.sight.movers.clone() }
    }
    /// The world a triangle belongs to and its number there.
    fn triangle(&self, id: i32) -> Option<(&World, usize, bool)> {
        let moving = id >= solid::layer::P0;
        let world = if moving { self.movers.as_deref()? } else { &self.still };
        Some((world, usize::try_from(if moving { id - solid::layer::P0 } else { id }).ok()?, moving))
    }
    /// What a point of the screen shows; `None` for the sky and outside the picture.
    pub fn at(&self, x: f64, y: f64) -> Option<Hit> {
        if !(x >= 0.0 && y >= 0.0 && x < self.w as f64 && y < self.h as f64) || self.ids.is_empty() {
            return None;
        }
        let o = y as usize * self.w + x as usize;
        let (world, t, moving) = self.triangle(self.ids[o])?;
        let l = world.lumps.iter().find(|l| t >= l.t0 && t < l.t1)?;
        let place = self.lens.place(x * self.fine, y * self.fine, f64::from(self.keys[o]));
        Some(Hit { thing: l.thing, part: l.part.clone(), moving, ground: l.ground, place })
    }
    /// Where the line of sight through a point of the screen meets the height `up`, in metres; `None` when it does not.
    pub fn floor_at(&self, x: f64, y: f64, up: f64) -> Option<V3> {
        let t = &self.lens;
        // two places on the line of sight
        let [a, b] = if t.flat { [0.0, 1.0] } else { [1.0, 0.5] }.map(|key| t.place(x * self.fine, y * self.fine, key));
        let s = (up - a[1]) / (b[1] - a[1]);
        (s.is_finite() && (t.flat || s > -1.0)).then(|| [a[0] + (b[0] - a[0]) * s, up, a[2] + (b[2] - a[2]) * s])
    }
    /// Where a place of the world is on the screen; `None` behind the eye or outside the picture.
    pub fn see(&self, p: V3) -> Option<[f64; 2]> {
        let s = self.lens.see(p)?;
        let q = [s[0] / self.fine, s[1] / self.fine];
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] < self.w as f64 && q[1] < self.h as f64).then_some(q)
    }
    /// The points whose thing passes `of` (its number, its part, whether it moves), as runs `(y, x0, x1)` with both
    /// ends in them.
    pub fn runs(&self, of: impl Fn(i32, &str, bool) -> bool) -> Vec<(u32, u32, u32)> {
        let spans = |w: &World, moving: bool| -> Vec<(i32, i32)> {
            let from = if moving { solid::layer::P0 } else { 0 };
            w.lumps.iter().filter(|l| of(l.thing, &l.part, moving)).map(|l| (from + l.t0 as i32, from + l.t1 as i32)).collect()
        };
        let mut wanted = spans(&self.still, false);
        if let Some(m) = &self.movers {
            wanted.extend(spans(m, true));
        }
        let mut out = Vec::new();
        if wanted.is_empty() || self.ids.is_empty() {
            return out;
        }
        for (y, row) in self.ids.chunks(self.w).enumerate() {
            let mut from: Option<usize> = None;
            for x in 0..=self.w {
                let on = row.get(x).is_some_and(|id| wanted.iter().any(|(a, b)| id >= a && id < b));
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

/// For what the game lays over the picture.
impl Frame {
    /// Where the camera is.
    pub fn eye(&self) -> V3 {
        self.lens.eye
    }
    /// Where a place of the world would be if the picture went on past its edges; one behind the eye lies far out on its
    /// side.
    pub fn toward(&self, p: V3) -> [f64; 2] {
        let t = &self.lens;
        let [x, y, _] = t.see(p).unwrap_or_else(|| {
            let (v, f) = (t.view(p), t.s * t.dist / 0.05);
            [t.cx + v[0] * f, t.cy - v[1] * f, 0.0]
        });
        [x / self.fine, y / self.fine]
    }
    /// The place at the height `up` (metres) in the line of sight through a point of the screen, and how far over
    /// that height is what is seen there: nothing for ground, less than nothing under it, without end for the sky and for
    /// what moves.
    pub fn level_at(&self, x: f64, y: f64, up: f64) -> Option<(V3, f64)> {
        let place = self.floor_at(x, y, up)?;
        let over = match self.at(x, y) {
            Some(h) if h.ground => 0.0,
            Some(h) if !h.moving => h.place[1] - up,
            _ => f64::INFINITY,
        };
        Some((place, over))
    }
    /// Whether what a point of the screen shows stands nearer to the eye than an upright board at a place.
    pub fn before(&self, x: f64, y: f64, board: V3) -> bool {
        let to = self.lens.to_eye;
        let flat = to[0].hypot(to[2]).max(1e-6);
        self.at(x, y).is_some_and(|h| ((h.place[0] - board[0]) * to[0] + (h.place[2] - board[2]) * to[2]) / flat > 0.02)
    }
    /// The box round all solids that pass `of`, in metres.
    pub fn extent(&self, of: impl Fn(i32, &str, bool) -> bool) -> Option<[V3; 2]> {
        let still = self.still.lumps.iter().map(|l| (l, false));
        let movers = self.movers.iter().flat_map(|m| m.lumps.iter().map(|l| (l, true)));
        let mine = still.chain(movers).filter(|(l, moving)| l.lo[0] <= l.hi[0] && of(l.thing, &l.part, *moving));
        mine.map(|(l, _)| [l.lo, l.hi]).reduce(|a, b| [std::array::from_fn(|i| a[0][i].min(b[0][i])), std::array::from_fn(|i| a[1][i].max(b[1][i]))])
    }
}
