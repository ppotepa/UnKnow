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
    Wood,
    Herbs,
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
    pub const ALL: [Item; 12] = [
        Item::Knife, Item::Spear, Item::Bow, Item::Jerkin, Item::Coat,
        Item::Draught, Item::Tonic, Item::Bread, Item::Meat, Item::Hide,
        Item::Wood, Item::Herbs,
    ];

    pub const fn kind(self) -> Kind {
        match self {
            Item::Knife | Item::Spear | Item::Bow => Kind::Weapon,
            Item::Jerkin | Item::Coat => Kind::Armour,
            Item::Draught | Item::Tonic => Kind::Potion,
            Item::Bread | Item::Meat => Kind::Food,
            Item::Hide | Item::Wood | Item::Herbs => Kind::Goods,
        }
    }

    /// The name the code gives the item in `world/packs/core/game.txt` (list `item`).
    pub const fn graph_name(self) -> &'static str {
        match self {
            Item::Knife => "Knife",
            Item::Spear => "Spear",
            Item::Bow => "Bow",
            Item::Jerkin => "Jerkin",
            Item::Coat => "Coat",
            Item::Draught => "Draught",
            Item::Tonic => "Tonic",
            Item::Bread => "Bread",
            Item::Meat => "Meat",
            Item::Hide => "Hide",
            Item::Wood => "Wood",
            Item::Herbs => "Herbs",
        }
    }

    /// What the item is worth in coins before anyone haggles: the `coins` line of its entry in the files of the world.
    pub fn base(self) -> u32 {
        numbers()[self as usize].0
    }

    /// What the item does, from the `attack`, `defence`, `calms` and `heals` lines of its entry.
    pub fn effect(self) -> Effect {
        numbers()[self as usize].1
    }

    /// True when using the item uses it up.
    pub const fn consumed(self) -> bool {
        matches!(self.kind(), Kind::Potion | Kind::Food)
    }
}

/// The numbers of every item, read once from the graph of the world and kept in the order of `Item::ALL`.
/// A missing entry or line is a mistake of the files, which the build of `worldgraph` and its test
/// `the_core_pack_fits_the_game` refuse, so there is nothing to fall back on here.
fn numbers() -> &'static [(u32, Effect); 12] {
    static TABLE: std::sync::OnceLock<[(u32, Effect); 12]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let g = worldgraph::graph();
        let mut out = [(0, Effect { attack: 0, guard: 0, calm: 0, heal: 0 }); 12];
        for item in Item::ALL {
            let Some(worldgraph::Named::Concept(n)) = g.named("item", item.graph_name()) else { panic!("world/packs/core/game.txt has no item {}", item.graph_name()) };
            let small = |what: &str| u8::try_from(g.number(n, what).unwrap_or(0)).unwrap_or(u8::MAX);
            out[item as usize] = (
                g.number(n, "coins").unwrap_or(1),
                Effect { attack: small("attack"), guard: small("defence"), calm: small("calms"), heal: small("heals") },
            );
        }
        out
    })
}

/// What a person holds: coins, a count of each item, and what is wielded and worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Holdings {
    pub coins: u32,
    /// Indexed by `Item as usize`.
    pub counts: [u16; 12],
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
        "keeper" | "clerk" => &[(Item::Draught, 3), (Item::Tonic, 3), (Item::Bread, 4), (Item::Jerkin, 1), (Item::Coat, 1), (Item::Hide, 2), (Item::Herbs, 2)],
        "smith" => &[(Item::Knife, 3), (Item::Spear, 2)],
        "carpenter" => &[(Item::Bow, 2), (Item::Spear, 1), (Item::Wood, 4)],
        "farmer" => &[(Item::Bread, 3), (Item::Meat, 3), (Item::Hide, 2), (Item::Herbs, 2)],
        "host" | "cook" => &[(Item::Bread, 4), (Item::Meat, 2), (Item::Draught, 2), (Item::Herbs, 1)],
        "tailor" => &[(Item::Jerkin, 2), (Item::Coat, 1)],
        t if t.contains("stall") || t.contains("vendor") || t.contains("trader") || t.contains("monger") => {
            &[(Item::Bread, 4), (Item::Meat, 2), (Item::Hide, 2), (Item::Draught, 1), (Item::Wood, 2)]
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
            assert!(item.base() > 0);
        }
        assert!(!stock_for("smith").is_empty() && stock_for("warden").is_empty());
    }
}
