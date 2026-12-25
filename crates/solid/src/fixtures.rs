//! Reads what `spikes/world-2d5/fixtures.mjs` wrote from the mock-up, and says where a mesh made here differs.
//!
//! Used by the examples named `compare` and by tests that are given a folder of fixtures; nothing of the game uses it.
#![cfg(feature = "mockup")]
use crate::json::Val;
use crate::mesh::{Hit, Mesh};
use std::path::Path;

/// One file of arrays; a slot `{at, n, as}` of the JSON beside it says what lies where.
pub struct Bin {
    bytes: Vec<u8>,
}
impl Bin {
    pub fn read(path: &Path) -> Result<Bin, String> {
        std::fs::read(path).map(|bytes| Bin { bytes }).map_err(|e| format!("{}: {e}", path.display()))
    }
    fn span(&self, slot: &Val, size: usize) -> &[u8] {
        let (at, n) = (slot.n("at") as usize, slot.n("n") as usize);
        self.bytes.get(at..at + n * size).unwrap_or(&[])
    }
    pub fn f32s(&self, slot: &Val) -> Vec<f32> {
        self.span(slot, 4).as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
    }
    pub fn i32s(&self, slot: &Val) -> Vec<i32> {
        self.span(slot, 4).as_chunks::<4>().0.iter().map(|b| i32::from_le_bytes(*b)).collect()
    }
    pub fn u16s(&self, slot: &Val) -> Vec<u16> {
        self.span(slot, 2).as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect()
    }
    pub fn u8s(&self, slot: &Val) -> Vec<u8> {
        self.span(slot, 1).to_vec()
    }
}

/// Reads a JSON file.
pub fn read_json(path: &Path) -> Result<Val, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Val::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Where a texture is asked: places on the surface and two sizes of a point, the same as in `fixtures.mjs`.
pub fn asks() -> Vec<[f64; 3]> {
    use crate::math::hash;
    (0..24).map(|i| [hash(i as f64 * 3.3 + 1.0) * 3.0 - 1.0, hash(i as f64 * 7.7 + 2.0) * 3.0 - 1.0, if i % 2 == 1 { 0.02 } else { 0.002 }]).collect()
}

/// How far two numbers may lie apart: places of corners are kept in 32 bits, and a sine may differ in its last bit.
pub const NEAR: f64 = 4e-5;

fn apart(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(1.0)
}

/// Everything in which a mesh differs from the one the mock-up made; empty when they are the same.
pub fn mesh_gaps(mesh: &Mesh, want: &Val, bin: &Bin) -> Vec<String> {
    let mut gaps = Vec::new();
    let (nv, nt) = (want.n("nv") as usize, want.n("nt") as usize);
    if mesh.nv() != nv || mesh.nt() != nt {
        gaps.push(format!("corners {} for {nv}, triangles {} for {nt}", mesh.nv(), mesh.nt()));
        return gaps;
    }
    let v = bin.f32s(want.at("v"));
    let mut worst = [0.0_f64; 3];
    let mut first = [usize::MAX; 3];
    for (n, (a, b)) in mesh.v.iter().zip(&v).enumerate() {
        let what = match n % 8 {
            0..=2 => 0,
            3..=5 => 1,
            _ => 2,
        };
        let d = apart(f64::from(*a), f64::from(*b));
        if d > worst[what] {
            worst[what] = d;
            first[what] = n / 8;
        }
    }
    for (what, name) in ["place", "slope", "surface place"].iter().enumerate() {
        // a slope is a direction of length one: a little more room for it
        if worst[what] > if what == 1 { NEAR * 5.0 } else { NEAR } {
            gaps.push(format!("{name} of a corner differs by {:.2e} (corner {})", worst[what], first[what]));
        }
    }
    let i = bin.i32s(want.at("i"));
    if let Some(t) = mesh.i.iter().zip(&i).position(|(a, b)| *a as i32 != *b) {
        gaps.push(format!("triangle {} has other corners", t / 3));
    }
    if let Some(t) = mesh.tm.iter().zip(bin.u16s(want.at("tm"))).position(|(a, b)| *a != b) {
        gaps.push(format!("triangle {t} has another material"));
    }
    if let Some(t) = mesh.tp.iter().zip(bin.u16s(want.at("tp"))).position(|(a, b)| *a != b) {
        gaps.push(format!("triangle {t} belongs to another part"));
    }
    let mats = want.at("mats").list();
    if mats.len() != mesh.mats.len() {
        gaps.push(format!("{} materials for {}", mesh.mats.len(), mats.len()));
    }
    let asked = asks();
    for (n, (m, w)) in mesh.mats.iter().zip(mats).enumerate() {
        let c: [f64; 3] = w.at("c").row();
        if m.c != c || m.kind.name() != w.s("kind") {
            gaps.push(format!("material {n} is {:?} {} for {:?} {}", m.c, m.kind.name(), c, w.s("kind")));
        }
        if m.weight != w.n("weight") || apart(m.glow, w.n("glow")) > 1e-9 || m.always != w.at("always").truthy() || m.through != w.at("through").truthy() {
            gaps.push(format!("material {n}: weight {} glow {} always {} through {}, wanted {} {} {} {}", m.weight, m.glow, m.always, m.through, w.n("weight"), w.n("glow"), w.at("always").truthy(), w.at("through").truthy()));
        }
        match (&m.tex, w.at("tex").list()) {
            (None, []) => {}
            (Some(_), []) => gaps.push(format!("material {n} has a texture and should have none")),
            (None, _) => gaps.push(format!("material {n} lacks its texture")),
            (Some(tex), answers) => {
                for (a, ans) in asked.iter().zip(answers) {
                    let mut q = Hit { m: n, l: 0.0, px: a[2], x: a[0] * 1.3, y: 0.2, z: a[1] * 0.7 };
                    tex(a[0], a[1], &mut q);
                    let [l, to]: [f64; 2] = ans.row();
                    if (q.l - l).abs() > 1e-6 || q.m != to as usize {
                        gaps.push(format!("texture of material {n} at ({:.3}, {:.3}) point {}: light {:.6} material {}, wanted {:.6} {}", a[0], a[1], a[2], q.l, q.m, l, to));
                        break;
                    }
                }
            }
        }
    }
    let names: Vec<&str> = want.at("parts").list().iter().filter_map(Val::text).collect();
    if names != mesh.parts.iter().map(String::as_str).collect::<Vec<_>>() {
        gaps.push(format!("parts {:?} for {:?}", mesh.parts, names));
    }
    let tags: Vec<&str> = want.at("tagOf").list().iter().filter_map(Val::text).collect();
    if tags != mesh.tag_of.iter().map(String::as_str).collect::<Vec<_>>() {
        gaps.push(format!("tags of parts {:?} for {:?}", mesh.tag_of, tags));
    }
    let lamps = want.at("lamps").list();
    if lamps.len() != mesh.lamps.len() {
        gaps.push(format!("{} lamps for {}", mesh.lamps.len(), lamps.len()));
    }
    for (n, (l, w)) in mesh.lamps.iter().zip(lamps).enumerate() {
        let (p, c): ([f64; 3], [f64; 3]) = (w.at("p").row(), w.at("color").row());
        let far = (0..3).any(|a| apart(l.p[a], p[a]) > NEAR);
        if far || l.color != c || l.reach != w.n("reach") || l.strength != w.n("strength") || l.when.name() != w.s("when") {
            gaps.push(format!("lamp {n} is {l:?}, wanted {}", w.write()));
        }
    }
    gaps
}

/// Where two values differ, as a path into them; `None` when they say the same. Numbers may lie `NEAR` apart, the
/// keys of a map must come in the same order.
pub fn val_gap(got: &Val, want: &Val) -> Option<String> {
    fn walk(got: &Val, want: &Val, path: &mut String) -> bool {
        match (got, want) {
            (Val::Num(a), Val::Num(b)) => apart(*a, *b) <= NEAR,
            (Val::List(a), Val::List(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b).enumerate().all(|(n, (x, y))| {
                        let keep = path.len();
                        path.push_str(&format!("[{n}]"));
                        let same = walk(x, y, path);
                        if same {
                            path.truncate(keep);
                        }
                        same
                    })
            }
            (Val::Map(a), Val::Map(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b).all(|((k, x), (l, y))| {
                        let keep = path.len();
                        path.push_str(&format!(".{k}"));
                        let same = k == l && walk(x, y, path);
                        if same {
                            path.truncate(keep);
                        }
                        same
                    })
            }
            (a, b) => a == b,
        }
    }
    let mut path = String::new();
    (!walk(got, want, &mut path)).then(|| format!("at `{path}`: {} for {}", got.write(), want.write()))
}
