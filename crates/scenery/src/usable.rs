//! What can be used and the parts of a thing that live by themselves (`use.js` of `spikes/world-2d5`).
//!
//! One action for each kind. A kind not yet translated has no range `open` here, so it answers as one that is shut
//! when it says nothing itself.
use crate::kinds::kind_of;
use solid::Val;

/// What using a thing does: `does` (open, light, take, draw water, buy, read, work, sleep), the label, the seconds
/// of the movement (0: at once), and for a setting that changes its key and the values from and to.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub does: &'static str,
    pub label: &'static str,
    pub time: f64,
    pub key: Option<&'static str>,
    pub from: Val,
    pub to: Val,
}

/// Kinds whose fire is used through a part: their state is theirs, and the masonry is background.
const BODIES: [&str; 3] = ["hearth", "forge", "oven"];

fn act(does: &'static str, label: &'static str, time: f64) -> Use {
    Use { does, label, time, key: None, from: Val::Null, to: Val::Null }
}
/// Opening or shutting.
fn open(t: &Val, time: f64) -> Use {
    let plain = || kind_of(t.s("kind")).and_then(|k| k.range.iter().find(|r| r.key == "open")).map_or(0.0, |r| r.plain);
    let is = t.at("open").num().unwrap_or_else(plain) > 0.0;
    let (from, to) = if is { (1.0, 0.0) } else { (0.0, 1.0) };
    Use { key: Some("open"), from: from.into(), to: to.into(), ..act("open", if is { "Close" } else { "Open" }, time) }
}
/// Lighting or putting out.
fn light(t: &Val) -> Use {
    let on = !t.is("lit", "no");
    let (from, to) = if on { ("yes", "no") } else { ("no", "yes") };
    Use { key: Some("lit"), from: from.into(), to: to.into(), ..act("light", if on { "Put out" } else { "Light" }, 0.0) }
}
/// The action of the kind's own, if it has one.
fn of_kind(t: &Val) -> Option<Use> {
    Some(match t.s("kind") {
        "door" => open(t, 0.6),
        "chest" | "cupboard" | "hatchLid" => open(t, 0.7),
        "lantern" | "wallLamp" | "candles" | "candle" | "fire" | "hearth" | "forge" | "oven" => light(t),
        "well" => act("draw water", "Draw water", 2.0),
        "trough" => act("draw water", "Draw water", 1.5),
        "stall" | "counter" => act("buy", "Buy", 0.0),
        "notice" | "signpost" => act("read", "Read", 0.0),
        "anvil" => act("work", "Forge", 3.0),
        "loom" => act("work", "Weave", 3.0),
        "spinning" => act("work", "Spin", 3.0),
        "chopping" => act("work", "Chop wood", 3.0),
        "woodpile" => act("work", "Take firewood", 1.0),
        "wheelbarrow" => act("work", "Push", 0.0),
        "cart" => act("work", "Load", 2.0),
        "beehive" => act("work", "Tend", 2.0),
        "sack" | "crate" | "crates" | "barrel" => act("work", "Search", 1.0),
        "ladder" | "ladderIn" | "hatch" | "stairs" => act("work", "Climb", 1.5),
        "bed" => act("sleep", "Sleep", 0.0),
        "loaf" | "cheese" | "apples" | "cabbage" | "fish" | "jug" | "mug" | "plate" | "book" | "bottle" | "cloth" | "basket" | "bucket" => act("take", "Take", 0.0),
        _ => return None,
    })
}
/// What a thing says of itself: `live` yes or no.
fn live(t: &Val) -> Option<bool> {
    match t.at("live") {
        Val::Bool(b) => Some(*b),
        _ => None,
    }
}

/// What using the thing does, or `None` when there is nothing to do with it.
pub fn use_of(t: &Val) -> Option<Use> {
    match live(t) {
        Some(false) => None,
        said => of_kind(t).or_else(|| said.map(|_| act("work", "Use", 0.0))),
    }
}
/// Whether a player can use it.
pub fn usable(t: &Val) -> bool {
    live(t).unwrap_or_else(|| of_kind(t).is_some() && !BODIES.contains(&t.s("kind")))
}
/// Things that belong to `t` and live by themselves (a door, a fire), in the metres of `t` before it is turned; their
/// state is kept in `t`: the parts of its kind, else none.
pub fn parts_of(t: &Val) -> Vec<Val> {
    kind_of(t.s("kind")).and_then(|k| k.parts).map_or_else(Vec::new, |parts| parts(t))
}
