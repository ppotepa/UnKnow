//! Constant dictionary of semantic relations over the concepts of [`CONCEPTS`](super::table::CONCEPTS), whose rows are the data files `docs/mcl-dict-1.tsv` to `-3.tsv` (docs/lingua.md 16.6).

use super::legend::{self, Class};
use super::table::CONCEPTS;
use super::Concept;

/// Closed semantic relations between MCL legend concepts (docs/lingua.md 16.6).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Rel {
    KindOf,   // taxonomic parent: Bread -> Food, Food -> Thing, Axe -> Tool, Baker -> Person, Inn -> Place
    UnitOf,   // unit/piece of mass or whole: Plank -> Wood, Flour -> Wheat, Seed -> Grain
    MadeFrom, // Bread -> Flour, Flour -> Wheat, Meal -> Meat, Plank -> Wood, Axe -> Iron
    SoldBy,   // Bread -> Baker, Meal -> Host, Meat -> Host, Axe -> Smith, Knife -> Smith, Salt -> Keeper, Wood -> Carpenter, Wheat -> Farmer
    MadeAt,   // Bread -> Workshop, Meal -> Inn, Axe -> Forge, Plank -> Workshop, Flour -> Mill
    FoundAt,  // Fish -> River, Wood -> Forest, Tree -> Forest, Water -> Well, Grain -> Farm, Wheat -> Field, NoticeBoard -> Square
    UsedFor,  // Axe -> Cut, Saw -> Cut, Hammer -> Build, Spade -> Labour, Knife -> Cut, Spear -> Hunt, Bow -> Hunt, Bed -> Sleep, Coin -> Buy, Lamp -> See, Candle -> See, Key -> Open
    Eases,    // Food -> Hunger, Bread -> Hunger, Meal -> Hunger, Water -> Hunger, Bed -> Rest, Sleep -> Rest, Inn -> Rest, Home -> Rest, Jerkin -> Safety, Coat -> Safety, Warden -> Safety, Friend -> Belonging, Family -> Belonging, News -> Curiosity, Book -> Curiosity
    Opposite, // symmetric quality opposites present in CONCEPTS (e.g. Near <-> Far, Good <-> Bad, Full <-> Empty, Hot <-> Cold)
}

const fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn cn(name: &str) -> Concept {
    let target = name.as_bytes();
    let mut i = 0;
    while i < CONCEPTS.len() {
        if eq_bytes(CONCEPTS[i].name.as_bytes(), target) {
            return Concept(i as u16);
        }
        i += 1;
    }
    panic!("unknown concept name in mcl::dict")
}

const fn less_link(a: (Rel, Concept), b: (Rel, Concept)) -> bool {
    let ar = a.0 as u8;
    let br = b.0 as u8;
    if ar != br {
        ar < br
    } else {
        a.1 .0 < b.1 .0
    }
}

const fn sorted<const N: usize>(mut xs: [(Rel, Concept); N]) -> [(Rel, Concept); N] {
    let mut i = 0;
    while i < N {
        let mut j = i + 1;
        while j < N {
            if xs[i].0 as u8 == xs[j].0 as u8 && xs[i].1 .0 == xs[j].1 .0 {
                panic!("duplicate relation in mcl::dict row");
            }
            if less_link(xs[j], xs[i]) {
                let tmp = xs[i];
                xs[i] = xs[j];
                xs[j] = tmp;
            }
            j += 1;
        }
        i += 1;
    }
    xs
}

const fn build_table(rows: &[(Concept, &'static [(Rel, Concept)])]) -> [&'static [(Rel, Concept)]; CONCEPTS.len()] {
    let mut out: [&'static [(Rel, Concept)]; CONCEPTS.len()] = [&[]; CONCEPTS.len()];
    let mut i = 0;
    while i < rows.len() {
        let idx = rows[i].0 .0 as usize;
        if !out[idx].is_empty() {
            panic!("duplicate concept row in mcl::dict");
        }
        out[idx] = rows[i].1;
        i += 1;
    }
    out
}

// A row of the table the build script writes: concepts by their number in the legend, which the script has checked.
macro_rules! row {
    ($name:literal => [ $( $rel:ident : $target:literal ),* $(,)? ]) => {
        (Concept($name), const { &sorted([ $( (Rel::$rel, Concept($target)) ),* ]) })
    };
}

include!(concat!(env!("OUT_DIR"), "/mcl_dict_rows.rs"));

const fn bitset_has(bits: &[u64; 6], idx: usize) -> bool {
    let word = idx / 64;
    word < 6 && (bits[word] & (1u64 << (idx % 64))) != 0
}

fn bitset_set(bits: &mut [u64; 6], idx: usize) {
    let word = idx / 64;
    if word < 6 {
        bits[word] |= 1u64 << (idx % 64);
    }
}

/// Direct outgoing `(Rel, target)` links for `c`, sorted by `(Rel, Concept)`. Empty outside the legend.
pub fn relations(c: Concept) -> &'static [(Rel, Concept)] {
    TABLE.get(c.0 as usize).copied().unwrap_or(&[])
}

/// Direct targets `t` where `(rel, t)` is in `relations(c)`.
pub fn related(c: Concept, rel: Rel) -> Vec<Concept> {
    relations(c)
        .iter()
        .filter_map(|(r, t)| (*r == rel).then_some(*t))
        .collect()
}

/// Direct sources `s` where `(rel, c)` is in `relations(s)` (e.g. `inverse(Food, Rel::KindOf)` gives all food concepts).
pub fn inverse(target: Concept, rel: Rel) -> Vec<Concept> {
    if target.0 as usize >= CONCEPTS.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (idx, row) in TABLE.iter().enumerate() {
        if row.iter().any(|(r, t)| *r == rel && *t == target) {
            out.push(Concept(idx as u16));
        }
    }
    out
}

/// True when `child == parent` or `parent` is reachable from `child` via `Rel::KindOf` (cycle-safe fixed `[u64; 6]` bitset, max 8 steps; NO HashSet).
pub fn is_a(child: Concept, parent: Concept) -> bool {
    if child == parent {
        return true;
    }
    if child.0 as usize >= CONCEPTS.len() || parent.0 as usize >= CONCEPTS.len() {
        return false;
    }
    let mut visited = [0u64; 6];
    bitset_set(&mut visited, child.0 as usize);
    let mut frontier = vec![child];
    for _step in 0..8 {
        let mut next = Vec::new();
        for cur in frontier {
            for &(rel, target) in relations(cur) {
                if rel != Rel::KindOf {
                    continue;
                }
                if target == parent {
                    return true;
                }
                let idx = target.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    bitset_set(&mut visited, idx);
                    next.push(target);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    false
}

const NON_LADDER_FOODS: [Concept; 3] = [cn("Grain"), cn("Draught"), cn("Tonic")];

/// Immediate taxonomic parent on MCL's specificity ladder, matching `ladder::general_of` exactly so `ladder.rs` delegates to this function with zero change in behaviour.
pub fn ladder_parent(c: Concept) -> Option<Concept> {
    let entry = legend::get(c)?;
    if c == cn("Person") || c == cn("Place") || c == cn("Food") || c == cn("Tool") || c == cn("Thing") {
        return None;
    }
    match entry.class {
        Class::Person | Class::Trade => is_a(c, cn("Person")).then(|| cn("Person")),
        Class::Place => is_a(c, cn("Place")).then(|| cn("Place")),
        Class::Thing | Class::Material => {
            if !NON_LADDER_FOODS.contains(&c) && is_a(c, cn("Food")) {
                Some(cn("Food"))
            } else if is_a(c, cn("Tool")) {
                Some(cn("Tool"))
            } else if is_a(c, cn("Thing")) {
                Some(cn("Thing"))
            } else {
                None
            }
        }
        Class::Time => {
            let day = cn("Day");
            related(c, Rel::KindOf).contains(&day).then_some(day)
        }
        _ => None,
    }
}

/// Deterministic spreading-activation neighborhood of `c` up to `max_hops` (1..=3):
/// traverses outgoing `relations(x)` AND incoming `Rel::KindOf` (`inverse(x, Rel::KindOf)`, so `Food` reaches `Bread`, `Tool` reaches `Axe`, `Place` reaches `Inn`).
/// Returns `(concept, hop_distance, first_step_rel)` sorted by `(hop_distance, concept.0)`, deduplicated (keeping shortest hop), excluding `c` itself.
pub fn neighbors(c: Concept, max_hops: u8) -> Vec<(Concept, u8, Rel)> {
    let cap = max_hops.min(3);
    if cap == 0 || c.0 as usize >= CONCEPTS.len() {
        return Vec::new();
    }
    let mut visited = [0u64; 6];
    bitset_set(&mut visited, c.0 as usize);
    let mut out = Vec::new();
    let mut frontier: Vec<(Concept, Option<Rel>)> = vec![(c, None)];
    for hop in 1..=cap {
        let mut next: Vec<(Concept, Rel)> = Vec::new();
        for &(cur, first_rel) in &frontier {
            for &(rel, target) in relations(cur) {
                let idx = target.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    next.push((target, first_rel.unwrap_or(rel)));
                }
            }
            for src in inverse(cur, Rel::KindOf) {
                let idx = src.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    next.push((src, first_rel.unwrap_or(Rel::KindOf)));
                }
            }
        }
        next.sort_by_key(|&(target, first_rel)| (target.0, first_rel));
        next.dedup_by_key(|(target, _)| target.0);
        let mut next_frontier = Vec::with_capacity(next.len());
        for (target, first_rel) in next {
            bitset_set(&mut visited, target.0 as usize);
            out.push((target, hop, first_rel));
            next_frontier.push((target, Some(first_rel)));
        }
        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }
    out.sort_by_key(|&(target, hop, _)| (hop, target.0));
    out
}

#[cfg(test)]
mod tests;
