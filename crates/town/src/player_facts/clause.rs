//! What a visitor told of their work or of where they are from that no trade concept and no place word holds: kept from
//! the message of the clause, so that it is said back as told and an older fact is not given for it.
//!
//! A work fact with no concept holds the message of the clause in `text` ("You bake bread.", "You were a guard."). An
//! origin fact holds the kind of place in `concept`, or nothing at all: the line spoke of the origin and what it named
//! was not taken in, and the older origin is not said for it.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role, Tense};
use lingua::marks::{Register, Time};
use lingua::say::{Np, Say};
use lingua::speech_plan::{Reading, SpeechPlan};

use super::{Kind, Said};

/// The first words of a message's spelling: no name and no place word starts so.
const TAG: &str = "mcl1 ";

/// The events that are work when the speaker does them now. Listed here because the world graph cannot tell it: for
/// "Make", "Grow", "Catch" and most of these `named("legend", ..)` gives no activity, so no doer and no frame.
const DEEDS: &[&str] = &["Labour", "Make", "Build", "Grow", "Catch", "Sell", "Trade", "Repair", "Teach", "Heal", "Cut", "Dig", "Plant", "Sew", "Hunt", "Feed"];

fn message_of(r: &Reading) -> Message {
    crate::speech::default_tongue().heard(r).0
}

/// The event of the first clause, with its roles and attributes.
fn root(m: &Message) -> Option<(&'static str, &[(Role, lingua::mcl::NodeId)], lingua::mcl::Attrs)> {
    match m.nodes.first()? {
        Node::Ev { concept, roles, attrs } => Some((legend::name_of(*concept), roles, *attrs)),
        _ => None,
    }
}

fn ent<'a>(m: &'a Message, roles: &[(Role, lingua::mcl::NodeId)], role: Role) -> Option<&'a Ent> {
    let id = roles.iter().find(|(r, _)| *r == role)?.1;
    match m.nodes.get(usize::from(id.0))? {
        Node::En(e) => Some(e),
        _ => None,
    }
}

/// Whether the node is the speaker's own, of one of `kinds`: "my home", "my family".
fn mine(m: &Message, e: &Ent, kinds: &[&str]) -> bool {
    match e {
        Ent::Desc { concept, of: Some(of), .. } => {
            kinds.contains(&legend::name_of(*concept)) && matches!(m.nodes.get(usize::from(of.0)), Some(Node::En(Ent::Speaker)))
        }
        _ => false,
    }
}

/// An entry of the world's files that is a kind of person by work, not by kin or bond.
fn works_as(key: u32) -> bool {
    let g = worldgraph::graph();
    g.by_key(key).is_some_and(|n| g.under(n, "person") && !g.under(n, "relation"))
}

fn record(kind: Kind, concept: Option<Concept>, text: String) -> Said {
    Said { kind, pred: None, concept, text, time: Time::None }
}

/// Whether what a deed is done to is a kind of thing, as of a habit ("I sell cloth."): not one's own or a known single
/// thing ("my knife", "the bread"), nor something that is no thing at all ("a mistake").
fn of_a_kind(e: &Ent) -> bool {
    let g = worldgraph::graph();
    let tangible = |n: worldgraph::NodeId| !matches!(g.node(n).dom.as_str(), "idea" | "activity" | "thing") && !g.under(n, "relation");
    match e {
        Ent::Kind(_) => true,
        Ent::Entry(k) => g.by_key(*k).is_some_and(tangible),
        Ent::Desc { concept, of: None, given: false, qualities, .. } => match g.named("legend", legend::name_of(*concept)) {
            Some(worldgraph::Named::Concept(n)) => tangible(n),
            // A thing the graph does not hold is a kind when spoken of in the plural: "I repair shoes."
            _ => qualities.iter().any(|q| legend::name_of(*q) == "Plural"),
        },
        _ => false,
    }
}

/// The work a clause tells of when no trade concept holds it: a deed of work, a trade the game has no concept for (an
/// entry of the world's files), or that there is no work. A former trade is no trade of now and gives nothing.
pub(super) fn work(r: &Reading) -> Option<Said> {
    let m = message_of(r);
    if m.act != MAct::Assert {
        return None;
    }
    let (event, roles, attrs) = root(&m)?;
    let speaker = |role| matches!(ent(&m, roles, role), Some(Ent::Speaker));
    let now = matches!(attrs.tense, None | Some((Tense::Now, _)));
    let tells = match event {
        "Be" if speaker(Role::Theme) && now && !attrs.negative => match ent(&m, roles, Role::Quality) {
            Some(Ent::Entry(key)) => works_as(*key),
            Some(Ent::Desc { concept, .. }) => legend::get(*concept).is_some_and(|e| e.class == legend::Class::Trade),
            _ => false,
        },
        // "I don't have a job."
        "Have" if speaker(Role::Agent) && now && attrs.negative => {
            matches!(ent(&m, roles, Role::Theme), Some(Ent::Desc { concept, .. }) if matches!(legend::name_of(*concept), "Work" | "Job"))
        }
        _ => speaker(Role::Agent) && now && !attrs.negative && DEEDS.contains(&event) && ent(&m, roles, Role::Theme).is_none_or(of_a_kind),
    };
    (tells && m.validate().is_ok()).then(|| record(Kind::Trade, None, m.spell()))
}

/// The spelling of a line's clause, to be said back as told; empty when the message is not whole.
pub(super) fn kept(r: &Reading) -> String {
    let m = message_of(r);
    if m.validate().is_ok() { m.spell() } else { String::new() }
}

/// A deed of the speaker that is over, whatever its verb, kept as the clause: agent, event, what it was done to, to whom
/// and when are all as the line gave them.
pub(super) fn deed(r: &Reading) -> Option<Said> {
    let m = message_of(r);
    if m.act != MAct::Assert {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    let done = past && !attrs.negative && attrs.modality == lingua::mcl::Modality::None && !lingua::mcl::implied::is_state(*concept);
    if !done || !matches!(ent(&m, roles, Role::Agent), Some(Ent::Speaker)) || m.validate().is_err() {
        return None;
    }
    let thing = [Role::Theme, Role::Patient].into_iter().find_map(|role| match ent(&m, roles, role) {
        Some(Ent::Desc { concept, .. }) => lingua::concepts::from_mcl(*concept),
        _ => None,
    });
    Some(Said { kind: Kind::Deed, pred: lingua::concepts::from_mcl(*concept), concept: thing, text: m.spell(), time: Time::None })
}

/// A clause told of someone or something of the speaker's, kept whole: "My brother lives in the capital."
pub(super) fn about(r: &Reading) -> Option<Said> {
    let m = message_of(r);
    if m.act != MAct::Assert || m.validate().is_err() {
        return None;
    }
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    // what is told of one of theirs ("my friend"), or of what a third person does toward them ("Kana owes me")
    let kind = [Role::Agent, Role::Theme, Role::Quality].into_iter().find_map(|role| match ent(&m, roles, role) {
        Some(Ent::Desc { concept: k, of: Some(o), .. }) if m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Speaker)) => Some(*k),
        _ => None,
    });
    let toward = [Role::Recipient, Role::Patient].into_iter().any(|r| matches!(ent(&m, roles, r), Some(Ent::Speaker)))
        && matches!(ent(&m, roles, Role::Agent), Some(Ent::Name(_) | Ent::Person(_) | Ent::Desc { .. }));
    if kind.is_none() && !toward {
        return None;
    }
    // The name has its own fact (`Kind::Name`): kept once.
    if kind.is_some_and(|k| legend::name_of(k) == "Name") {
        return None;
    }
    Some(Said { kind: Kind::About, pred: lingua::concepts::from_mcl(*concept), concept: kind.and_then(lingua::concepts::from_mcl), text: m.spell(), time: Time::None })
}

/// The origin a clause tells of when it gives no name and no place word.
pub(super) fn origin(r: &Reading) -> Option<Said> {
    let m = message_of(r);
    if m.act != MAct::Assert {
        return None;
    }
    let (event, roles, attrs) = root(&m)?;
    if attrs.negative || roles.iter().any(|(role, _)| matches!(role, Role::Time | Role::Purpose)) {
        return None;
    }
    let speaker = |role| matches!(ent(&m, roles, role), Some(Ent::Speaker));
    // The kind of place a role names; none for a road, which is a way come by and no home.
    let kind = |role| match ent(&m, roles, role) {
        Some(Ent::Desc { concept, .. }) if legend::name_of(*concept) != "Road" => lingua::concepts::from_mcl(*concept),
        _ => None,
    };
    let found = [Role::Source, Role::Place].into_iter().find_map(kind);
    let named = [Role::Source, Role::Place].into_iter().find_map(|role| match ent(&m, roles, role) {
        Some(Ent::Name(k)) => m.names.get(usize::from(*k)),
        _ => None,
    });
    let theme = ent(&m, roles, Role::Theme);
    // "My family is from Varn": the reader keeps the name beside the clause, in no role of it.
    let own = theme.is_some_and(|e| mine(&m, e, &["Home", "Family"]));
    let named = named.or_else(|| m.names.first().filter(|_| own)).filter(|n| super::place_ok(n));
    let tells = match event {
        "Come" => speaker(Role::Agent),
        "Live" => speaker(Role::Agent) && found.is_some(),
        "Go" => speaker(Role::Agent) && matches!(ent(&m, roles, Role::Goal), None | Some(Ent::Unknown)) && (found.is_some() || named.is_some()),
        // Being at a place is where one is now; being of a part of the land or of a town is where one is from.
        "Be" => own || (speaker(Role::Theme) && (found.is_some_and(|c| super::PLACE_WORDS.iter().any(|(p, _)| *p == c)) || matches!(ent(&m, roles, Role::Quality), Some(Ent::Entry(k)) if !works_as(*k) && is_place(*k)))),
        _ => false,
    };
    // A kind of place no older concept holds, or one with a description, is kept as the clause, to be said as told.
    let described = [Role::Source, Role::Place].into_iter().find_map(|role| match ent(&m, roles, role) {
        Some(Ent::Desc { concept, qualities, .. }) if legend::name_of(*concept) != "Road" => Some((*concept, qualities.clone())),
        _ => None,
    });
    // one who says where they live tells of a home, not of where they come from
    let home = event == "Live";
    tells.then(|| match (named, described) {
        (Some(n), _) => record(Kind::Origin, None, n.trim().to_string()),
        (None, Some((place, qualities))) if found.is_none() || !qualities.is_empty() => {
            record(Kind::Origin, found, come_from(place, qualities).unwrap_or_default())
        }
        (None, _) => record(Kind::Origin, found, String::new()),
    }).map(|said| Said { pred: home.then_some(Concept::Live), ..said })
}

/// The spelling of "I come from" the described kind of place.
fn come_from(place: lingua::mcl::Concept, qualities: Vec<lingua::mcl::Concept>) -> Option<String> {
    let mut m = Say::new(Act::Assert, Concept::Come).agent(Np::Speaker).message();
    let node = lingua::mcl::NodeId(u8::try_from(m.nodes.len()).ok()?);
    m.nodes.push(Node::En(Ent::Desc { concept: place, count: None, qualities, of: None, given: false }));
    if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
        roles.retain(|(r, _)| !matches!(r, Role::Source | Role::Place | Role::Goal));
        roles.push((Role::Source, node));
        roles.sort_by_key(|(r, _)| *r);
    }
    let m = m.canonical();
    m.validate().is_ok().then(|| m.spell())
}

fn is_place(key: u32) -> bool {
    let g = worldgraph::graph();
    g.by_key(key).is_some_and(|n| g.node(n).dom == "place")
}

/// The place an origin fact holds, as it is said: the name, or the kind of place ("the north", "a town"). None when
/// the line it came from named nothing that was taken in.
pub fn origin_np(said: &Said) -> Option<Np> {
    // A clause kept is no name; with a concept beside it the concept says the place.
    if said.concept.is_none() && said.text.starts_with(TAG) {
        return None;
    }
    let kind = said.concept.or_else(|| super::PLACE_WORDS.iter().find(|(_, w)| *w == said.text).map(|(c, _)| *c));
    match kind {
        Some(c) if matches!(c, Concept::Town) => Some(Np::A(c)),
        Some(c) => Some(Np::The(c)),
        None => (!said.text.is_empty()).then(|| Np::Name(said.text.clone())),
    }
}

/// "`who` comes from `place`", with the place as the source of the coming, as the reader gives a question of it: said
/// with the place where one is going, the line would read "You come to the north.".
pub fn coming_from(who: Np, place: Np) -> Option<Message> {
    let mut m = Say::new(Act::Assert, Concept::Come).agent(who).place(place).message();
    if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
        for (r, _) in roles.iter_mut().filter(|(r, _)| *r == Role::Place) {
            *r = Role::Source;
        }
    }
    let m = m.canonical();
    m.validate().is_ok().then_some(m)
}

/// The clause a fact keeps.
pub fn message(said: &Said) -> Option<Message> {
    said.text.starts_with(TAG).then(|| Message::parse(&said.text).ok()).flatten()
}

/// The clause a fact keeps, said back to the one who told it: the speaker and the addressee change places.
pub fn said_back(said: &Said, reg: Register) -> Option<SpeechPlan> {
    let mut m = message(said)?;
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    // Said of the time it was told in: "You make bread.", not "You make bread now."
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        if matches!(attrs.tense, Some((Tense::Now, _))) {
            attrs.tense = None;
        }
    }
    let m = m.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(line: &str) -> Option<Said> {
        let readings = crate::test_tongue::tongue().analyze(line, &lingua::speech_plan::LanguageContext::everything()).readings;
        work(readings.first().expect(line))
    }

    #[test]
    fn a_habit_or_a_kind_of_thing_is_work_and_ones_own_single_thing_is_not() {
        for line in ["I sell cloth.", "I make bread.", "I grow wheat.", "I make tools.", "I work at the mill."] {
            assert!(told(line).is_some(), "{line}");
        }
        for line in ["I sell my knife.", "I will cut the bread.", "I make a mistake.", "I sell the knife."] {
            assert!(told(line).is_none(), "{line}");
        }
    }
}
