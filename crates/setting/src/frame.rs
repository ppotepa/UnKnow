//! What a finished picture can be asked: which thing a point shows, where a place of the world is, and all the points
//! of a thing. It reads the view that drew the picture.

use solid::{Layer, View, World, V3};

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
pub struct Frame<'a> {
    w: usize,
    h: usize,
    layer: &'a Layer,
    /// Finer points to a point of the screen.
    fine: f64,
    still: &'a World,
    movers: Option<&'a World>,
}
impl<'a> Frame<'a> {
    /// What the view shows now, with those who move in it.
    pub fn of(view: &'a View) -> Frame<'a> {
        let b = &view.live;
        let fine = b.q as f64 / b.point.max(1) as f64;
        Frame { w: view.bw, h: view.bh, layer: b, fine, still: &view.sight.world, movers: view.sight.movers.as_deref() }
    }
    /// The finer point in the middle of a point of the screen.
    fn finer(&self, x: usize, y: usize) -> usize {
        let on = |v: usize, most: usize| (((v as f64 + 0.5) * self.fine) as usize).min(most.saturating_sub(1));
        on(y, self.layer.h) * self.layer.w + on(x, self.layer.w)
    }
    /// The world a triangle belongs to and its number there.
    fn triangle(&self, id: i32) -> Option<(&World, usize, bool)> {
        let moving = id >= solid::layer::P0;
        let world = if moving { self.movers? } else { self.still };
        Some((world, usize::try_from(if moving { id - solid::layer::P0 } else { id }).ok()?, moving))
    }
    /// What a point of the screen shows; `None` for the sky and outside the picture.
    pub fn at(&self, x: f64, y: f64) -> Option<Hit> {
        if !(x >= 0.0 && y >= 0.0 && x < self.w as f64 && y < self.h as f64) || self.layer.ids.is_empty() {
            return None;
        }
        let o = self.finer(x as usize, y as usize);
        let (world, t, moving) = self.triangle(self.layer.ids[o])?;
        let l = world.lumps.iter().find(|l| t >= l.t0 && t < l.t1)?;
        let place = self.layer.t.place(x * self.fine, y * self.fine, f64::from(self.layer.key[o]));
        Some(Hit { thing: l.thing, part: l.part.clone(), moving, ground: l.ground, place })
    }
    /// Where the line of sight through a point of the screen meets the height `up`, in metres; `None` when it does not.
    pub fn floor_at(&self, x: f64, y: f64, up: f64) -> Option<V3> {
        let t = &self.layer.t;
        // two places on the line of sight
        let [a, b] = if t.flat { [0.0, 1.0] } else { [1.0, 0.5] }.map(|key| t.place(x * self.fine, y * self.fine, key));
        let s = (up - a[1]) / (b[1] - a[1]);
        (s.is_finite() && (t.flat || s > -1.0)).then(|| [a[0] + (b[0] - a[0]) * s, up, a[2] + (b[2] - a[2]) * s])
    }
    /// Where a place of the world is on the screen; `None` behind the eye or outside the picture.
    pub fn see(&self, p: V3) -> Option<[f64; 2]> {
        let s = self.layer.t.see(p)?;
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
        let mut wanted = spans(self.still, false);
        if let Some(m) = self.movers {
            wanted.extend(spans(m, true));
        }
        let mut out = Vec::new();
        if wanted.is_empty() || self.layer.ids.is_empty() {
            return out;
        }
        for y in 0..self.h {
            let mut from: Option<usize> = None;
            for x in 0..=self.w {
                let on = x < self.w && {
                    let id = self.layer.ids[self.finer(x, y)];
                    wanted.iter().any(|(a, b)| id >= *a && id < *b)
                };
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
