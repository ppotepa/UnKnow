//! English inventory phrases for physical kinds and held items.

use world::items::{Item, Kind as ItemKind};
use world::things::Kind as ThingKind;
use lingua::english::noungroup::article_a;

pub trait ItemWords {
    fn name(self) -> &'static str;
    fn plural(self) -> String;
    fn category(self) -> &'static str;
    fn use_word(self) -> &'static str;
    fn count_words(self, count: u16) -> String;
}

impl ItemWords for Item {
    /// Lower-case English for one.
    fn name(self) -> &'static str {
        match self {
            Item::Knife => "knife",
            Item::Spear => "spear",
            Item::Bow => "bow",
            Item::Jerkin => "leather jerkin",
            Item::Coat => "padded coat",
            Item::Draught => "calming draught",
            Item::Tonic => "tonic",
            Item::Bread => "loaf of bread",
            Item::Meat => "cut of meat",
            Item::Hide => "hide",
        }
    }

    /// Lower-case English for more than one.
    fn plural(self) -> String {
        phrase::plural(self.name())
    }

    /// The category of the item, in lower-case English: "weapon", "armour", "potion", "food" or "goods".
    fn category(self) -> &'static str {
        match self.kind() {
            ItemKind::Weapon => "weapon",
            ItemKind::Armour => "armour",
            ItemKind::Potion => "potion",
            ItemKind::Food => "food",
            ItemKind::Goods => "goods",
        }
    }

    /// What the item is for, in lower-case English, as the book's Enter does it: a weapon is
    /// wielded in the hand, armour worn on the body, a potion drunk, food eaten, goods traded.
    fn use_word(self) -> &'static str {
        match self {
            Item::Knife | Item::Spear | Item::Bow => "wield in the hand",
            Item::Jerkin | Item::Coat => "wear on the body",
            Item::Draught => "drink to calm",
            Item::Tonic => "drink to heal",
            Item::Bread | Item::Meat => "eat",
            Item::Hide => "trade",
        }
    }

    /// "a knife", "3 knives".
    fn count_words(self, n: u16) -> String {
        match n {
            1 => format!("{} {}", article_a(self.name()), self.name()),
            _ => format!("{} {}", n, self.plural()),
        }
    }
}

pub trait ThingWords {
    fn name(self) -> &'static str;
}

impl ThingWords for ThingKind {
    fn name(self) -> &'static str {
        use ThingKind::*;
        match self {
            Table => "table",
            Shelf => "shelf",
            Counter => "counter",
            Barrel => "barrel",
            Chest => "chest",
            Basket => "basket",
            Bowl => "bowl",
            Cup => "cup",
            Loaf => "loaf",
            Stew => "stew",
            Grain => "grain",
            Flour => "flour",
            Seed => "seed",
            Wood => "wood",
            Plank => "plank",
            Axe => "axe",
            Saw => "saw",
            Hammer => "hammer",
            Spade => "spade",
            Notebook => "notebook",
            Key => "key",
            Lamp => "lamp",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_wording_preserves_the_existing_names_and_irregular_counts() {
        let expected = ["knives", "spears", "bows", "leather jerkins", "padded coats",
            "calming draughts", "tonics", "loaves of bread", "cuts of meat", "hides"];
        for (item, plural) in Item::ALL.into_iter().zip(expected) {
            assert_eq!(item.plural(), plural);
            assert!(!item.name().is_empty());
            assert!(!item.category().is_empty());
            assert!(!item.use_word().is_empty());
        }
        assert_eq!(Item::Knife.count_words(1), "a knife");
        assert_eq!(Item::Knife.count_words(2), "2 knives");
        assert_eq!(Item::Draught.count_words(3), "3 calming draughts");
        assert_eq!(Item::Bread.count_words(2), "2 loaves of bread");
        assert_eq!((ThingKind::Loaf.name(), ThingKind::Stew.name()), ("loaf", "stew"));
    }
}
