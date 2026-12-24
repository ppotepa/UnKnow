//! Hay and loose straws.
use super::parts::kept;
use solid::math::{add, cross, len, mul, noise, sub, unit, V3};
use solid::mesh;
use solid::tex::seen_at;
use solid::{Draw, Kit, Stuff};

/// The material of a heap of hay, with darker and paler tufts.
pub(crate) fn hay_mat(k: &mut Kit) -> usize {
    let dark = kept(k, "#937a34", Stuff::Cloth, None, "hayd");
    let light = kept(k, "#d9c276", Stuff::Cloth, None, "hayl");
    let tufts = mesh::tex(move |u, w, q| {
        let a = noise(u * 7.0 + w * 22.0, w * 3.0 - u * 5.0);
        if a < 0.34 {
            q.m = dark;
        } else if noise(u * 24.0 - w * 9.0, w * 20.0 + u * 8.0) > 0.66 {
            q.m = light;
        }
        q.l += (noise(u * 34.0 + w * 12.0, w * 9.0) - 0.5) * 0.55 * seen_at(0.03, q.px) + if noise(u * 3.0, w * 9.0) < 0.36 { -0.2 } else { 0.0 };
    });
    kept(k, "#b99b4c", Stuff::Cloth, tufts, "hay")
}

/// Single straws, one thin triangle each, so that a thousand cost little: `at` gives the place and the way out of
/// each; `ground` keeps their far ends above the earth.
pub(crate) fn straws(k: &mut Kit, r: &mut Draw, n: usize, mut at: impl FnMut(&mut Draw) -> (V3, V3), ground: bool) {
    let mut mats = [0; 3];
    for (i, c) in ["#cfb568", "#a98f42", "#dcc884"].into_iter().enumerate() {
        mats[i] = kept(k, c, Stuff::Cloth, None, &format!("blade{i}"));
    }
    for i in 0..n {
        let (p, out) = at(r);
        let l = r.within(0.1, 0.26);
        let x = r.within(-0.9, 0.9);
        let y = r.within(-0.5, 0.6);
        let z = r.within(-0.9, 0.9);
        let mut q = add(p, mul(unit(add(out, [x, y, z])), l));
        if ground {
            q[1] = q[1].max(0.006);
        }
        let e = cross(sub(q, p), [0.0, 1.0, 0.0]);
        let e = mul(if len(e) < 1e-5 { [1.0, 0.0, 0.0] } else { unit(e) }, 0.011);
        k.face("straw", mats[i % 3], &[sub(p, e), add(p, e), q], None);
    }
}
