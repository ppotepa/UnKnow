//! The codes of the game's kinds, animals, items and feelings as MCL descriptions, and where each
//! concept's patient and thing ride (docs/lingua.md 13.9, step 4L1h3; what was `frame_conv`).
//!
//! The codes that the legend has a concept for are that concept (the 17 trades, 4 animals, 10
//! items, 16 feelings); a code beyond the table rides as the count of a description (a kind beyond
//! the 17 trades is a person with that count, a beast beyond the 4 is a boar, an item a thing, a
//! feeling a joy), and an unidentified animal is a boar with the count 0.

use super::ladder::cn;
use super::*;

/// The legend names of `worldgraph::TRADES`, capitalised, in its order (code 0 first). A `&'static`
/// list cannot be capitalised in a const, and `rungs.rs` reads `names` as legend names, so the list
/// is written out; the test `the_trade_legend_names_are_the_pack_trades_capitalised` holds it to the pack.
pub(super) const TRADES: CodeTable = CodeTable { fallback: "Person", names: &[
    "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
    "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker", "Baker",
] };
pub(super) const ANIMALS: CodeTable = CodeTable { fallback: "Boar", names: &["Boar", "Squirrel", "Deer", "Wolf"] };
pub(super) const ITEMS: CodeTable = CodeTable { fallback: "Thing", names: &["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"] };
pub(super) const FEELINGS: CodeTable = CodeTable { fallback: "Joy", names: &[
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
] };

pub(super) struct CodeTable {
    pub names: &'static [&'static str],
    fallback: &'static str,
}

impl CodeTable {
    pub fn encode(&self, code: u8) -> Ent {
        match self.names.get(usize::from(code)) {
            Some(name) => plain(name),
            None => counted(self.fallback, u16::from(code)),
        }
    }

    pub fn decode(&self, entity: &Ent) -> Option<u8> {
        let Ent::Desc { concept, count, qualities, of: None, .. } = entity else { return None };
        if !qualities.is_empty() {
            return None;
        }
        let name = legend::name_of(*concept);
        match count {
            None => self.names.iter().position(|n| *n == name).map(|i| i as u8),
            Some(code) if name == self.fallback && usize::from(*code) >= self.names.len() => u8::try_from(*code).ok(),
            _ => None,
        }
    }
}

pub(super) fn plain(name: &str) -> Ent {
    Ent::Desc { concept: cn(name), count: None, qualities: Vec::new(), of: None, given: false }
}

pub(super) fn counted(name: &str, n: u16) -> Ent {
    Ent::Desc { concept: cn(name), count: Some(n), qualities: Vec::new(), of: None, given: false }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_codes_round_trip_and_reject_non_codes() {
        for table in [TRADES, ANIMALS, ITEMS, FEELINGS] {
            for code in u8::MIN..=u8::MAX {
                assert_eq!(table.decode(&table.encode(code)), Some(code));
            }
            assert_eq!(table.decode(&counted(table.fallback, 256)), None);
            assert_eq!(table.decode(&counted(table.fallback, 0)), None);
        }
    }

    #[test]
    fn saved_item_codes_keep_their_own_order() {
        for (code, name) in ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"]
            .into_iter().enumerate()
        {
            assert_eq!(ITEMS.encode(code as u8), plain(name));
        }
        assert_eq!(ITEMS.encode(10), counted("Thing", 10));
        assert_eq!(ITEMS.decode(&counted("Bread", 2)), None);
    }

    #[test]
    fn the_beast_codes_keep_the_worlds_order() {
        // The world numbers its beasts boar 0 and squirrel 1 (world::social::beast).
        assert_eq!(ANIMALS.names[0], "Boar");
        assert_eq!(ANIMALS.names[1], "Squirrel");
        assert_eq!(ANIMALS.encode(1), plain("Squirrel"));
    }

    /// Each trade's legend name is the pack's trade word with its first letter capitalised.
    #[test]
    fn the_trade_legend_names_are_the_pack_trades_capitalised() {
        assert_eq!(TRADES.names.len(), worldgraph::TRADES.len());
        for (i, trade) in worldgraph::TRADES.iter().enumerate() {
            let mut letters = trade.chars();
            let want = match letters.next() {
                Some(c) => c.to_ascii_uppercase().to_string() + letters.as_str(),
                None => String::new(),
            };
            assert_eq!(TRADES.names[i], want, "trade {i}");
            assert!(legend::concept(&want).is_some(), "no legend line for {want}");
        }
    }

    /// The first sixteen trade codes keep the legend names they had before the pack set the list.
    #[test]
    fn the_first_sixteen_trade_codes_are_the_old_ones() {
        let old: [&str; 16] = [
            "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
            "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
        ];
        assert_eq!(&TRADES.names[..16], &old[..]);
        assert_eq!(TRADES.names[16], "Baker");
        assert_eq!(TRADES.encode(16), plain("Baker"));
        assert_eq!(TRADES.decode(&plain("Baker")), Some(16));
        // A count of 16 is no longer a person beyond the table: the baker has that code now.
        assert_eq!(TRADES.decode(&counted("Person", 16)), None);
    }
}

