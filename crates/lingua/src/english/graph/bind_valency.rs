//! The roles the valency of a verb gives to the phrases of its clause (docs/lingua.md 22.25): the patterns of the verb, the ways to give
//! their complements to the phrases, and the roles of the phrases beside a pattern. The phrases are read in bind_clause.rs.

use super::clause::{Asks, Bound, Item, Shape};
use crate::english::analyze::{generic_reading, Generic};
use crate::english::{attach, families};
use crate::english::frames::{self, Comp};
use crate::english::graph::classes;
use crate::english::graph::tables::kind_of;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Concept, Ent, Node, NodeId, Role};

/// The prepositions that put what is done at a place: those of a phrase at the edge of a clause (languages/en/function).
pub(super) const PLACING: [&str; 14] = word_list!(EDGE_PREPS_PLACE);

/// The class of what a node stands for; none for a pronoun of the talk.
pub(super) fn class_of(node: &Node) -> Option<Class> {
    match node {
        Node::En(Ent::Name(_)) => Some(Class::Person),
        Node::En(Ent::Entry(_)) => Some(Class::Thing),
        Node::En(Ent::Desc { concept, .. }) => legend::get(*concept).map(|e| e.class),
        _ => None,
    }
}

/// Whether it may be one who gives, hears and is spoken to: a person, one of a trade, a pronoun of the talk.
pub(super) fn someone(node: &Node) -> bool {
    !matches!(node, Node::Nu { .. }) && matches!(class_of(node), None | Some(Class::Person | Class::Trade))
}

const FOR: [&str; 1] = word_list!(ADJUNCT_FOR);

/// The complements of a pattern with their roles, and the event it means where that is not the verb's own.
pub(super) type Frame = (Vec<Comp>, Vec<Role>, Option<Concept>);

/// The patterns of a verb; for one the valency does not list, those the signature of its event has a place for.
pub(super) fn patterns(known: Option<&frames::Valency>, concept: Concept) -> Vec<Frame> {
    if let Some(v) = known {
        return v.patterns.iter().map(|p| (p.comps.to_vec(), p.roles.to_vec(), p.concept.and_then(legend::concept))).collect();
    }
    let sig = legend::signature(concept);
    let has = |r: &Role| sig.may.contains(r) || sig.needs.iter().any(|n| n.contains(r));
    let first = |roles: &[Role]| roles.iter().copied().find(has);
    [(Comp::Np, first(&[Role::Theme, Role::Patient])), (Comp::PpAbout, first(&[Role::Topic])), (Comp::PpFrom, first(&[Role::Source])), (Comp::PpTo, first(&[Role::Goal, Role::Recipient]))]
        .into_iter()
        .filter_map(|(comp, role)| Some((vec![comp], vec![role?], None)))
        .collect()
}

/// The preposition of a complement that is a phrase with one.
fn prep_of(comp: Comp) -> Option<&'static str> {
    Some(match comp {
        Comp::PpTo => "to",
        Comp::PpFor => "for",
        Comp::PpAbout => "about",
        Comp::PpFrom => "from",
        Comp::PpWith => "with",
        Comp::PpAgainst => "against",
        Comp::PpAlongside => "alongside",
        Comp::PpAt => "at",
        Comp::PpIn => "in",
        Comp::PpOn => "on",
        Comp::PpOver => "over",
        Comp::PpOf => "of",
        Comp::PpAfter => "after",
        Comp::PpLike => "like",
        _ => return None,
    })
}

/// Whether what a phrase stands for can fill the role.
fn fits(role: Role, item: &Item) -> bool {
    let sum = matches!(item.held, Node::Nu { .. });
    let class = item.class();
    let time = class == Some(Class::Time);
    let person = item.someone() || class == Some(Class::Animal);
    let group = item.shape == Shape::Group;
    match item.asks {
        Some(Asks::Person) if group => return matches!(role, Role::Recipient | Role::Patient | Role::Theme | Role::Topic),
        Some(Asks::Thing) if group => return !matches!(role, Role::Recipient | Role::Goal | Role::Source | Role::Place | Role::Time),
        Some(_) => return !matches!(role, Role::Time),
        None => {}
    }
    match role {
        Role::Amount => sum,
        Role::Time | Role::Until => time,
        Role::Recipient | Role::Beneficiary | Role::Side => person,
        Role::Place | Role::Goal | Role::Source => !sum && !time,
        // "about the winter" is what is talked of; "for a week" and "in the evening" are when
        Role::Topic => group || !time || item.shape == Shape::Prep("about".to_string()),
        _ => group || !time && !sum,
    }
}

/// Every way to give the complements of a pattern to the phrases, from the complement `at` on: noun groups in their order (what is
/// asked stands where one is missing), the others wherever they are.
fn fill(frame: &Frame, at: usize, items: &[Item], done: &mut Vec<Option<Role>>, used: &mut Vec<bool>, out: &mut Vec<Vec<Option<Role>>>) {
    let (Some(&comp), Some(&role)) = (frame.0.get(at), frame.1.get(at)) else {
        if at >= frame.0.len() {
            out.push(done.clone());
        }
        return;
    };
    let earlier = |i: usize| items[i].asks.is_none() && items[..i].iter().zip(used.iter()).any(|(o, u)| !u && o.shape == Shape::Group && o.asks.is_none() && o.class() != Some(Class::Time));
    let takes: Vec<usize> = (0..items.len())
        .filter(|&i| !used[i])
        .filter(|&i| match (&items[i].shape, comp) {
            // "Did you sell it?": a lone "it" is never the one a thing is given to
            (Shape::Group, Comp::Np2) if items[i].thing && role == Role::Recipient => false,
            (Shape::Group, Comp::Np | Comp::Np2) => fits(role, &items[i]) && !earlier(i),
            (Shape::Prep(p), _) => !items[i].barred && prep_of(comp) == Some(p.as_str()) && fits(role, &items[i]),
            (Shape::Quality, Comp::Adj) => true,
            (Shape::Adverb(a), Comp::Particle(p)) => a == p,
            (Shape::Told(told), _) => *told == comp,
            _ => false,
        })
        .collect();
    for i in takes {
        used[i] = true;
        // a particle says no thing: its role is the one of the object it goes with, or what the event leaves unsaid
        done[i] = (!matches!(comp, Comp::Particle(_))).then_some(role);
        fill(frame, at + 1, items, done, used, out);
        done[i] = None;
        used[i] = false;
    }
}

/// The phrases with "out of" as the verb has it: two words of its own ("run out of bread"), or the preposition that says from where.
fn parted(items: &[Item], patterns: &[Frame]) -> Vec<Item> {
    let own = |item: &Item| item.class() != Some(Class::Place) && patterns.iter().any(|(comps, ..)| comps.windows(2).any(|two| matches!(two, [Comp::Particle("out"), Comp::PpOf])));
    let mut out = Vec::with_capacity(items.len() + 1);
    for item in items {
        let mut item = item.clone();
        if item.shape == Shape::Prep(super::things::OUT_OF.to_string()) {
            if own(&item) {
                out.push(Item { shape: Shape::Adverb("out".to_string()), ..item.clone() });
            }
            item.shape = Shape::Prep(if own(&item) { "of" } else { "from" }.to_string());
        }
        out.push(item);
    }
    out
}

/// The ways to bind the phrases under an event, the likeliest first: a phrase of time is one before it is a thing, then the pattern
/// that takes the most phrases, then the order of the patterns in the file.
pub(super) fn ways(patterns: &[Frame], items: &[Item], family: Option<families::ViewId>, concept: Concept, out: &mut Vec<Bound>) {
    let mut items = parted(items, patterns);
    items.iter_mut().for_each(|item| item.barred = barred(item, family));
    let items = &items[..];
    let mut found: Vec<((usize, usize, usize), Concept, Vec<(Role, NodeId)>)> = Vec::new();
    let nothing: Frame = (Vec::new(), Vec::new(), None);
    // "Did you tell him?": either object of a verb of two may stand alone
    let alone = patterns.iter().filter(|(c, ..)| matches!(c.as_slice(), [Comp::Np, Comp::Np2])).flat_map(|(_, r, own)| r.iter().map(move |r| (vec![Comp::Np2], vec![*r], *own)));
    let all: Vec<Frame> = patterns.iter().cloned().chain(alone).chain([nothing]).collect();
    for (rank, frame) in all.iter().enumerate() {
        let mut ways = Vec::new();
        fill(frame, 0, items, &mut vec![None; items.len()], &mut vec![false; items.len()], &mut ways);
        // "give up", "look for": the pattern's own event
        let concept = frame.2.unwrap_or(concept);
        for way in ways {
            // "Ask the smith.": of the two things such a verb takes, a lone person is the one it is said or given to
            let person = |(item, role): (&Item, &Option<Role>)| {
                role.is_some_and(|r| r != Role::Recipient) && item.asks.is_none() && !item.thing && item.someone()
            };
            if (patterns.len()..all.len() - 1).contains(&rank) && items.iter().zip(&way).any(person) {
                continue;
            }
            // "Give me": the one spoken to or of here is never the thing given
            let talker = |(item, role): (&Item, &Option<Role>)| *role == Some(Role::Theme) && matches!(item.held, Node::En(Ent::Speaker | Ent::Addressee));
            // "What brings you here?": but where a goal is said, one may be brought there
            let brought = items.iter().any(|i| i.shape == Shape::There || i.shape == Shape::Prep("to".to_string()) && !i.someone());
            if frame.0.len() == 1 && !brought && all[patterns.len()..].iter().any(|(_, r, _)| r.contains(&Role::Recipient)) && items.iter().zip(&way).any(talker) {
                continue;
            }
            // "Don't forget me.": where the event may have either, a person alone is one it is done to
            let may = legend::signature(concept).may;
            let done_to = |item: &Item| frame.0[..] == [Comp::Np] && [Role::Theme, Role::Patient].iter().all(|r| may.contains(r)) && item.asks.is_none() && !item.thing && item.someone();
            let particle = |item: &Item| matches!(&item.shape, Shape::Adverb(a) if frame.0.iter().any(|c| matches!(c, Comp::Particle(p) if p == a)));
            let times = items.iter().zip(&way).filter(|(i, r)| r.is_some_and(|r| r != Role::Time) && i.class() == Some(Class::Time)).count();
            let left = items.len() - frame.0.len();
            let sig = legend::signature(concept);
            let carries = |r: Role| sig.may.contains(&r) || sig.needs.iter().any(|n| n.contains(&r));
            let mut options: Vec<Vec<(Role, NodeId)>> = vec![Vec::new()];
            for (item, role) in items.iter().zip(&way) {
                let roles = match role {
                    // "What do you love?" asks for no one: the thing, where the event has a place for one
                    Some(Role::Patient) if item.asks == Some(Asks::Thing) && legend::signature(concept).needs.iter().any(|n| n.contains(&Role::Theme)) => vec![Role::Theme],
                    Some(Role::Theme) if done_to(item) => vec![Role::Patient],
                    // the other party of a deed that has no hearer is the one it is done with or to
                    Some(Role::Recipient) if !carries(Role::Recipient) && carries(Role::Patient) => vec![Role::Patient],
                    Some(role) => vec![*role],
                    None if particle(item) || unsaid(item, patterns) => continue,
                    None => aside(item, patterns, family, concept),
                };
                options = roles.iter().flat_map(|r| options.iter().map(|o| o.iter().copied().chain([(*r, item.node)]).collect())).collect();
            }
            found.extend(options.into_iter().map(|roles| ((times, left, rank), concept, roles)));
        }
    }
    found.sort_by_key(|(score, ..)| *score);
    out.extend(found.into_iter().map(|(_, concept, roles)| Bound { concept, roles, nodes: Vec::new(), class: None, purpose: None, small: false, which: None, at: None }));
}

/// The kind of what the phrase stands for, as the table of families names it.
fn kind(item: &Item) -> Option<families::Kind> {
    match (item.asks, &item.held) {
        (Some(Asks::Person), _) => Some(families::Kind::Person),
        (Some(_), _) => Some(families::Kind::Goods),
        (None, Node::Nu { coins: true, .. }) => Some(families::Kind::Money),
        (None, _) if item.site => Some(families::Kind::Place),
        (None, held) => kind_of(held).or((!item.thing && someone(held)).then_some(families::Kind::Person)),
    }
}

/// Whether the table of families leaves the phrase no role of the verb: the preposition takes another kind of thing with this event ("buy
/// from the inn": one buys from a person), or may mean one of two ("fight with him": against him, or at his side).
fn barred(item: &Item, family: Option<families::ViewId>) -> bool {
    use families::Kind::{Animal, Being, Goods, Money, Person, Place};
    let (Shape::Prep(p), Some(view), Some(kind), None) = (&item.shape, family, kind(item), item.asks) else { return false };
    // whom a thing is made for is asked of the event (`aside`)
    if matches!(p.as_str(), "about" | "for") {
        return false;
    }
    let table = attach::table();
    let takes = |k| table.role_of(view, p, k).is_some();
    // a person the valency of the verb lists with the preposition stands ("argue with her"), unless it may mean two things
    !takes(kind) && (attach::open_ways(view, p, kind).is_some() || kind != Person && [Person, Animal, Being, Goods, Money, Place].into_iter().any(takes))
}

/// The role of the pattern that is a phrase with this preposition alone.
fn lone(item: &Item, prep: &str, patterns: &[Frame]) -> Option<Role> {
    patterns.iter().find_map(|(comps, roles, _)| match (comps.as_slice(), roles.as_slice()) {
        ([comp], [role]) if prep_of(*comp) == Some(prep) && fits(*role, item) => Some(*role),
        _ => None,
    })
}

/// Whether a phrase the clause has no role for leaves what is claimed as it is: an adverb that no pattern of the verb takes
/// as its particle and that neither limits nor denies ("I work hard", "Do you sing often enough?").
fn unsaid(item: &Item, patterns: &[Frame]) -> bool {
    // "stay like this": how, by what one points at
    if item.shape == Shape::Prep("like".to_string()) && item.held == Node::En(Ent::Unknown) {
        return true;
    }
    let Shape::Adverb(a) = &item.shape else { return false };
    let particle = patterns.iter().any(|(comps, ..)| comps.iter().any(|c| matches!(c, Comp::Particle(p) if p == a)));
    let turns = |r: &classes::Row| r.word == a.as_str() && (r.class == "PREP" || r.feats.iter().any(|f| matches!(*f, "limits" | "none")));
    !particle && !frames::is_particle(a) && !classes::rows().iter().any(turns)
}

/// Whether the group names one of a kind with a quality ("a dry week"), and not one that is known.
fn of_a_kind(held: &Node) -> bool {
    matches!(held, Node::En(Ent::Desc { count: None, qualities, given: false, .. }) if !qualities.is_empty())
}

/// The roles a phrase beside the pattern may fill: what the verb gives a phrase with its preposition alone ("talk to him" and "talk
/// about it" make "talk to him about it"), what the family of the verb says of the preposition, else a place, a time or a duration,
/// which any event has. None for any other phrase.
fn aside(item: &Item, patterns: &[Frame], family: Option<families::ViewId>, concept: Concept) -> Vec<Role> {
    let goal = legend::signature(concept).needs.iter().any(|n| n.contains(&Role::Goal));
    let sig = legend::signature(concept);
    // a motion that may leave its goal unsaid ("I walk a lot.") has a place for one, and none for a thing done to
    let moves = goal || sig.may.contains(&Role::Goal) && !sig.needs.iter().chain([&sig.may]).any(|n| n.contains(&Role::Theme) || n.contains(&Role::Patient));
    let time = item.class() == Some(Class::Time);
    match &item.shape {
        // "Where are you going?" asks the goal of a motion, "Where did you come?" and "Where do you sleep?" the place
        Shape::Asked([Role::Goal, rest @ ..]) if !rest.is_empty() && (!goal || legend::name_of(concept) == "Come") => vec![Role::Place, Role::Goal],
        Shape::Asked(roles) => roles.to_vec(),
        Shape::When => vec![Role::Time],
        // "Is it going to be a dry week?": a time of some kind is what it is, no time at which it is
        Shape::Group if time && legend::name_of(concept) == "Be" && of_a_kind(&item.held) => vec![Role::Quality],
        Shape::Group if time && item.asks.is_none() => vec![Role::Time],
        // "Go home.", "Do you walk the square?": the place a motion is through or to
        Shape::Group if moves && item.asks.is_none() && class_of(&item.held) == Some(Class::Place) => vec![Role::Goal],
        Shape::There if goal => vec![Role::Goal],
        Shape::There => vec![Role::Place],
        // "He stole bread from the shop.": where it was done, for the one it was taken from is a person
        Shape::Prep(p) if item.barred => {
            let place = item.class() == Some(Class::Place) && (p == "from" || PLACING.contains(&p.as_str()));
            if place { vec![Role::Place] } else { Vec::new() }
        }
        // "walk from here to the mill": a motion begins where it is from
        Shape::Prep(p) if moves && p == "from" && !time && legend::signature(concept).may.contains(&Role::Source) => vec![Role::Source],
        Shape::Prep(p) if lone(item, p, patterns).is_some() => lone(item, p, patterns).into_iter().collect(),
        Shape::Prep(p) if time => match p.as_str() {
            "at" | "in" | "on" | "for" | "since" => vec![Role::Time],
            "until" => vec![Role::Until],
            _ => Vec::new(),
        },
        Shape::Prep(p) => {
            // "What is near the well?": nearness is what the line says, not where a thing is
            if p == "near" && legend::name_of(concept) == "Be" {
                return Vec::new();
            }
            // "with her", "with a knife", "for him", "for the winter", "because of the boar": roles of any deed
            let person = match item.asks {
                Some(Asks::Person) => true,
                Some(_) => false,
                None => (!item.thing && item.someone()) || item.class() == Some(Class::Animal),
            };
            if super::things::COMPANY.contains(&p.as_str()) {
                return vec![if person { Role::Side } else { Role::Instrument }];
            }
            if FOR.contains(&p.as_str()) && !matches!(item.held, Node::Nu { .. }) {
                return vec![if person { Role::Beneficiary } else { Role::Purpose }];
            }
            if p == "because of" {
                return vec![Role::Cause];
            }
            let kind = kind(item);
            match generic_reading(attach::table(), family, p, kind) {
                // what is said about a thing is said to nobody
                Generic::Role(role) if p == "about" && role != Role::Topic => return Vec::new(),
                Generic::Role(role) => return vec![role],
                // a role the event cannot carry is not made a place
                Generic::Unsupported => return Vec::new(),
                Generic::Place => {}
            }
            // "What are you working on?" asks for no place, as "where" does, but for what the deed is done to
            if item.asks == Some(Asks::Thing) && PLACING.contains(&p.as_str()) && (sig.may.contains(&Role::Theme) || sig.needs.iter().any(|n| n.contains(&Role::Theme))) {
                return vec![Role::Theme];
            }
            let place = item.asks.is_none() && !matches!(item.class(), Some(c) if !matches!(c, Class::Place | Class::Thing | Class::Person | Class::Trade));
            match p.as_str() {
                "into" if place => vec![Role::Goal],
                p if place && !matches!(item.held, Node::Nu { .. }) && PLACING.contains(&p) => vec![Role::Place],
                _ => Vec::new(),
            }
        }
        // "The inn is warm.": after "be" the adjective or the noun group is the predicate
        Shape::Quality if legend::name_of(concept) == "Be" => vec![Role::Quality],
        Shape::Group if legend::name_of(concept) == "Be" && item.asks.is_none() && !matches!(item.held, Node::Nu { .. }) => vec![Role::Quality],
        Shape::Group | Shape::Quality | Shape::Whose | Shape::Adverb(_) | Shape::Told(_) => Vec::new(),
    }
}
