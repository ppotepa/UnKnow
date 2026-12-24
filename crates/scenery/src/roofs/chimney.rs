//! The chimney: from the hood over the hearth to the cap above the ridge.
use super::build::Roof;
use crate::plan::Plan;
use solid::math::{noise, step, RAD};
use solid::mesh::{tex, Tex};
use solid::tex::{self as t, Rough, Stone};
use solid::{BallOpt, BoxOpt, Draw, Kit, LatheOpt, Stuff, Turn, Val};

/// Builds the chimney of a house and gives the height of its top.
pub fn roof_chimney(k: &mut Kit, d: &Val, p: &Plan, r: &Roof, rnd: &mut Draw) -> f64 {
    let c = p.chimney;
    if c.wide <= 0.0 {
        return p.roof.top;
    }
    let [u, v] = r.shape.local(c.x, c.z);
    let top = (r.surf(u, v) + 2.4).min((r.surf(u, v) + 0.95).max(r.top_y(u) + 0.35));
    let stone = d.is("walls", "stone") || d.n("wealth") < 30.0 && !d.is("walls", "brick");
    let soot = d.is("trade", "smith") || d.is("trade", "baker");
    let brickwork = |dark: f64| -> Tex {
        let body = t::stone(if stone {
            Stone { long: 0.3, high: 0.17, ragged: 0.55, ..Stone::default() }
        } else {
            Stone { long: 0.24, high: 0.09, gap: 0.01, ragged: 0.12, uneven: 0.11, ..Stone::default() }
        });
        let from = top - if soot { 1.1 } else { 0.55 };
        tex(move |uu, w, q| {
            body(uu, w, q);
            q.l -= dark * step(from, top, q.y);
        })
    };
    let col = if stone { "#8f877a" } else { "#9a5a43" };
    let m = k.mat(col, Stuff::Stone, brickwork(if soot { 0.3 } else { 0.14 }));
    let cap = k.mat(if stone { "#77726a" } else { "#857c6f" }, Stuff::Stone, t::rough(Rough { size: 0.1, ..Rough::default() }));
    let black = k.mat("#37302b", Stuff::Stone, None);
    let wide = c.wide;
    let first = p.storeys[0];
    let back = -p.d / 2.0 + p.wall - 0.01;
    let depth = c.z + wide / 2.0 - back;
    let z = back + depth / 2.0;
    let n = p.storeys.len();
    let piece = |k: &mut Kit, y0: f64, y1: f64, tag: &str| {
        if y1 - y0 > 0.02 {
            k.tag(tag, |k| k.block("chimney", m, [c.x, y0, z], [wide, y1 - y0, depth], BoxOpt { shift: y0, ..BoxOpt::default() }));
        }
    };
    let roof_low = r.surf(u, v) - 0.45;
    let mut y = roof_low;
    if c.inside {
        // inside: a hood that narrows into the stack, cut into storeys so a view can lift them away
        let hy = first.y + 1.62;
        k.block("hood", m, [c.x, hy, z], [wide + 0.42, 0.55, depth + 0.14], BoxOpt { taper: [wide / (wide + 0.42), depth / (depth + 0.14)], ..BoxOpt::default() });
        k.block("hood", cap, [c.x, hy - 0.09, z], [wide + 0.5, 0.1, depth + 0.2], BoxOpt::default());
        y = hy + 0.55;
        piece(k, y, first.y + first.h + 0.009, "");
        y = first.y + first.h + 0.009;
        if n > 1 {
            piece(k, y, r.shape.foot - 0.05, "upper");
            y = r.shape.foot - 0.05;
        }
    }
    let side = if rnd.next() < 0.5 { -1.0 } else { 1.0 };
    let lean = side * if rnd.next() < 0.25 { rnd.within(0.06, 0.11) } else { rnd.next() * 0.02 * (1.0 + p.wear * 2.0) };
    piece(k, y, roof_low, "roof");
    y = y.max(roof_low);
    k.tag("roof", |k| {
        let over = top - y;
        k.at([c.x, y, c.z], Turn::Xyz([0.0, 0.0, lean / RAD * 0.6]), |k| {
            let s = wide * 0.9;
            k.block("stack", m, [0.0, 0.0, 0.0], [s, over, s], BoxOpt { shift: y, ..BoxOpt::default() });
            // lead where it comes through the roof, a corbelled head, a cap stone and pots
            let flash = r.surf(u, v) - y;
            k.block("flashing", cap, [0.0, flash - s * r.shape.tan * 0.5 - 0.04, 0.0], [s + 0.07, 0.1 + s * r.shape.tan * 0.35, s + 0.07], BoxOpt::default());
            k.block("head", m, [0.0, over - 0.3, 0.0], [s + 0.08, 0.11, s + 0.08], BoxOpt::default());
            k.block("head", m, [0.0, over - 0.19, 0.0], [s + 0.17, 0.1, s + 0.17], BoxOpt::default());
            k.block("cap", cap, [0.0, over - 0.09, 0.0], [s + 0.24, 0.1, s + 0.24], BoxOpt::default());
            if d.is("season", "winter") {
                let bump = |v: [f64; 3]| 0.8 + 0.4 * noise(v[0] * 3.0, v[2] * 3.0);
                k.ball("cap snow", r.mats.snow, [0.0, over + 0.008, 0.0], [s * 0.64, 0.09, s * 0.64], BallOpt { rows: 3, sides: 10, to: 0.5, bump: Some(&bump), ..BallOpt::default() });
            }
            k.block("flue", black, [0.0, over + 0.012, 0.0], [s * 0.55, 0.012, s * 0.55], BoxOpt::default());
            if p.rich > 0.55 {
                for x in [-0.17, 0.17] {
                    let pot = k.mat("#a9684a", Stuff::Tile, None);
                    k.lathe("pot", pot, [x, over + 0.02, 0.0], &[[0.11, 0.0], [0.085, 0.3], [0.1, 0.33], [0.1, 0.36], [0.07, 0.36]], LatheOpt { sides: 9, ..LatheOpt::default() });
                }
            } else if d.n("age") < 60.0 {
                for x in [-s * 0.34, s * 0.34] {
                    k.block("prop", cap, [x, over + 0.005, 0.0], [0.11, 0.2, s * 0.85], BoxOpt::default());
                    if x > 0.0 {
                        let turn = Turn::Y((rnd.next() - 0.5) * 6.0);
                        k.block("lid", cap, [0.0, over + 0.21, 0.0], [s + 0.06, 0.06, s + 0.02], BoxOpt { turn, ..BoxOpt::default() });
                    }
                }
            }
        });
    });
    top
}
