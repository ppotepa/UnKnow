//! What a question points at: place kinds, trades and the target of a question.

use super::*;

pub(super) fn kinds_of(c: Concept) -> Option<Vec<PlaceKind>> {
    if c == Concept::Home {
        return None;
    }
    // The notice board stands on the square: "Where is the notice board?" is answered as for a place of that kind.
    if c == Concept::NoticeBoard {
        return Some(vec![PlaceKind::Square]);
    }
    let ks = crate::concepts::place_kinds_of_mcl(c.mcl());
    (!ks.is_empty()).then(|| ks.to_vec())
}

/// Whether a place is of the kind a question names. A kind of the world's own (an inn, a shop, a workshop) is any place
/// of that kind. A finer kind (a forge, a mill, a field, a market) is only a place whose workers show it, by the trades
/// the dictionary finds there (`townmodel::kinds_of`): the nearest workshop is not "the forge". What is no kind of
/// place itself (the notice board) is found by the kind it stands on.
pub(crate) fn is_of(world: &world::World, place: &Place, kinds: &[PlaceKind], concept: Concept) -> bool {
    is_of_mcl(world, place, kinds, concept.mcl())
}

/// As [`is_of`], for a kind given as the dictionary's concept.
pub(crate) fn is_of_mcl(world: &world::World, place: &Place, kinds: &[PlaceKind], concept: lingua::mcl::Concept) -> bool {
    kinds.contains(&place.kind)
        && (crate::concepts::place_kinds_of_mcl(concept).is_empty()
            || crate::answers::townmodel::kinds_of(world, place).contains(&concept))
}

pub(super) fn trade_of(c: Concept) -> Option<&'static [&'static str]> {
    match c {
        Concept::Host | Concept::Cook => Some(&["host", "cook"]),
        Concept::Keeper | Concept::Clerk => Some(&["keeper", "clerk"]),
        Concept::Acolyte => Some(&["acolyte", "warden"]),
        Concept::Newcomer => None,
        _ => {
            let ts = crate::concepts::trades_of_mcl(c.mcl());
            (!ts.is_empty()).then_some(ts)
        }
    }
}

/// "The shop near the inn" is read as the content keeps it: the first place only, and the relation to the second is lost here,
/// so the answer is about the first (the shop), never about the inn.
pub(super) fn target_of(arg: &Arg) -> Option<Target> {
    match arg {
        Arg::Name(n) => Some(Target::Person(n.clone())),
        Arg::Thing { concept, .. } => {
            kinds_of(*concept).map(|k| Target::Kind(k, *concept)).or_else(|| trade_of(*concept).map(|t| Target::Trade(t, *concept)))
        }
        _ => None,
    }
}

/// The name of the first event of the line's message.
fn event_of(c: &Content) -> Option<&'static str> {
    c.frame.as_ref()?.message.as_deref()?.nodes.iter().find_map(|n| match n {
        lingua::mcl::Node::Ev { concept, .. } => Some(lingua::mcl::legend::name_of(*concept)),
        _ => None,
    })
}

/// What a line asks the name of by what it is called ("What is the inn called?"), from its message: the flat content has no word for it.
fn called(c: &Content) -> Option<Concept> {
    use lingua::mcl::{legend, Ent, Node, Role};
    let m = c.frame.as_ref()?.message.as_deref()?;
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if legend::name_of(*concept) != "Call" || attrs.negative || at(Role::Quality) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    match at(Role::Patient).or_else(|| at(Role::Theme))? {
        Node::En(Ent::Desc { concept, of: None, .. }) => lingua::concepts::from_mcl(*concept),
        _ => None,
    }
}

/// What the question wants, when it is one of this file's.
pub(super) fn target(act: Act, c: &Content) -> Option<Target> {
    match act {
        Act::AskWh(Wh::Where) if c.place == Arg::Asked => match c.pred {
            Concept::Be if c.agent == Arg::Speaker => Some(Target::Here),
            Concept::Be => target_of(&c.agent),
            Concept::Sleep if c.agent == Arg::Speaker => Some(Target::Sleep(
                if c.time == Time::Tonight { Time::Tonight } else { Time::None }
            )),
            Concept::Eat if c.agent == Arg::Speaker => Some(Target::Eat(None)),
            Concept::Do if c.agent == Arg::Speaker && event_of(c) == Some("Drink") => Some(Target::Drink),
            Concept::Find if c.agent == Arg::Speaker => target_of(&c.patient).or_else(|| target_of(&c.thing)),
            _ => None,
        },
        Act::AskWh(Wh::What)
            if c.pred == Concept::Be && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Distance, .. }) =>
        {
            Some(Target::Distance(c.place.clone()))
        }
        Act::AskIf if c.pred == Concept::Eat && c.agent == Arg::Speaker && !c.neg => match c.place {
            Arg::Thing { concept: site @ (Concept::Inn | Concept::Shop), .. } => Some(Target::Eat(Some(site))),
            _ => None,
        },
        Act::AskIf if c.pred == Concept::Be && matches!(c.quality, Some(Quality::Far | Quality::Near)) => Some(Target::Distance(c.agent.clone())),
        // "What is this place called?", "What is the inn called?": the name of the place
        Act::AskWh(Wh::What) if c.pred == Concept::Name && c.thing == Arg::Asked => match &c.owner {
            Arg::Thing { concept: Concept::Place, .. } => Some(Target::Called),
            Arg::Thing { concept: Concept::Town, .. } => Some(Target::TownCalled),
            Arg::Thing { concept, .. } => kinds_of(*concept).map(|k| Target::Kind(k, *concept)),
            _ => None,
        },
        Act::AskWh(Wh::What) if called(c).is_some() => match called(c)? {
            Concept::Place => Some(Target::Called),
            Concept::Town => Some(Target::TownCalled),
            concept => kinds_of(concept).map(|k| Target::Kind(k, concept)),
        },
        Act::AskWh(Wh::What)
            if c.pred == Concept::Be && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Place, .. }) =>
        {
            Some(Target::Called)
        }
        _ => None,
    }
}
