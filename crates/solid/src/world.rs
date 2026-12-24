//! The world: the triangles of all things in one list (`World` of `spikes/world-2d5/draw.js`).
use crate::math::{mul, V3, RAD};
use crate::mesh::{Lamp, Material, Mesh};

/// One thing taken into a world: which triangles and corners are its own, and the box round them.
#[derive(Clone, Debug)]
pub struct Lump {
    pub t0: usize,
    pub t1: usize,
    pub v0: usize,
    pub v1: usize,
    pub lo: V3,
    pub hi: V3,
    /// Too wide to fit the shadows to.
    pub ground: bool,
    /// The number of the thing in its scene, -1 for none.
    pub thing: i32,
    /// A crown of leaves: left out when the eye stands in it.
    pub airy: bool,
    /// A thing that can be used.
    pub useful: bool,
    /// The part of the thing that lives by itself, as its door.
    pub part: String,
    /// Throws no shadow of its own while it moves, as a flame.
    pub quiet: bool,
    /// Whether it stands in the sun: set anew for every moment by the view.
    pub sun: bool,
}

/// How a thing is taken into a world.
#[derive(Clone, Debug)]
pub struct Take {
    pub at: V3,
    /// Degrees round the standing axis.
    pub turn: f64,
    pub scale: f64,
    pub ground: bool,
    pub thing: i32,
    pub airy: bool,
    pub quiet: bool,
    pub useful: bool,
    pub part: String,
}
impl Default for Take {
    fn default() -> Take {
        Take { at: [0.0; 3], turn: 0.0, scale: 1.0, ground: false, thing: -1, airy: false, quiet: false, useful: false, part: String::new() }
    }
}

const FAR: f64 = 1e9;

#[derive(Clone, Debug)]
pub struct World {
    pub v: Vec<f32>,
    pub i: Vec<u32>,
    pub tm: Vec<u16>,
    pub tp: Vec<u16>,
    pub mats: Vec<Material>,
    /// The tag of each part.
    pub part_tag: Vec<String>,
    pub lamps: Vec<Lamp>,
    pub lumps: Vec<Lump>,
    /// Triangles from here on belong to things that can be used; `usize::MAX` when there are none.
    pub use_from: usize,
    /// The box round all that is not ground.
    pub lo: V3,
    pub hi: V3,
}
impl Default for World {
    fn default() -> World {
        World::new()
    }
}

impl World {
    pub fn new() -> World {
        World { v: Vec::new(), i: Vec::new(), tm: Vec::new(), tp: Vec::new(), mats: Vec::new(), part_tag: Vec::new(), lamps: Vec::new(), lumps: Vec::new(), use_from: usize::MAX, lo: [FAR; 3], hi: [-FAR; 3] }
    }
    pub fn clear(&mut self) -> &mut World {
        self.v.clear();
        self.i.clear();
        self.tm.clear();
        self.tp.clear();
        self.mats.clear();
        self.part_tag.clear();
        self.lamps.clear();
        self.lumps.clear();
        self.use_from = usize::MAX;
        self.lo = [FAR; 3];
        self.hi = [-FAR; 3];
        self
    }
    pub fn nv(&self) -> usize {
        self.v.len() / 8
    }
    pub fn nt(&self) -> usize {
        self.tm.len()
    }

    /// Takes the triangles of a thing in, moved, turned and scaled. All things that can be used are taken in last,
    /// so that a triangle from `use_from` on belongs to one.
    pub fn take(&mut self, k: &Mesh, o: &Take) -> &mut World {
        self.take_part(k, o, true)
    }
    /// Only the lamps of a thing: what is left out of a picture still gives its light.
    pub fn take_lamps(&mut self, k: &Mesh, o: &Take) -> &mut World {
        self.take_part(k, o, false)
    }
    fn take_part(&mut self, k: &Mesh, o: &Take, solid: bool) -> &mut World {
        let (s, c) = (o.turn * RAD).sin_cos();
        let (at, scale) = (o.at, o.scale);
        for l in &k.lamps {
            let p = mul(l.p, scale);
            self.lamps.push(Lamp { p: [p[0] * c + p[2] * s + at[0], p[1] + at[1], p[2] * c - p[0] * s + at[2]], ..*l });
        }
        if !solid {
            // the mock-up counts one part for it all the same, and the parts after it are numbered from there
            self.part_tag.push(String::new());
            return self;
        }
        let (n0, t0, m0, p0) = (self.nv(), self.nt(), self.mats.len(), self.part_tag.len());
        let (mut lo, mut hi) = ([FAR; 3], [-FAR; 3]);
        self.v.reserve(k.v.len());
        for q in k.v.as_chunks::<8>().0 {
            let (x, y, z) = (f64::from(q[0]) * scale, f64::from(q[1]) * scale, f64::from(q[2]) * scale);
            // the box is measured before the places are kept in 32 bits, as the mock-up measures it
            let p = [x * c + z * s + at[0], y + at[1], z * c - x * s + at[2]];
            let (nx, nz) = (f64::from(q[3]), f64::from(q[5]));
            self.v.extend([p[0] as f32, p[1] as f32, p[2] as f32, (nx * c + nz * s) as f32, q[4], (nz * c - nx * s) as f32, q[6], q[7]]);
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let mut most = 0;
        for t in 0..k.nt() {
            self.i.extend([k.i[t * 3] + n0 as u32, k.i[t * 3 + 1] + n0 as u32, k.i[t * 3 + 2] + n0 as u32]);
            self.tm.push(k.tm[t] + m0 as u16);
            let p = usize::from(k.tp[t]);
            most = most.max(p);
            self.tp.push((p + p0) as u16);
        }
        for m in &k.mats {
            self.mats.push(Material { base: m0, ..m.clone() });
        }
        for p in 0..k.parts.len().max(most + 1) {
            self.part_tag.push(k.tag_of.get(p).cloned().unwrap_or_default());
        }
        if k.nt() == 0 {
            // nothing to draw: its corners are not kept either
            self.v.truncate(n0 * 8);
            return self;
        }
        self.lumps.push(Lump { t0, t1: self.nt(), v0: n0, v1: self.nv(), lo, hi, ground: o.ground, thing: o.thing, airy: o.airy, useful: o.useful, part: o.part.clone(), quiet: o.quiet, sun: false });
        if o.useful && t0 < self.use_from {
            self.use_from = t0;
        }
        if !o.ground {
            for a in 0..3 {
                self.lo[a] = self.lo[a].min(lo[a]);
                self.hi[a] = self.hi[a].max(hi[a]);
            }
        }
        self
    }
    /// Whether nothing but ground has been taken in.
    pub fn bare(&self) -> bool {
        self.lo[0] > self.hi[0]
    }
}
