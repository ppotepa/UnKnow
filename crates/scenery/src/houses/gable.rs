//! The triangle of wall under the roof, at the two ends of the ridge.
use super::parts::{timber, Face};
use crate::roofs::RoofShape;
use solid::math::TAU;
use solid::{Draw, Kit, TubeOpt};

pub(super) fn gable(k: &mut Kit, c: &Face, rnd: &mut Draw, r: &RoofShape) {
    let (h, tan, foot) = (r.h, r.tan, r.foot);
    let (rich, wob, walls, m) = (c.rich, c.wob, c.walls, c.m);
    let rise = tan * h;
    let top = |x: f64| foot + rise * (1.0 - x.abs() / h);
    let j = |rnd: &mut Draw| (rnd.next() - 0.5) * wob;
    let boards = c.wear > 0.3 && rich < 0.35 && walls != "stone" && walls != "brick";
    let tri = |k: &mut Kit, z: f64, mat: usize, name: &str| {
        k.face(name, mat, &[[-h, foot, z], [h, foot, z], [0.0, foot + rise, z]], Some(&[[-h, foot], [h, foot], [0.0, foot + rise]]));
    };
    tri(k, 0.0, if walls == "log" { m.log[0] } else { m.wall }, "gable");
    tri(k, -c.wall, m.inside, "gable back");
    if boards {
        let mut x = -h + 0.02;
        while x < h - 0.1 {
            let (a, b) = (x + 0.006, h.min(x + 0.214));
            let low = foot - 0.06 - rnd.next() * 0.07;
            let mat = *rnd.of(&m.log);
            let pts = [[a, low, 0.035], [b, low, 0.035], [b, top(b) - 0.02, 0.035], [a, top(a) - 0.02, 0.035]];
            k.face("gable board", mat, &pts, Some(&[[low, 0.0], [low, b - a], [top(b), b - a], [top(a), 0.0]]));
            x += 0.22;
        }
        timber(k, "gable rail", m.beam, -h, foot, h, foot, 0.13, 0.066);
        return;
    }
    if walls == "timber" {
        let w = 0.13;
        timber(k, "rail", m.beam, -h, foot + 0.05, h, foot + 0.05, 0.14, 0.063);
        timber(k, "gable beam", m.beam, -h + 0.05, foot + 0.04, -0.02, foot + rise - 0.06, w, 0.043);
        timber(k, "gable beam", m.beam, h - 0.05, foot + 0.04, 0.02, foot + rise - 0.06, w, 0.051);
        let collar = foot + rise * 0.52;
        let y0 = collar + j(rnd);
        let y1 = collar + j(rnd);
        timber(k, "collar", m.beam, -h * 0.48, y0, h * 0.48, y1, 0.12, 0.035);
        let x0 = j(rnd);
        let x1 = j(rnd);
        timber(k, "king post", m.beam, x0, foot, x1, foot + rise - 0.1, w, 0.025);
        for s in [-1.0, 1.0] {
            let x = s * h * 0.48;
            let x0 = x + j(rnd);
            let x1 = x + j(rnd);
            timber(k, "post", m.beam, x0, foot, x1, top(x) - 0.05, w, 0.025);
            if rich > 0.4 || rnd.is(0.5) {
                timber(k, "brace", m.beam2, x, foot + 0.1, s * 0.06, collar - 0.06, 0.1, 0.017);
            }
        }
    } else if walls == "log" {
        let r = 0.12;
        let mut y = foot + r;
        while y < foot + rise - 0.25 {
            let half = h * (1.0 - (y + r * 0.5 - foot) / rise);
            if half < 0.15 {
                break;
            }
            let mat = *rnd.of(&m.log);
            let pts = [[-half, y, -0.045], [half, y + j(rnd) * 0.3, -0.045]];
            let radius = r * (0.93 + rnd.next() * 0.12);
            k.tube("log", mat, &pts, &[radius], TubeOpt { sides: 7, ..TubeOpt::default() });
            y += r * 1.86;
        }
    } else {
        // a coping under the roof and, on masonry, a round breathing hole
        for s in [-1.0, 1.0] {
            let z = 0.03 + if s > 0.0 { 0.011 } else { 0.0 };
            timber(k, "gable edge", if walls == "plaster" { m.beam } else { m.cut }, s * (h - 0.02), foot + 0.02, s * 0.02, foot + rise - 0.03, 0.13, z);
        }
        if walls != "plaster" || rich > 0.3 {
            let y = foot + rise * 0.42;
            let hole: Vec<[f64; 3]> = (0..10)
                .map(|i| {
                    let g = f64::from(-i) / 10.0 * TAU;
                    [g.sin() * 0.16, y + (f64::from(i) / 10.0 * TAU).cos() * 0.16, 0.012]
                })
                .collect();
            k.face("vent", m.dark, &hole, None);
            let ring: Vec<[f64; 3]> = (0..=12)
                .map(|i| {
                    let g = f64::from(i) / 12.0 * TAU;
                    [g.sin() * 0.19, y + g.cos() * 0.19, 0.012]
                })
                .collect();
            k.tube("vent ring", m.cut, &ring, &[0.045], TubeOpt { sides: 5, cap: false });
        }
    }
}
