//! The ground: one flat sheet drawn by place, and small things strewn on it (`ground.js` of `spikes/world-2d5`).
//!
//! The sheet's texture picks a material for every point (grass, trodden earth, cobbles, flags), with every border
//! shifted by noise, so that nothing runs straight. Real blades, stones, flowers and leaves stand on it near the
//! middle. A description may hold `paths` (`pts`, `wide`, `kind`), `yards` (`at`, `r` or `d`, `kind`) and `calm`
//! places (`at`, `r` or `d`) round the feet of things. A ground that is a part of a wider land says its `middle` (x, z):
//! the sheet lies round it and its grids with it, while everything on it stays where its own place says.
mod bake;
mod look;
mod strew;

use crate::kinds::{range, Choice, Kind};
use solid::math::{rgb, V3};
use solid::mesh::tex;
use solid::{Draw, Kit, Stuff, Val};
use std::sync::Arc;

pub use bake::{bake, bake_about, cells, grid_about, grid_of, near_path, near_yard, Baked, Cell, Grid, Path, Surface, Yard};
pub use look::{Floor, Look};
pub use strew::{strew, strew_patch};

const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];

/// Five greens close to one another round the main one (the third), then a warmer straw; a season moves them all.
fn grass_colours(season: &str) -> [&'static str; 6] {
    match season {
        "spring" => ["#587438", "#5e7b3b", "#65823e", "#6c8842", "#748e46", "#7b8b47"],
        "autumn" => ["#6e6a2e", "#767031", "#7e7634", "#867c37", "#8e823a", "#94803a"],
        "winter" => ["#77714a", "#7f784f", "#878054", "#8f8859", "#978f5f", "#9c9060"],
        _ => ["#56692f", "#5d7033", "#647737", "#6b7d3a", "#73833e", "#758140"],
    }
}
const EARTH: [&str; 5] = ["#6a4f35", "#73573a", "#7d5f40", "#876846", "#92724f"];
const STONE: [&str; 5] = ["#857e72", "#948c7e", "#777269", "#9d9180", "#8a7b6c"];
const PALE_STONE: [&str; 5] = ["#a59d8e", "#b0a593", "#928c80", "#b4a790", "#a2917f"];
const FLAG: [&str; 5] = ["#8f887a", "#969083", "#888174", "#9b9282", "#8d8578"];

/// The materials of the ground's sheet, by what they show.
#[derive(Clone, Copy, Debug, Default)]
pub struct Materials {
    pub grass: [usize; 6],
    pub earth: [usize; 5],
    pub stone: [usize; 5],
    pub pale: [usize; 5],
    pub shade: usize,
    pub flag: [usize; 5],
    pub joint_flag: usize,
    pub joint_earth: usize,
    pub moss: usize,
    pub puddle: usize,
    pub snow: usize,
    pub snow2: usize,
    pub rime: usize,
    pub slush: usize,
}

/// A colour darkened and cooled by how wet the ground is.
fn damp(c: [f64; 3], wet: f64) -> V3 {
    let f = 1.0 - 0.22 * wet;
    [c[0] * f, c[1] * f, c[2] * (f + 0.03 * wet)]
}

/// Half the width of a sheet, its place and what the ground of a description looks like, its materials being `mats`;
/// and the calm places.
pub fn look_of(d: &Val, mats: Materials) -> (Look, Vec<Yard>) {
    let wet = d.n("wet");
    let paths: Vec<Path> = d.at("paths").list().iter().map(Path::of).collect();
    let yards: Vec<Yard> = d.at("yards").list().iter().map(Yard::of).collect();
    let calm: Vec<Yard> = d.at("calm").list().iter().map(Yard::of).collect();
    // how far inside each kind of floor a place is (negative: inside), its border made ragged
    let reach = d.n("worn") / 100.0 * 1.5;
    let look = Look::new(paths, yards, &calm, reach, wet, seed_of(d), d.s("season") == "winter", mats, middle_of(d));
    (look, calm)
}
fn seed_of(d: &Val) -> f64 {
    let seed = d.n("seed");
    (if seed != 0.0 { seed } else { 1.0 }) * 5.17
}
/// The `middle` of a ground that is a part of a wider land, else the origin.
fn middle_of(d: &Val) -> [f64; 2] {
    if d.at("middle").is_null() { [0.0; 2] } else { d.at("middle").row() }
}

fn ground(k: &mut Kit, d: &Val, r: &mut Draw) {
    let size = d.n("size");
    let season = d.s("season");
    let wet = d.n("wet");
    let m = |k: &mut Kit, c: &str, kind: Stuff| k.mat(damp(rgb(c), wet), kind, None);
    // the sheet's own material draws itself; its look is put into it after the materials it chooses among
    let base = k.mat(damp(rgb(grass_colours(season)[2]), wet), Stuff::Grass, None);
    let grass = grass_colours(season).map(|c| m(k, c, Stuff::Grass));
    let earth = EARTH.map(|c| m(k, c, Stuff::Earth));
    let stone = STONE.map(|c| m(k, c, Stuff::Stone));
    let pale = PALE_STONE.map(|c| m(k, c, Stuff::Stone));
    let shade = m(k, "#696155", Stuff::Stone);
    let flag = FLAG.map(|c| m(k, c, Stuff::Stone));
    let joint_flag = m(k, "#776246", Stuff::Earth);
    let joint_earth = m(k, "#62482e", Stuff::Earth);
    let moss = m(k, "#5c6a33", Stuff::Grass);
    let puddle = m(k, "#6c6f6a", Stuff::Water);
    let snow = m(k, "#c0c5ca", Stuff::Stone);
    let snow2 = m(k, "#b9bec5", Stuff::Stone);
    let rime = m(k, "#a3a188", Stuff::Stone);
    let slush = m(k, "#9d9089", Stuff::Stone);
    let mats = Materials { grass, earth, stone, pale, shade, flag, joint_flag, joint_earth, moss, puddle, snow, snow2, rime, slush };
    let (look, calm) = look_of(d, mats);
    let look = Arc::new(look);
    let drawn = Arc::clone(&look);
    k.mesh.mats[base].tex = Some(tex(move |u, w, q| drawn.paint(u, w, q)));
    let s = size;
    let [x, z] = middle_of(d);
    let (x0, x1, z0, z1) = (x - s, x + s, z - s, z + s);
    k.face("ground", base, &[[x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0], [x0, 0.0, z0]], Some(&[[x0, z1], [x1, z1], [x1, z0], [x0, z0]]));
    strew(k, d, r, &look, &calm);
}

/// Adds the kind of this file.
pub fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "ground",
        label: "Ground",
        group: "ground",
        range: vec![
            range("size", "Half width", 60.0, 20.0, 100.0, 5.0),
            range("wet", "Wetness", 0.0, 0.0, 1.0, 0.05),
            range("worn", "Worn borders", 40.0, 0.0, 100.0, 5.0),
            range("strewn", "Tufts and stones", 60.0, 0.0, 100.0, 5.0),
        ],
        choose: vec![Choice { key: "season", label: "Season", plain: "summer", values: SEASONS.to_vec() }],
        make: ground,
        parts: None,
    });
}
