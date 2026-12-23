//! A claim spelled with names, read from its message (lingua.md 13.9, step 4L1d).
//!
//! `Op::spell`, the chronicle's operation lines and the run's record spell a claim as
//! `kill(agent:you patient:boar place:at(p4) time:d60)`; the text came from the frame, and is
//! now read off the message, so that the frame can go. The codes that `Names` takes (the trades of
//! the pack, four animals, ten items, sixteen feelings, in the order the game numbers them) are the
//! legend's concepts by name; a code beyond a table rides as the count of a description.
//! The trades are named by the projection of `lingua::mcl::gist::Who::trade_names()` (the table the gist codec
//! uses: a legend concept of class Trade that the trade's entry targets, a name used once, up to the first trade
//! that fails); the codes from there on ride as a counted person. A name is matched without regard to case.
//! `overmind/tests/spell_diff.rs` holds the text equal to the old spelling over every frame of the
//! set that a message holds exactly.

use kernel::{PersonId, PlaceId};
use lingua::mcl::legend;
use lingua::mcl::{Act, Certainty, Concept, Ent, Message, Node, NodeId, Op as MOp, Role};
use world::Namer;

const ANIMALS: [&str; 4] = ["Boar", "Squirrel", "Deer", "Wolf"];
const ITEMS: [&str; 12] = ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide", "Wood", "Herb"];
const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];
pub(crate) const COMPASS: [&str; 8] = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];

/// A word as one token: spaces joined by dashes, lower case.
pub(crate) fn token(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase()
}

/// The spelled verb and the roles that carry its patient and its thing.
fn verb_of(concept: &str) -> Option<(&'static str, Option<Role>, Option<Role>)> {
    let p = Some(Role::Patient);
    let r = Some(Role::Recipient);
    let s = Some(Role::Source);
    let th = Some(Role::Theme);
    Some(match concept {
        "Attack" => ("attack", p, None),
        "Hunt" => ("hunt", p, None),
        "Insult" => ("insult", p, None),
        "Threaten" => ("threaten", p, None),
        "Quarrel" => ("quarrel", p, None),
        "Kill" => ("kill", p, None),
        "Frighten" => ("fright", p, None),
        "Flee" => ("flee", s, None),
        "Steal" => ("steal", s, th),
        "Give" => ("give", r, th),
        "Offer" => ("offer", r, th),
        "Aid" => ("rescue", r, None),
        "Lie" => ("lie", r, None),
        "BreakPromise" => ("breakpromise", r, None),
        "Owe" => ("owe", r, th),
        "Feel" => ("feel", p, Some(Role::Quality)),
        "Ruin" => ("ruin", None, th),
        "Need" => ("need", None, th),
        "Look" | "Find" => ("seek", None, th),
        "Borrow" => ("seek", s, th),
        "Trespass" => ("trespass", None, None),
        "Live" => ("dwell", None, None),
        _ => return None,
    })
}

/// A word with its first letter capitalised: the legend's name of a trade.
fn capitalised(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + letters.as_str(),
        None => String::new(),
    }
}

/// How many words from the start of `table` the legend has a concept for (the capitalised word). A table of the
/// game's own kinds is all named; the trades are named up to the first one a pack adds with no legend line. The
/// codes from there on ride as the count of a description, as `lingua::mcl::codes` writes them.
fn named(table: &[&str]) -> usize {
    table.iter().take_while(|word| legend::concept(&capitalised(word)).is_some()).count()
}

/// The table position of a plain description, or the count a code beyond the named part of the table rides
/// in. A table word matches the legend name whatever its case (`host` is the legend's `Host`). A trade after one
/// that the legend lacks has no name of its own, so its plain form is no code.
fn code(e: &Ent, table: &[&str], fallback: &str) -> Option<u8> {
    let Ent::Desc { concept, count, qualities, of: None, .. } = e else { return None };
    if !qualities.is_empty() {
        return None;
    }
    let name = legend::name_of(*concept);
    let named = named(table);
    match count {
        None => table[..named].iter().position(|n| n.eq_ignore_ascii_case(name)).map(|i| i as u8),
        Some(k) if name == fallback && usize::from(*k) >= named => u8::try_from(*k).ok(),
        _ => None,
    }
}

fn plain(e: &Ent, name: &str) -> bool {
    matches!(e, Ent::Desc { concept, count: None, qualities, of: None, .. } if qualities.is_empty() && legend::name_of(*concept) == name)
}

/// A person or beast, as `spell_ref` of the old spelling gave it.
fn spell_ent(e: &Ent, n: &dyn Namer) -> Option<String> {
    Some(match e {
        Ent::Unknown => "unknown".into(),
        Ent::Person(p) => token(&n.person(PersonId(*p))),
        Ent::Desc { concept, count: Some(0), qualities, of: None, .. } if qualities.is_empty() && legend::name_of(*concept) == "Boar" => {
            "some-beast".into()
        }
        _ if plain(e, "Person") => "someone".into(),
        _ if plain(e, "Town") => "town".into(),
        _ if plain(e, "Thing") => "unspecified".into(),
        _ => {
            if let Some(k) = code(e, lingua::mcl::gist::Who::trade_names(), "Person") {
                format!("a-{}", token(&n.kind(k)))
            } else {
                token(&n.beast(code(e, &ANIMALS, "Boar")?))
            }
        }
    })
}

fn spell_thing(node: &Node, n: &dyn Namer) -> Option<String> {
    match node {
        Node::Nu { n: c, coins: true } => u16::try_from(*c).ok().map(|c| format!("{c}-coins")),
        Node::En(e) => {
            for (name, word) in [("Field", "fields"), ("Stores", "stores"), ("Help", "help"), ("Work", "work")] {
                if plain(e, name) {
                    return Some(word.into());
                }
            }
            if let Some(i) = code(e, &ITEMS, "Thing") {
                return Some(token(&n.item(i)));
            }
            code(e, &FEELINGS, "Joy").map(|f| token(&n.feeling(f)))
        }
        _ => None,
    }
}

fn place_at(m: &Message, id: NodeId) -> Option<PlaceId> {
    match m.nodes.get(id.0 as usize)? {
        Node::En(Ent::Place(p)) => Some(PlaceId(*p)),
        _ => None,
    }
}

fn spell_where(m: &Message, node: &Node, n: &dyn Namer) -> Option<String> {
    let Node::En(e) = node else { return None };
    match e {
        Ent::Place(p) => Some(format!("at({})", token(&n.place(PlaceId(*p))))),
        Ent::Desc { concept, count, qualities, of, .. } => {
            let is = |q: &Concept, name: &str| legend::name_of(*q) == name;
            match (legend::name_of(*concept), count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Some("intown".into()),
                ("Place", None, [q], None) if is(q, "Far") => Some("outside".into()),
                ("Place", Some(k), [q], None) if is(q, "Far") => u8::try_from(*k).ok().map(|d| format!("wild-{}", COMPASS[usize::from(d % 8)])),
                ("Place", None, [q], Some(x)) if is(q, "Near") => Some(format!("near({})", token(&n.place(place_at(m, *x)?)))),
                _ => None,
            }
        }
        _ => None,
    }
}

fn spell_when(node: &Node) -> Option<String> {
    match node {
        Node::Nu { n, coins: false } => Some(format!("d{n}")),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            let name = |q: &Concept| legend::name_of(*q);
            match (count, qualities.as_slice()) {
                (Some(c), []) => Some(format!("about(d{c})")),
                (None, [q]) if name(q) == "Near" => Some("lately".into()),
                (None, [q]) if name(q) == "Far" => Some("longago".into()),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A claim's message in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say nothing are left out; a
/// mode other than fact wraps the event, as in `not(...)`, `maybe(...)`, `wants(edda kill(...))`,
/// `ask(agent attack(...))`, `askif(...)`. A message that holds no frame is spelled as its text.
pub fn spell_message(m: &Message, n: &dyn Namer) -> String {
    spell_event(m, n).unwrap_or_else(|| m.spell())
}

fn spell_event(m: &Message, n: &dyn Namer) -> Option<String> {
    let node = |id: NodeId| m.nodes.get(id.0 as usize);
    let (ev, wants) = match m.nodes.first()? {
        Node::Ev { .. } => (NodeId(0), None),
        Node::Op { op: MOp::Wants, args } if args.len() == 2 => (args[1], Some(args[0])),
        _ => return None,
    };
    let Node::Ev { concept, roles, attrs } = node(ev)? else { return None };
    let (verb, patient_role, thing_role) = verb_of(legend::name_of(*concept))?;
    let (mut agent, mut patient, mut thing, mut place, mut time) = (None, None, None, None, None);
    let mut asked: Option<&str> = None;
    for (role, id) in roles {
        let nd = node(*id)?;
        let slot = match role {
            Role::Agent => "agent",
            Role::Place => "place",
            Role::Time => "time",
            r if Some(*r) == patient_role => "patient",
            r if Some(*r) == thing_role => "thing",
            Role::Topic if matches!(nd, Node::Nx { start: 0, len: 0 }) => continue,
            _ => return None,
        };
        if matches!(nd, Node::En(Ent::Asked)) {
            asked = Some(slot);
            continue;
        }
        let text = match slot {
            "agent" | "patient" => {
                let Node::En(e) = nd else { return None };
                let t = spell_ent(e, n)?;
                (t != "unknown").then_some(t)
            }
            "thing" => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_thing(nd, n)?),
            },
            "place" => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_where(m, nd, n)?),
            },
            _ => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_when(nd)?),
            },
        };
        match slot {
            "agent" => agent = text,
            "patient" => patient = text,
            "thing" => thing = text,
            "place" => place = text,
            _ => time = text,
        }
    }
    let mut args: Vec<String> = Vec::new();
    for (key, v) in [("agent", agent), ("patient", patient), ("thing", thing), ("place", place), ("time", time)] {
        if let Some(v) = v {
            args.push(format!("{key}:{v}"));
        }
    }
    let body = format!("{verb}({})", args.join(" "));
    let negative = attrs.negative;
    Some(match (m.act, m.certainty, wants) {
        (Act::Assert, Certainty::Sure, None) if negative => format!("not({body})"),
        (Act::Assert, Certainty::Sure, None) => body,
        (Act::Assert, Certainty::Guess, None) if !negative => format!("maybe({body})"),
        (Act::Assert, Certainty::Sure, Some(h)) if !negative => {
            let Node::En(e) = node(h)? else { return None };
            format!("wants({} {body})", spell_ent(e, n)?)
        }
        (Act::AskIf, _, None) if !negative => format!("askif({body})"),
        (Act::AskWh, _, None) if !negative => format!("ask({} {body})", asked?),
        _ => return None,
    })
}


#[cfg(test)]
mod tests {
    use super::{capitalised, code, named, ANIMALS};
    use lingua::mcl::{legend, Ent};
    use world::social::beast;

    #[test]
    fn the_beast_table_counts_the_beasts_as_the_world_does() {
        assert_eq!(ANIMALS[usize::from(beast::BOAR)], "Boar");
        assert_eq!(ANIMALS[usize::from(beast::SQUIRREL)], "Squirrel");
    }

    /// A plain description of a legend concept.
    fn plain_of(name: &str) -> Ent {
        Ent::Desc { concept: legend::concept(name).expect("a legend line"), count: None, qualities: Vec::new(), of: None, given: false }
    }

    #[test]
    fn every_world_trade_is_a_legend_line_and_has_its_code() {
        let trades = world::social::trades();
        // the core's seventeen are named; a trade a pack adds with no legend line is not, and rides as a count
        assert!(named(trades) >= 17, "the core's trades are in the legend");
        for (k, trade) in trades.iter().enumerate().take(named(trades)) {
            assert_eq!(code(&plain_of(&capitalised(trade)), trades, "Person"), Some(k as u8), "{trade}");
        }
    }

    fn person_counted(k: u16) -> Ent {
        Ent::Desc { concept: legend::concept("Person").expect("a legend line"), count: Some(k), qualities: Vec::new(), of: None, given: false }
    }

    /// W01d: with an eighteenth trade the legend has no line for, code 17 rides as a person counted 17, as
    /// `lingua::mcl::codes` writes it; with the table of seventeen the old code read it as no code at all.
    #[test]
    fn the_first_trade_without_a_legend_line_is_a_counted_person_and_the_named_codes_stay() {
        let mut table: Vec<&str> = world::social::trades().to_vec();
        let core = named(&table);
        assert!(core >= 17);
        table.push("ropemaker");
        assert_eq!(named(&table), core, "the new trade has no legend line");
        assert_eq!(code(&person_counted(core as u16), &table, "Person"), Some(core as u8));
        assert_eq!(code(&person_counted(core as u16 + 1), &table, "Person"), Some(core as u8 + 1), "a code past the table rides too");
        assert_eq!(code(&person_counted(1), &table, "Person"), None, "a named code has its plain form only");
        assert_eq!(code(&plain_of("Baker"), &table, "Person"), Some(16));
        // a legend name that stands after the first trade without a line is no code: lingua writes that code as a count
        let slid = ["Newcomer", "ropemaker", "Host"];
        assert_eq!(named(&slid), 1);
        assert_eq!(code(&plain_of("Host"), &slid, "Person"), None);
        assert_eq!(code(&person_counted(2), &slid, "Person"), Some(2));
    }

    #[test]
    fn the_first_sixteen_trade_codes_are_the_old_legend_names() {
        let old = [
            "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
            "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
        ];
        for (k, name) in old.iter().enumerate() {
            assert_eq!(code(&plain_of(name), world::social::trades(), "Person"), Some(k as u8), "{name}");
        }
        assert_eq!(code(&plain_of("Baker"), world::social::trades(), "Person"), Some(16));
    }

    #[test]
    fn a_trade_beyond_the_list_rides_as_a_count_of_a_person() {
        let beyond = Ent::Desc { concept: legend::concept("Person").expect("a legend line"), count: Some(17), qualities: Vec::new(), of: None, given: false };
        assert_eq!(code(&beyond, world::social::trades(), "Person"), Some(17));
        assert_eq!(code(&plain_of("Person"), world::social::trades(), "Person"), None);
    }

    /// W42: the spelling reads the table the gist codec writes, so every code of the byte spells back to itself, a
    /// plain `Boar` is a beast and never a trade, and a counted person past the named codes is that code.
    #[test]
    fn the_spelled_trades_are_the_projection_the_gist_codec_uses() {
        let names = lingua::mcl::gist::Who::trade_names();
        assert!(names.len() >= 17);
        for k in 0..=u8::MAX {
            let ent = if usize::from(k) < names.len() { plain_of(names[usize::from(k)]) } else { person_counted(u16::from(k)) };
            assert_eq!(code(&ent, names, "Person"), Some(k), "code {k}");
        }
        assert_eq!(code(&plain_of("Boar"), names, "Person"), None, "a beast is not a trade");
        assert_eq!(code(&plain_of("Boar"), &ANIMALS, "Boar"), Some(0));
        assert_eq!(code(&person_counted(0), names, "Person"), None, "a named code has its plain form only");
    }
}
