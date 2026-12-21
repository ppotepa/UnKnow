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
/// longest run of trades from the start that [`trade_names`] accepts. A trade it refuses (a pack's `ropemaker`,
/// or `boar = baker`) ends the table, and its code, and every code after it, rides as the count of a person, as
/// any code beyond a table does. The core's seventeen trades are all accepted, so their codes are the old
/// ones; `overmind::spell` reads the same table through `Who::trade_names`. The list is built once, on first use.
pub(super) static TRADES: TradeTable = TradeTable(OnceLock::new());

/// `TRADES`, built on first use and then read as a `CodeTable`.
pub(super) struct TradeTable(OnceLock<CodeTable>);

impl std::ops::Deref for TradeTable {
    type Target = CodeTable;
    fn deref(&self) -> &CodeTable {
        self.0.get_or_init(|| {
            let graph = worldgraph::graph();
            let has = |name: &str, entry: &str| graph.look(entry).is_some_and(|n| graph.names_of("legend", n).any(|l| l == name));
            let names: Vec<&'static str> = trade_names(worldgraph::TRADES, worldgraph::TRADE_CONCEPTS, &has).into_iter().map(|n| &*Box::leak(n.into_boxed_str())).collect();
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

/// The one projection of the trades onto the legend, used by both codecs (the gist and `overmind::spell`): the
/// capitalised names of the trades from the start of `trades` up to the first one that is not safe to name. A trade
/// is named only when its capitalised word is a legend concept of class Trade (not a beast, an item or a feeling:
/// `boar` is no trade name), the legend line of that name targets the same graph entry as the trade does
/// (`target_has(name, entry)`: `legend Baker = baker` for `trade baker = baker`), and no earlier trade has the
/// name (`Smith` and `smith` are one name). The first trade that fails ends the table: its code, and every code
/// after it, rides as the count of a person (decision 301). Words of the town that stand for a trade stay legal
/// there; they are not codes.
fn trade_names(trades: &[&str], entries: &[&str], target_has: &dyn Fn(&str, &str) -> bool) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (i, trade) in trades.iter().enumerate() {
        let name = capitalised(trade);
        let is_trade = legend::concept(&name).and_then(legend::get).is_some_and(|e| e.class == legend::Class::Trade);
        let targeted = entries.get(i).is_some_and(|entry| target_has(&name, entry));
        if !is_trade || !targeted || names.contains(&name) {
            break;
        }
        names.push(name);
    }
    names
}

impl super::gist::Who {
    /// The legend names of the trade codes, code 0 first: the names the codecs give a trade, capitalised. The
    /// codes from the length of this list on ride as the count of a counted `Person`.
    pub fn trade_names() -> &'static [&'static str] {
        TRADES.names
    }
}

pub(super) const ANIMALS: CodeTable = CodeTable { fallback: "Boar", names: &["Boar", "Squirrel", "Deer", "Wolf"] };
pub(super) const ITEMS: CodeTable = CodeTable { fallback: "Thing", names: &["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide", "Wood", "Herb"] };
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
        for (code, name) in ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide", "Wood", "Herb"]
            .into_iter().enumerate()
        {
            assert_eq!(ITEMS.encode(code as u8), plain(name));
        }
        assert_eq!(ITEMS.encode(12), counted("Thing", 12));
        assert_eq!(ITEMS.decode(&counted("Bread", 2)), None);
    }

    #[test]
    fn the_beast_codes_keep_the_worlds_order() {
        // The world numbers its beasts boar 0 and squirrel 1 (world::social::beast).
        assert_eq!(ANIMALS.names[0], "Boar");
        assert_eq!(ANIMALS.names[1], "Squirrel");
        assert_eq!(ANIMALS.encode(1), plain("Squirrel"));
    }

    /// The legend lines of the core: the capitalised trade word targets the trade's own entry.
    fn core_has(name: &str, entry: &str) -> bool {
        let graph = worldgraph::graph();
        graph.look(entry).is_some_and(|n| graph.names_of("legend", n).any(|l| l == name))
    }

    /// Each trade's legend name is the pack's trade word with its first letter capitalised, as far as the legend
    /// accepts it; the core's seventeen are all there, and a trade it refuses ends the table.
    #[test]
    fn the_trade_legend_names_are_the_pack_trades_capitalised() {
        let named = trade_names(worldgraph::TRADES, worldgraph::TRADE_CONCEPTS, &core_has).len();
        assert_eq!(TRADES.names.len(), named);
        assert!(named >= 17, "the core's trades are in the legend");
        for (i, trade) in worldgraph::TRADES.iter().enumerate().take(named) {
            assert_eq!(TRADES.names[i], capitalised(trade), "trade {i}");
        }
        assert_eq!(super::super::gist::Who::trade_names(), TRADES.names);
    }

    /// A fake legend: the trade class names of the core, and what each targets.
    fn fake_has(name: &str, entry: &str) -> bool {
        matches!((name, entry), ("Newcomer", "newcomer") | ("Host", "innkeeper") | ("Smith", "blacksmith") | ("Baker", "baker") | ("Boar", "boar"))
    }

    /// A pack's trade the legend does not accept ends the named codes: its code rides as a counted person, and so
    /// does every trade after it, whatever the legend has for them. The table does not slide.
    #[test]
    fn a_trade_the_legend_lacks_ends_the_named_codes() {
        let names = |trades: &[&str], entries: &[&str]| trade_names(trades, entries, &fake_has);
        // an unknown trade (no legend concept), then a good one after the gap
        assert_eq!(names(&["newcomer", "host", "ropemaker", "baker"], &["newcomer", "innkeeper", "rope", "baker"]), ["Newcomer", "Host"]);
        assert_eq!(names(&["ropemaker"], &["rope"]), Vec::<String>::new());
        let table = CodeTable { fallback: "Person", names: &["Newcomer", "Host"] };
        assert_eq!(table.encode(1), plain("Host"));
        assert_eq!(table.encode(2), counted("Person", 2));
        assert_eq!(table.decode(&counted("Person", 2)), Some(2));
        assert_eq!(table.decode(&counted("Person", 1)), None, "a named code has one form");
        assert_eq!(table.decode(&plain("Baker")), None, "a name past the end of the table is no code");
    }

    /// W42: `trade boar = baker` is no trade name (the legend's `Boar` is an animal), `trade Smith = baker` repeats a
    /// name, an alias word has no legend line, and a legend name that targets another entry is not this trade's.
    #[test]
    fn a_trade_name_cannot_be_another_class_a_repeat_or_another_target() {
        let core = ["newcomer", "host", "smith"];
        let core_entries = ["newcomer", "innkeeper", "blacksmith"];
        let with = |trade: &'static str, entry: &'static str| {
            let trades: Vec<&str> = core.iter().copied().chain([trade]).collect();
            let entries: Vec<&str> = core_entries.iter().copied().chain([entry]).collect();
            let names = trade_names(&trades, &entries, &fake_has);
            (names.len(), CodeTable { fallback: "Person", names: Box::leak(names.iter().map(|n| &*Box::leak(n.clone().into_boxed_str())).collect::<Vec<&'static str>>().into_boxed_slice()) })
        };
        // the good one is the fourth name
        let (n, table) = with("baker", "baker");
        assert_eq!(n, 4);
        assert_eq!(table.encode(3), plain("Baker"));
        // a beast: the code is a counted person, never Beast 0
        let (n, table) = with("boar", "baker");
        assert_eq!(n, 3);
        assert_eq!(table.encode(3), counted("Person", 3));
        assert_eq!(table.decode(&plain("Boar")), None);
        // a case collision with an earlier trade
        assert_eq!(with("Smith", "baker").0, 3);
        // the right class, the wrong target
        assert_eq!(with("baker", "blacksmith").0, 3);
        // an unknown entry has no legend line at all
        assert_eq!(with("baker", "nowhere").0, 3);
    }

    /// The reversibility matrix of the real table: every code of the byte encodes to a form that decodes to it, and a
    /// code beyond the named part is a counted person, never a beast or an item.
    #[test]
    fn every_trade_code_of_the_byte_is_reversible_and_none_is_another_class() {
        for code in u8::MIN..=u8::MAX {
            let ent = TRADES.encode(code);
            assert_eq!(TRADES.decode(&ent), Some(code), "{code}");
            assert!(ANIMALS.decode(&ent).is_none() && ITEMS.decode(&ent).is_none() && FEELINGS.decode(&ent).is_none(), "{code}");
        }
        assert_eq!(TRADES.encode(255), counted("Person", 255));
    }

    /// W41: every trade of the packs this build holds goes through a whole message and its text and comes back as
    /// the same trade code. A trade past the named ones (the add-on's `ropemaker`, code 17, when the add-on is mounted)
    /// is written as a counted person with its code, never a name; the core's codes keep their names.
    #[test]
    fn every_pack_trade_code_survives_a_message_and_its_text() {
        use super::super::gist::{Gist, Who};
        use super::super::Message;
        let named = TRADES.names.len();
        assert!(worldgraph::TRADES.len() >= named && named >= 17);
        for (i, trade) in worldgraph::TRADES.iter().enumerate() {
            let code = u8::try_from(i).unwrap();
            let g = Gist::new("Attack").agent(Who::Kind(code)).patient(Who::Someone);
            let text = g.message().spell();
            let back = Message::parse(&text).ok().unwrap_or_else(|| panic!("{trade}: {text} does not parse"));
            assert!(Gist::of(&back).is_ok_and(|b| b == g), "{trade} (code {code}): {text}");
            let ent = TRADES.encode(code);
            if i < named {
                assert_eq!(ent, plain(&capitalised(trade)), "{trade}");
            } else {
                assert_eq!(ent, counted("Person", u16::from(code)), "{trade} rides as a counted person");
            }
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

