//! Where the corners of a world fall on a picture, and which triangles may cover a point of it.
use super::{Fill, Near, Touched};
use crate::crew;
use crate::lens::Lens;
use crate::math::{mix, round, V3};
use crate::whole::ceil;
use crate::world::{Lump, Patch, World};

/// What is drawn of a world, kept between calls so that nothing is allocated for each.
#[derive(Default)]
pub struct Scratch {
    /// The patches that may be seen, each with the place of its lump in `lumps`.
    patches: Vec<(u32, u32)>,
    /// For each triangle whether it is left out, when several threads ask.
    out: Vec<bool>,
    /// What each job found, in the order of the triangles.
    pub(super) parts: Vec<Part>,
    /// The lumps that are drawn, by their numbers among those asked for.
    pub(super) lumps: Vec<usize>,
}
impl Scratch {
    /// About how many points there are to fill.
    pub(super) fn work(&self) -> usize {
        self.parts.iter().map(|p| p.work).sum()
    }
}
/// Some triangles that may cover a point, in their order.
#[derive(Default)]
pub(super) struct Part {
    pub tris: Vec<Drawn>,
    /// For each lump met here its place in `lumps`, and where its triangles end in `tris`.
    pub lumps: Vec<(u32, u32)>,
    /// The corners of the patch at work.
    corners: Vec<[f32; 3]>,
    /// About how many points the triangles have.
    work: usize,
}
/// A triangle that may cover a point.
#[derive(Clone, Copy)]
pub(super) struct Drawn {
    /// Its number in the world.
    pub t: u32,
    /// The rows it may cover.
    pub y0: i32,
    pub y1: i32,
    /// A corner lies behind the eye: only what lies before it is drawn, and `at` is not good.
    pub cut: bool,
    /// Its corners: the place on the picture and the key.
    pub at: [[f32; 3]; 3],
}

/// The rows a triangle may cover in a picture `h` high, from the lowest and the highest of its corners.
pub(super) fn rows_between(ay: f64, by: f64, dy: f64, h: usize) -> (i64, i64) {
    let mut lo = if ay < by { ay } else { by };
    let mut hi = if ay > by { ay } else { by };
    if dy < lo {
        lo = dy;
    }
    if dy > hi {
        hi = dy;
    }
    (ceil(lo - 0.5).max(0), (ceil(hi - 0.5) - 1).min(h as i64 - 1))
}

/// What a lens sees of the world, a little widened, as planes: a normal and what is added. What lies wholly on the wrong
/// side of one covers no point.
struct Planes {
    at: V3,
    of: [(V3, f64); 5],
}
impl Planes {
    fn of(t: &Lens, w: usize, h: usize) -> Planes {
        // a corner that jumps may come from half a grid beside the picture
        let wide = 1.0 + if t.jump != 0.0 { t.grid.abs().max(1.0) } else { 0.0 };
        let (left, right, up, down) = (t.cx + wide, w as f64 + wide - t.cx, t.cy + wide, h as f64 + wide - t.cy);
        // each side is `s * v + room * d > 0`, with `d` the distance from the eye, or 1 where the picture is flat
        let s = if t.flat { t.s } else { t.s * t.dist };
        let side = |axis: usize, s: f64, room: f64| {
            let mut n = [0.0; 3];
            n[axis] = s;
            if !t.flat {
                n[2] = -room;
            }
            (n, if t.flat { room } else { room * t.dist })
        };
        let near = if t.flat { ([0.0; 3], 1.0) } else { ([0.0, 0.0, -1.0], t.dist - t.near + 1e-3) };
        let of = [side(0, s, left), side(0, -s, right), side(1, -s, up), side(1, s, down), near];
        // from the space of the view to the world's
        Planes { at: t.at, of: of.map(|(n, more)| (std::array::from_fn(|i| t.r[i][0] * n[0] + t.r[i][1] * n[1] + t.r[i][2] * n[2]), more)) }
    }
    /// Whether some of a box may be seen.
    fn meet(&self, lo: V3, hi: V3) -> bool {
        let mid: V3 = std::array::from_fn(|a| (lo[a] + hi[a]) / 2.0 - self.at[a]);
        let half: V3 = std::array::from_fn(|a| (hi[a] - lo[a]) / 2.0 + 1e-4);
        self.of.iter().all(|(n, more)| {
            let far = |a: usize| n[a] * mid[a] + n[a].abs() * half[a];
            far(0) + far(1) + far(2) + more >= 0.0
        })
    }
}

/// Says (part, material) -> leave this triangle out, to any thread.
pub(crate) type Shared<'a> = &'a (dyn Fn(usize, usize) -> bool + Sync);

/// What the jobs read.
struct Placing<'a> {
    world: &'a World,
    lens: &'a Lens,
    w: usize,
    h: usize,
}
impl Placing<'_> {
    /// Where a corner falls. One behind the eye has the key -1 (only where the picture is not flat).
    fn corner(&self, n: usize) -> [f32; 3] {
        let t = self.lens;
        let v = &self.world.v[n * 8..n * 8 + 3];
        let [vx, vy, vz] = t.view([f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]);
        let mut out = if t.flat && t.snap != 0.0 {
            let whole = |v: f64| (round(v * t.snap) / t.snap) as f32;
            [whole(t.cx + vx * t.s), whole(t.cy - vy * t.s), vz as f32]
        } else if t.flat {
            [(t.cx + vx * t.s) as f32, (t.cy - vy * t.s) as f32, vz as f32]
        } else {
            let d = t.dist - vz;
            if d < t.near {
                return [0.0, 0.0, -1.0];
            }
            let k = t.s * t.dist / d;
            [(t.cx + vx * k) as f32, (t.cy - vy * k) as f32, (1.0 / d) as f32]
        };
        // corners that jump from point to point, as on machines that counted in whole points
        if t.jump != 0.0 {
            let grid = if t.grid != 0.0 { t.grid } else { 1.0 };
            for v in &mut out[..2] {
                let x = f64::from(*v);
                *v = mix(x, round(x / grid) * grid, t.jump) as f32;
            }
        }
        out
    }
    /// The triangles of a patch that may cover a point. `skip`: which are left out.
    fn patch(&self, p: &Patch, skip: impl Fn(usize) -> bool, out: &mut Part) {
        // a patch mostly has corners of its own; one that takes them from all over asks for each by itself
        let near = p.v1 - p.v0 <= (p.t1 - p.t0) * 3;
        if near {
            out.corners.clear();
            out.corners.extend((p.v0..p.v1).map(|n| self.corner(n)));
        }
        let (w, h) = (self.w, self.h);
        for t in (p.t0..p.t1).filter(|&t| !skip(t)) {
            let at = [0, 1, 2].map(|n| {
                let n = self.world.i[t * 3 + n] as usize;
                if near {
                    out.corners[n - p.v0]
                } else {
                    self.corner(n)
                }
            });
            let behind = if self.lens.flat { 0 } else { at.iter().filter(|c| c[2] < 0.0).count() };
            if behind == 3 {
                continue;
            }
            let (mut y0, mut y1) = (0, h as i64 - 1);
            if behind == 0 {
                let [[ax, ay, _], [bx, by, _], [cx, cy, _]] = at;
                (y0, y1) = rows_between(f64::from(ay), f64::from(by), f64::from(cy), h);
                let (left, right) = (ax.min(bx).min(cx), ax.max(bx).max(cx));
                if y0 > y1 || right < 0.0 || left > w as f32 {
                    continue;
                }
                out.work += (y1 - y0 + 1) as usize * (right.min(w as f32) - left.max(0.0)) as usize / 2;
            }
            out.work += 20;
            out.tris.push(Drawn { t: t as u32, y0: y0 as i32, y1: y1 as i32, cut: behind > 0, at });
        }
    }
}

/// The patches in runs of `some`, each with the part its job writes.
fn jobs<'a>(patches: &'a [(u32, u32)], parts: &'a mut [Part], some: usize) -> Vec<(&'a [(u32, u32)], &'a mut Part)> {
    patches.chunks(some).zip(parts).collect()
}

impl Fill<'_> {
    /// Finds what may be seen and where its corners fall, into `scratch`, on at most `threads` threads. `crowns`: a
    /// crown of leaves round the eye is left out.
    pub(crate) fn place(&self, threads: usize, scratch: &mut Scratch, crowns: bool) {
        self.place_asking(threads, scratch, crowns, None);
    }
    /// `run_on` where the one who says what is left out may be asked by any thread: the jobs ask it for their own
    /// triangles. It stands in the place of `skip`.
    pub(crate) fn run_shared(&self, threads: usize, scratch: &mut Scratch, fresh: bool, key: &mut [f32], ids: Option<&mut [i32]>, skip: Shared) -> Vec<(usize, Touched)> {
        self.place_asking(threads, scratch, ids.is_some(), Some(skip));
        self.placed(threads, scratch, fresh, key, ids)
    }
    fn place_asking(&self, threads: usize, scratch: &mut Scratch, crowns: bool, shared: Option<Shared>) {
        let Scratch { patches, out, parts, lumps } = scratch;
        patches.clear();
        lumps.clear();
        let planes = Planes::of(self.lens, self.w, self.h);
        for (number, l) in self.lumps.iter().enumerate().filter(|(_, l)| self.shows(l, crowns) && planes.meet(l.lo, l.hi)) {
            let some = (l.p0..l.p1).filter(|&p| planes.meet(self.world.patches[p].lo, self.world.patches[p].hi));
            patches.extend(some.map(|p| (p as u32, lumps.len() as u32)));
            lumps.push(number);
        }
        let (world, placing) = (self.world, Placing { world: self.world, lens: self.lens, w: self.w, h: self.h });
        let threads = crew::worth(threads, patches.len(), 100);
        let some = crew::rows_of(threads, patches.len());
        parts.resize_with(patches.len().div_ceil(some), Part::default);
        for part in parts.iter_mut() {
            part.tris.clear();
            part.lumps.clear();
            part.work = 0;
        }
        let skip = |t: usize| self.skip.is_some_and(|skip| skip(usize::from(world.tp[t]), usize::from(world.tm[t])));
        let run = |patches: &[(u32, u32)], part: &mut Part, skip: &dyn Fn(usize) -> bool| {
            for &(p, lump) in patches {
                placing.patch(&world.patches[p as usize], skip, part);
                let end = part.tris.len() as u32;
                match part.lumps.last_mut() {
                    Some(last) if last.0 == lump => last.1 = end,
                    _ => part.lumps.push((lump, end)),
                }
            }
        };
        if let Some(shared) = shared {
            let ask = |t: usize| shared(usize::from(world.tp[t]), usize::from(world.tm[t]));
            crew::each(threads, jobs(patches, parts, some), || (), |_, (patches, part)| run(patches, part, &ask));
        } else if self.skip.is_none() {
            crew::each(threads, jobs(patches, parts, some), || (), |_, (patches, part)| run(patches, part, &|_| false));
        } else if parts.len() <= 1 {
            parts.iter_mut().for_each(|part| run(patches, part, &skip));
        } else {
            // what to leave out is asked here: the one who says it need not be fit for threads
            out.clear();
            out.resize(world.nt(), false);
            for p in patches.iter().map(|p| &world.patches[p.0 as usize]) {
                (p.t0..p.t1).for_each(|t| out[t] = skip(t));
            }
            let out: &[bool] = out;
            crew::each(threads, jobs(patches, parts, some), || (), |_, (patches, part)| run(patches, part, &|t| out[t]));
        }
    }
    /// Whether a lump is drawn when it lies before the eye.
    fn shows(&self, l: &Lump, crowns: bool) -> bool {
        let t = self.lens;
        // a crown the eye stands in is left out, else its leaves would hide the world
        let hidden = crowns && l.airy && !t.flat && (0..3).all(|a| t.eye[a] > l.lo[a] - 0.6 && t.eye[a] < l.hi[a] + 0.6);
        let beyond = |near: Near| (0..3).any(|a| l.lo[a] > near.p[a] + near.r || l.hi[a] < near.p[a] - near.r);
        self.only.is_none_or(|only| only(l)) && !self.near.is_some_and(beyond) && !hidden
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{yard, Camera};

    /// Every triangle placed without asking the planes, for a lens.
    fn all(world: &World, lens: &Lens, w: usize, h: usize) -> Part {
        let mut out = Part::default();
        let placing = Placing { world, lens, w, h };
        world.patches.iter().for_each(|p| placing.patch(p, |_| false, &mut out));
        out
    }

    #[test]
    fn what_the_planes_leave_out_covers_no_point() {
        let world = yard::world();
        let (mut fewer, mut scratch) = (0, Scratch::default());
        for n in 0..60 {
            let turn = f64::from(n);
            let eye = [(turn * 0.7).sin() * 4.0, 0.3 + turn * 0.05, (turn * 0.7).cos() * 3.0];
            let at = [(turn * 1.9).cos() * 3.0, 0.8, (turn * 1.3).sin() * 3.0];
            let camera = if n % 3 == 0 { Camera { at, yaw: turn * 40.0, span: 2.0, ..Camera::default() } } else { Camera { at, eye: Some(eye), fov: 40.0 + turn, shift: 0.2, ..Camera::default() } };
            let mut lens = Lens::of(&camera, 120.0, 80.0, 1.0);
            if n % 4 == 0 {
                (lens.jump, lens.grid) = (1.0, 2.0);
            }
            let fill = Fill { world: &world, lumps: &world.lumps, lens: &lens, w: 120, h: 80, mark: 0, skip: None, near: None, only: None };
            fill.place(1, &mut scratch, false);
            let kept: Vec<u32> = scratch.parts.iter().flat_map(|p| &p.tris).map(|d| d.t).collect();
            fewer += usize::from(kept.len() < world.nt());
            let missing = all(&world, &lens, 120, 80).tris.into_iter().filter(|d| kept.binary_search(&d.t).is_err());
            let (mut key, mut ids) = (vec![-1e9; 9600], vec![-1; 9600]);
            for d in missing {
                assert!(!fill.covers(&d, &mut key, &mut ids), "view {n}, triangle {}", d.t);
            }
        }
        assert!(fewer > 40);
    }

    #[test]
    fn what_jobs_ask_is_left_out_as_what_is_asked_before_them() {
        let _share = crate::crew::sharing_from(2);
        let world = yard::world();
        let lens = Lens::of(&Camera { span: 6.0, ..Camera::default() }, 120.0, 80.0, 1.0);
        let skip = |p: usize, m: usize| (p + m) % 3 == 0;
        let fill = |skip| Fill { world: &world, lumps: &world.lumps, lens: &lens, w: 120, h: 80, mark: 0, skip, near: None, only: None };
        let [mut before, mut within, mut all] = [0, 1, 2].map(|_| vec![-1e9_f32; 9600]);
        fill(Some(&skip)).run_on(4, &mut Scratch::default(), true, &mut before, None);
        fill(None).run_shared(4, &mut Scratch::default(), true, &mut within, None, &skip);
        fill(None).run_on(4, &mut Scratch::default(), true, &mut all, None);
        assert!(before == within && before != all);
    }
}
