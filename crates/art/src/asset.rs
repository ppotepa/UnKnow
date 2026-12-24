//! Assets by key: the identity of one drawn asset (its category, kind, seed, level of detail and
//! parameters), the total order of those keys, and the draw that a key names. The asset studio, the
//! cache and the atlases all draw through `draw`, so one key gives one picture.
//!
//! The parameters are the studio's: an animated kind takes `step`.

use crate::{Cell, Category, Leaf};
use std::collections::BTreeMap;
use std::fmt;

/// Smallest and largest native size accepted by `draw` (and by the studio's `--lod`).
pub const LOD_RANGE: std::ops::RangeInclusive<i32> = 6..=256;

/// The levels of detail of the category sheets and atlases; `--lod all` draws them.
pub const LEVELS: [i32; 2] = [16, 32];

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
    /// For example `creatures boar seed 3 lod 32 step=2`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} seed {} lod {}", self.category.name(), self.kind, self.seed, self.lod)?;
        for (name, value) in &self.params {
            write!(f, " {name}={value}")?;
        }
        Ok(())
    }
}

/// Every key of a category at the given seeds and levels of detail: each kind once, with every frame
/// of an animated kind.
pub fn keys_of(cat: Category, seeds: &[u64], lods: &[i32]) -> Vec<Key> {
    let mut out = Vec::new();
    for (kind, leaf) in kinds(cat) {
        let mut sets: Vec<Vec<(&str, String)>> = vec![Vec::new()];
        for p in params_of(leaf).into_iter() {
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

/// Draws the asset a key names, exactly as `crate::draw` draws it. An unknown kind, parameter or value, a step that is not a frame number, or a level of detail outside `LOD_RANGE` is an error.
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
    let step: u8 = match key.params.get("step") {
        Some(v) => v.parse().map_err(|_| format!("{key}: step takes one frame number, not '{v}'"))?,
        None => 0,
    };
    Ok(crate::draw(at(leaf, step), key.seed, key.lod))
}

/// A parameter of a kind and the values it accepts.
pub struct Param {
    pub name: &'static str,
    pub values: &'static [&'static str],
}

const FRAMES: &[&str] = &["0", "1", "2", "3", "all"];

static STEP: Param = Param { name: "step", values: FRAMES };

/// The parameters a leaf takes: a kind with frames its frame, every other kind none.
pub fn params_of(leaf: Leaf) -> Vec<&'static Param> {
    if leaf.frames() > 1 {
        vec![&STEP]
    } else {
        Vec::new()
    }
}

/// The name of a leaf's kind: its variant, lower case, without the carried numbers.
pub fn kind_name(leaf: Leaf) -> String {
    let full = match leaf {
        Leaf::Ground(k) => format!("{k:?}"),
        Leaf::Plant(k) => format!("{k:?}"),
        Leaf::Building(k) => format!("{k:?}"),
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

/// The leaf at a frame; kinds without frames are unchanged.
fn at(leaf: Leaf, step: u8) -> Leaf {
    match leaf {
        Leaf::Beast(k, _) => Leaf::Beast(k, step),
        Leaf::Effect(k, _) => Leaf::Effect(k, step),
        Leaf::Light(k, _) => Leaf::Light(k, step),
        Leaf::Particle(k, _) => Leaf::Particle(k, step),
        other => other,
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
        assert!(draw(&Key::new(Category::Creatures, "boar", 1, 32).with("step", "all")).is_err());
        assert!(draw(&Key::new(Category::Creatures, "boar", 1, 32).with("step", "2")).is_ok());
    }
}
