//! What every solid must be, whatever it shows: the mesh checks of `spikes/world-2d5/check.mjs` (its timing and its
//! ready scenes are not translated).
use crate::kinds::Kind;
use crate::shapes::seed_of;
use solid::math::{fixed, round};
use solid::{Mesh, Val};

/// How far a part may stand from the ground or from another part and still count as touching.
const NEAR: f64 = 0.02;

/// The most triangles a kind may have with this description.
pub fn budget_of(kind: &Kind, d: &Val) -> f64 {
    kind.budget(d)
}

/// The solid of a description of a kind, built anew.
fn built(kind: &Kind, d: &Val) -> Mesh {
    kind.kit(d).mesh
}

/// Whether two meshes differ in their corners, triangles or the materials of their triangles.
pub fn differs(p: &Mesh, q: &Mesh) -> bool {
    p.nv() != q.nv() || p.i != q.i || p.tm != q.tm || p.v.iter().zip(&q.v).any(|(a, b)| a != b && !(a.is_nan() && b.is_nan()))
}

/// The first thing wrong with the numbers of a mesh, if any.
fn broken(k: &Mesh) -> Option<String> {
    for (i, v) in k.v.iter().enumerate() {
        if !v.is_finite() {
            let normal = if i % 8 > 2 && i % 8 < 6 { " (normal)" } else { "" };
            return Some(format!("NaN or infinite number in vertex {}{normal}", i / 8));
        }
    }
    if let Some(i) = k.i.iter().position(|&c| c as usize >= k.nv()) {
        return Some(format!("index out of range in triangle {}", i / 3));
    }
    for t in 0..k.nt() {
        let (part, mat) = (usize::from(k.tp[t]), k.mats.get(usize::from(k.tm[t])));
        if part >= k.parts.len() {
            return Some(format!("bad part on triangle {t}"));
        }
        if !mat.is_some_and(|m| m.c.iter().all(|c| c.is_finite())) {
            return Some(format!("bad material on triangle {t} of part {}", k.parts[part]));
        }
    }
    None
}

/// The box of each part, `[x0, y0, z0, x1, y1, z1]`; a part without triangles keeps the empty box.
fn boxes(k: &Mesh) -> Vec<[f64; 6]> {
    let mut all = vec![[1e9, 1e9, 1e9, -1e9, -1e9, -1e9]; k.parts.len()];
    for t in 0..k.nt() {
        let b = &mut all[usize::from(k.tp[t])];
        for c in 0..3 {
            let p = k.place(k.i[t * 3 + c] as usize);
            for j in 0..3 {
                b[j] = f64::min(b[j], p[j]);
                b[j + 3] = f64::max(b[j + 3], p[j]);
            }
        }
    }
    all
}

/// The parts that neither stand on the ground nor touch (boxes within 2 cm) a part that does, by name.
pub fn loose(k: &Mesh) -> Vec<String> {
    let all = boxes(k);
    let mut held: Vec<bool> = all.iter().map(|b| b[1] <= NEAR).collect();
    let mut todo: Vec<usize> = (0..held.len()).filter(|&i| held[i]).collect();
    while let Some(at) = todo.pop() {
        let p = all[at];
        for (i, q) in all.iter().enumerate() {
            if !held[i] && q[0] <= 1e8 && (0..3).all(|j| q[j] <= p[j + 3] + NEAR && q[j + 3] >= p[j] - NEAR) {
                held[i] = true;
                todo.push(i);
            }
        }
    }
    let loose = k.parts.iter().enumerate().filter(|&(i, _)| !held[i] && all[i][0] < 1e8);
    loose.map(|(_, n)| n.strip_suffix('|').unwrap_or(n).to_string()).collect()
}

/// Everything wrong with the solid of `d`, one line each, `what: text`. `mesh` is that solid; the description is
/// built again to see that it gives the same triangles, and, for the first three seeds, with another seed.
pub fn faults_of(mesh: &Mesh, kind: &Kind, d: &Val) -> Vec<String> {
    if let Some(bad) = broken(mesh) {
        return vec![format!("broken: {bad}")];
    }
    let mut faults = Vec::new();
    if mesh.nt() == 0 {
        faults.push("empty: no triangles".to_string());
    }
    let empty: Vec<&str> = boxes(mesh).iter().zip(&mesh.parts).filter(|(b, _)| b[0] > 1e8).map(|(_, n)| n.as_str()).collect();
    if !empty.is_empty() {
        faults.push(format!("hollow: parts without triangles: {}", empty.join(", ")));
    }
    if differs(mesh, &built(kind, d)) {
        faults.push("unstable: the same description gives other triangles".to_string());
    }
    if seed_of(d) <= 3.0 && kind.group.varies() {
        let mut other = d.clone();
        other.set("seed", seed_of(d) + 100.0);
        if !differs(mesh, &built(kind, &other)) {
            faults.push("same: another seed (+100) gives the same triangles".to_string());
        }
    }
    let top = budget_of(kind, d);
    if mesh.nt() as f64 > top {
        faults.push(format!("budget: {} triangles, budget {}", mesh.nt(), round(top)));
    }
    if kind.group.outdoors() {
        let low = (0..mesh.nv()).fold(1e9, |low: f64, i| low.min(mesh.place(i)[1]));
        if low > 0.01 {
            faults.push(format!("floats: lowest point {} cm over the ground", fixed(low * 100.0, 1)));
        }
        if low < -0.35 {
            faults.push(format!("sunk: lowest point {} cm under the ground", fixed(-low * 100.0, 1)));
        }
    }
    if kind.name != "ground" {
        let names = loose(mesh);
        if !names.is_empty() {
            faults.push(format!("floating: parts touching nothing that stands: {}", names.join(", ")));
        }
    }
    faults
}
