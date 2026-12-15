//! Things a person can own: a closed list of items, each with exact effects
//! and a base value in coins, and what one person holds.

use kernel::Hash64;

/// Every item there is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Item {
    Knife,
    Spear,
    Bow,
    Jerkin,
    Coat,
    Draught,
    Tonic,
    Bread,
    Meat,
    Hide,
}

/// What an item is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Weapon,
    Armour,
    Potion,
    Food,
    Goods,
}

/// What an item does, in exact numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Effect {
    /// Added to the wielder's blows.
    pub attack: u8,
    /// Taken off blows against the wearer.
    pub guard: u8,
    /// Percent taken off each part of the user's tension.
    pub calm: u8,
    /// Health points restored, up to 100.
    pub heal: u8,
}

impl Item {
    pub const ALL: [Item; 10] = [
        Item::Knife, Item::Spear, Item::Bow, Item::Jerkin, Item::Coat,
        Item::Draught, Item::Tonic, Item::Bread, Item::Meat, Item::Hide,
    ];

    /// Lower-case English for one.
    pub const fn name(self) -> &'static str {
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
    pub const fn plural(self) -> &'static str {
        match self {
            Item::Knife => "knives",
            Item::Spear => "spears",
            Item::Bow => "bows",
            Item::Jerkin => "leather jerkins",
            Item::Coat => "padded coats",
            Item::Draught => "calming draughts",
            Item::Tonic => "tonics",
            Item::Bread => "loaves of bread",
            Item::Meat => "cuts of meat",
            Item::Hide => "hides",
        }
    }

    pub const fn kind(self) -> Kind {
        match self {
            Item::Knife | Item::Spear | Item::Bow => Kind::Weapon,
            Item::Jerkin | Item::Coat => Kind::Armour,
            Item::Draught | Item::Tonic => Kind::Potion,
            Item::Bread | Item::Meat => Kind::Food,
            Item::Hide => Kind::Goods,
        }
    }

    /// The category of the item, in lower-case English: "weapon", "armour", "potion", "food" or "goods".
    pub const fn category(self) -> &'static str {
        match self.kind() {
            Kind::Weapon => "weapon",
            Kind::Armour => "armour",
            Kind::Potion => "potion",
            Kind::Food => "food",
            Kind::Goods => "goods",
        }
    }

    /// What the item is for, in lower-case English, as the book's Enter does it: a weapon is
    /// wielded in the hand, armour worn on the body, a potion drunk, food eaten, goods traded.
    pub const fn use_word(self) -> &'static str {
        match self {
            Item::Knife | Item::Spear | Item::Bow => "wield in the hand",
            Item::Jerkin | Item::Coat => "wear on the body",
            Item::Draught => "drink to calm",
            Item::Tonic => "drink to heal",
            Item::Bread | Item::Meat => "eat",
            Item::Hide => "trade",
        }
    }

    /// What the item is worth in coins before anyone haggles.
    pub const fn base(self) -> u32 {
        match self {
            Item::Knife => 12,
            Item::Spear => 18,
            Item::Bow => 24,
            Item::Jerkin => 20,
            Item::Coat => 30,
            Item::Draught => 8,
            Item::Tonic => 10,
            Item::Bread => 2,
            Item::Meat => 4,
            Item::Hide => 5,
        }
    }

    pub const fn effect(self) -> Effect {
        let none = Effect { attack: 0, guard: 0, calm: 0, heal: 0 };
        match self {
            Item::Knife => Effect { attack: 3, ..none },
            Item::Spear => Effect { attack: 5, ..none },
            Item::Bow => Effect { attack: 6, ..none },
            Item::Jerkin => Effect { guard: 3, ..none },
            Item::Coat => Effect { guard: 5, ..none },
            Item::Draught => Effect { calm: 25, ..none },
            Item::Tonic => Effect { heal: 30, ..none },
            Item::Bread => Effect { heal: 5, ..none },
            Item::Meat => Effect { heal: 10, ..none },
            Item::Hide => none,
        }
    }

    /// True when using the item uses it up.
    pub const fn consumed(self) -> bool {
        matches!(self.kind(), Kind::Potion | Kind::Food)
    }

    /// "a knife", "3 knives".
    pub fn count_words(self, n: u16) -> String {
        match n {
            1 => format!("{} {}", article(self.name()), self.name()),
            _ => format!("{} {}", n, self.plural()),
        }
    }
}

fn article(word: &str) -> &'static str {
    if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// What a person holds: coins, a count of each item, and what is wielded and worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Holdings {
    pub coins: u32,
    /// Indexed by `Item as usize`.
    pub counts: [u16; 10],
    pub wielded: Option<Item>,
    pub worn: Option<Item>,
}

impl Holdings {
    pub fn count(&self, item: Item) -> u16 {
        self.counts[item as usize]
    }

    pub fn add(&mut self, item: Item, n: u16) {
        let c = &mut self.counts[item as usize];
        *c = c.saturating_add(n);
    }

    /// Takes `n` of an item; false and nothing taken when there are fewer.
    /// The last one wielded or worn is put down with it.
    pub fn take(&mut self, item: Item, n: u16) -> bool {
        let c = &mut self.counts[item as usize];
        if *c < n {
            return false;
        }
        *c -= n;
        if *c == 0 {
            if self.wielded == Some(item) {
                self.wielded = None;
            }
            if self.worn == Some(item) {
                self.worn = None;
            }
        }
        true
    }

    /// The items held, in list order, with their counts.
    pub fn items(&self) -> Vec<(Item, u16)> {
        Item::ALL.iter().map(|&i| (i, self.count(i))).filter(|&(_, n)| n > 0).collect()
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.coins);
        for c in self.counts {
            h.u16(c);
        }
        h.u8(self.wielded.map_or(255, |i| i as u8)).u8(self.worn.map_or(255, |i| i as u8));
    }
}

/// What a person of a trade keeps to sell, and how many of each.
/// Trades that sell nothing give an empty list.
pub fn stock_for(trade: &str) -> &'static [(Item, u16)] {
    match trade {
        "keeper" | "clerk" => &[(Item::Draught, 3), (Item::Tonic, 3), (Item::Bread, 4), (Item::Jerkin, 1), (Item::Coat, 1), (Item::Hide, 2)],
        "smith" => &[(Item::Knife, 3), (Item::Spear, 2)],
        "carpenter" => &[(Item::Bow, 2), (Item::Spear, 1)],
        "farmer" => &[(Item::Bread, 3), (Item::Meat, 3), (Item::Hide, 2)],
        "host" | "cook" => &[(Item::Bread, 4), (Item::Meat, 2), (Item::Draught, 2)],
        "tailor" => &[(Item::Jerkin, 2), (Item::Coat, 1)],
        t if t.contains("stall") || t.contains("vendor") || t.contains("trader") || t.contains("monger") => {
            &[(Item::Bread, 4), (Item::Meat, 2), (Item::Hide, 2), (Item::Draught, 1)]
        }
        _ => &[],
    }
}

/// True when a person of this trade has a use for the item and will buy it.
pub fn wanted_by(trade: &str, item: Item) -> bool {
    stock_for(trade).iter().any(|&(i, _)| i == item)
        || matches!((trade, item), ("smith", Item::Hide) | ("tailor", Item::Hide) | ("cook" | "host", Item::Hide))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taking_more_than_held_takes_nothing() {
        let mut h = Holdings::default();
        h.add(Item::Knife, 1);
        h.wielded = Some(Item::Knife);
        assert!(!h.take(Item::Knife, 2));
        assert_eq!(h.count(Item::Knife), 1);
        assert!(h.take(Item::Knife, 1));
        assert_eq!((h.count(Item::Knife), h.wielded), (0, None));
    }

    #[test]
    fn the_list_is_whole() {
        for (i, item) in Item::ALL.iter().enumerate() {
            assert_eq!(*item as usize, i);
            assert!(item.base() > 0 && !item.name().is_empty());
            assert!(!item.category().is_empty() && !item.use_word().is_empty());
        }
        assert_eq!(Item::Knife.count_words(1), "a knife");
        assert_eq!(Item::Draught.count_words(3), "3 calming draughts");
        assert!(!stock_for("smith").is_empty() && stock_for("warden").is_empty());
    }
}
