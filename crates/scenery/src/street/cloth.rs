//! Cloth roofs: the awnings of stalls and shops.
use super::parts::kept;
use crate::goods::{litter, snow_m};
use solid::math::{clamp, fixed, mix, noise, round, V3};
use solid::mesh;
use solid::tex::seen_at;
use solid::{Draw, Kit, SheetOpt, Stuff};
use std::f64::consts::PI;

/// The dyes of awnings, each with its colour.
pub(crate) const DYE: [(&str, &str); 6] = [("red", "#96423a"), ("blue", "#466189"), ("green", "#5a7550"), ("ochre", "#b38539"), ("plum", "#6d4767"), ("undyed", "#bfae89")];
/// The edges a valance may have.
pub(crate) const VALANCE: [&str; 4] = ["scallop", "points", "straight", "uneven"];
/// What a market stall may sell.
pub(crate) const TRADES: [&str; 5] = ["bread", "vegetables", "cloth", "pots", "fish"];

/// The colour of a dye; empty for a name that is none.
pub(crate) fn dye_of(name: &str) -> &'static str {
    DYE.iter().find(|d| d.0 == name).map_or("", |d| d.1)
}

/// A cloth roof: `cw` wide, from z0 (high, y0) down to z1 (low, y1).
pub(crate) struct Roof<'a> {
    pub cw: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
    pub sag: f64,
    pub col: &'a str,
    pub weave: &'a str,
    pub valance: &'a str,
    pub season: &'a str,
}

/// Cloth sagging between its holds, with a valance; in winter snow lies on it.
pub(crate) fn roof_cloth(k: &mut Kit, r: &mut Draw, o: Roof) {
    let Roof { cw, z0, z1, y0, y1, sag, col, weave, valance, season } = o;
    let dye = dye_of(col);
    let other = if col == "undyed" { "#8a4a3a" } else { "#d6c6a0" };
    let band = r.within(0.17, 0.25);
    let pale = kept(k, other, Stuff::Cloth, None, &format!("pale{col}"));
    let (undyed, striped, edged) = (col == "undyed", weave == "striped", weave == "edged");
    let marks = mesh::tex(move |u, v, q| {
        if undyed {
            if u.abs() < cw * 0.13 {
                q.m = pale;
            }
        } else if (striped && (u / band + 0.5).floor() as i64 & 1 != 0) || (edged && (u.abs() > cw / 2.0 - 0.14 || (v - 1.15).abs() < 0.06)) {
            q.m = pale;
        }
        q.l += (noise(u * 3.0, v * 5.0) - 0.5) * 0.2 + (noise(u * 40.0, v * 40.0) - 0.5) * 0.1 * seen_at(0.03, q.px);
    });
    let awning = kept(k, dye, Stuff::Cloth, marks, &format!("awn{col}{weave}{:.2}", fixed(band, 2)));
    let at = |t: f64, u: f64| -> V3 {
        let x = (u - 0.5) * cw;
        let z = mix(z0, z1, t);
        let hold = (PI * clamp((u - 0.07) / 0.86, 0.0, 1.0)).sin();
        [x, mix(y0, y1, t) - sag * (PI * t).sin() * hold + (u * 23.0).sin() * 0.006 * (PI * t).sin(), z]
    };
    let uv = |t: f64, u: f64| [(u - 0.5) * cw, t * 1.2];
    k.sheet("awning", awning, 7, 18, at, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
    let n = round(cw / 0.2).max(6.0);
    for i in 0..n as usize {
        let i = i as f64;
        let deep = match valance {
            "uneven" => r.within(0.07, 0.22),
            "straight" => 0.15,
            "points" => 0.2,
            _ => 0.14,
        };
        let hang = |t: f64, c: f64| {
            let u = (i + c) / n;
            let p = at(1.0, u);
            let low = match valance {
                "scallop" => 0.65 + 0.35 * (PI * c).sin(),
                "points" => 0.35 + 0.65 * (1.0 - (c * 2.0 - 1.0).abs()),
                "uneven" => 1.0 - 0.18 * c,
                _ => 1.0,
            };
            [p[0], p[1] - t * deep * low, p[2] + t * (0.014 + (u * 40.0).sin() * 0.012)]
        };
        let uv = |t: f64, c: f64| [(i + c) / n * cw - cw / 2.0, 1.2 + t * 0.2];
        k.sheet("fringe", awning, 2, 4, hang, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
    }
    if season == "winter" {
        let t = r.within(0.05, 0.085);
        let f = |v: f64| (1.0 - v * v * v * v).max(0.0).powf(0.45);
        let s0 = r.next() * 9.0;
        let snow = snow_m(k);
        let lie = |a: f64, b: f64| {
            let p = at((1.0 - (a * PI).cos()) / 2.0, (1.0 - (b * PI).cos()) / 2.0);
            [p[0], p[1] + 0.006 + t * f((a * PI).cos()) * f((b * PI).cos()) * (0.65 + 0.7 * noise(b * 6.0 + s0, a * 5.0)), p[2]]
        };
        k.sheet("snow", snow, 6, 14, lie, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
    } else if season != "summer" {
        litter(k, r, season, 16.0, |r| {
            let t = r.within(0.05, 0.95);
            let u = r.within(0.04, 0.96);
            at(t, u)
        });
    }
}
