//! Assets by key: the identity of one drawn asset (its category, kind, seed, level of detail and
//! parameters), the total order of those keys, and the draw that a key names. The asset studio, the
//! cache and the atlases all draw through `draw`, so one key gives one picture.
//!
//! The parameters are the studio's: a figure takes `facing`, `step` and the person's values (`build`,
//! `age`, `hair_style`, ...); an animated kind takes `step`; a portrait takes the person's values.

use crate::people::{self, Accessory, Age, BodyWear, Build, Clothing, Facing, HairStyle, Held, HeadWear, Mood, Person, Action};
use crate::{Cell, Category, Leaf};
use std::collections::BTreeMap;
use std::fmt;

/// Smallest and largest native size accepted by `draw` (and by the studio's `--lod`).
pub const LOD_RANGE: std::ops::RangeInclusive<i32> = 6..=256;

/// The two levels of detail of the category sheets and atlases; `--lod all` draws them.
pub const LEVELS: [i32; 2] = [16, 32];

/// The levels of the figure and the portrait: the two of `LEVELS` and the large one, 64 (5G5).
pub const PERSON_LEVELS: [i32; 3] = [16, 32, 64];

/// The levels of detail a category is drawn at for its sheets: `PERSON_LEVELS` for the characters,
/// `LEVELS` for every other category.
pub fn levels_of(cat: Category) -> &'static [i32] {
    if cat == Category::Characters {
        &PERSON_LEVELS
    } else {
        &LEVELS
    }
}

/// The identity of one asset. Keys are totally ordered: by category, then kind, seed, level of
/// detail and parameters (by name, then value).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub category: Category,
    pub kind: String,
    pub seed: u64,
    pub lod: i32,
    pub params: BTreeMap<String, String>,
}

impl Key {
    /// A key with no parameters: the kind as the category draws it by default.
    pub fn new(category: Category, kind: &str, seed: u64, lod: i32) -> Key {
        Key { category, kind: kind.to_string(), seed, lod, params: BTreeMap::new() }
    }

    /// The same key with one parameter set.
    pub fn with(mut self, name: &str, value: &str) -> Key {
        self.params.insert(name.to_string(), value.to_string());
        self
    }
}

impl fmt::Display for Key {
    /// For example `characters figure seed 3 lod 32 facing=up step=2`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} seed {} lod {}", self.category.name(), self.kind, self.seed, self.lod)?;
        for (name, value) in &self.params {
            write!(f, " {name}={value}")?;
        }
        Ok(())
    }
}

/// Every key of a category at the given seeds and levels of detail: each kind once, with every facing
/// of a figure and every frame of an animated kind, and no person parameters (the person is the seed's).
pub fn keys_of(cat: Category, seeds: &[u64], lods: &[i32]) -> Vec<Key> {
    let mut out = Vec::new();
    for (kind, leaf) in kinds(cat) {
        let mut sets: Vec<Vec<(&str, String)>> = vec![Vec::new()];
        for p in params_of(leaf).into_iter().filter(|p| p.name == "facing" || p.name == "step") {
            sets = sets
                .iter()
                .flat_map(|set| {
                    p.values.iter().copied().filter(|v| *v != "all").map(move |v| {
                        let mut s = set.clone();
                        s.push((p.name, v.to_string()));
                        s
                    })
                })
                .collect();
        }
        for &seed in seeds {
            for &lod in lods {
                for set in &sets {
                    let mut key = Key::new(cat, &kind, seed, lod);
                    for (name, value) in set {
                        key = key.with(name, value);
                    }
                    out.push(key);
                }
            }
        }
    }
    out
}

/// Draws the asset a key names. A figure and a portrait are drawn from the person of the seed with the
/// key's person parameters; every other kind is drawn exactly as `crate::draw` draws it. An unknown kind,
/// parameter or value, a step that is not a frame number, or a level of detail outside `LOD_RANGE` is an error.
pub fn draw(key: &Key) -> Result<Cell, String> {
    if !LOD_RANGE.contains(&key.lod) {
        return Err(format!("{key}: the level of detail takes {} to {}", LOD_RANGE.start(), LOD_RANGE.end()));
    }
    let leaf = base_leaf(key.category, &key.kind).ok_or_else(|| format!("{key}: no kind '{}' in {}", key.kind, key.category.name()))?;
    let allowed = params_of(leaf);
    for (n, v) in &key.params {
        let p = allowed.iter().find(|p| p.name == n).ok_or_else(|| format!("{key}: no parameter '{n}'"))?;
        if !p.values.contains(&v.as_str()) {
            return Err(format!("{key}: {n} takes {}, not '{v}'", p.values.join(" ")));
        }
    }
    let facing = match key.params.get("facing").map(String::as_str) {
        Some("up") => Facing::Up,
        Some("left") => Facing::Left,
        Some("right") => Facing::Right,
        _ => Facing::Down,
    };
    let step: u8 = match key.params.get("step") {
        Some(v) => v.parse().map_err(|_| format!("{key}: step takes one frame number, not '{v}'"))?,
        None => 0,
    };
    let who = person(key.seed, &key.params);
    Ok(draw_tile(at(leaf, facing, step), &who, key.seed, key.lod))
}

/// The key of a person's figure (`kind` "figure", with a facing and a frame) or portrait (`kind`
/// "portrait"): every value of the person is a parameter, so `person(key.seed, &key.params)` is the
/// person again. The game draws its people through the cache with these keys.
pub fn person_key(kind: &str, seed: u64, lod: i32, facing: Facing, step: u8, who: &Person) -> Key {
    let mut key = Key::new(Category::Characters, kind, seed, lod);
    if kind == "figure" {
        let f = match facing {
            Facing::Down => "down",
            Facing::Up => "up",
            Facing::Left => "left",
            Facing::Right => "right",
        };
        key = key.with("facing", f).with("step", &step.to_string());
    }
    let build = ["slight", "average", "stocky"][who.build as usize];
    let age = ["child", "adult", "old"][who.age as usize];
    let hair_style = ["bald", "short", "long", "tied", "curly"][who.hair_style as usize];
    let clothing = ["tunic", "coat", "dress", "robe"][who.clothing as usize];
    let held = ["nothing", "axe", "spear", "knife", "bow", "basket"][who.held as usize];
    let head = ["bare", "hat", "helmet", "hood"][who.head as usize];
    let body = ["nothing", "jerkin", "mail"][who.body as usize];
    let accessory = ["nothing", "pouch", "scarf"][who.accessory as usize];
    let mood = ["neutral", "smile", "frown", "surprise", "wary"][who.mood as usize];
    key.with("build", build)
        .with("age", age)
        .with("skin", &who.skin.to_string())
        .with("hair_style", hair_style)
        .with("hair", &who.hair.to_string())
        .with("beard", if who.beard { "yes" } else { "no" })
        .with("clothing", clothing)
        .with("cloth", &who.cloth.to_string())
        .with("held", held)
        .with("head", head)
        .with("head_color", &who.head_color.to_string())
        .with("body", body)
        .with("accessory", accessory)
        .with("mood", mood)
        .with("blink", if who.blink { "yes" } else { "no" })
        .with("breath", if who.breath { "yes" } else { "no" })
        .with("action", who.action.name())
        .with("carrying", if who.carrying { "yes" } else { "no" })
}

/// A parameter of a kind and the values it accepts.
pub struct Param {
    pub name: &'static str,
    pub values: &'static [&'static str],
}

const DIGITS: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7"];
const SKINS: &[&str] = &["0", "1", "2", "3"];
const FRAMES: &[&str] = &["0", "1", "2", "3", "all"];

static FACING: Param = Param { name: "facing", values: &["down", "up", "left", "right"] };
static STEP: Param = Param { name: "step", values: FRAMES };

/// The description of a person, the parameters of the figure and of the portrait.
static PERSON: [Param; 18] = [
    Param { name: "build", values: &["slight", "average", "stocky"] },
    Param { name: "age", values: &["child", "adult", "old"] },
    Param { name: "skin", values: SKINS },
    Param { name: "hair_style", values: &["bald", "short", "long", "tied", "curly"] },
    Param { name: "hair", values: DIGITS },
    Param { name: "beard", values: &["yes", "no"] },
    Param { name: "clothing", values: &["tunic", "coat", "dress", "robe"] },
    Param { name: "cloth", values: DIGITS },
    Param { name: "held", values: &["nothing", "axe", "spear", "knife", "bow", "basket"] },
    Param { name: "head", values: &["bare", "hat", "helmet", "hood"] },
    Param { name: "head_color", values: DIGITS },
    Param { name: "body", values: &["nothing", "jerkin", "mail"] },
    Param { name: "accessory", values: &["nothing", "pouch", "scarf"] },
    Param { name: "mood", values: &["neutral", "smile", "frown", "surprise", "wary"] },
    Param { name: "blink", values: &["yes", "no"] },
    Param { name: "breath", values: &["yes", "no"] },
    Param { name: "action", values: &["idle", "walk", "run", "talk", "listen", "hammer", "dig", "tend", "chop", "attack", "defend", "hit", "stunned", "sleep", "death"] },
    Param { name: "carrying", values: &["yes", "no"] },
];

/// The parameters a leaf takes: a figure its facing, frame and person; a portrait its person;
/// a kind with frames its frame; every other kind none.
pub fn params_of(leaf: Leaf) -> Vec<&'static Param> {
    match leaf {
        Leaf::Figure(..) => [&FACING, &STEP].into_iter().chain(PERSON.iter()).collect(),
        Leaf::Portrait => PERSON.iter().collect(),
        other if other.frames() > 1 => vec![&STEP],
        _ => Vec::new(),
    }
}

/// The name of a leaf's kind: its variant, lower case, without the carried numbers.
pub fn kind_name(leaf: Leaf) -> String {
    let full = match leaf {
        Leaf::Ground(k) => format!("{k:?}"),
        Leaf::Plant(k) => format!("{k:?}"),
        Leaf::Building(k) => format!("{k:?}"),
        Leaf::Figure(..) => "figure".to_string(),
        Leaf::Portrait => "portrait".to_string(),
        Leaf::Beast(k, _) => format!("{k:?}"),
        Leaf::Thing(k) => format!("{k:?}"),
        Leaf::Effect(k, _) => format!("{k:?}"),
        Leaf::Light(k, _) => format!("{k:?}"),
        Leaf::Particle(k, _) => format!("{k:?}"),
        Leaf::Piece(k) => format!("{k:?}"),
    };
    full.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_lowercase()
}

/// The kinds of a category, each once, with a leaf of that kind.
pub fn kinds(cat: Category) -> Vec<(String, Leaf)> {
    let mut out: Vec<(String, Leaf)> = Vec::new();
    for leaf in cat.leaves() {
        let name = kind_name(leaf);
        if !out.iter().any(|(n, _)| *n == name) {
            out.push((name, leaf));
        }
    }
    out
}

/// The leaf of a kind as the category lists it, when the kind exists.
pub fn base_leaf(cat: Category, kind: &str) -> Option<Leaf> {
    kinds(cat).into_iter().find(|(n, _)| n == kind).map(|(_, leaf)| leaf)
}

/// Sets one person's value from a validated parameter value; the figure's facing and frame are not
/// the person's.
fn apply_person(p: &mut Person, name: &str, v: &str) {
    let num = || v.parse::<u8>().unwrap_or(0);
    match name {
        "build" => p.build = pick(v, &[("slight", Build::Slight), ("average", Build::Average), ("stocky", Build::Stocky)]),
        "age" => p.age = pick(v, &[("child", Age::Child), ("adult", Age::Adult), ("old", Age::Old)]),
        "skin" => p.skin = num(),
        "hair_style" => {
            p.hair_style = pick(
                v,
                &[
                    ("bald", HairStyle::Bald),
                    ("short", HairStyle::Short),
                    ("long", HairStyle::Long),
                    ("tied", HairStyle::Tied),
                    ("curly", HairStyle::Curly),
                ],
            )
        }
        "hair" => p.hair = num(),
        "beard" => p.beard = v == "yes",
        "clothing" => {
            p.clothing = pick(v, &[("tunic", Clothing::Tunic), ("coat", Clothing::Coat), ("dress", Clothing::Dress), ("robe", Clothing::Robe)])
        }
        "cloth" => p.cloth = num(),
        "held" => {
            p.held = pick(
                v,
                &[("nothing", Held::Nothing), ("axe", Held::Axe), ("spear", Held::Spear), ("knife", Held::Knife), ("bow", Held::Bow), ("basket", Held::Basket)],
            )
        }
        "head" => p.head = pick(v, &[("bare", HeadWear::Bare), ("hat", HeadWear::Hat), ("helmet", HeadWear::Helmet), ("hood", HeadWear::Hood)]),
        "head_color" => p.head_color = num(),
        "body" => p.body = pick(v, &[("nothing", BodyWear::Nothing), ("jerkin", BodyWear::Jerkin), ("mail", BodyWear::Mail)]),
        "accessory" => {
            p.accessory = pick(v, &[("nothing", Accessory::Nothing), ("pouch", Accessory::Pouch), ("scarf", Accessory::Scarf)])
        }
        "mood" => {
            p.mood = pick(v, &[("neutral", Mood::Neutral), ("smile", Mood::Smile), ("frown", Mood::Frown), ("surprise", Mood::Surprise), ("wary", Mood::Wary)])
        }
        "blink" => p.blink = v == "yes",
        "breath" => p.breath = v == "yes",
        "action" => p.action = Action::named(v).unwrap_or(Action::Idle),
        "carrying" => p.carrying = v == "yes",
        _ => {}
    }
}

/// The option named by a value; the values were checked against the parameter's list first.
fn pick<T: Copy>(v: &str, options: &[(&str, T)]) -> T {
    options.iter().find(|(n, _)| *n == v).map_or(options[0].1, |(_, t)| *t)
}

/// The person of a seed with the person parameters of the request applied.
pub fn person(seed: u64, params: &BTreeMap<String, String>) -> Person {
    let mut p = Person::from_seed(seed);
    for (n, v) in params {
        apply_person(&mut p, n, v);
    }
    p
}

/// The leaf at a facing and a frame; kinds without facings or frames are unchanged.
fn at(leaf: Leaf, facing: Facing, step: u8) -> Leaf {
    match leaf {
        Leaf::Figure(..) => Leaf::Figure(facing, step),
        Leaf::Beast(k, _) => Leaf::Beast(k, step),
        Leaf::Effect(k, _) => Leaf::Effect(k, step),
        Leaf::Light(k, _) => Leaf::Light(k, step),
        Leaf::Particle(k, _) => Leaf::Particle(k, step),
        other => other,
    }
}

/// One picture of a leaf at a seed and a native size. A person is drawn from its parameters; every
/// other leaf is drawn exactly as `art::draw` draws it.
pub fn draw_tile(leaf: Leaf, who: &Person, seed: u64, lod: i32) -> Cell {
    match leaf {
        Leaf::Figure(facing, step) => people::figure(who, facing, step, seed, lod),
        Leaf::Portrait => people::portrait(who, seed, lod * 2),
        other => crate::draw(other, seed, lod),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::{look, picture};
    use crate::cache::Cache;
    use crate::{png, CATEGORIES};
    use present::palette::PALETTES;

    /// The PNG bytes of a cell in its category's usual palette, scaled by 2.
    fn bytes(cat: Category, cell: &Cell) -> Vec<u8> {
        let (usual, background, _) = look(cat);
        let (w, h, rgb) = picture(cell, &PALETTES[usual], background, 2);
        png::encode_rgb(w, h, &rgb)
    }

    #[test]
    fn a_person_is_its_key_and_the_key_is_the_person() {
        for seed in 0..200u64 {
            let who = Person::from_seed(seed);
            for (kind, facing) in [("figure", Facing::Left), ("portrait", Facing::Down)] {
                let key = person_key(kind, seed, 24, facing, 3, &who);
                assert_eq!(person(seed, &key.params), who, "seed {seed} {kind}");
                let plain = if kind == "figure" { Key::new(Category::Characters, kind, seed, 24).with("facing", "left").with("step", "3") } else { Key::new(Category::Characters, kind, seed, 24) };
                assert_eq!(draw(&key).unwrap(), draw(&plain).unwrap(), "seed {seed} {kind}: the full key draws the seed's person");
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_bytes() {
        for cat in CATEGORIES {
            let keys = keys_of(cat, &[1, 2], &[16, 32]);
            assert!(!keys.is_empty(), "{} has no keys", cat.name());
            let mut cache = Cache::new();
            for key in &keys {
                let first = bytes(cat, &draw(key).unwrap());
                assert_eq!(first, bytes(cat, &draw(key).unwrap()), "{key} drew other bytes the second time");
                assert_eq!(first, bytes(cat, cache.get(key).unwrap()), "{key} through the cache drew other bytes");
            }
        }
    }

    #[test]
    fn keys_are_distinct_and_cover_every_kind() {
        for cat in CATEGORIES {
            let keys = keys_of(cat, &[1, 2], &[32]);
            let mut sorted = keys.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), keys.len(), "{} has repeated keys", cat.name());
            for (kind, _) in kinds(cat) {
                assert!(keys.iter().any(|k| k.kind == kind), "{kind} has no key");
            }
        }
    }

    #[test]
    fn the_key_order_puts_category_then_kind_then_seed_first() {
        let a = Key::new(Category::Terrain, "grass", 9, 32);
        let b = Key::new(Category::Terrain, "water", 1, 16);
        let c = Key::new(Category::Terrain, "water", 2, 16).with("x", "1");
        assert!(a < b && b < c, "the order is not category, kind, seed, level of detail, parameters");
        assert!(Key::new(Category::Items, "axe", 1, 8) > c, "the category comes first");
    }

    #[test]
    fn a_key_that_names_nothing_real_is_refused() {
        assert!(draw(&Key::new(Category::Items, "no-such-thing", 1, 32)).is_err());
        assert!(draw(&Key::new(Category::Items, "crate", 1, 4)).is_err(), "a size under the range");
        assert!(draw(&Key::new(Category::Items, "crate", 1, 32).with("step", "1")).is_err(), "a still kind has no step");
        assert!(draw(&Key::new(Category::Characters, "figure", 1, 32).with("step", "all")).is_err());
        assert!(draw(&Key::new(Category::Characters, "figure", 1, 32).with("build", "tiny")).is_err());
        assert!(draw(&Key::new(Category::Characters, "figure", 1, 32).with("facing", "up")).is_ok());
    }
}
