//! A place on a triangle: its slope, its place on the surface, its material, and how the light shapes it (`read` and
//! `shape` of the mock-up's painter).
use super::painter::Painter;
use super::tones::Toned;
use crate::math::{mix, noise, step, V3};
use crate::mesh::{Material, Stuff};
use crate::world::World;

/// A world as the painter reads it.
pub(super) struct Side<'a> {
    pub world: &'a World,
    /// The corners, eight numbers each.
    corners: &'a [[f32; 8]],
    tones: &'a [Toned],
}
/// A material with its colours.
#[derive(Clone, Copy)]
pub(super) struct Tint<'a> {
    pub m: &'a Material,
    pub tones: &'a Toned,
}
impl Tint<'_> {
    /// Whether both are one material of one world.
    pub fn is(&self, other: &Tint) -> bool {
        std::ptr::eq(self.m, other.m)
    }
    /// Leaves and grass, which let some light through.
    pub fn leafy(&self) -> bool {
        matches!(self.m.kind, Stuff::Leaf | Stuff::Grass)
    }
}
impl<'a> Side<'a> {
    pub fn new(world: &'a World, tones: &'a [Toned]) -> Side<'a> {
        Side { world, corners: world.v.as_chunks::<8>().0, tones }
    }
    pub fn tint(&self, m: usize) -> Tint<'a> {
        Tint { m: &self.world.mats[m], tones: &self.tones[m] }
    }
    /// The material `m` counted within the thing that `of` belongs to; `of` itself when there is none.
    pub fn named(&self, of: Tint<'a>, m: usize) -> Tint<'a> {
        let at = of.m.base + m;
        if at < self.world.mats.len() {
            self.tint(at)
        } else {
            of
        }
    }
}

/// What `read` finds at a place.
pub(super) struct Spot {
    /// The slope, turned to the side that is seen.
    pub slope: V3,
    /// Below 0 where the back of the triangle is seen, down to -1.
    pub turned: f64,
    /// The place on the surface.
    pub u: f64,
    pub w: f64,
    /// The number of the material in its world.
    pub m: usize,
}

/// What `read` needs of a triangle wherever on it a place lies.
#[derive(Clone, Copy, Default)]
pub(super) struct Face {
    /// Its corners.
    a: [f64; 8],
    b: [f64; 8],
    c: [f64; 8],
    /// Two edges, their products, and one over the determinant of these.
    e1: V3,
    e2: V3,
    d11: f64,
    d12: f64,
    d22: f64,
    k: f64,
    /// The slope of the triangle itself, not one long, and one over its length; only where facets are asked.
    f: V3,
    over_f: f64,
}
/// So many faces a thread keeps; a power of two.
const FACES: usize = 64;
/// The faces a thread has met in this call: neighbouring points mostly lie on one.
#[derive(Default)]
pub(super) struct Faces(Vec<(i32, Face)>);
impl Faces {
    /// The face of the triangle `t` of a world, whose id on the layer is `id`. Both painters of one call must ask with the
    /// same worlds and `facets`.
    pub fn of(&mut self, side: &Side, t: usize, id: i32, facets: bool) -> &Face {
        if self.0.is_empty() {
            self.0.resize(FACES, (-1, Face::default()));
        }
        let kept = &mut self.0[id as usize % FACES];
        if kept.0 != id {
            *kept = (id, Face::of(side, t, facets));
        }
        &kept.1
    }
}
impl Face {
    fn of(side: &Side, t: usize, facets: bool) -> Face {
        let i = &side.world.i[t * 3..t * 3 + 3];
        let [a, b, c] = [i[0], i[1], i[2]].map(|n| side.corners[n as usize].map(f64::from));
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let (d11, d12, d22) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
        let det = d11 * d22 - d12 * d12;
        let k = 1.0 / if det == 0.0 { 1e-12 } else { det };
        let (mut f, mut over_f) = ([0.0; 3], 0.0);
        if facets {
            f = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            over_f = 1.0 / long(f);
        }
        Face { a, b, c, e1, e2, d11, d12, d22, k, f, over_f }
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn over(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn long(a: V3) -> f64 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if l == 0.0 {
        1.0
    } else {
        l
    }
}

impl Painter<'_> {
    /// Slope, place on the surface and material of the triangle `t`, whose face is `face`, at a place of the world.
    pub(super) fn read(&self, side: &Side, face: &Face, t: usize, pos: V3) -> Spot {
        let Face { a, b, c, e1, e2, d11, d12, d22, k, f, over_f } = face;
        let (d11, d12, d22, k) = (*d11, *d12, *d22, *k);
        let p = [pos[0] - a[0], pos[1] - a[1], pos[2] - a[2]];
        let (p1, p2) = (dot(p, *e1), dot(p, *e2));
        let mut u = (d22 * p1 - d12 * p2) * k;
        let mut s = (d11 * p2 - d12 * p1) * k;
        u = u.clamp(0.0, 1.0);
        if s < 0.0 {
            s = 0.0;
        } else if s > 1.0 - u {
            s = 1.0 - u;
        }
        let r = 1.0 - u - s;
        let at = |n: usize| a[n] * r + b[n] * u + c[n] * s;
        let mut n = [at(3), at(4), at(5)];
        n = over(n, 1.0 / long(n));
        let flatness = self.style.facets;
        if flatness != 0.0 {
            // a flat facet: the slope of the triangle itself
            let k = over_f * if dot(*f, n) < 0.0 { -1.0 } else { 1.0 };
            n = [mix(n[0], f[0] * k, flatness), mix(n[1], f[1] * k, flatness), mix(n[2], f[2] * k, flatness)];
            n = over(n, 1.0 / long(n));
        }
        // the side that is seen
        let lens = &self.layer.t;
        let e = if lens.flat { lens.to_eye } else { [lens.eye[0] - pos[0], lens.eye[1] - pos[1], lens.eye[2] - pos[2]] };
        let mut turned = dot(n, e);
        if turned < 0.0 {
            n = over(n, -1.0);
            if !lens.flat {
                turned /= dot(e, e).sqrt();
            }
        }
        Spot { slope: n, turned, u: at(6), w: at(7), m: usize::from(side.world.tm[t]) }
    }

    /// The shape of a thing in tones, 0 to 1.3: as people have it, without what the place adds.
    pub(super) fn shape(&self, kind: Stuff, n: V3, pos: V3) -> f64 {
        let (r, style, shine) = (&self.layer.t.r, self.style, self.style.shine);
        let on = |a: usize| r[0][a] * n[0] + r[1][a] * n[1] + r[2][a] * n[2];
        let (x, y, z) = (on(0), on(1), on(2));
        let d = x * self.key[0] + y * self.key[1] + z * self.key[2];
        let s = f64::max(0.0, x * self.gleam[0] + y * self.gleam[1] + z * self.gleam[2]);
        let mut l = match kind {
            Stuff::Metal => {
                let (ry, rx) = (2.0 * z * y, 2.0 * z * x);
                let band = (ry - rx * 0.2 + 0.22) / 0.13;
                0.3 + 0.42 * step(-0.25, 0.35, ry - rx * 0.25) - 0.3 * (-(band * band)).exp() + 0.75 * shine * s.powi(22) + 0.12 * d
            }
            Stuff::Glass | Stuff::Water => {
                let f = pos[0] * 0.9 + pos[1] * 1.3 - pos[2] * 0.6;
                0.42 + 0.2 * shine * step(0.55, 0.7, noise(f * 1.7, 3.0)) + 0.25 * shine * s.powi(30)
            }
            Stuff::Leaf | Stuff::Grass => 0.34 + 0.42 * f64::max(0.0, (d + 0.45) / 1.45),
            _ => {
                let l = 0.2 + 0.56 * f64::max(0.0, (d + 0.22) / 1.22) + 0.07 * n[1];
                match kind {
                    Stuff::Hair => l + 0.3 * shine * s.powi(16),
                    Stuff::Leather => l + 0.2 * shine * s.powi(12),
                    Stuff::Skin => l + (0.05 + 0.1 * shine * s.powi(10)),
                    Stuff::Wood | Stuff::Tile | Stuff::Stone if shine > 1.0 => l + 0.3 * (shine - 1.0) * s.powi(9),
                    _ => l,
                }
            }
        };
        if style.rim != 0.0 {
            // a slope one long may measure a last bit more
            l += style.rim * f64::max(0.0, 1.0 - z.abs()).powf(2.5) * step(-0.5, 0.6, x * 0.8 + y * 0.6);
        }
        l
    }
}
