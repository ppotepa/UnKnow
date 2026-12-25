//! Small goods for stalls, tables and shelves (`goods.js` of `spikes/world-2d5`).
//!
//! [`goods`] builds one of them into a running kit, foot at `at`; each is also a kind of the group `goods`. All stand
//! on y = 0 and go up.
mod food;
mod things;
mod ware;
mod wear;

use crate::kinds::{kind_of, plain_of, range, Choice, Group, Kind, Range};
use solid::math::{mix, rgb, round, V3};
use solid::tex::{self, Rough};
use solid::{Draw, Kit, More, Stuff, Tex, Turn, Val};

pub use food::{apple, bun, cabbage, fish, heap, APPLE, FISH};
pub use things::DYES;
pub use ware::{handle, pot, POTTERY};
pub use wear::{grain, litter, on_round, on_top, plank, snow_m, snow_on};
pub use crate::shapes::SEASON;

/// One material for each colour and surface in a kit, however many goods use it.
pub fn m(k: &mut Kit, color: &str, kind: Stuff, tex: impl Into<Option<Tex>>, key: &str, more: More) -> usize {
    let id = format!("{color}{}{key}", kind.name());
    if let Some(&at) = k.memo.get(&id) {
        return at;
    }
    let at = k.mat_more(color, kind, tex, more);
    k.memo.insert(id, at);
    at
}

/// A rough skin of a colour: grain of the given size and strength.
fn skin(seed: f64, much: f64, size: f64) -> Tex {
    tex::rough(Rough { seed, size, much })
}

/// The colour a part `t` of the way from `a` to `b`, written as `#rrggbb` (`blendc` of the mock-up).
pub fn blendc(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (rgb(a), rgb(b));
    let [x, y, z]: [u8; 3] = std::array::from_fn(|i| round(mix(a[i], b[i], t)) as u8);
    format!("#{x:02x}{y:02x}{z:02x}")
}

/// Builds one of the goods into a running kit, foot at `at`; `opts` are settings laid over the kind's plain ones.
/// `r`: the caller's draws, or `None` for `Draw::new(1.0)`. A name that is no goods builds nothing.
pub fn goods(k: &mut Kit, name: &str, at: V3, turn: impl Into<Turn>, r: Option<&mut Draw>, opts: &Val) {
    let kind = kind_of(name).filter(|kind| kind.group == Group::Goods);
    debug_assert!(kind.is_some(), "no goods {name}");
    let Some(kind) = kind else {
        return;
    };
    let mut own = Draw::new(1.0);
    let r = r.unwrap_or(&mut own);
    let d = plain_of(name).with(opts);
    k.at(at, turn, |k| (kind.make)(k, &d, r));
}

/// A kind of the group `goods`.
fn good(name: &'static str, label: &'static str, range: Vec<Range>, choose: Vec<Choice>, make: fn(&mut Kit, &Val, &mut Draw)) -> Kind {
    Kind { name, label, group: Group::Goods, range, choose, make, parts: None }
}

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    all.push(good(
        "loaf",
        "Loaf of bread",
        vec![range("size", "Size", 1.0, 0.6, 1.5, 0.05), range("bake", "Baking", 50.0, 0.0, 100.0, 1.0), range("cuts", "Cuts", 3.0, 0.0, 5.0, 1.0)],
        vec![c("shape", "Shape", &["any", "round", "long"])],
        food::loaf,
    ));
    all.push(good(
        "cheese",
        "Cheese",
        vec![range("size", "Size", 1.0, 0.6, 1.6, 0.05), range("tall", "Height", 0.1, 0.06, 0.18, 0.01), range("cut", "Wedge cut out", 55.0, 0.0, 120.0, 5.0)],
        vec![c("rind", "Rind", &["any", "yellow", "orange", "white", "red wax"])],
        food::cheese,
    ));
    all.push(good(
        "apples",
        "Bowl of apples",
        vec![range("count", "Apples", 12.0, 1.0, 18.0, 1.0), range("wide", "Bowl width", 0.34, 0.24, 0.5, 0.01), range("ripe", "Apple size", 1.0, 0.75, 1.3, 0.05)],
        vec![c("colour", "Apples", &["mixed", "red", "green", "yellow"]), c("bowl", "Bowl", &["wood", "earth", "cream", "blue"])],
        food::apples,
    ));
    all.push(good(
        "cabbage",
        "Cabbage",
        vec![range("size", "Size", 1.0, 0.6, 1.5, 0.05), range("leaves", "Loose leaves", 7.0, 0.0, 10.0, 1.0), range("tint", "Leaf shade", 50.0, 0.0, 100.0, 1.0)],
        vec![c("colour", "Sort", &["green", "red", "pale"])],
        food::cabbage_alone,
    ));
    all.push(good(
        "fish",
        "Fish",
        vec![range("long", "Length", 0.34, 0.18, 0.6, 0.01), range("count", "How many", 2.0, 1.0, 5.0, 1.0)],
        vec![c("colour", "Sort", &["any", "herring", "trout", "perch"]), c("on", "Lying on", &["board", "nothing"])],
        food::fishes,
    ));
    all.push(good(
        "jug",
        "Jug",
        vec![range("tall", "Height", 0.3, 0.18, 0.45, 0.01), range("belly", "Belly", 50.0, 0.0, 100.0, 1.0), range("lip", "Spout", 50.0, 0.0, 100.0, 1.0)],
        vec![c("glaze", "Glaze", &["any", "earth", "cream", "green", "blue", "brown"])],
        ware::jug,
    ));
    all.push(good(
        "mug",
        "Mug",
        vec![range("tall", "Height", 0.12, 0.08, 0.18, 0.005), range("wide", "Width", 0.09, 0.065, 0.13, 0.005)],
        vec![
            c("sort", "Made of", &["any", "clay", "wood", "pewter"]),
            c("glaze", "Glaze", &["any", "earth", "cream", "green", "blue", "brown"]),
            c("full", "Filled", &["ale", "empty"]),
        ],
        ware::mug,
    ));
    all.push(good(
        "plate",
        "Plate",
        vec![range("wide", "Width", 0.26, 0.18, 0.4, 0.01), range("deep", "Depth", 0.025, 0.015, 0.06, 0.005), range("crumbs", "Food", 2.0, 0.0, 3.0, 1.0)],
        vec![c("sort", "Made of", &["any", "wood", "earth", "cream", "blue", "green", "pewter"])],
        ware::plate,
    ));
    all.push(good(
        "candle",
        "Candle",
        vec![
            range("tall", "Candle height", 0.16, 0.05, 0.3, 0.01),
            range("drips", "Wax runs", 4.0, 0.0, 8.0, 1.0),
            range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0),
            range("thick", "Thickness", 0.04, 0.025, 0.07, 0.005),
        ],
        vec![c("holder", "Holder", &["any", "dish", "stick"]), c("lit", "Lit", &["yes", "no"])],
        ware::candle,
    ));
    all.push(good(
        "book",
        "Books",
        vec![range("count", "How many", 1.0, 1.0, 5.0, 1.0), range("thick", "Thickness", 0.055, 0.02, 0.1, 0.005), range("size", "Size", 1.0, 0.7, 1.4, 0.05)],
        vec![c("colour", "Cover", &["any", "brown", "red", "green", "blue"])],
        things::book,
    ));
    all.push(good(
        "bottle",
        "Bottle",
        vec![range("tall", "Height", 0.3, 0.18, 0.42, 0.01), range("wide", "Width", 0.1, 0.07, 0.16, 0.005), range("neck", "Neck length", 50.0, 0.0, 100.0, 1.0)],
        vec![c("sort", "Made of", &["any", "green glass", "brown glass", "clay", "flask"])],
        ware::bottle,
    ));
    all.push(good(
        "cloth",
        "Bolt of cloth",
        vec![range("long", "Length", 0.62, 0.35, 1.0, 0.01), range("thick", "Thickness", 0.18, 0.1, 0.28, 0.01), range("loose", "Loose end", 0.12, 0.0, 0.45, 0.01)],
        vec![
            c("colour", "Colour", &["any", "red", "blue", "ochre", "green", "plum", "undyed"]),
            c("pattern", "Weave", &["any", "plain", "striped", "checked"]),
        ],
        things::cloth,
    ));
}
