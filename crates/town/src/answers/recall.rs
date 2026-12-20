//! What a villager remembers, asked about: "Did I ask you about apples?", "What did I ask you?", "Did you see me
//! today?", "Did you sell me bread?", "Have we met before?", "Do you remember me?", and the rest of the past:
//! "Where did you see me?", "Who did you see today?", "Did you see Alta today?", "Who bought bread today?", "How much
//! did I pay?", "Do I owe you anything?", "Was I here yesterday?", "How often do I come here?", and the statements
//! about a shared past ("You sold me bread yesterday.") (docs/lingua.md, 18.4 and 19, FOUNDATION decisions 58
//! and 59). The answer is read from the records of events only (`crate::memory`), never made up: a record that is
//! not there is a "No, I don't think so.", and the wording of a record that is there follows how sure the holder is
//! (`lead::recalled`, `lead::recalled_when`, `lead::recalled_where`, `lead::recalled_who`, `lead::confirmed`,
//! `lead::often_said`).
//!
//! The question is the message the reader makes of the line (`speech::heard`): `speaker` is the asker and
//! `addressee` is the one asked. The plan returned carries the meaning (an acceptance or a refusal with the
//! certainty of the wording); [`said`] gives the line itself, which replaces the composer's text at delivery.
use std::collections::BTreeSet;

use kernel::{GameTime, PersonId, PlaceId};
use lingua::english::lead::{self, Recall};
use lingua::english::say::Say;
use lingua::english::{Act, Certainty, Engine, LanguageContext, LanguageEngine, Register, SpeechPlan};
use lingua::mcl::{legend, Act as MAct, Concept as MConcept, Ent, Message, Node, NodeId, Role};

use super::Said;
use crate::memory::{self, Cue, Kind, Memory, Profile, When};
use crate::speech::Ground;
use world::PlaceKind;

pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    /// The hour the question was heard: the days a time word names ("today", "yesterday", "this morning") are those of
    /// this hour, whenever the answer is given (`when.rs`). `now` stays the hour of the answer.
    pub heard: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub memory: &'a Memory,
    /// When the talk now going on began.
    pub since: Option<GameTime>,
    pub last_question: Option<u64>,
    /// Whether "Why did you refuse?" is answered from the decisions remembered (`Organic.basis`).
    pub basis: bool,
}

/// A question about who: of the people seen, of those at a kind of place, of the buyers of a thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Crowd {
    Saw,
    At,
    Bought,
}

/// What the question is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    /// "Did you see me today?", "Where was Alta this morning?": `who` is seen by the one asked.
    See(PersonId),
    /// "I saw you at the well.": the one asked was seen, and keeps no record of it.
    SeenBy,
    /// "Did we talk yesterday?", "Have we met before?", "Did we quarrel?".
    Together,
    /// A named third party. An absent talk is inconclusive, even if they are familiar.
    Encounter(PersonId),
    /// "Did I ask you about apples?", "What did I tell you?".
    Line,
    /// "Did you sell me bread?", "When did I buy bread?", "How much did I pay?".
    Trade,
    /// "Do you remember me?".
    Remember(PersonId),
    /// "Who did you see today?", "Who was at the market this morning?", "Who bought bread today?".
    Crowd(Crowd),
    /// "Do I owe you anything?".
    Owe,
    /// "How often do I come here?": the place.
    Often(u32),
}

/// What is asked of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wants {
    /// Whether it happened.
    Whether,
    /// When it happened.
    When,
    /// What it was.
    What,
    /// Where it happened.
    Where,
    /// How much was paid.
    How,
    /// Who it was (the answer of a [`Crowd`]).
    Who,
}

/// The time a question names, as a hard range of days and a soft part of the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Named {
    Today,
    Yesterday,
    Part(u16, u16),
}

/// A question read as far as the memory answers it.
struct Want {
    shape: Shape,
    event: &'static str,
    wants: Wants,
    time: Option<Named>,
    /// The concepts the record should hold: the theme of a sale, the topic of a line.
    mentions: Vec<MConcept>,
    /// The kind of place named ("at the market").
    place: Option<MConcept>,
    /// The place named by its own id ("here").
    at: Option<u32>,
    /// Whether the one asked did it (for a sale): the record then is `did`, else `got`.
    by_me: bool,
    /// A statement, not a question: the answer is `lead::confirmed`.
    assert: bool,
    /// The count a statement gives of the goods ("two loaves").
    stated: Option<u16>,
    stated_coins: Option<u32>,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(id.0 as usize)
}

fn role_node(m: &Message, r: Role) -> Option<&Node> {
    match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id)),
        _ => None,
    }
}

/// The two who talk, and how a name in the line is taken for a person.
#[derive(Clone, Copy)]
struct Pair<'a> {
    me: PersonId,
    asker: PersonId,
    resolve: &'a dyn Fn(&str) -> Option<PersonId>,
}

/// The person a role is: the asker, the one asked, or one named by the world's id or by a name of the line.
fn person(w: Pair, m: &Message, n: Option<&Node>) -> Option<PersonId> {
    let Node::En(ent) = n? else { return None };
    person_entity(w, m, ent)
}

fn person_entity(w: Pair, m: &Message, ent: &Ent) -> Option<PersonId> {
    match ent {
        Ent::Speaker => Some(w.asker),
        Ent::Addressee => Some(w.me),
        Ent::Person(p) => Some(PersonId(*p)),
        Ent::Name(k) => (w.resolve)(m.names.get(usize::from(*k))?),
        _ => None,
    }
}

/// A question about the listener's age is encoded as `Have(agent, Year, asked)`.
fn age_question(m: &Message) -> bool {
    if m.act != MAct::AskWh {
        return false;
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let current_or_unspecified = matches!(attrs.tense, None | Some((lingua::mcl::Tense::Now, None)));
    !attrs.negative
        && current_or_unspecified
        && !roles.iter().any(|(r, _)| matches!(r, Role::Time | Role::Until))
        && legend::name_of(*concept) == "Have"
        && matches!(
            role_node(m, Role::Theme),
            Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }))
                if legend::name_of(*concept) == "Year" && qualities.is_empty()
        )
        && is_asked(role_node(m, Role::Amount))
}

/// The `Have` relation must concern the one this resident answered, not merely a message containing a year.
fn asked_about_listener_age(who: Pair, m: &Message) -> bool {
    age_question(m)
        && person(who, m, role_node(m, Role::Agent)) == Some(who.me)
        && person_entity(who, m, &m.addressee) == Some(who.me)
}

/// A stored question has its listener in the message header, even after the exchange-local roles are retained.
fn asked_about_addressee_age(m: &Message) -> bool {
    if !age_question(m) {
        return false;
    }
    match (role_node(m, Role::Agent), &m.addressee) {
        (Some(Node::En(Ent::Addressee)), _) => true,
        (Some(Node::En(Ent::Person(agent))), Ent::Person(addressee)) => agent == addressee,
        _ => false,
    }
}

/// The concepts a node describes (the thing itself and what it belongs to).
fn concepts(m: &Message, n: Option<&Node>, out: &mut Vec<MConcept>) {
    if let Some(Node::En(Ent::Desc { concept, of, .. })) = n {
        out.push(*concept);
        if let Some(of) = of {
            concepts(m, node(m, *of), out);
        }
    }
}

fn is_asked(n: Option<&Node>) -> bool {
    matches!(n, Some(Node::En(Ent::Asked)))
}

fn named_time(n: Option<&Node>) -> Result<Option<Named>, ()> {
    match n {
        None => Ok(None),
        Some(Node::En(Ent::Desc { concept, .. })) => match legend::name_of(*concept) {
            "Today" => Ok(Some(Named::Today)),
            "Yesterday" => Ok(Some(Named::Yesterday)),
            "Morning" => Ok(Some(Named::Part(300, 719))),
            "Afternoon" => Ok(Some(Named::Part(720, 1079))),
            "Evening" => Ok(Some(Named::Part(1080, 1439))),
            "Night" => Ok(Some(Named::Part(0, 299))),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

/// A want with nothing in it but the shape and what is asked.
fn plain(shape: Shape, event: &'static str, wants: Wants) -> Want {
    Want { shape, event, wants, time: None, mentions: Vec::new(), place: None, at: None, by_me: true, assert: false, stated: None, stated_coins: None }
}

/// The question, read; none when it is not one the memory answers.
fn want(who: Pair, m: &Message) -> Option<Want> {
    let assert = m.act == MAct::Assert;
    if !matches!(m.act, MAct::AskIf | MAct::AskWh | MAct::Assert) {
        return None;
    }
    let Some(Node::Ev { concept, attrs, .. }) = m.nodes.first() else { return None };
    let event = legend::name_of(*concept);
    if attrs.negative && (m.act != MAct::AskIf || !matches!(event, "Buy" | "Sell" | "Give" | "Lend" | "Pay")) {
        return None;
    }
    // Only the events two people share, said of the two, are taken as statements.
    if assert && !matches!(event, "See" | "Talk" | "Meet" | "Sell" | "Buy" | "Give" | "Pay" | "Be") {
        return None;
    }
    let time_node = role_node(m, Role::Time);
    let p = |r: Role| person(who, m, role_node(m, r));
    // "What did I just ask?" reaches the older reader, which leaves out the tense and the one asked: a question of the asker
    // about what they asked ("I" asks, the topic is asked after) is the question of the past all the same.
    let asked_before = event == "Ask"
        && m.act == MAct::AskWh
        && attrs.tense.is_none()
        && matches!(role_node(m, Role::Agent), Some(Node::En(Ent::Speaker)))
        && matches!(role_node(m, Role::Recipient), Some(Node::En(Ent::Unknown)))
        && is_asked(role_node(m, Role::Topic));
    let past = asked_before || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)));
    match event {
        // "How often do I come here?", "Do I come here often?": the days the asker was seen at this place.
        "Come" if !assert => {
            if p(Role::Agent)? != who.asker {
                return None;
            }
            let Some(Node::En(Ent::Place(l))) = role_node(m, Role::Goal) else { return None };
            let ok = match (m.act, time_node) {
                (MAct::AskWh, t) => is_asked(t),
                (MAct::AskIf, Some(Node::En(Ent::Desc { concept, .. }))) => legend::name_of(*concept) == "Often",
                _ => false,
            };
            return ok.then(|| plain(Shape::Often(*l), "Come", Wants::Whether));
        }
        // "Do I owe you anything?"
        "Owe" if m.act == MAct::AskIf => {
            let ok = p(Role::Agent)? == who.asker && p(Role::Patient)? == who.me;
            return ok.then(|| plain(Shape::Owe, "Owe", Wants::Whether));
        }
        _ => {}
    }
    let asked_time = is_asked(time_node);
    if assert && asked_time {
        return None;
    }
    let time = if asked_time { None } else { named_time(time_node).ok()? };
    let mut wants = if asked_time { Wants::When } else { Wants::Whether };
    let mut mentions = Vec::new();
    let mut place = None;
    let mut at = None;
    let mut by_me = true;
    let mut stated = None;
    let mut stated_coins = None;
    let shape = match event {
        "See" if past => {
            let agent = p(Role::Agent)?;
            if agent == who.asker {
                // "I saw you at the well this morning.": the holder was seen and keeps no record of it.
                if !assert || p(Role::Theme)? != who.me {
                    return None;
                }
                Shape::SeenBy
            } else if agent != who.me {
                return None;
            } else if is_asked(role_node(m, Role::Theme)) {
                // "Who did you see today?"
                if assert || time.is_none() || role_node(m, Role::Place).is_some() {
                    return None;
                }
                wants = Wants::Who;
                Shape::Crowd(Crowd::Saw)
            } else {
                let theme = p(Role::Theme)?;
                if theme == who.me {
                    return None;
                }
                match role_node(m, Role::Place) {
                    None => {}
                    Some(Node::En(Ent::Desc { concept, .. })) => place = Some(*concept),
                    Some(Node::En(Ent::Place(l))) => at = Some(*l),
                    Some(Node::En(Ent::Asked)) if !asked_time && !assert => wants = Wants::Where,
                    _ => return None,
                }
                Shape::See(theme)
            }
        }
        "Be" if past => match role_node(m, Role::Place) {
            // "Who was at the market this morning?"
            Some(Node::En(Ent::Desc { concept, .. })) if is_asked(role_node(m, Role::Theme)) => {
                if assert || time.is_none() || kind_of(*concept).is_none() {
                    return None;
                }
                place = Some(*concept);
                wants = Wants::Who;
                Shape::Crowd(Crowd::At)
            }
            // "Where was Alta this morning?"
            Some(Node::En(Ent::Asked)) if !assert && !asked_time => {
                let who_is = p(Role::Theme)?;
                if who_is == who.me {
                    return None;
                }
                wants = Wants::Where;
                Shape::See(who_is)
            }
            // "Was I here yesterday?"
            Some(Node::En(Ent::Place(l))) => {
                if p(Role::Theme)? != who.asker {
                    return None;
                }
                at = Some(*l);
                Shape::See(who.asker)
            }
            _ => return None,
        },
        "Meet" if past && m.act == MAct::AskIf && p(Role::Agent)? == who.me
            && matches!(role_node(m, Role::Patient), Some(Node::En(Ent::Name(_)))) => {
            let other = p(Role::Patient)?;
            if other == who.me || other == who.asker || asked_time || role_node(m, Role::Place).is_some() {
                return None;
            }
            Shape::Encounter(other)
        }
        "Talk" | "Meet" | "Quarrel" if past => {
            let (a, b) = (p(Role::Agent)?, p(if event == "Talk" { Role::Recipient } else { Role::Patient })?);
            if !(a == who.me && b == who.asker || a == who.asker && b == who.me) {
                return None;
            }
            concepts(m, role_node(m, Role::Topic), &mut mentions);
            if !mentions.is_empty() && wants != Wants::Whether && wants != Wants::When {
                return None;
            }
            Shape::Together
        }
        "Ask" | "Tell" | "Say" if past => {
            if p(Role::Agent)? != who.asker {
                return None;
            }
            match role_node(m, Role::Recipient) {
                Some(Node::En(Ent::Unknown)) if asked_before => {}
                Some(_) if p(Role::Recipient)? != who.me => return None,
                None if event != "Say" => return None,
                _ => {}
            }
            let topic = role_node(m, Role::Topic);
            if is_asked(topic) || topic.is_none() {
                // "What did I ask you?": the topic is what is asked.
                if m.act != MAct::AskWh || asked_time || event == "Say" {
                    return None;
                }
                wants = Wants::What;
            } else {
                concepts(m, topic, &mut mentions);
                if mentions.is_empty() {
                    return None;
                }
            }
            Shape::Line
        }
        // "Who bought bread today?"
        "Buy" if past && is_asked(role_node(m, Role::Agent)) => {
            if assert || asked_time {
                return None;
            }
            if let Some(source) = role_node(m, Role::Source) {
                if person(who, m, Some(source))? != who.me { return None; }
            }
            let theme = role_node(m, Role::Theme);
            if let Some(Node::En(Ent::Desc { count, .. })) = theme { stated = *count; }
            concepts(m, theme, &mut mentions);
            if mentions.is_empty() {
                return None;
            }
            wants = Wants::Who;
            Shape::Crowd(Crowd::Bought)
        }
        "Sell" | "Give" | "Pay" | "Buy" | "Lend" if past || (event == "Pay" && !assert) => {
            let agent = p(Role::Agent)?;
            let other_node = role_node(m, if event == "Buy" { Role::Source } else { Role::Recipient });
            // "How much did I pay?", "When did I buy bread?": the other side is not said, and it is the one asked.
            let other = match other_node {
                None => {
                    if agent == who.asker {
                        who.me
                    } else {
                        who.asker
                    }
                }
                // Pay requires a recipient even in “How much did I pay?”.
                // An optional source explicitly left unknown is different.
                Some(Node::En(Ent::Unknown)) if event == "Pay" && !assert
                    && is_asked(role_node(m, Role::Amount)) && agent == who.asker => who.me,
                n => person(who, m, n)?,
            };
            if !(agent == who.me && other == who.asker || agent == who.asker && other == who.me) {
                return None;
            }
            // A sale is one thing seen from both sides: the seller keeps `did`, the buyer `got` (and one who pays, `got`).
            by_me = (agent == who.me) != matches!(event, "Buy" | "Pay");
            if let Some(Node::Nu { n, coins: true }) = role_node(m, Role::Amount) {
                stated_coins = Some(*n);
            }
            if event == "Pay" {
                if is_asked(role_node(m, Role::Amount)) {
                    if m.act != MAct::AskWh || asked_time {
                        return None;
                    }
                    wants = Wants::How;
                }
            } else if is_asked(role_node(m, Role::Theme)) {
                // "What did I buy from you?"
                if m.act != MAct::AskWh || asked_time || event == "Give" {
                    return None;
                }
                wants = Wants::What;
            } else {
                let theme = role_node(m, Role::Theme);
                // The indefinite object of "Did I buy anything?" ranges over
                // this pair's sales. An absent, unbound or named object is
                // not an invitation to erase a condition on an event.
                let any_item = event == "Buy" && !assert && matches!(theme,
                    Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }))
                    if legend::name_of(*concept) == "Thing" && qualities.is_empty());
                if !any_item {
                    concepts(m, theme, &mut mentions);
                }
                if mentions.is_empty() && !any_item && !matches!(theme, Some(Node::En(Ent::Thing(_)))) {
                    return None;
                }
                if let Some(Node::En(Ent::Desc { count, .. })) = theme {
                    stated = *count;
                }
            }
            Shape::Trade
        }
        "Remember" if m.act == MAct::AskIf => {
            if p(Role::Agent)? != who.me {
                return None;
            }
            Shape::Remember(p(Role::Topic)?)
        }
        _ => return None,
    };
    Some(Want { shape, event: static_name(*concept), wants, time, mentions, place, at, by_me, assert, stated, stated_coins })
}

fn static_name(c: MConcept) -> &'static str {
    legend::name_of(c)
}

fn query(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> Option<Want> {
    want(Pair { me, asker, resolve: &|name| resolve_name(world, name) }, m)
}

/// Use the same names as the answer. A named seller could be the listener.
pub fn asks(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> bool {
    query(world, me, asker, m).is_some()
}

/// Whether this line asks for the latest question the listener remembers from the asker.
pub(crate) fn asks_last_question(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> bool {
    query(world, me, asker, m).is_some_and(|w| {
        w.shape == Shape::Line && w.event == "Ask" && w.wants == Wants::What && w.time.is_none() && w.mentions.is_empty()
    })
}

/// Missing participant or day information cannot turn an inquiry
/// about an earlier transfer into an offer to enter one now.
pub fn past_deal(m: &Message) -> bool {
    matches!(m.act, MAct::AskIf | MAct::AskWh)
        && matches!(m.nodes.first(), Some(Node::Ev { concept, attrs, .. })
            if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)))
            && matches!(legend::name_of(*concept), "Buy" | "Sell" | "Lend" | "Give" | "Pay"))
}

fn when_of(now: GameTime) -> When {
    When { day: now.day() as u32, minute: (now.second_of_day() / 60) as u16 }
}

/// The kind of place a concept of the legend names, in the world's terms.
fn kind_of(c: MConcept) -> Option<PlaceKind> {
    Some(match legend::name_of(c) {
        "Home" => PlaceKind::Home,
        "Farm" => PlaceKind::Farm,
        "Workshop" => PlaceKind::Workshop,
        "Shop" => PlaceKind::Store,
        "Inn" => PlaceKind::Tavern,
        "Shrine" => PlaceKind::Shrine,
        "Square" | "Market" => PlaceKind::Square,
        "Well" => PlaceKind::Well,
        _ => return None,
    })
}

/// The places of a kind of place.
fn places_of(a: &Ask, kind: PlaceKind) -> Vec<PlaceId> {
    a.g.sim.world().places.iter().enumerate().filter(|(_, p)| p.kind == kind).map(|(i, _)| PlaceId(i as u32)).collect()
}

/// The cue of a question.
fn cue_of(a: &Ask, w: &Want) -> Cue {
    // The days of a time word are those of the hour it was heard (`when::day_range`), so a question heard before
    // midnight and answered after it keeps its day. "Yesterday" on day 0 is the empty range: no day before.
    let heard_day = a.heard.day() as u32;
    let days = |t: lingua::english::Time| super::when::day_range(&t, a.heard);
    let mut cue = Cue { mentions: w.mentions.iter().map(|c| legend::name_of(*c)).collect(), ..Cue::default() };
    match w.time {
        Some(Named::Today) => cue.days = Some(days(lingua::english::Time::Today)),
        Some(Named::Yesterday) => cue.days = Some(days(lingua::english::Time::Yesterday)),
        Some(Named::Part(lo, hi)) => {
            cue.days = Some((heard_day, heard_day));
            cue.minutes = Some((lo, hi));
        }
        None => {}
    }
    let since = a.since.map(when_of);
    let kind_places = |c: Option<MConcept>| c.and_then(kind_of).map(|k| places_of(a, k)).unwrap_or_default();
    match w.shape {
        Shape::See(who) => {
            cue.kinds = vec![Kind::Sight];
            cue.other = Some(who);
            cue.places = kind_places(w.place);
            if let Some(l) = w.at {
                cue.places = vec![PlaceId(l)];
            }
            // "Have you seen me before?": before this talk, not the sight that goes on now.
            if w.time.is_none() && w.place.is_none() && w.at.is_none() && w.wants == Wants::Whether && !w.assert {
                cue.before = since;
            }
        }
        Shape::Crowd(Crowd::Saw) => cue.kinds = vec![Kind::Sight],
        Shape::Crowd(Crowd::At) => {
            cue.kinds = vec![Kind::Sight];
            cue.places = kind_places(w.place);
        }
        Shape::Crowd(Crowd::Bought) => {
            cue.kinds = vec![Kind::Trade];
            cue.quantity = w.stated;
            cue.verb = Some("Sell");
            cue.ev = Some(memory::Ev::Did);
        }
        Shape::Encounter(other) => {
            cue.kinds = vec![Kind::Talk];
            cue.talk_pair = Some((a.me, other));
            cue.before = since;
        }
        Shape::Together => {
            cue.kinds = vec![Kind::Talk];
            cue.other = Some(a.asker);
            match w.event {
                "Quarrel" => cue.verb = Some("Quarrel"),
                "Meet" => {
                    cue.talk_pair = Some((a.me, a.asker));
                    cue.before = since;
                }
                _ => {
                    cue.talk_pair = Some((a.me, a.asker));
                    cue.verb = Some("Talk");
                    if w.time.is_none() {
                        cue.before = since;
                    }
                }
            }
        }
        Shape::Line => {
            cue.kinds = vec![Kind::Move];
            // What the asker said, not what this resident said in return (`memory::said`).
            cue.ev = Some(memory::Ev::Heard);
            cue.other = Some(a.asker);
            cue.verb = Some(w.event);
            if w.event == "Ask" && w.wants == Wants::What && w.time.is_none() && w.mentions.is_empty() {
                cue.preferred = a.last_question;
            }
        }
        Shape::Trade => {
            cue.kinds = vec![Kind::Trade];
            cue.quantity = w.stated;
            cue.coins = w.stated_coins;
            cue.other = Some(a.asker);
            // A sale and a gift can concern identical goods and people.
            cue.verb = Some(match w.event { "Give" => "Give", "Lend" => "Lend", _ => "Sell" });
            cue.ev = Some(if w.by_me { memory::Ev::Did } else { memory::Ev::Got });
        }
        Shape::Remember(who) => {
            cue.kinds = vec![Kind::Talk, Kind::Sight, Kind::Trade];
            cue.other = Some(who);
            cue.before = since;
        }
        Shape::SeenBy | Shape::Owe | Shape::Often(_) => {}
    }
    cue
}

/// What the holder makes of a recall: how sure, and the record when there is one worth saying.
struct Found {
    word: Recall,
    mem: Option<memory::Mem>,
}

fn profile_of(a: &Ask) -> Profile {
    a.g.sim.world().people.get(a.me.index()).map_or_else(Profile::plain, Profile::of)
}

fn recall(a: &Ask, w: &Want) -> Found {
    let r = a.memory.recall(a.me, &cue_of(a, w), when_of(a.now), &profile_of(a));
    // A record that misses what was asked (the thing, the place, the part of the day) is not the one asked about.
    let mut word = match (&r.mem, r.miss) {
        (Some(_), 0) => memory::recall_word(r.confidence, r.found),
        _ => Recall::Nothing,
    };
    if let Some(rec) = &r.mem {
        // A gift is not a payment. Explicit counts have already constrained the search.
        let free = w.shape == Shape::Trade && w.event == "Pay" && memory::amounts(&rec.msg).1 == 0;
        if free {
            word = Recall::Nothing;
        }
    }
    if word == Recall::Nothing {
        // Of what one would know, no record is a no.
        return Found { word: Recall::No, mem: None };
    }
    Found { word, mem: r.mem }
}

/// What the composer says of a plan, when it says it whole.
fn worded(plan: &SpeechPlan) -> Option<String> {
    // The composer is the speaker (the switch is read once; asking sets it).
    let _ = crate::answer::old_composer();
    let r = Engine.realize(plan, &LanguageContext::everything());
    (r.lost.is_empty() && !r.text.trim().is_empty()).then_some(r.text)
}

/// The line the composer says of a message a record holds, from the point of view of the one asked ("I sold you
/// two loaves for 4 coins."); none when it cannot be said whole.
/// A day word of the record ("today") is meant for the day of the record: said on a later day it moves with the day
/// (`day::set_time`), and a record whose day has no word is not said with a wrong one (P29c, told days).
fn told_later(a: &Ask, m: &mut Message, day: u32) -> Option<()> {
    if u64::from(day) >= a.now.day() {
        return Some(());
    }
    let time = match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(r, _)| *r == Role::Time).and_then(|(_, id)| m.nodes.get(usize::from(id.0))),
        _ => None,
    };
    let Some(Node::En(Ent::Desc { concept, .. })) = time else { return Some(()) };
    let day = u64::from(day);
    let named = match legend::name_of(*concept) {
        "Today" => day,
        "Yesterday" => day.checked_sub(1)?,
        "Tomorrow" => day.checked_add(1)?,
        _ => return Some(()),
    };
    let label = super::when::day_word(named, a.now)?;
    super::day::set_time(m, &label)
}

fn remembered_event(a: &Ask, msg: &Message, day: u32) -> Option<SpeechPlan> {
    let mut m = msg.clone();
    told_later(a, &mut m, day)?;
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Person(p) if *p == a.me.0 => *e = Ent::Speaker,
                Ent::Person(p) if *p == a.asker.0 => *e = Ent::Addressee,
                _ => {}
            }
        }
    }
    m.act = MAct::Assert;
    m.certainty = lingua::mcl::Certainty::Sure;
    m.speaker = Ent::Speaker;
    m.addressee = Ent::Addressee;
    m.source = lingua::mcl::Source::None;
    lingua::english::speech::plan_of_message(&m, Register::Plain)
}

/// A sale seen from the buyer: `Buy(agent: buyer, theme, amount)`, with no word of the seller ("You bought one loaf
/// for 2 coins.").
fn as_purchase(sale: &Message) -> Option<Message> {
    let mut m = sale.clone();
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first_mut() else { return None };
    *concept = legend::concept("Buy")?;
    roles.retain(|(r, _)| *r != Role::Agent && *r != Role::Source);
    for (r, _) in roles.iter_mut() {
        if *r == Role::Recipient {
            *r = Role::Agent;
        }
    }
    roles.sort_by_key(|(r, _)| *r as usize);
    Some(m.canonical())
}

/// "2 coins", "1 coin".
fn coins_said(n: u32) -> String {
    if n == 1 { "1 coin".to_string() } else { format!("{n} coins") }
}

/// "You paid me 2 coins." / "I paid you 2 coins.", from the composer when it says it whole.
fn payment_plan(asker_paid: bool, coins: u32) -> SpeechPlan {
    use lingua::english::say::Np;
    let (agent, patient) = if asker_paid { (Np::Addressee, Np::Speaker) } else { (Np::Speaker, Np::Addressee) };
    let say = Say::new(Act::Assert, lingua::english::Concept::Pay).agent(agent).patient(patient).coins(coins).verb_group(
        Some(lingua::mcl::Tense::Past),
        None,
        lingua::mcl::Modality::None,
    );
    say.plan()
}

/// "How much?": the coins, as sure as the memory is.
fn how_much(word: Recall, coins: u32) -> String {
    match word {
        Recall::Sure => format!("{}.", coins_said(coins)),
        Recall::Think => format!("I think it was {}.", coins_said(coins)),
        Recall::Unsure => "I'm not sure how much.".to_string(),
        Recall::No | Recall::Nothing => "I don't remember.".to_string(),
    }
}

/// "You asked me about apples." from the topic of a remembered line: its theme or topic, through the composer (the
/// plural of a thing is its own).
pub fn repeat_question(rec: &memory::Mem, certainty: Certainty) -> Option<String> {
    let words = if asked_about_addressee_age(&rec.msg) {
        "You asked me how old I am.".to_string()
    } else {
        match topic_plan(rec, "Ask") {
            Some(plan) => worded(&plan)?,
            None => question_said(&rec.msg)?,
        }
    };
    Some(if certainty == Certainty::Think { format!("I think {}", lower(&words)) } else { words })
}

/// "You asked me what I do." from a remembered question that names no thing or topic: the question word of the role
/// that was asked ("what", "where", "when") and the clause of the one it was about, seen from the answerer ("you" of
/// the line is "I" here). Only a question with the one asked role and the agent, a person it can say, is said; any
/// other is left to the caller.
fn question_said(m: &Message) -> Option<String> {
    use lingua::english::say::Np;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskWh || attrs.negative {
        return None;
    }
    let mut asked = None;
    let mut agent = None;
    for (role, id) in roles {
        match (role, node(m, *id)) {
            (_, Some(Node::En(Ent::Asked))) if asked.is_none() => asked = Some(*role),
            (Role::Agent, Some(Node::En(Ent::Addressee))) => agent = Some(Np::Speaker),
            (Role::Agent, Some(Node::En(Ent::Speaker))) => agent = Some(Np::Addressee),
            _ => return None,
        }
    }
    let word = match asked? {
        Role::Theme | Role::Patient | Role::Topic => "what",
        Role::Place | Role::Goal => "where",
        Role::Time => "when",
        _ => return None,
    };
    let verb = lingua::concepts::from_mcl(*concept)?;
    let tense = attrs.tense.map(|(t, _)| t);
    let clause = Say::new(Act::Assert, verb).agent(agent?).verb_group(tense, None, lingua::mcl::Modality::None);
    let said = worded(&clause.plan())?;
    // The composer fills the empty places of the clause ("I do something now."): the question asked after them.
    let mut clause = said.trim().trim_end_matches('.');
    while let Some(rest) = ["something", "now"].iter().find_map(|w| clause.strip_suffix(w).map(str::trim_end)) {
        clause = rest;
    }
    // The clause must stand alone: no object of its own was said.
    (!clause.is_empty() && clause.split(' ').count() <= 3).then(|| format!("You asked me {word} {}.", clause.replacen("You ", "you ", 1)))
}

fn topic_plan(rec: &memory::Mem, event: &str) -> Option<SpeechPlan> {
    use lingua::english::say::Np;
    let m = &rec.msg;
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let concept = [Role::Theme, Role::Topic].into_iter().find_map(|r| {
        let (_, id) = roles.iter().find(|(x, _)| *x == r)?;
        match node(m, *id) {
            Some(Node::En(Ent::Desc { concept, of: None, .. })) => Some(*concept),
            _ => None,
        }
    })?;
    let thing = lingua::concepts::from_mcl(concept)?;
    let verb = lingua::concepts::from_mcl(legend::concept(event)?)?;
    let topic = if legend::entry(concept).class == legend::Class::Place { Np::The(thing) } else { Np::Bare(thing) };
    let say = Say::new(Act::Assert, verb)
        .agent(lingua::english::say::Np::Addressee)
        .patient(Np::Speaker)
        .thing(topic)
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
    Some(say.plan())
}

/// A place as it stands in a sentence: "the well", "Market Square".
fn place_said(a: &Ask, l: u32) -> Option<String> {
    a.g.sim.world().places.get(PlaceId(l).index()).map(|p| place_sentence(&p.name, p.kind))
}

/// The name of a place as it stands in a sentence: the well is "the well", another name with a leading "The" has it
/// small ("the Ember Plow"), and any other is as it is ("Market Square").
fn place_sentence(name: &str, kind: PlaceKind) -> String {
    match name.strip_prefix("The ") {
        Some(_) if kind == PlaceKind::Well => "the well".to_string(),
        Some(rest) => format!("the {rest}"),
        None => name.to_string(),
    }
}

/// The person a role of a record's message is.
fn person_of(m: &Message, r: Role) -> Option<PersonId> {
    match role_node(m, r) {
        Some(Node::En(Ent::Person(p))) => Some(PersonId(*p)),
        _ => None,
    }
}

/// The one person a name of the line is: the whole name, else the first word of it, when only one person bears it.
fn resolve_name(world: &world::World, name: &str) -> Option<PersonId> {
    let name = name.trim();
    let one = |found: Vec<PersonId>| (found.len() == 1).then(|| found[0]);
    one(world.people.iter().filter(|p| p.name.eq_ignore_ascii_case(name)).map(|p| p.id).collect()).or_else(|| {
        one(world.people.iter().filter(|p| p.name.split_whitespace().next().is_some_and(|f| f.eq_ignore_ascii_case(name))).map(|p| p.id).collect())
    })
}

/// What the asker owes the one asked, in coins: the town keeps no debt (a sale is paid whole on the spot, and the
/// ledger holds no credit), so nothing is.
fn owed(_a: &Ask) -> u32 {
    0
}

/// "Do I owe you anything?": from what is owed, said by these lines (the composer has no word for owing).
fn owe_said(coins: u32) -> String {
    if coins == 0 { "No, you don't owe me anything.".to_string() } else { format!("Yes, {}.", coins_said(coins)) }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    /// The specific question remembered by "What did I ask you?".
    pub question: Option<u64>,
    /// What the line rests on, when the answer says (`Unset`: the turn gives it).
    pub basis: crate::basis::Basis,
}

/// The days of the last seven the asker was seen at a place, the current day counted only for a sight that began
/// before the talk now going on.
fn days_seen(a: &Ask, l: u32) -> u32 {
    let today = a.now.day() as u32;
    let cue = Cue { kinds: vec![Kind::Sight], other: Some(a.asker), places: vec![PlaceId(l)], days: Some((today.saturating_sub(7), today)), ..Cue::default() };
    let since = a.since.map(when_of);
    let days: BTreeSet<u32> = a
        .memory
        .matching(a.me, &cue)
        .into_iter()
        .filter(|r| r.day < today || since.is_some_and(|s| (r.day, r.first) < (s.day, s.minute)))
        .map(|r| r.day)
        .collect();
    (days.len() as u32).min(7)
}

/// The days a habit of the asker's coming to a place stands for: the count of the summary that folded their sights there
/// (`Memory::consolidate`), up to the seven days asked about, while it is not stale; 0 when there is none.
fn habit_days(a: &Ask, l: u32) -> u32 {
    let today = a.now.day() as u32;
    let cue = Cue { kinds: vec![Kind::Summary], other: Some(a.asker), places: vec![PlaceId(l)], ..Cue::default() };
    let days = a.memory.matching(a.me, &cue).into_iter()
        .filter(|r| r.ev == memory::Ev::Saw && today.saturating_sub(r.day) <= 14)
        .map(|r| u32::from(r.n))
        .max();
    days.unwrap_or(0).min(7)
}

/// What a "who" is answered with: the names of the people the records name, newest first.
fn crowd(a: &Ask, w: &Want, kind: Crowd) -> (Recall, String) {
    let cue = cue_of(a, w);
    let world = a.g.sim.world();
    let (mut names, mut newest): (Vec<String>, Option<&memory::Mem>) = (Vec::new(), None);
    for r in a.memory.matching(a.me, &cue) {
        let Some(p) = person_of(&r.msg, if kind == Crowd::Bought { Role::Recipient } else { Role::Theme }) else { continue };
        if p == a.me || (p == a.asker && kind != Crowd::Bought) {
            continue;
        }
        let name = if p == a.asker { "you".to_string() } else { world.people.get(p.index()).map(|q| q.name.clone()).unwrap_or_default() };
        if name.is_empty() || names.contains(&name) {
            continue;
        }
        names.push(name);
        newest = newest.or(Some(r));
    }
    let best = a.memory.recall(a.me, &cue, when_of(a.now), &profile_of(a));
    let word = match (&best.mem, best.miss, names.is_empty()) {
        (Some(_), 0, false) => memory::recall_word(best.confidence, best.found),
        _ => Recall::No,
    };
    let now = when_of(a.now);
    let when = newest.map_or(String::new(), |r| lead::when_said(now.day, now.minute, r.day, r.first, r.clarity).to_string());
    (word, lead::recalled_who(word, &names, &when))
}

/// The line for the last question of this asker when the record names no thing: the question said back, else none (the
/// caller's own "I do not know.").
fn question_line(r: &memory::Mem, word: Recall) -> Option<(Recall, String, Option<u64>)> {
    let said = question_said(&r.msg)?;
    let text = if word == Recall::Think { format!("I think {}", lower(&said)) } else { said };
    Some((word, text, Some(r.fp)))
}

/// What a question about one happening is answered with: how sure, and the line.
fn single(a: &Ask, w: &Want, fact: &mut Option<SpeechPlan>) -> Option<(Recall, String, Option<u64>)> {
    let f = recall(a, w);
    if matches!(w.shape, Shape::Encounter(_)) && f.mem.is_none() {
        // Acquaintance may still be known, but cannot date a meeting.
        w.time?;
        return Some((Recall::Nothing, lead::recalled(Recall::Nothing, "", None), None));
    }
    let now = when_of(a.now);
    let when = f.mem.as_ref().map(|r| lead::when_said(now.day, now.minute, r.day, r.first, r.clarity));
    let coins = f.mem.as_ref().map_or(0, |r| memory::amounts(&r.msg).1);
    let text = match (w.assert, w.wants, &f.mem) {
        (true, _, _) => lead::confirmed(f.word).to_string(),
        (_, Wants::Whether, rec) => {
            let event = match (rec, w.shape, f.word) {
                (Some(r), Shape::Trade, Recall::Sure | Recall::Think) => {
                    if w.event == "Pay" { Some(payment_plan(w.by_me, coins)) }
                    else { remembered_event(a, &r.msg, r.day) }
                }
                _ => None,
            };
            let detail = event.as_ref().and_then(worded).or_else(|| {
                if event.is_none() || w.event != "Pay" { return None; }
                let who = if w.by_me { "You paid me" } else { "I paid you" };
                Some(format!("{who} {}.", coins_said(coins)))
            });
            if detail.is_some() { *fact = event; }
            lead::recalled(f.word, when.unwrap_or(""), detail.as_deref())
        }
        (_, Wants::When, _) => lead::recalled_when(f.word, when.unwrap_or("")),
        (_, Wants::Where, rec) => {
            let said = rec.as_ref().and_then(|r| memory::place_of(&r.msg)).and_then(|l| place_said(a, l));
            match said {
                Some(place) => lead::recalled_where(f.word, &place, when.unwrap_or("")),
                None => lead::recalled_when(f.word, when.unwrap_or("")),
            }
        }
        (_, Wants::How, _) => {
            if w.event == "Pay" && matches!(f.word, Recall::Sure | Recall::Think) {
                *fact = Some(payment_plan(w.by_me, coins));
            }
            how_much(f.word, coins)
        }
        (_, Wants::What, Some(r)) if matches!(f.word, Recall::Sure | Recall::Think) => {
            let age_question = asked_about_listener_age(
                Pair { me: a.me, asker: a.asker, resolve: &|name| resolve_name(a.g.sim.world(), name) },
                &r.msg,
            );
            let (plan, said) = if age_question {
                (None, "You asked me how old I am.".to_string())
            } else {
                let plan = if w.shape == Shape::Trade {
                    match w.event {
                        "Buy" => remembered_event(a, &as_purchase(&r.msg)?, r.day)?,
                        _ => remembered_event(a, &r.msg, r.day)?,
                    }
                } else {
                    match topic_plan(r, w.event) {
                        Some(plan) => plan,
                        None if w.event == "Ask" => return question_line(r, f.word),
                        None => return None,
                    }
                };
                (Some(plan.clone()), worded(&plan)?)
            };
            *fact = plan;
            if f.word == Recall::Think { format!("I think {}", lower(&said)) } else { said }
        }
        (_, Wants::What, None) if w.shape == Shape::Line && w.event == "Ask" => "You have not asked me anything yet.".to_string(),
        (_, Wants::What, _) => lead::recalled_when(Recall::No, ""),
        (_, Wants::Who, _) => lead::recalled_who(Recall::No, &[], ""),
    };
    let question = match (&f.mem, w.shape, w.event, w.wants, f.word) {
        (Some(r), Shape::Line, "Ask", Wants::What | Wants::Whether | Wants::When, Recall::Sure | Recall::Think) => Some(r.fp),
        _ => None,
    };
    Some((f.word, text, question))
}

/// The reason of a decision as the composer says it, from the point of view of the one who decided ("I do not know you.").
fn reason_said(a: &Ask, why: &Message) -> Option<String> {
    let plan = remembered_event(a, why, a.now.day() as u32)?;
    worded(&plan)
}

/// "Because " and the reason, its first letter small unless it begins with "I" or a name.
fn because_said(reason: &str, why: &Message) -> String {
    let keeps = reason.starts_with("I ") || reason.starts_with("I'") || why.names.iter().any(|n| reason.starts_with(n.as_str()));
    if keeps { format!("Because {reason}") } else { format!("Because {}", lower(reason)) }
}

/// "Why did you refuse?", "Why won't you tell me?", "Why did you say that?", "Why?": the reason of the last decision this
/// resident made toward the asker in this talk, said from the record; with none held, "Why what?" (docs/lingua.md#contracts-of-reading).
/// A line that is not such a question gives none, and neither does a decision whose reason the composer cannot say.
fn why_answer(a: &Ask, m: &Message) -> Option<(SpeechPlan, Line)> {
    if m.act != MAct::AskWh {
        return None;
    }
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let has = |role: Role, is: &dyn Fn(&Ent) -> bool| roles.iter().any(|(r, id)| *r == role && matches!(node(m, *id), Some(Node::En(e)) if is(e)));
    let by_me = has(Role::Agent, &|e| *e == Ent::Addressee || *e == Ent::Person(a.me.0));
    if !by_me || !has(Role::Cause, &|e| *e == Ent::Asked) || !matches!(legend::name_of(*concept), "Refuse" | "Tell" | "Say") {
        return None;
    }
    let since = a.since.map(when_of);
    let cue = Cue { kinds: vec![Kind::Decision], other: Some(a.asker), ..Cue::default() };
    let last = a.memory.matching(a.me, &cue).into_iter().find(|r| since.is_none_or(|s| (r.day, r.last) >= (s.day, s.minute)));
    let reg = a.reg;
    Some(match last {
        Some(r) => {
            let why = r.why.as_ref()?;
            let reason = reason_said(a, why)?;
            let plan = Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said();
            (plan, Line { text: because_said(&reason, why), question: None, basis: crate::basis::Basis::Mem(r.fp) })
        }
        None => {
            let plan = Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said();
            (plan, Line { text: "Why what?".to_string(), question: None, basis: crate::basis::Basis::Formula })
        }
    })
}

/// Resolve the memory once for the act, the words and the record they refer to.
pub fn answer(a: &Ask, m: &Message) -> Option<(SpeechPlan, Line)> {
    if a.basis {
        if let Some(found) = why_answer(a, m) {
            return Some(found);
        }
    }
    let world = a.g.sim.world();
    let mut w = query(world, a.me, a.asker, m)?;
    if w.shape == Shape::Trade {
        // A resolved “it” names a stack. Trade memory retains its kind,
        // never the physical stack id. A missing stack cannot match all.
        if let Some(Node::En(Ent::Thing(id))) = role_node(m, Role::Theme) {
            let kind = a.g.living?.things.get(world::things::ThingId(*id))?.kind;
            w.mentions.push(crate::reply::concept_of(kind)?.mcl());
        }
    }
    let reg = a.reg;
    let yes_no = matches!(m.act, MAct::AskIf | MAct::Assert);
    let mut fact = None;
    let (word, text, question) = match w.shape {
        Shape::Owe => {
            let owed = owed(a);
            let plan = if owed == 0 { Say::bare(Act::Refuse).register(reg).said() } else { Say::bare(Act::Accept).certainty(Certainty::Sure).register(reg).said() };
            return Some((plan, Line { text: owe_said(owed), question: None, basis: Default::default() }));
        }
        Shape::Often(l) => {
            let days = days_seen(a, l).max(habit_days(a, l));
            let text = lead::often_said(m.act == MAct::AskIf, days, 7);
            let plan = match (m.act, days) {
                (MAct::AskIf, 0 | 1) => Say::bare(Act::Refuse).register(reg).said(),
                (MAct::AskIf, _) => Say::bare(Act::Accept).certainty(Certainty::Sure).register(reg).said(),
                _ => Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said(),
            };
            return Some((plan, Line { text, question: None, basis: Default::default() }));
        }
        Shape::Crowd(kind) => {
            let (word, text) = crowd(a, &w, kind);
            (word, text, None)
        }
        Shape::SeenBy => (Recall::Nothing, lead::confirmed(Recall::Nothing).to_string(), None),
        _ => single(a, &w, &mut fact)?,
    };
    let certainty = match word {
        Recall::Sure => Certainty::Sure,
        Recall::Think => Certainty::Think,
        Recall::Unsure => Certainty::Guess,
        Recall::No => Certainty::Sure,
        Recall::Nothing => Certainty::DontKnow,
    };
    let plan = if let Some(mut remembered) = fact {
        remembered.certainty = certainty;
        remembered.register = reg;
        // A yes to a past question is still a yes. Only the fact actually
        // stated as its detail belongs to the reply. No new deed is planned.
        if w.wants == Wants::Whether {
            remembered.utt.act = Act::Accept;
        }
        if let Some(m) = remembered.utt.content.as_mut().and_then(|c| c.frame.as_mut()).and_then(|f| f.message.as_mut()) {
            if w.wants == Wants::Whether { m.act = MAct::Accept; }
            m.certainty = if word == Recall::Think { lingua::mcl::Certainty::Think } else { lingua::mcl::Certainty::Sure };
            debug_assert!(m.validate().is_ok());
        }
        remembered
    } else {
        match (yes_no, word) {
            (true, Recall::No) => Say::bare(Act::Refuse).register(reg).said(),
            (_, Recall::No | Recall::Nothing) => Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said(),
            (true, _) => Say::bare(Act::Accept).certainty(certainty).register(reg).said(),
            _ => Say::bare(Act::Assert).certainty(certainty).register(reg).said(),
        }
    };
    let negative = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative);
    let text = if negative && word == Recall::No && w.shape == Shape::Trade {
        lead::no_event(w.event, w.by_me, w.mentions.is_empty())
    } else { text };
    // A line said back from a record rests on that record.
    let basis = match question {
        Some(fp) if a.basis => crate::basis::Basis::Mem(fp),
        _ => Default::default(),
    };
    Some((plan, Line { text, question, basis }))
}

fn lower(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map(|c| c.to_lowercase().chain(cs).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_recall_uses_the_listener_relation_not_any_year_mention() {
        let pair = Pair { me: PersonId(1), asker: PersonId(2), resolve: &|_| None };
        let addressee = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
        ).unwrap();
        let resolved = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En P1 | n2 En D Year | n3 En asked",
        ).unwrap();
        let other_person = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En P2 | n2 En D Year | n3 En asked",
        ).unwrap();
        let stated_years = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 Nu 2",
        ).unwrap();
        let another_year = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Year",
        ).unwrap();
        let mut past = addressee.clone();
        let mut negative = addressee.clone();
        let mut current = addressee.clone();
        if let Some(Node::Ev { attrs, .. }) = past.nodes.first_mut() {
            attrs.tense = Some((lingua::mcl::Tense::Past, None));
        }
        if let Some(Node::Ev { attrs, .. }) = negative.nodes.first_mut() {
            attrs.negative = true;
        }
        if let Some(Node::Ev { attrs, .. }) = current.nodes.first_mut() {
            attrs.tense = Some((lingua::mcl::Tense::Now, None));
        }
        let mut with_time = addressee.clone();
        let yesterday = NodeId(with_time.nodes.len() as u8);
        with_time.nodes.push(Node::En(Ent::Desc {
            concept: legend::concept("Yesterday").unwrap(),
            count: None,
            qualities: Vec::new(),
            of: None,
            given: true,
        }));
        if let Some(Node::Ev { roles, .. }) = with_time.nodes.first_mut() {
            roles.push((Role::Time, yesterday));
        }
        let mut wrong_addressee = addressee.clone();
        wrong_addressee.addressee = Ent::Person(2);

        assert!(asked_about_listener_age(pair, &addressee));
        assert!(asked_about_listener_age(pair, &current));
        assert!(asked_about_listener_age(pair, &resolved));
        assert!(!asked_about_listener_age(pair, &other_person));
        assert!(!asked_about_listener_age(pair, &stated_years));
        assert!(!asked_about_listener_age(pair, &past));
        assert!(!asked_about_listener_age(pair, &negative));
        assert!(!asked_about_listener_age(pair, &with_time));
        assert!(!asked_about_listener_age(pair, &wrong_addressee));
        assert!(!age_question(&another_year));
    }

    #[test]
    fn repeating_an_age_question_keeps_the_memory_certainty() {
        let mut msg = Message::parse(
            "mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
        ).unwrap();
        msg.speaker = Ent::Person(2);
        msg.addressee = Ent::Person(1);
        let rec = memory::Mem {
            kind: Kind::Move,
            fp: 1,
            day: 0,
            first: 0,
            last: 0,
            n: 1,
            strength: 255,
            clarity: 100,
            ev: memory::Ev::Heard,
            from: Some(PersonId(2)),
            msg,
            why: None,
        };

        assert_eq!(repeat_question(&rec, Certainty::Sure).as_deref(), Some("You asked me how old I am."));
        assert_eq!(repeat_question(&rec, Certainty::Think).as_deref(), Some("I think you asked me how old I am."));
    }

    #[test]
    fn a_question_that_names_no_thing_is_said_back() {
        let rec = |text: &str| memory::Mem {
            kind: Kind::Move, fp: 1, day: 0, first: 0, last: 0, n: 1, strength: 255, clarity: 100, ev: memory::Ev::Heard,
            from: Some(PersonId(2)), msg: Message::parse(text).unwrap(), why: None,
        };
        let what_do = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked");
        assert_eq!(repeat_question(&what_do, Certainty::Sure).as_deref(), Some("You asked me what I do."));
        assert_eq!(repeat_question(&what_do, Certainty::Think).as_deref(), Some("I think you asked me what I do."));
        let where_be = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Go agent:n1 goal:n2 | n1 En addressee | n2 En asked");
        assert_eq!(repeat_question(&where_be, Certainty::Sure).as_deref(), Some("You asked me where I go."));
        // A question about a thing is still said by the topic, and one this cannot say is left alone.
        let thing = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En asked | n2 En D Bread | n3 En D Today");
        assert!(question_said(&thing.msg).is_none());
    }

    /// The messages the reader makes of the lines of the packet (docs/lingua.md), as spelled.
    const LINES: [(&str, bool); 35] = [
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En unknown", false),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En addressee", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Thing | n3 En D Yesterday", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En unknown | n3 En addressee", false),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En unknown | n3 En addressee", false),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En speaker | n3 En D Today", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En speaker | n3 En asked", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 place:n3 t:past | n1 En addressee | n2 En speaker | n3 En asked", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En name:0 | n3 En D Today | names Alta", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En name:0 | n2 En asked | n3 En D Morning x1 given | names Alta", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En asked | n2 En D Market given | n3 En D Morning x1 given", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En asked | n2 En D Bread | n3 En D Today", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En asked | n3 En addressee", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Bread | n3 En asked", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En unknown | n3 En asked", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En addressee | n3 En unknown", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Owe agent:n1 patient:n2 | n1 En speaker | n2 En addressee", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L3 | n3 En D Yesterday", true),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 a:hab | n1 En speaker | n2 En L3 | n3 En asked", true),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 | n1 En speaker | n2 En L3 | n3 En D Often", true),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En addressee | n2 En D Bread | n3 En speaker | n4 En D Yesterday", true),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 place:n3 time:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Well given | n4 En D Morning x1 given", true),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday", true),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L3 | n3 En D Yesterday", true),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Bread x2 | n3 En addressee", true),
        // Not the memory's: who is known, what was said (no event), a statement of another event, a person seen by a third.
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En asked", false),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 En asked", false),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread | n2 Nu 2c", false),
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Apple", false),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En addressee", false),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En asked", false),
        ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 | n1 En addressee | n2 En L3 | n3 En D Often", false),
        ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:past | n1 En asked | n2 En D Market given", false),
    ];

    #[test]
    fn the_questions_and_statements_of_the_past_are_the_memorys_and_the_rest_is_not() {
        for (text, memory) in LINES {
            let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
            let pair = Pair { me: PersonId(1), asker: PersonId(2), resolve: &|_| Some(PersonId(3)) };
            assert_eq!(want(pair, &m).is_some(), memory, "{text}");
        }
    }

    #[test]
    fn a_place_stands_in_a_sentence_and_coins_and_debts_are_said_whole() {
        assert_eq!(place_sentence("The Well", PlaceKind::Well), "the well");
        assert_eq!(place_sentence("The Ember Plow", PlaceKind::Tavern), "the Ember Plow");
        assert_eq!(place_sentence("Market Square", PlaceKind::Square), "Market Square");
        assert_eq!(coins_said(1), "1 coin");
        assert_eq!(coins_said(2), "2 coins");
        assert_eq!(owe_said(0), "No, you don't owe me anything.");
        assert_eq!(owe_said(3), "Yes, 3 coins.");
        assert_eq!(how_much(Recall::Sure, 2), "2 coins.");
        assert_eq!(how_much(Recall::Think, 1), "I think it was 1 coin.");
        assert_eq!(how_much(Recall::No, 0), "I don't remember.");
    }

    #[test]
    fn a_sale_seen_from_the_buyer_is_a_purchase_with_no_seller() {
        let sale = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En P3 | n2 En D Bread x1 | n3 En P5 | n4 Nu 2c").unwrap();
        let buy = as_purchase(&sale).unwrap();
        let text = buy.spell();
        assert!(text.contains("Ev Buy agent:") && !text.contains("P3") && text.contains("P5") && text.contains("Nu 2c"), "{text}");
        assert!(buy.validate().is_ok(), "{text}");
    }
}
