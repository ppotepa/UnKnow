//! The woven cloth on a rod.
use super::{alone, wall_thing};
use crate::furniture::parts::{beam, bx, cloth, iron, lump, round_rod, wd};
use crate::kinds::{range, Choice, Kind};
use solid::math::noise;
use solid::mesh;
use solid::tex::{seen_at, Wood};
use solid::{Draw, Kit, SheetOpt, Stuff, Val};

/// A hanging with its rod, knobs and tassels.
fn hanging(k: &mut Kit, d: &Val, r: &mut Draw) {
    alone(k, d, r);
    let (long, tall) = (d.n("long"), d.n("tall"));
    let top = 2.04;
    let a = *r.of(&["#7a3f38", "#3f5570", "#6a5a34", "#4f5f48", "#63465a"]);
    let b_colour = *r.of(&["#c4ad7c", "#b48a4e", "#9a5a44"]);
    let b = cloth(k, b_colour);
    let edge = cloth(k, "#45372c");
    let seed = r.next() * 9.0;
    let pattern = match d.s("weave") {
        "bands" => 0,
        "checks" => 1,
        _ => 2,
    };
    let weave = mesh::tex(move |u, w, q| {
        if u.min(long - u) < 0.06 || w < 0.07 || tall - w < 0.07 {
            q.m = edge;
        } else if pattern == 0 {
            let s = ((w / 0.29) + seed) % 1.0;
            if s < 0.16 || (s > 0.3 && s < 0.36) {
                q.m = b;
            }
        } else if pattern == 1 {
            if ((u / 0.14).floor() + (w / 0.14).floor()) % 3.0 == 0.0 {
                q.m = b;
            }
        } else if ((w + ((u / 0.16) % 1.0 - 0.5).abs() * 0.16) / 0.2) % 1.0 < 0.3 {
            q.m = b;
        }
        q.l += (noise(u * 22.0, w * 22.0) - 0.5) * 0.14 * seen_at(0.03, q.px) + (noise(u * 3.0 + seed, w * 3.0) - 0.5) * 0.1;
    });
    let m = k.mat(a, Stuff::Cloth, weave);
    let rod = wd(k, "#54392a", Wood::default());
    k.tube("rod", rod, &[[-long / 2.0 - 0.07, top, 0.045], [long / 2.0 + 0.07, top, 0.045]], &[0.018], round_rod(7));
    for s in [-1.0, 1.0] {
        let knob = iron(k);
        k.ball("knob", knob, [s * (long / 2.0 + 0.085), top, 0.045], [0.028; 3], lump(4, 7));
        let bracket = iron(k);
        bx(k, "bracket", bracket, [s * (long / 2.0 + 0.03), top - 0.012, 0.022], [0.018, 0.024, 0.045]);
    }
    let at = |s: f64, t: f64| {
        [
            (t - 0.5) * long,
            top - 0.012 - s * tall + if s > 0.98 { (t * 14.0 + seed).sin() * 0.01 } else { 0.0 },
            0.038 + 0.014 * (t * long * 19.0 + seed).sin() * (s * 3.0).min(1.0) + 0.008,
        ]
    };
    let uv = |s: f64, t: f64| [t * long, s * tall];
    k.sheet("hanging", m, 6, 14, at, SheetOpt { uv: Some(&uv), out: Some([0.0, 0.0, 1.0]), closed: false });
    for i in 0..=18 {
        let p = at(1.0, f64::from(i) / 18.0);
        let end = [p[0] + r.within(-0.01, 0.01), p[1] - r.within(0.05, 0.08), p[2]];
        beam(k, "tassel", b, p, end, 0.012, 0.008);
    }
}

/// Adds the wall cloth.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(wall_thing(
        "wallCloth",
        "Wall cloth",
        vec![range("long", "Width", 1.2, 0.7, 1.8, 0.05), range("tall", "Drop", 1.0, 0.6, 1.3, 0.05)],
        vec![Choice::new("weave", "Weave", &["bands", "checks", "waves"])],
        hanging,
    ));
}
