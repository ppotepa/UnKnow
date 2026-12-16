//! The codes of the game's kinds, animals, items and feelings as MCL descriptions, and where each
//! concept's patient and thing ride (docs/lingua.md 13.9, step 4L1h3; what was `frame_conv`).
//!
//! The codes that the legend has a concept for are that concept (the 16 trades, 4 animals, 10
//! items, 16 feelings); a code beyond the table rides as the count of a description (a kind beyond
//! the 16 trades is a person with that count, a beast beyond the 4 is a boar, an item a thing, a
//! feeling a joy), and an unidentified animal is a boar with the count 0.

use super::ladder::cn;
use super::*;

pub(super) const TRADES: [&str; 16] = [
    "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
    "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
];
pub(super) const ANIMALS: [&str; 4] = ["Boar", "Wolf", "Deer", "Squirrel"];
pub(super) const ITEMS: [&str; 10] = ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"];
pub(super) const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];

pub(super) fn plain(name: &str) -> Ent {
    Ent::Desc { concept: cn(name), count: None, qualities: Vec::new(), of: None, given: false }
}

pub(super) fn counted(name: &str, n: u16) -> Ent {
    Ent::Desc { concept: cn(name), count: Some(n), qualities: Vec::new(), of: None, given: false }
}

pub(super) fn coded(table: &[&str], k: u8, fallback: &str) -> Ent {
    match table.get(k as usize) {
        Some(n) => plain(n),
        None => counted(fallback, u16::from(k)),
    }
}

/// The verb of a concept, and the roles of its patient and thing.
pub(super) fn verb_info(name: &str) -> Option<(Option<Role>, Option<Role>)> {
    let p = Some(Role::Patient);
    let r = Some(Role::Recipient);
    let s = Some(Role::Source);
    let th = Some(Role::Theme);
    Some(match name {
        "Attack" => (p, None),
        "Hunt" => (p, None),
        "Insult" => (p, None),
        "Quarrel" => (p, None),
        "Kill" => (p, None),
        "Frighten" => (p, None),
        "Flee" => (s, None),
        "Steal" => (s, th),
        "Give" => (r, th),
        "Offer" => (r, th),
        "Aid" => (r, None),
        "Lie" => (r, None),
        "BreakPromise" => (r, None),
        "Owe" => (r, th),
        "Feel" => (p, Some(Role::Quality)),
        "Ruin" => (None, th),
        "Need" => (None, th),
        "Look" | "Find" => (None, th),
        "Borrow" => (s, th),
        "Trespass" => (None, None),
        "Live" => (None, None),
        _ => return None,
    })
}

