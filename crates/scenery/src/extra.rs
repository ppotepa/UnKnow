//! Solids the game has and the mock-up lacks: shrine, altar, water and bridge, field, wicket gate, fire basket, den,
//! tools and small goods. They are kinds of the group `extra`, made in the mock-up's manner; [`crate::check`] is
//! their proof, as there is no mock-up to compare them with.
//!
//! What shows each thing of the game ([`shown_as`] holds the same as data). Kinds of the street (`barrel`, `basket`,
//! `sack`, `well`, `stall`, `lantern`, `fence`) are of the mock-up; some are still being translated.
//!
//! | The game | Solid | Settings |
//! |---|---|---|
//! | `Kind::Table` | `table` | |
//! | `Kind::Shelf` | `shelf` | |
//! | `Kind::Counter` | `counter` | |
//! | `Kind::Barrel` | `barrel` | |
//! | `Kind::Chest` | `chest` | |
//! | `Kind::Basket` | `basket` | `fill: empty` |
//! | `Kind::Bowl` | `bowl` | |
//! | `Kind::Cup` | `mug` | `full: empty` |
//! | `Kind::Loaf` | `loaf` | |
//! | `Kind::Stew` | `stew` | |
//! | `Kind::Grain` | `grainheap` | |
//! | `Kind::Flour` | `sack` | `what: flour, count: 1` |
//! | `Kind::Seed` | `sack` | `what: beans, neck: open, count: 1, tall: 0.45` |
//! | `Kind::Wood` | `firewood` | |
//! | `Kind::Plank` | `planks` | |
//! | `Kind::Axe` | `axe` | |
//! | `Kind::Saw` | `saw` | |
//! | `Kind::Hammer` | `hammer` | |
//! | `Kind::Spade` | `spade` | |
//! | `Kind::Notebook` | `book` | `count: 1, thick: 0.025` |
//! | `Kind::Key` | `key` | |
//! | `Kind::Lamp` | `candle` | `holder: dish` |
//! | `Tile::Tuft` | `flowers` | a small thin one without edging |
//! | `Tile::Water` | `water` | `join` by the neighbours |
//! | `Tile::Tree` | `tree` | |
//! | `Tile::Rock` | `rock` | |
//! | `Tile::Field` | `field` | `stage` by the season |
//! | `Tile::Fence` | `fence` | `long: 1` |
//! | `Tile::Wall`, `Tile::Roof` | `house` | the house of the place builds both |
//! | `Tile::Door` | `door` | |
//! | `Tile::Well` | `well` | |
//! | `Tile::Stall` | `stall` | |
//! | `Tile::Bridge` | `footbridge` | over `water` |
//! | `Tile::Gate` | `wicket` | `open: 0` |
//! | `Tile::GateOpen` | `wicket` | `open: 1` |
//! | `Tile::Lamp`, `LampKind::Post` | `lantern` | |
//! | `LampKind::Lantern` | `wallLamp` | |
//! | `LampKind::Brazier` | `firebasket` | |
//! | `Furn::Counter` | `counter` | |
//! | `Furn::Shelf` | `shelf` | |
//! | `Furn::Table` | `table` | |
//! | `Furn::Bench` | `benchIn` | |
//! | `Furn::Bed` | `bed` | |
//! | `Furn::Hearth` | `hearth` | |
//! | `Furn::Barrel` | `barrel` | |
//! | `Furn::Altar` | `altar` | |
//! | `Furn::Anvil` | `anvil` | |
//!
//! `shrine` (by a shrine's place), `den` (where a beast lives) and `noticeBoard` (the town's board) have no tile of their
//! own.
mod board;
mod food;
mod holy;
mod land;
mod stock;
mod tools;
mod yard;

use crate::goods::SEASON;
use crate::kinds::{Choice, Kind, Range};
use solid::math::{TAU, V3};
use solid::mesh::{Lamp, When};
use solid::tex::{self, Rough, Wood};
use solid::{Draw, Kit, More, SheetOpt, Stuff, Val};
use std::f64::consts::PI;

/// The kind of solid, with its settings, that shows a thing of the game, by the game's name (`"Kind::Bowl"`).
pub fn shown_as(what: &str) -> Option<(&'static str, Val)> {
    let text = |all: &[(&str, &str)]| {
        let mut d = Val::map();
        for (k, v) in all {
            d.set(k, *v);
        }
        d
    };
    let with = |mut d: Val, all: &[(&str, f64)]| {
        for (k, v) in all {
            d.set(k, *v);
        }
        d
    };
    let plain = Val::map();
    Some(match what {
        "Kind::Table" | "Furn::Table" => ("table", plain),
        "Kind::Shelf" | "Furn::Shelf" => ("shelf", plain),
        "Kind::Counter" | "Furn::Counter" => ("counter", plain),
        "Kind::Barrel" | "Furn::Barrel" => ("barrel", plain),
        "Kind::Chest" => ("chest", plain),
        "Kind::Basket" => ("basket", text(&[("fill", "empty")])),
        "Kind::Bowl" => ("bowl", plain),
        "Kind::Cup" => ("mug", text(&[("full", "empty")])),
        "Kind::Loaf" => ("loaf", plain),
        "Kind::Stew" => ("stew", plain),
        "Kind::Grain" => ("grainheap", plain),
        "Kind::Flour" => ("sack", with(text(&[("what", "flour")]), &[("count", 1.0)])),
        "Kind::Seed" => ("sack", with(text(&[("what", "beans"), ("neck", "open")]), &[("count", 1.0), ("tall", 0.45)])),
        "Kind::Wood" => ("firewood", plain),
        "Kind::Plank" => ("planks", plain),
        "Kind::Axe" => ("axe", plain),
        "Kind::Saw" => ("saw", plain),
        "Kind::Hammer" => ("hammer", plain),
        "Kind::Spade" => ("spade", plain),
        "Kind::Notebook" => ("book", with(plain, &[("count", 1.0), ("thick", 0.025)])),
        "Kind::Key" => ("key", plain),
        "Kind::Lamp" => ("candle", text(&[("holder", "dish")])),
        "Tile::Tuft" => ("flowers", with(plain, &[("long", 0.6), ("deep", 0.4), ("tall", 0.15), ("full", 10.0), ("edged", 0.0)])),
        "Tile::Water" => ("water", plain),
        "Tile::Tree" => ("tree", plain),
        "Tile::Rock" => ("rock", plain),
        "Tile::Field" => ("field", plain),
        "Tile::Fence" => ("fence", with(plain, &[("long", 1.0)])),
        "Tile::Wall" | "Tile::Roof" => ("house", plain),
        "Tile::Door" => ("door", plain),
        "Tile::Well" => ("well", plain),
        "Tile::Stall" => ("stall", plain),
        "Tile::Bridge" => ("footbridge", plain),
        "Tile::Gate" => ("wicket", with(plain, &[("open", 0.0)])),
        "Tile::GateOpen" => ("wicket", with(plain, &[("open", 1.0)])),
        "Tile::Lamp" | "LampKind::Post" => ("lantern", plain),
        "LampKind::Lantern" => ("wallLamp", plain),
        "LampKind::Brazier" => ("firebasket", plain),
        "Furn::Bench" => ("benchIn", plain),
        "Furn::Bed" => ("bed", plain),
        "Furn::Hearth" => ("hearth", plain),
        "Furn::Altar" => ("altar", plain),
        "Furn::Anvil" => ("anvil", plain),
        _ => return None,
    })
}

/// A kind of the group `extra`.
fn extra(name: &'static str, label: &'static str, range: Vec<Range>, choose: Vec<Choice>, make: fn(&mut Kit, &Val, &mut Draw)) -> Kind {
    Kind { name, label, group: "extra", range, choose, make, parts: None }
}
/// The choice of the season, summer when nothing is said.
fn season() -> Choice {
    Choice::new("season", "Season", &SEASON)
}

/// Wood of a colour with a grain drawn from a seed.
fn wood(k: &mut Kit, color: &str, seed: f64) -> usize {
    k.mat(color, Stuff::Wood, tex::wood(Wood { grain: 1.2, seed, ..Wood::default() }))
}
/// A rough skin of a colour.
fn rough(k: &mut Kit, color: &str, kind: Stuff, size: f64, much: f64, seed: f64) -> usize {
    k.mat(color, kind, tex::rough(Rough { size, much, seed }))
}
/// Forged iron, rusty by `wear` (0 to 100).
fn iron(k: &mut Kit, wear: f64) -> usize {
    let color = crate::goods::blendc("#565a63", "#7a5438", wear / 100.0 * 0.75);
    rough(k, &color, Stuff::Metal, 0.05, 0.06 + wear / 700.0, 2.0)
}
/// A point of a circle of radius `rad` round (0, `y`, 0), `a` of a turn.
fn ring_at(rad: f64, y: f64, a: f64) -> V3 {
    [(a * TAU).sin() * rad, y, (a * TAU).cos() * rad]
}

/// A flat slab with a convex outline in (x, z), counter-clockwise when z is taken as up, from `y0` to `y1`.
fn slab(k: &mut Kit, name: &str, mat: usize, outline: &[[f64; 2]], y0: f64, y1: f64) {
    let at = |p: [f64; 2], y: f64| [p[0], y, p[1]];
    let top: Vec<V3> = outline.iter().rev().map(|&p| at(p, y1)).collect();
    let foot: Vec<V3> = outline.iter().map(|&p| at(p, y0)).collect();
    k.face(name, mat, &top, None);
    k.face(name, mat, &foot, None);
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        k.face(name, mat, &[at(b, y0), at(a, y0), at(a, y1), at(b, y1)], None);
    }
}

/// The shining materials of a flame: the outer, the inner and the embers below.
fn glows(k: &mut Kit) -> [usize; 3] {
    [("#e8702a", 0.8), ("#ffd070", 1.0), ("#98301c", 0.55)].map(|(c, glow)| k.mat_more(c, Stuff::Glow, None, More { glow, always: true, ..More::default() }))
}
/// A bent drop of flame, `h` high and `w` wide, standing at `p`; `flicker` 0 to 7 turns through eight shapes.
#[allow(clippy::too_many_arguments)]
fn flame(k: &mut Kit, mat: usize, p: V3, h: f64, w: f64, flicker: f64, r: &mut Draw) {
    let lean = r.within(-0.2, 0.2);
    let ph = r.next() * 6.0;
    let turn = flicker / 8.0 * TAU;
    let tall = h * (1.0 + 0.2 * (turn + ph).sin());
    let at = |s: f64, t: f64| {
        let rad = w * (PI * (s * 0.72 + 0.14).min(0.98)).sin() * (1.0 - s * s * 0.8);
        let a = t * TAU;
        let sway = (s * 5.0 + ph - turn).sin() * w * 0.7 * s;
        [p[0] + a.sin() * rad + lean * tall * s * s + sway, p[1] + tall * s, p[2] + a.cos() * rad * 0.8]
    };
    let uv = |s: f64, t: f64| [t, s];
    k.sheet("flame", mat, 5, 6, at, SheetOpt { closed: true, uv: Some(&uv), out: None });
}
/// A light that burns by day too.
fn light(k: &mut Kit, p: V3, color: [f64; 3], reach: f64, strength: f64) {
    k.lamp(Lamp { p, color, reach, strength, when: When::Always });
}

/// Adds the kinds of this file.
pub fn register(all: &mut Vec<Kind>) {
    holy::register(all);
    food::register(all);
    stock::register(all);
    tools::register(all);
    land::register(all);
    yard::register(all);
    board::register(all);
}
