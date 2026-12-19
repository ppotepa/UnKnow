//! Names for the words of the board: people by their full names, places by
//! their names, and the game's words for kinds, beasts, items and feelings.

use crate::item_words::ItemWords;
use kernel::{PersonId, PlaceId};
use world::items::Item;
use world::{Feeling, World};

/// The names the board writes with. Someone without a body in the town is
/// "the stranger".
pub struct SpeechNames<'a> {
    pub world: &'a World,
}

impl world::Namer for SpeechNames<'_> {
    fn person(&self, id: PersonId) -> String {
        self.world.people.get(id.index()).map_or("the stranger".to_string(), |p| p.name.clone())
    }

    fn place(&self, id: PlaceId) -> String {
        self.world.places.get(id.index()).map_or("somewhere".to_string(), |p| p.name.clone())
    }

    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }

    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }

    fn item(&self, i: u8) -> String {
        Item::ALL.get(i as usize).map_or("thing", |t| t.name()).to_string()
    }

    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().to_string()
    }
}
