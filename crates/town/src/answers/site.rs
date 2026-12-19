//! From a name heard to a place this resident knows (packet P11, part A).
//!
//! Only the places the resident knows (`place::known_places`) are looked at, so a place the resident has no
//! knowledge of is never found by its name. Letter case does not matter, and the article of the place's own name
//! ("The Ember Plow") may be left out or added by the asker ("Ember Plow"); which words are articles is
//! decided by `lingua::english::manner::is_article`, never by a word here.
#![allow(dead_code)]

use kernel::PlaceId;
use world::PlaceKind;

use super::place::{known_places, Ask};

/// What a name stands for among the places the resident knows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Named {
    None,
    One(PlaceId),
    /// More than one known place has this name; sorted by id.
    Several(Vec<PlaceId>),
}

/// The words of a name, lowercased, without a leading article.
fn key(name: &str) -> Vec<String> {
    let mut words: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
    if words.len() > 1 && lingua::english::manner::is_article(&words[0]) {
        words.remove(0);
    }
    words
}

/// The known place or places a name may mean. A private home is never given away by its name: the rule followed is
/// the one `place::kinds_of` follows for the word "home" (no kind of place is read from it) and the day account
/// follows when it hides homes (`answers/day.rs`): a `PlaceKind::Home` is never named, even one the resident knows
/// of the people it has met. The order is by id, which `known_places` already gives.
pub(crate) fn named(a: &Ask, name: &str) -> Named {
    let wanted = key(name);
    if wanted.is_empty() {
        return Named::None;
    }
    let world = a.g.sim.world();
    let found: Vec<PlaceId> = known_places(a)
        .into_iter()
        .filter_map(|id| world.places.get(id.index()))
        .filter(|p| p.kind != PlaceKind::Home && key(&p.name) == wanted)
        .map(|p| p.id)
        .collect();
    match found.as_slice() {
        [] => Named::None,
        [one] => Named::One(*one),
        _ => Named::Several(found),
    }
}
