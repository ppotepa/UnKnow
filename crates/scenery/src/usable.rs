//! What can be used and the parts of a thing that live by themselves (`use.js` of `spikes/world-2d5`).
//!
//! One action for each kind. A kind not yet translated has no range `open` here, so it answers as one that is shut
//! when it says nothing itself.
use crate::kinds::{kind_of, Kind};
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

/// What the thing of a kind does when nothing else is said of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Nothing,
    /// Opens and shuts, in so many seconds.
    Open(f64),
    /// Is lit and put out.
    Light,
    /// A fire that is used through a part: its state is its own, and the masonry is background.
    LightByPart,
    /// Does the thing named, with a label, in so many seconds.
    Act(&'static str, &'static str, f64),
}

impl Kind {
    /// What the thing of the kind of this name does: by name, for a description may name a kind that is not built.
    pub fn action(name: &str) -> Action {
        use Action::{Act, Light, LightByPart, Nothing, Open};
        match name {
            "door" => Open(0.6),
            "chest" | "cupboard" | "hatchLid" => Open(0.7),
            "lantern" | "wallLamp" | "candles" | "candle" | "fire" => Light,
            "hearth" | "forge" | "oven" => LightByPart,
            "well" => Act("draw water", "Draw water", 2.0),
            "trough" => Act("draw water", "Draw water", 1.5),
            "stall" | "counter" => Act("buy", "Buy", 0.0),
            "notice" | "signpost" => Act("read", "Read", 0.0),
            "anvil" => Act("work", "Forge", 3.0),
            "loom" => Act("work", "Weave", 3.0),
            "spinning" => Act("work", "Spin", 3.0),
            "chopping" => Act("work", "Chop wood", 3.0),
            "woodpile" => Act("work", "Take firewood", 1.0),
            "wheelbarrow" => Act("work", "Push", 0.0),
            "cart" => Act("work", "Load", 2.0),
            "beehive" => Act("work", "Tend", 2.0),
            "sack" | "crate" | "crates" | "barrel" => Act("work", "Search", 1.0),
            "ladder" | "ladderIn" | "hatch" | "stairs" => Act("work", "Climb", 1.5),
            "bed" => Act("sleep", "Sleep", 0.0),
            "loaf" | "cheese" | "apples" | "cabbage" | "fish" | "jug" | "mug" | "plate" | "book" | "bottle" | "cloth" | "basket" | "bucket" => Act("take", "Take", 0.0),
            _ => Nothing,
        }
    }
}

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
    match Kind::action(t.s("kind")) {
        Action::Nothing => None,
        Action::Open(time) => Some(open(t, time)),
        Action::Light | Action::LightByPart => Some(light(t)),
        Action::Act(does, label, time) => Some(act(does, label, time)),
    }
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
    live(t).unwrap_or_else(|| match Kind::action(t.s("kind")) {
        Action::Nothing | Action::LightByPart => false,
        Action::Open(_) | Action::Light | Action::Act(..) => true,
    })
}
/// Things that belong to `t` and live by themselves (a door, a fire), in the metres of `t` before it is turned; their
/// state is kept in `t`: the parts of its kind, else none.
pub fn parts_of(t: &Val) -> Vec<Val> {
    kind_of(t.s("kind")).and_then(|k| k.parts).map_or_else(Vec::new, |parts| parts(t))
}
