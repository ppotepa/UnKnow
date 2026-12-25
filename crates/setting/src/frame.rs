//! What a finished picture can be asked: which thing a point shows, where a place of the world is, and all the points
//! of a thing. It reads the view that drew the picture.

use solid::{Layer, Lens, View, World, V3};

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
        level(&self.layer.t, x * self.fine, y * self.fine, up)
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
        let (mut wanted, mut boxes) = (Vec::new(), Vec::new());
        for (w, moving) in std::iter::once((self.still, false)).chain(self.movers.map(|m| (m, true))) {
            let from = if moving { solid::layer::P0 } else { 0 };
            for l in w.lumps.iter().filter(|l| of(l.thing, &l.part, moving)) {
                wanted.push((from + l.t0 as i32, from + l.t1 as i32));
                boxes.push([l.lo, l.hi]);
            }
        }
        let mut out = Vec::new();
        if wanted.is_empty() || self.layer.ids.is_empty() {
            return out;
        }
        // only the part of the screen that their boxes reach is asked; all of it when a box has no place there
        let t = &self.layer.t;
        let seen = |p: V3| t.see(p).map(|s| [s[0] / self.fine, s[1] / self.fine]);
        let [x0, y0, x1, y1] = area(&boxes, seen, 4.0, [self.w, self.h]).unwrap_or([0, 0, self.w, self.h]);
        for y in y0..y1 {
            let mut from: Option<usize> = None;
            for x in x0..=x1 {
                let on = x < x1 && {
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

/// For what the game lays over the picture.
impl Frame<'_> {
    /// Where the camera is.
    pub fn eye(&self) -> V3 {
        self.layer.t.eye
    }
    /// Where a place of the world would be if the picture went on past its edges; one behind the eye lies far out on its
    /// side.
    pub fn toward(&self, p: V3) -> [f64; 2] {
        let t = &self.layer.t;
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
        self.at(x, y).is_some_and(|h| nearer(&self.layer.t, h.place, board))
    }
    /// The box round all solids that pass `of`, in metres.
    pub fn extent(&self, of: impl Fn(i32, &str, bool) -> bool) -> Option<[V3; 2]> {
        let still = self.still.lumps.iter().map(|l| (l, false));
        let movers = self.movers.iter().flat_map(|m| m.lumps.iter().map(|l| (l, true)));
        let mine = still.chain(movers).filter(|(l, moving)| l.lo[0] <= l.hi[0] && of(l.thing, &l.part, *moving));
        mine.map(|(l, _)| [l.lo, l.hi]).reduce(|a, b| [std::array::from_fn(|i| a[0][i].min(b[0][i])), std::array::from_fn(|i| a[1][i].max(b[1][i]))])
    }
}

/// So much room in metres is left round a box, for what sways and for corners that fall on whole points.
const ROOM: f64 = 0.5;
/// The points `[x0, y0, x1, y1]` of a screen of `size`, the last ones not in it, that boxes in metres reach, `margin`
/// points more on every side; `seen` says where a place falls. None when there is no box or one has no place.
pub(crate) fn area(boxes: &[[V3; 2]], seen: impl Fn(V3) -> Option<[f64; 2]>, margin: f64, size: [usize; 2]) -> Option<[usize; 4]> {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for b in boxes {
        if (0..3).any(|a| !(b[0][a] <= b[1][a])) {
            return None;
        }
        for n in 0..8 {
            let p = seen(std::array::from_fn(|a| if n >> a & 1 == 0 { b[0][a] - ROOM } else { b[1][a] + ROOM }))?;
            for a in 0..2 {
                (lo[a], hi[a]) = (lo[a].min(p[a]), hi[a].max(p[a]));
            }
        }
    }
    if boxes.is_empty() {
        return None;
    }
    let on = |v: f64, most: usize| (v.max(0.0) as usize).min(most);
    Some([on((lo[0] - margin).floor(), size[0]), on((lo[1] - margin).floor(), size[1]), on((hi[0] + margin).ceil(), size[0]), on((hi[1] + margin).ceil(), size[1])])
}

/// Where the line of sight through a finer point of a lens meets the height `up`, in metres; `None` when it does not.
pub(crate) fn level(t: &Lens, x: f64, y: f64, up: f64) -> Option<V3> {
    // two places on the line of sight
    let [a, b] = if t.flat { [0.0, 1.0] } else { [1.0, 0.5] }.map(|key| t.place(x, y, key));
    let s = (up - a[1]) / (b[1] - a[1]);
    (s.is_finite() && (t.flat || s > -1.0)).then(|| [a[0] + (b[0] - a[0]) * s, up, a[2] + (b[2] - a[2]) * s])
}
/// Whether a place that is seen stands nearer to the eye than an upright board at another.
pub(crate) fn nearer(t: &Lens, seen: V3, board: V3) -> bool {
    let to = t.to_eye;
    let flat = to[0].hypot(to[2]).max(1e-6);
    ((seen[0] - board[0]) * to[0] + (seen[2] - board[2]) * to[2]) / flat > 0.02
}
