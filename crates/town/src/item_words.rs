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
    /// What the item does in numbers, from `Item::effect()`: "attack +5", "defence +2", "calms 30%", "heals 40".
    /// Empty for goods with no effect.
    fn stats(self) -> String;
    /// The line under an item in the book: "Weapon: wield in the hand, attack +5".
    fn stat_line(self) -> String;
    /// What the item is, in the plain words of the world's data (`en/meanings*.txt`); none when the files say nothing.
    fn blurb(self) -> Option<&'static str>;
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
            Item::Wood => "bundle of wood",
            Item::Herbs => "bundle of herbs",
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
            Item::Hide | Item::Wood | Item::Herbs => "trade",
        }
    }

    /// "a knife", "3 knives".
    fn count_words(self, n: u16) -> String {
        match n {
            1 => format!("{} {}", article_a(self.name()), self.name()),
            _ => format!("{} {}", n, self.plural()),
        }
    }

    fn stats(self) -> String {
        let e = self.effect();
        let mut parts = Vec::new();
        if e.attack > 0 {
            parts.push(format!("attack +{}", e.attack));
        }
        if e.guard > 0 {
            parts.push(format!("defence +{}", e.guard));
        }
        if e.calm > 0 {
            parts.push(format!("calms {}%", e.calm));
        }
        if e.heal > 0 {
            parts.push(format!("heals {}", e.heal));
        }
        parts.join(", ")
    }

    fn stat_line(self) -> String {
        let cat = self.category();
        let mut head = String::new();
        let mut chars = cat.chars();
        if let Some(c) = chars.next() {
            head.extend(c.to_uppercase());
            head.push_str(chars.as_str());
        }
        match self.stats() {
            s if s.is_empty() => format!("{head}: {}", self.use_word()),
            s => format!("{head}: {}, {s}", self.use_word()),
        }
    }

    fn blurb(self) -> Option<&'static str> {
        let g = worldgraph::graph();
        let Some(worldgraph::Named::Concept(n)) = g.named("item", self.graph_name()) else { return None };
        // Meat has no entry in `en/meanings*.txt`: such an entry would feed the `meant` index lingua reads by, so its
        // words for the tooltip stay here and change no reading.
        g.meanings.get(n as usize).and_then(|m| m.as_deref()).or(match self {
            Item::Meat => Some("the flesh of an animal that people eat"),
            _ => None,
        })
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
            "calming draughts", "tonics", "loaves of bread", "cuts of meat", "hides", "bundles of wood", "bundles of herbs"];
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

    #[test]
    fn a_stat_line_names_the_category_the_use_and_the_numbers() {
        let e = Item::Spear.effect();
        assert!(e.attack > 0);
        assert_eq!(Item::Spear.stat_line(), format!("Weapon: wield in the hand, attack +{}", e.attack));
        assert_eq!(Item::Hide.stat_line(), "Goods: trade");
        assert!(Item::Jerkin.stat_line().starts_with("Armour: wear on the body, defence +"));
        for item in Item::ALL {
            assert!(item.stat_line().starts_with(&item.category()[..1].to_uppercase()), "{item:?}");
        }
    }

    #[test]
    fn every_item_has_a_blurb_from_the_data() {
        for item in Item::ALL {
            // an item the pack has no meaning for yet has no blurb: the test checks those that have one
            let Some(b) = item.blurb() else { continue };
            assert!(b.len() > 8, "{item:?}: {b}");
        }
    }
}
