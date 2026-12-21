//! Prepositions that know their head (packet P10a, docs/lingua.md section 22).
//!
//! Where a clause says `head preposition phrase`, the family table of `languages/en/semantics/families.ron`
//! says which role the phrase fills for the view the head names, by the preposition and the kind of
//! the phrase (the parse index of the binding rows of `families/binding.rs`, derived from the same table).
//! "Buy flour for three coins" has a price, "buy flour for John" a beneficiary. This reads the table over the words of one clause
//! and the message the clause was read as, and gives the messages it may mean:
//!
//! * a projectable attachment puts the phrase in the role the view carries it in, when the clause
//!   does not already hold that role;
//! * an attachment the table declares and no message can say changes nothing and is a gap over the
//!   phrase;
//! * a preposition the table leaves open for a head ("fight with John": against or alongside) gives
//!   one reading per way. A place phrase that may hang on the noun is ambiguous until the noun can
//!   carry it as its own relation. No reading may discard that phrase.
//!
//! A head with no view, a preposition the table does not know for it and a phrase of no kind
//! change nothing. No phrase is matched whole: the kind comes from the word class of the head of
//! the phrase.

use super::families::{self, Kind};
use super::{lexicon, sequence};
use crate::mcl::legend::{self, Class};
use crate::mcl::{good_name, Ent, Message, Node, NodeId, Role};
use crate::plan::{Gap, SearchStop};

#[cfg(test)]
thread_local! {
    /// The table a test gives this thread in place of the English one (see [`TestTable`]).
    static TEST_TABLE: std::cell::Cell<Option<&'static families::Families>> = const { std::cell::Cell::new(None) };
}

/// The table of families that both ways of reading a preposition ask: the English table, and in a test the one that
/// [`TestTable`] sets for the thread, so that the whole parser can be run on a table of a test's own.
pub(super) fn table() -> &'static families::Families {
    #[cfg(test)]
    if let Some(table) = TEST_TABLE.with(std::cell::Cell::get) {
        return table;
    }
    families::families()
}

/// For the length of its life, this thread reads prepositions by a table of its own (the table is leaked: a test is short).
#[cfg(test)]
pub(super) struct TestTable;

#[cfg(test)]
impl TestTable {
    pub(super) fn set(table: families::Families) -> Self {
        TEST_TABLE.with(|cell| cell.set(Some(Box::leak(Box::new(table)))));
        TestTable
    }
}

#[cfg(test)]
impl Drop for TestTable {
    fn drop(&mut self) {
        TEST_TABLE.with(|cell| cell.set(None));
    }
}

/// Prepositions a phrase may hang on a head by.
const PREPS: [&str; 11] = ["in", "at", "on", "for", "with", "against", "over", "about", "alongside", "from", "to"];

/// Words that end a phrase besides the prepositions: other prepositions this reader does not use,
/// and the words that join clauses.
const ENDS: [&str; 20] = [
    "of", "near", "by", "into", "under", "through", "behind", "and", "or", "but", "because", "so", "if", "unless",
    "before", "after", "while", "although", "though", "that",
];

/// A preposition the table leaves open for a head with no entry of its own, and the prepositions
/// whose entries it may mean.
pub(super) const OPEN: [(&str, [&str; 2]); 1] = [("with", ["against", "alongside"])];

/// The explicit family relations licensed by an otherwise unspecified preposition.
pub(super) fn open_ways(view: families::ViewId, prep: &str, kind: Kind) -> Option<[&'static str; 2]> {
    let table = table();
    let binding = table.binding();
    if binding.parse(view, prep, kind).is_some() {
        return None;
    }
    let (_, ways) = OPEN.iter().find(|(p, _)| *p == prep)?;
    ways.iter().all(|way| binding.parse(view, way, kind).is_some()).then_some(*ways)
}

/// Prepositions that put a thing in a place: after a noun they may hang on the noun.
const PLACING: [&str; 3] = ["in", "at", "on"];

/// The most readings one clause is kept in.
const MAX_VARIANTS: usize = 4;

/// What the attachments of a clause make of its message.
pub(super) struct Attached {
    /// The messages the clause may mean, the first the one to take; never empty.
    pub variants: Vec<Message>,
    pub gaps: Vec<Gap>,
}

/// The phrase after a preposition, as the node it would be and its kind.
struct Built {
    kind: Kind,
    node: Node,
    /// The text of a name: its place among the names of the message is given when it is put in.
    name: Option<String>,
}

fn number(word: &str) -> Option<u32> {
    word.parse::<u32>().ok().or_else(|| lexicon::number_word(word))
}

fn is_noun(word: &str) -> bool {
    let hit = lexicon::lookup(word);
    hit.noun.is_some() && hit.verb.is_none()
}

/// The phrase made of the words `ws` (lower case, with their spans) of `words`, which starts at `at`.
fn build(words: &str, at: usize, ws: &[(String, usize, usize)]) -> Option<Built> {
    let last = ws.last()?;
    if ws.iter().any(|w| w.0 == "coin" || w.0 == "coins") {
        let n = ws.iter().find_map(|w| number(&w.0)).or_else(|| matches!(ws[0].0.as_str(), "a" | "an").then_some(1))?;
        return Some(Built { kind: Kind::Money, node: Node::Nu { n, coins: true }, name: None });
    }
    let person = |given: bool| -> Option<Node> {
        let concept = legend::concept("Person")?;
        Some(Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given }))
    };
    if ws.len() == 1 {
        match last.0.as_str() {
            "me" => return Some(Built { kind: Kind::Person, node: Node::En(Ent::Speaker), name: None }),
            "you" => return Some(Built { kind: Kind::Person, node: Node::En(Ent::Addressee), name: None }),
            "him" | "her" | "them" | "us" => return Some(Built { kind: Kind::Person, node: person(true)?, name: None }),
            _ => {}
        }
    }
    let noun = lexicon::lookup(&last.0).noun;
    let original = |w: &(String, usize, usize)| words.get(w.1 - at..w.2 - at).unwrap_or("").to_string();
    if noun.is_none() {
        let spelled: Vec<String> = ws.iter().map(original).collect();
        if spelled.iter().all(|w| w.chars().next().is_some_and(char::is_uppercase)) {
            let name = spelled.join(" ");
            if good_name(&name) {
                return Some(Built { kind: Kind::Person, node: Node::En(Ent::Name(0)), name: Some(name) });
            }
        }
        return None;
    }
    let (concept, _) = noun?;
    let concept = concept.mcl();
    let kind = match legend::get(concept)?.class {
        Class::Person => Kind::Person,
        Class::Place => Kind::Place,
        Class::Animal => Kind::Animal,
        Class::Thing | Class::Material => Kind::Goods,
        _ => return None,
    };
    let given = matches!(ws[0].0.as_str(), "the" | "that" | "this");
    Some(Built { kind, node: Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given }), name: None })
}

/// The message with the phrase in the role, or none when the event holds the role or the result is
/// not a valid message. A shared participant can carry several different roles.
fn insert(m: &Message, role: Role, built: &Built) -> Option<Message> {
    let mut out = m.clone();
    let mut node = built.node.clone();
    if let Some(name) = &built.name {
        let k = match out.names.iter().position(|n| n == name) {
            Some(k) => k,
            None => {
                out.names.push(name.clone());
                out.names.len() - 1
            }
        };
        node = Node::En(Ent::Name(u8::try_from(k).ok()?));
    }
    let Node::Ev { roles, .. } = out.nodes.first()? else { return None };
    if let Some((_, id)) = roles.iter().find(|(r, _)| *r == role) {
        return (out.nodes.get(usize::from(id.0)) == Some(&node)).then_some(out);
    }
    // Distinct roles may refer to the same participant. Keep each edge.
    let identified = matches!(node, Node::En(Ent::Speaker | Ent::Addressee | Ent::Name(_)));
    let id = match roles.iter().find(|(_, id)| identified && out.nodes.get(usize::from(id.0)) == Some(&node)) {
        Some((_, id)) => *id,
        None => {
            let id = NodeId(u8::try_from(out.nodes.len()).ok()?);
            out.nodes.push(node);
            id
        }
    };
    let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() else { return None };
    roles.push((role, id));
    roles.sort_by_key(|(r, _)| *r);
    let out = out.canonical();
    out.validate().ok()?;
    Some(out)
}

fn push_unique(into: &mut Vec<Message>, m: Message) {
    if !into.contains(&m) {
        into.push(m);
    }
}

/// The messages `meaning` may be once its prepositions are read by the table. `words` is the text of
/// the clause, which starts at byte `at` of the line.
pub(super) fn attach(meaning: &Message, words: &str, at: usize) -> Attached {
    attach_with(meaning, words, at, true)
}

/// The span of a phrase the table declares for the deed and the message cannot say (a role its view does not carry),
/// if the clause has one. The reader that reads without the table (the chart) must not read such a clause.
pub(super) fn declared_unsaid(meaning: &Message, words: &str, at: usize) -> Option<(usize, usize)> {
    attach_with(meaning, words, at, false).gaps.into_iter().find_map(|g| match g {
        Gap::Unsupported(r) => Some((r.start, r.end)),
        _ => None,
    })
}

fn attach_with(meaning: &Message, words: &str, at: usize, near: bool) -> Attached {
    let mut out = Attached { variants: vec![meaning.clone()], gaps: Vec::new() };
    let Some(Node::Ev { concept, .. }) = meaning.nodes.first() else { return out };
    let ws = sequence::words_of(words, at);
    if let Some(pair) = ws.windows(2).filter(|_| near).find(|pair| pair[0].0 == "near" && !ENDS.contains(&pair[1].0.as_str())) {
        // The compatibility reading has a flat Place role. Do not equate proximity with location.
        out.gaps.push(Gap::Unsupported(pair[0].1..pair[1].2));
    }
    let table = table();
    let binding = table.binding();
    let Some(view) = table.view_of_concept(*concept) else { return out };
    for (i, w) in ws.iter().enumerate() {
        let prep = w.0.as_str();
        if !PREPS.contains(&prep) {
            continue;
        }
        let end = (i + 1..ws.len()).find(|&j| PREPS.contains(&ws[j].0.as_str()) || ENDS.contains(&ws[j].0.as_str())).unwrap_or(ws.len());
        if end == i + 1 {
            continue;
        }
        let range = ws[i + 1].1..ws[end - 1].2;
        let Some(built) = build(words, at, &ws[i + 1..end]) else { continue };
        let wanted: Vec<&str> = if binding.parse(view, prep, built.kind).is_some() {
            vec![prep]
        } else {
            match open_ways(view, prep, built.kind) {
                Some(ways) => ways.to_vec(),
                _ => continue,
            }
        };
        let on_noun = i > 0 && built.kind == Kind::Place && PLACING.contains(&prep) && is_noun(&ws[i - 1].0);
        let mut next: Vec<Message> = Vec::new();
        let mut unsaid = false;
        for way in &wanted {
            // The row of the binding gives the family role and, when the view can say it, the MCL role that carries it.
            let Some(bound) = binding.parse(view, way, built.kind) else { continue };
            let role = bound.mcl;
            for v in &out.variants {
                let Some(role) = role else {
                    unsaid = true;
                    push_unique(&mut next, v.clone());
                    continue;
                };
                match insert(v, role, &built) {
                    Some(attached) => push_unique(&mut next, attached),
                    None => unsaid = true,
                }
            }
        }
        if unsaid {
            out.gaps.push(Gap::Unsupported(range.clone()));
        }
        if next.is_empty() {
            continue;
        }
        if next.len() > MAX_VARIANTS {
            out.gaps.push(Gap::SearchLimit(range.clone(), SearchStop::Alternatives));
            next.truncate(MAX_VARIANTS);
        }
        if next.len() > 1 || on_noun {
            out.gaps.push(Gap::AmbiguousReading(range));
        }
        out.variants = next;
    }
    out
}

#[cfg(test)]
mod participant_tests {
    use super::*;

    #[test]
    fn typed_phrases_keep_the_named_participant_without_reassigning_another_role() {
        for (text, event, object, role) in [
            ("I buy bread for John.", "Buy", "theme", Role::Beneficiary),
            ("I sell bread for John.", "Sell", "theme", Role::Beneficiary),
            ("I fought alongside John.", "Fight", "patient", Role::Side),
            ("I quarrel for John.", "Quarrel", "patient", Role::Side),
        ] {
            let base = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {event} agent:n1 {object}:n2 | n1 En speaker | n2 En unknown")).unwrap();
            let out = attach(&base, text, 0);
            assert!(out.gaps.is_empty(), "{text}: {:?}", out.gaps);
            let [m] = out.variants.as_slice() else { panic!("{text}") };
            let Node::Ev { roles, .. } = &m.nodes[0] else { panic!("{text}") };
            let id = roles.iter().find(|(r, _)| *r == role).unwrap().1;
            let Node::En(Ent::Name(n)) = m.nodes[id.0 as usize] else { panic!("{text}") };
            assert_eq!(m.names[n as usize], "John");
            assert!(roles.iter().any(|(r, i)| r.name() == object && m.nodes[i.0 as usize] == Node::En(Ent::Unknown)));
        }
    }
}
