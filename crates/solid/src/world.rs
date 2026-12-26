//! The world: the triangles of all things in one list (`World` of `spikes/world-2d5/draw.js`).
use crate::math::{mul, V3, RAD};
use crate::mesh::{Lamp, Material, Mesh};

/// Triangles that follow each other in one lump, and the box round them: what is not seen is passed over patch by patch.
#[derive(Clone, Debug)]
pub struct Patch {
    pub t0: usize,
    pub t1: usize,
    /// All its corners lie from here on, and before `v1`.
    pub v0: usize,
    pub v1: usize,
    pub lo: V3,
    pub hi: V3,
}
/// The most triangles of a patch.
const PATCH: usize = 48;

/// One thing taken into a world: which triangles and corners are its own, and the box round them.
#[derive(Clone, Debug)]
pub struct Lump {
    pub t0: usize,
    pub t1: usize,
    pub v0: usize,
    pub v1: usize,
    /// Its patches in the world, from `p0` on and before `p1`.
    pub p0: usize,
    pub p1: usize,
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

/// A world numbers its materials and its parts in 16 bits. Equal materials are not merged: a texture names another one
/// counted from the first of its thing, and a point of a picture votes among the materials of different things.
const NUMBERS: usize = 1 << 16;
/// Stops before a number would wrap round to another material or part.
fn room(materials: usize, parts: usize) {
    assert!(materials <= NUMBERS, "a world has room for {NUMBERS} materials, {materials} are asked");
    assert!(parts <= NUMBERS, "a world has room for {NUMBERS} parts, {parts} are asked");
}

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
    /// The triangles of all lumps in patches, in their order.
    pub patches: Vec<Patch>,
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
        World { v: Vec::new(), i: Vec::new(), tm: Vec::new(), tp: Vec::new(), mats: Vec::new(), part_tag: Vec::new(), lamps: Vec::new(), lumps: Vec::new(), patches: Vec::new(), use_from: usize::MAX, lo: [FAR; 3], hi: [-FAR; 3] }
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
        self.patches.clear();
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
    /// About how many bytes it takes; the pictures of its materials are shared with the solids.
    pub fn bytes(&self) -> usize {
        self.v.len() * 4 + self.i.len() * 4 + self.nt() * 4 + self.mats.len() * size_of::<Material>() + self.patches.len() * size_of::<Patch>()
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
        let most = k.tp.iter().copied().map(usize::from).max().unwrap_or(0);
        let parts = k.parts.len().max(most + 1);
        room(m0 + k.mats.len(), p0 + parts);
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
        for t in 0..k.nt() {
            self.i.extend([k.i[t * 3] + n0 as u32, k.i[t * 3 + 1] + n0 as u32, k.i[t * 3 + 2] + n0 as u32]);
            self.tm.push(k.tm[t] + m0 as u16);
            self.tp.push((usize::from(k.tp[t]) + p0) as u16);
        }
        for m in &k.mats {
            self.mats.push(Material { base: m0, ..m.clone() });
        }
        for p in 0..parts {
            self.part_tag.push(k.tag_of.get(p).cloned().unwrap_or_default());
        }
        if k.nt() == 0 {
            // nothing to draw: its corners are not kept either
            self.v.truncate(n0 * 8);
            return self;
        }
        let patches = self.patches.len();
        for t in (t0..self.nt()).step_by(PATCH) {
            let patch = self.patch(t, self.nt().min(t + PATCH));
            self.patches.push(patch);
        }
        self.lumps.push(Lump { t0, t1: self.nt(), v0: n0, v1: self.nv(), p0: patches, p1: self.patches.len(), lo, hi, ground: o.ground, thing: o.thing, airy: o.airy, useful: o.useful, part: o.part.clone(), quiet: o.quiet });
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
    /// A world of materials alone: those of the things `keep` says yes to, each thing's once and in their order. It
    /// tells a palette whose colours will be seen (`View::draw`) and holds nothing to draw.
    pub fn colours(&self, keep: impl Fn(&Lump) -> bool) -> World {
        let mut out = World::new();
        let mut taken: Vec<usize> = Vec::new();
        for l in self.lumps.iter().filter(|l| l.t1 > l.t0 && keep(l)) {
            let base = self.mats[usize::from(self.tm[l.t0])].base;
            if taken.contains(&base) {
                continue;
            }
            taken.push(base);
            let first = out.mats.len();
            out.mats.extend(self.mats[base..].iter().take_while(|m| m.base == base).map(|m| Material { base: first, ..m.clone() }));
        }
        out
    }
    /// Takes in all that another world has, as if each of its things had been taken in here one after another: so the
    /// parts of a large world can be made on several threads.
    pub fn append(&mut self, mut o: World) -> &mut World {
        let (mats, tags, lumps) = (std::mem::take(&mut o.mats), std::mem::take(&mut o.part_tag), std::mem::take(&mut o.lumps));
        self.join(&o, mats.into_iter(), tags.into_iter(), lumps.into_iter())
    }
    /// `append` of a world that stays where it is.
    pub fn append_ref(&mut self, o: &World) -> &mut World {
        self.join(o, o.mats.iter().cloned(), o.part_tag.iter().cloned(), o.lumps.iter().cloned())
    }
    /// What both do: the materials, tags and lumps of `o` are handed in, taken out of it or copied.
    fn join(&mut self, o: &World, mats: impl ExactSizeIterator<Item = Material>, tags: impl ExactSizeIterator<Item = String>, lumps: impl Iterator<Item = Lump>) -> &mut World {
        let (n0, t0, m0, p0, k0) = (self.nv(), self.nt(), self.mats.len(), self.part_tag.len(), self.patches.len());
        room(m0 + mats.len(), p0 + tags.len());
        self.v.extend_from_slice(&o.v);
        self.i.extend(o.i.iter().map(|i| i + n0 as u32));
        self.tm.extend(o.tm.iter().map(|m| m + m0 as u16));
        self.tp.extend(o.tp.iter().map(|p| p + p0 as u16));
        self.mats.extend(mats.map(|m| Material { base: m.base + m0, ..m }));
        self.part_tag.extend(tags);
        self.lamps.extend_from_slice(&o.lamps);
        self.patches.extend(o.patches.iter().map(|p| Patch { t0: p.t0 + t0, t1: p.t1 + t0, v0: p.v0 + n0, v1: p.v1 + n0, ..p.clone() }));
        self.lumps.extend(lumps.map(|l| Lump { t0: l.t0 + t0, t1: l.t1 + t0, v0: l.v0 + n0, v1: l.v1 + n0, p0: l.p0 + k0, p1: l.p1 + k0, ..l }));
        if o.use_from < usize::MAX {
            self.use_from = self.use_from.min(o.use_from + t0);
        }
        for a in 0..3 {
            self.lo[a] = self.lo[a].min(o.lo[a]);
            self.hi[a] = self.hi[a].max(o.hi[a]);
        }
        self
    }
    fn patch(&self, t0: usize, t1: usize) -> Patch {
        let mut p = Patch { t0, t1, v0: usize::MAX, v1: 0, lo: [FAR; 3], hi: [-FAR; 3] };
        for n in self.i[t0 * 3..t1 * 3].iter().map(|&n| n as usize) {
            (p.v0, p.v1) = (p.v0.min(n), p.v1.max(n + 1));
            for a in 0..3 {
                let v = f64::from(self.v[n * 8 + a]);
                (p.lo[a], p.hi[a]) = (p.lo[a].min(v), p.hi[a].max(v));
            }
        }
        p
    }
    /// Whether nothing but ground has been taken in.
    pub fn bare(&self) -> bool {
        self.lo[0] > self.hi[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Stuff;

    #[test]
    fn the_colours_of_a_world_are_those_of_the_things_kept() {
        let thing = |colours: &[&str]| {
            let mut k = crate::Kit::new();
            for (i, c) in colours.iter().enumerate() {
                let m = k.mat(*c, Stuff::Cloth, None);
                k.block("part", m, [i as f64, 0.0, 0.0], [0.5, 0.5, 0.5], Default::default());
            }
            k.mesh
        };
        let (a, b) = (thing(&["#102030", "#405060"]), thing(&["#708090"]));
        let mut w = World::new();
        w.take(&a, &Take { thing: 1, ..Take::default() });
        w.take(&b, &Take { at: [5.0, 0.0, 0.0], thing: 2, ..Take::default() });
        // of one thing: its materials in their order, counted from its first, and nothing to draw
        let one = w.colours(|l| l.thing == 2);
        assert_eq!((one.mats.len(), one.nt(), one.nv(), one.lumps.len()), (b.mats.len(), 0, 0, 0));
        assert!(one.mats.iter().zip(&b.mats).all(|(x, y)| x.c == y.c && x.kind == y.kind && x.base == 0));
        assert!(one.mats.iter().any(|m| m.c == [112.0, 128.0, 144.0]) && one.mats.iter().all(|m| m.c != [16.0, 32.0, 48.0]));
        // of both: one after the other; of none: nothing
        let both = w.colours(|_| true);
        assert_eq!(both.mats.len(), a.mats.len() + b.mats.len());
        assert!(both.mats[..a.mats.len()].iter().all(|m| m.base == 0) && both.mats[a.mats.len()..].iter().all(|m| m.base == a.mats.len()));
        assert!(w.colours(|_| false).mats.is_empty());
    }

    fn many(n: usize) -> Mesh {
        let one = Material { c: [1.0; 3], kind: Stuff::Wood, tex: None, weight: 1.0, glow: 0.0, always: false, through: false, base: 0 };
        Mesh { mats: vec![one; n], ..Mesh::default() }
    }

    #[test]
    fn materials_fill_every_number_of_16_bits() {
        let mut w = World::new();
        w.take(&many(40_000), &Take::default()).take(&many(25_536), &Take::default());
        assert_eq!(w.mats.len(), NUMBERS);
    }

    #[test]
    #[should_panic(expected = "room for 65536 materials")]
    fn one_material_too_many_is_said_and_not_wrapped() {
        let mut w = World::new();
        w.take(&many(40_000), &Take::default()).take(&many(25_537), &Take::default());
    }

    #[test]
    #[should_panic(expected = "room for 65536 materials")]
    fn a_world_appended_has_the_same_room() {
        let (mut a, mut b) = (World::new(), World::new());
        a.take(&many(40_000), &Take::default());
        b.take(&many(40_000), &Take::default());
        a.append(b);
    }

    #[test]
    fn a_world_appended_from_a_borrow_is_the_same() {
        let part = crate::yard::world();
        let (mut moved, mut borrowed) = (crate::yard::world(), crate::yard::world());
        moved.append(part.clone());
        borrowed.append_ref(&part);
        let all = |w: &World| {
            let mats: Vec<_> = w.mats.iter().map(|m| (m.c, m.kind, m.base, m.weight, m.glow, m.always, m.through, m.tex.is_some())).collect();
            let patches: Vec<_> = w.patches.iter().map(|p| (p.t0, p.t1, p.v0, p.v1, p.lo, p.hi)).collect();
            let lumps: Vec<_> = w.lumps.iter().map(|l| (l.t0, l.t1, l.v0, l.v1, l.p0, l.p1, l.lo, l.hi, l.thing, l.part.clone())).collect();
            format!("{:?}", (&w.v, &w.i, &w.tm, &w.tp, &w.part_tag, mats, patches, lumps, w.lamps.len(), w.use_from, w.lo, w.hi))
        };
        assert_eq!(moved.nt(), 2 * part.nt());
        assert!(all(&moved) == all(&borrowed));
    }
}
