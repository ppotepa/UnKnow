//! The codes of the game's kinds, animals, items and feelings as MCL descriptions, and where each
//! concept's patient and thing ride (docs/lingua.md 13.9, step 4L1h3; what was `frame_conv`).
//!
//! The codes that the legend has a concept for are that concept (the 17 trades, 4 animals, 10
//! items, 16 feelings); a code beyond the table rides as the count of a description (a kind beyond
//! the 17 trades is a person with that count, a beast beyond the 4 is a boar, an item a thing, a
//! feeling a joy), and an unidentified animal is a boar with the count 0.

use super::ladder::cn;
use super::*;
use std::sync::OnceLock;

/// The legend names of the trades of `worldgraph::TRADES`, capitalised, in its order (code 0 first): the
/// longest run of trades from the start that the legend has a concept for. A trade the legend lacks (a pack's
/// `ropemaker`) ends the table, and its code, and every code after it, rides as the count of a person, as any
/// code beyond a table does. The core's seventeen trades are all in the legend, so their codes are the old
/// ones; `overmind::spell` reads the same rule. The list is built once, on first use.
pub(super) static TRADES: TradeTable = TradeTable(OnceLock::new());

/// `TRADES`, built on first use and then read as a `CodeTable`.
pub(super) struct TradeTable(OnceLock<CodeTable>);

impl std::ops::Deref for TradeTable {
    type Target = CodeTable;
    fn deref(&self) -> &CodeTable {
        self.0.get_or_init(|| {
            let names: Vec<&'static str> = legend_prefix(worldgraph::TRADES).into_iter().map(|n| &*Box::leak(n.into_boxed_str())).collect();
            CodeTable { fallback: "Person", names: Box::leak(names.into_boxed_slice()) }
        })
    }
}

/// A word with its first letter capitalised: the legend's name of a trade.
fn capitalised(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + letters.as_str(),
        None => String::new(),
    }
}

/// The capitalised names of the trades from the start of `trades` up to the first the legend has no concept for.
fn legend_prefix(trades: &[&str]) -> Vec<String> {
    trades.iter().map(|t| capitalised(t)).take_while(|name| legend::concept(name).is_some()).collect()
}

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
        for table in [&*TRADES, &ANIMALS, &ITEMS, &FEELINGS] {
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

    /// Each trade's legend name is the pack's trade word with its first letter capitalised, as far as the legend
    /// has a concept; the core's seventeen are all there, and a trade the legend lacks ends the table.
    #[test]
    fn the_trade_legend_names_are_the_pack_trades_capitalised() {
        let named = worldgraph::TRADES.iter().take_while(|t| legend::concept(&capitalised(t)).is_some()).count();
        assert_eq!(TRADES.names.len(), named);
        assert!(named >= 17, "the core's trades are in the legend");
        for (i, trade) in worldgraph::TRADES.iter().enumerate().take(named) {
            let want = capitalised(trade);
            assert_eq!(TRADES.names[i], want, "trade {i}");
            assert!(legend::concept(&want).is_some(), "no legend line for {want}");
        }
    }

    /// A pack's trade with no legend line (`ropemaker`) has no name in the table: its code rides as a counted
    /// person, and so does every trade after it, whatever the legend has for them. The table does not slide.
    #[test]
    fn a_trade_the_legend_lacks_ends_the_named_codes() {
        assert_eq!(legend_prefix(&["newcomer", "host", "ropemaker", "baker"]), ["Newcomer", "Host"]);
        assert_eq!(legend_prefix(&["ropemaker"]), Vec::<String>::new());
        let table = CodeTable { fallback: "Person", names: &["Newcomer", "Host"] };
        assert_eq!(table.encode(1), plain("Host"));
        assert_eq!(table.encode(2), counted("Person", 2));
        assert_eq!(table.decode(&counted("Person", 2)), Some(2));
        assert_eq!(table.decode(&counted("Person", 1)), None, "a named code has one form");
        assert_eq!(table.decode(&plain("Baker")), None, "a name past the end of the table is no code");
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

