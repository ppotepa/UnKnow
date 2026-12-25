//! Questions about the town itself, answered from what any resident knows of it (`answers::townmodel`): whether it has
//! a place or a trade, who works at a kind of place, how many live in it, who leads it, and what there is to do. A
//! question of existence is answered by the place, or that the town has none, never by sending the asker to somebody.
use lingua::mcl::{dict, legend, Concept as MConcept, Ent, Message, Node, Role};

use super::*;
use crate::answers::query::Query;
use crate::answers::townmodel as model;
use crate::basis::Basis;

/// What a question of this file asks of the town.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Want {
    /// "Is there an inn?": a kind of place.
    Place(Concept),
    /// "Is there a smith?": a trade.
    Trade(Concept),
    /// "Who works at the forge?"
    WorksAt(Concept),
    /// "How many people live here?"
    Count,
    /// "Tell me about the town."
    Tell,
    /// "What can I do here?"
    Do,
    /// "What can I do at the inn?": at the one place the argument means.
    DoAt(Arg),
}

/// A place named by a line that says "the town", or none (the content keeps no "here"; see `elsewhere`).
fn of_the_town(place: &Arg) -> bool {
    matches!(place, Arg::None | Arg::Unknown | Arg::Thing { concept: Concept::Town, .. })
}

/// What a line asks, read from its content.
pub(crate) fn want(act: Act, c: &Content) -> Option<Want> {
    match act {
        // "Is there a smith in town?" says where by the quality `Near`: it asks whether there is one all the same
        Act::AskIf if c.pred == Concept::Be && !c.neg && matches!(c.quality, None | Some(lingua::marks::Quality::Near)) && matches!(c.thing, Arg::None | Arg::Unknown) && of_the_town(&c.place) => match &c.agent {
            Arg::Thing { concept, det: Det::A, .. } => match (kinds_of(*concept), trade_of(*concept)) {
                (Some(_), _) => Some(Want::Place(*concept)),
                (None, Some(_)) => Some(Want::Trade(*concept)),
                _ => None,
            },
            _ => None,
        },
        Act::AskWh(Wh::Who) if c.pred == Concept::WorkV && c.agent == Arg::Asked => match &c.place {
            Arg::Thing { concept, .. } if kinds_of(*concept).is_some() => Some(Want::WorksAt(*concept)),
            _ => None,
        },
        Act::AskWh(Wh::HowMany) if c.pred == Concept::Live && c.agent == Arg::Asked && matches!(c.thing, Arg::Thing { concept: Concept::Person, .. }) && of_the_town(&c.place) => {
            Some(Want::Count)
        }
        Act::AskWh(Wh::Who) if c.pred == Concept::Live && c.agent == Arg::Asked && matches!(c.place, Arg::Thing { concept: Concept::Town, .. }) => Some(Want::Count),
        Act::Request if c.pred == Concept::Tell && matches!(c.thing, Arg::Thing { concept: Concept::Town, .. }) => Some(Want::Tell),
        Act::AskWh(Wh::What) if c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked && of_the_town(&c.place) => Some(Want::Do),
        Act::AskWh(Wh::What) if c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked
            && matches!(c.place, Arg::Name(_) | Arg::Thing { .. }) => Some(Want::DoAt(c.place.clone())),
        _ => None,
    }
}

/// The office or trade a message asks who holds: "Who is the mayor?" (the content cannot hold an office).
pub(crate) fn holder_asked(m: &Message) -> Option<Concept> {
    use lingua::mcl::Act as MAct;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let now = !matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)));
    // "Who runs this town?": the one who manages the town holds its office
    if m.act == MAct::AskWh && !attrs.negative && now && attrs.modality == lingua::mcl::Modality::None && crate::answers::extra::core(m, roles) == 2 && legend::name_of(*concept) == "Manage"
        && at(Role::Agent) == Some(&Node::En(Ent::Asked)) && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Town") {
        return Some(Concept::Mayor);
    }
    if m.act != MAct::AskWh || attrs.negative || legend::name_of(*concept) != "Be" {
        return None;
    }
    // a person's class or a trade, as the legend says
    let holds = |c: &MConcept| legend::get(*c).is_some_and(|e| matches!(e.class, legend::Class::Person | legend::Class::Trade));
    // "What is the mayor's name?" asks who holds the office
    if let (Some(Node::En(Ent::Desc { concept: name, of: Some(owner), .. })), Some(Node::En(Ent::Asked))) = (at(Role::Theme), at(Role::Quality)) {
        return match m.nodes.get(usize::from(owner.0)) {
            Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*name) == "Name" && holds(concept) => lingua::concepts::from_mcl(*concept),
            _ => None,
        };
    }
    match (at(Role::Theme), at(Role::Quality)) {
        (Some(Node::En(Ent::Asked)), Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)))) if holds(concept) => lingua::concepts::from_mcl(*concept),
        _ => None,
    }
}

/// The answer, and the sentences after it.
pub(crate) struct Answered {
    pub plan: SpeechPlan,
    pub more: Vec<SpeechPlan>,
    /// What the answer rests on; none for "I don't know.".
    pub basis: Option<Basis>,
}

impl Answered {
    fn of(plan: SpeechPlan, more: Vec<SpeechPlan>) -> Answered {
        let basis = (plan.certainty != Certainty::DontKnow).then_some(Basis::World("town"));
        Answered { plan, more, basis }
    }
}

fn unknown(reg: Register) -> SpeechPlan {
    crate::answers::nonanswer::not_known(None, reg)
}

fn sure(s: Say, reg: Register) -> SpeechPlan {
    s.certainty(Certainty::Sure).register(reg).said()
}

/// The place of the kind nearest to where the one asked stands (the lowest id when they stand nowhere).
fn nearest_of<'w>(q: &Query, places: Vec<&'w world::Place>) -> Option<&'w world::Place> {
    let from = at(q.g, q.me).map(|s| s.tile());
    places.into_iter().min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id))
}

/// The kind of place of the world that a kind of place the language can word stands for: itself when it is one of the
/// world's, else the kind it is a part of (a forge is a workshop).
fn generic_of(kind: Concept) -> Option<Concept> {
    kinds_of(kind)?.first().map(|k| crate::concepts::eng_of_place_kind(*k))
}

/// That the town has no such thing. A finer kind of place has no noun in the language (a forge is worded as a place), so
/// it is denied by the kind it is a part of when the town has none of that either, and otherwise it is not known.
fn none_of(q: &Query, kind: Concept, reg: Register) -> SpeechPlan {
    let say = |c: Concept| sure(Say::new(Act::Assert, Concept::Have).agent(the(Concept::Town)).thing(Np::A(c)).no(), reg);
    match generic_of(kind) {
        _ if trade_of(kind).is_some() => say(kind),
        Some(g) if g == kind => say(kind),
        Some(g) if model::places_of(q.g.sim.world(), g.mcl()).is_empty() => say(g),
        _ => unknown(reg),
    }
}

fn who_works(q: &Query, kind: Concept, reg: Register) -> SpeechPlan {
    let world = q.g.sim.world();
    let places = model::places_of(world, kind.mcl());
    if places.is_empty() {
        return none_of(q, kind, reg);
    }
    let known = model::known(q);
    let works = |id: &PersonId| world.people.get(id.index()).filter(|p| places.iter().any(|pl| pl.id == p.work));
    // somebody else of the town first, the one asked when nobody else is known
    let person = known.iter().filter(|id| **id != q.me).find_map(works).or_else(|| known.iter().filter(|id| **id == q.me).find_map(works));
    match person {
        Some(p) if p.id == q.me => sure(Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).place(model::site(world.place(p.work))), reg),
        Some(p) => sure(Say::new(Act::Assert, Concept::WorkV).agent(Np::Name(p.name.clone())).place(model::site(world.place(p.work))), reg),
        None => unknown(reg),
    }
}

/// The nearest place of a kind, or that the town has none.
fn place_of_kind(q: &Query, kind: Concept, reg: Register) -> SpeechPlan {
    match nearest_of(q, model::places_of(q.g.sim.world(), kind.mcl())) {
        Some(p) => sure(Say::new(Act::Assert, Concept::Be).agent(model::site(p)).thing(Np::A(crate::concepts::eng_of_place_kind(p.kind))), reg),
        None => none_of(q, kind, reg),
    }
}

/// What the town holds of a kind a reply has told of, under the same limit of knowledge as the questions of the town: a trade is
/// held by one the resident knows, or by the town, or by none; a kind of place is its nearest place or none. Nothing for any
/// other kind (a beast, a thing).
pub(crate) fn holdings(q: &Query, kind: MConcept, reg: Register) -> Option<SpeechPlan> {
    let concept = lingua::concepts::from_mcl(kind)?;
    if trade_of(concept).is_some() {
        Some(has_trade(q, concept, reg))
    } else if kinds_of(concept).is_some() {
        Some(place_of_kind(q, concept, reg))
    } else {
        None
    }
}

fn has_trade(q: &Query, concept: Concept, reg: Register) -> SpeechPlan {
    let world = q.g.sim.world();
    let trades = trade_of(concept).unwrap_or(&[]);
    let people = || world.people.iter().filter(|p| trades.contains(&p.trade.as_str()));
    match model::known(q).iter().filter_map(|id| world.people.get(id.index())).find(|p| trades.contains(&p.trade.as_str())) {
        Some(p) if p.id == q.me => sure(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(the(concept)), reg),
        Some(p) => sure(Say::new(Act::Assert, Concept::Be).agent(the(concept)).thing(Np::Name(p.name.clone())), reg),
        None if people().next().is_some() => sure(Say::new(Act::Assert, Concept::Have).agent(the(Concept::Town)).thing(Np::A(concept)), reg),
        None => none_of(q, concept, reg),
    }
}

/// Who holds an office of the town, when the chain holds one in office.
fn leads(q: &Query, reg: Register) -> Option<SpeechPlan> {
    let world = q.g.sim.world();
    let p = model::leader(q).and_then(|w| world.people.get(w.index()))?;
    let who = if p.id == q.me { Np::Speaker } else { Np::Name(p.name.clone()) };
    Some(sure(Say::new(Act::Assert, Concept::Be).agent(who).thing(the(Concept::Mayor)), reg))
}

fn count(q: &Query, reg: Register) -> SpeechPlan {
    let n = model::residents(q.g.sim.world());
    sure(Say::new(Act::Assert, Concept::Have).agent(Np::Name(q.g.sim.world().name.clone())).thing(Np::Bare(Concept::Person)).qty(n), reg)
}

/// What a visitor does at a kind of place, from the dictionary: what the kind is used for, else what it eases and an
/// event that eases the same.
fn use_of(kind: MConcept) -> Option<Concept> {
    let events = |c: &MConcept| legend::get(*c).is_some_and(|e| e.class == legend::Class::Event);
    let used: Vec<MConcept> = dict::related(kind, dict::Rel::UsedFor);
    let eased = dict::related(kind, dict::Rel::Eases).into_iter().flat_map(|need| dict::inverse(need, dict::Rel::Eases));
    used.into_iter().chain(eased.filter(events)).find_map(lingua::concepts::from_mcl)
}

/// What a visitor can do in the town: one sentence for the nearest public place of each kind that has a use.
fn uses(q: &Query, reg: Register) -> Vec<SpeechPlan> {
    let world = q.g.sim.world();
    let mut kinds: Vec<PlaceKind> = world.places.iter().map(|p| p.kind).filter(|k| public(*k)).collect();
    kinds.sort_by_key(|k| *k as usize);
    kinds.dedup();
    kinds
        .into_iter()
        .filter_map(|kind| {
            let concept = crate::concepts::eng_of_place_kind(kind);
            let pred = use_of(concept.mcl())?;
            let place = nearest_of(q, world.places.iter().filter(|p| p.kind == kind).collect())?;
            Some(doing(pred, place).register(reg).said())
        })
        .collect()
}

/// Where work is posted: the square, when the board holds a request that is open.
fn board(q: &Query, reg: Register) -> Option<SpeechPlan> {
    let world = q.g.sim.world();
    if !q.g.requests.iter().any(|r| r.open()) {
        return None;
    }
    let square = nearest_of(q, world.places.iter().filter(|p| p.kind == PlaceKind::Square).collect())?;
    Some(sure(Say::new(Act::Assert, Concept::Have).agent(model::site(square)).thing(Np::Bare(Concept::Work)), reg))
}

/// "Tell me about the town.": the name and the people, what a visitor can use, where work is posted; up to three.
fn tell(q: &Query, reg: Register, with_name: bool) -> Answered {
    let world = q.g.sim.world();
    let mut said: Vec<SpeechPlan> = Vec::new();
    if with_name {
        let n = model::residents(world);
        said.push(sure(Say::new(Act::Assert, Concept::Have).agent(Np::Name(world.name.clone())).thing(Np::Bare(Concept::Person)).qty(n), reg));
    }
    said.extend(uses(q, reg));
    said.extend(board(q, reg));
    said.truncate(3);
    let mut said = said.into_iter();
    match said.next() {
        Some(plan) => Answered::of(plan, said.collect()),
        None => Answered::of(unknown(reg), Vec::new()),
    }
}

/// Whether the message puts the question at a place other than where the one asked stands ("How many people live there?",
/// of a place named before): that is not about the town.
fn elsewhere(q: &Query, m: Option<&Message>) -> bool {
    let Some(m) = m else { return false };
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    let here = at(q.g, q.me).and_then(|s| s.place).map(|p| p.0);
    roles.iter().filter(|(r, _)| *r == Role::Place).any(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Place(p))) if Some(*p) != here))
}

/// The place of the message when it puts the question at a place other than where the one asked stands.
fn elsewhere_id(q: &Query, m: Option<&Message>) -> Option<u32> {
    let m = m?;
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let here = at(q.g, q.me).and_then(|s| s.place).map(|p| p.0);
    roles.iter().filter(|(r, _)| *r == Role::Place).find_map(|(_, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Place(p))) if Some(*p) != here => Some(*p),
        _ => None,
    })
}

/// What one can do at one place: what each kind of the place is used for, from the dictionary (`use_of`), the kind of the
/// world's own first and then the finer kinds its workers show. A place with no use, or none the resident means, is not known.
fn do_at(q: &Query, arg: &Arg, reg: Register) -> Answered {
    let world = q.g.sim.world();
    let ask = Ask { me: q.me, asker: q.asker, now: q.now, reg, g: q.g };
    let Some(place) = meant(&ask, arg).and_then(|id| world.places.get(id.index())) else { return Answered::of(unknown(reg), Vec::new()) };
    let mut said: Vec<Concept> = Vec::new();
    for kind in model::kinds_of(world, place) {
        if let Some(pred) = use_of(kind).filter(|p| !said.contains(p)) {
            said.push(pred);
        }
    }
    let mut plans = said.into_iter().map(|pred| doing(pred, place).register(reg).said());
    match plans.next() {
        Some(plan) => Answered::of(plan, plans.collect()),
        None => Answered::of(unknown(reg), Vec::new()),
    }
}

/// Whether the message says "here" or the town as the place of its event (the content keeps no "here"): "What can I do
/// here?" is of the town, "What do I do for a living?" is not.
fn says_here(m: Option<&Message>) -> bool {
    let Some(m) = m else { return false };
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    roles.iter().any(|(r, _)| *r == Role::Place)
}

/// "How big is this town?": the degree of its size asked, which is the count of its people.
fn size_asked(m: &Message) -> bool {
    use lingua::mcl::Act as MAct;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    if m.act != MAct::AskWh || attrs.negative || legend::name_of(*concept) != "Be" || attrs.modality != lingua::mcl::Modality::None
        || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) || roles.iter().any(|(r, _)| !matches!(r, Role::Theme | Role::Quality | Role::Amount)) {
        return false;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let named = |n: Option<&Node>, want: &[&str]| matches!(n, Some(Node::En(Ent::Desc { concept, .. })) if want.contains(&legend::name_of(*concept)));
    let asked = |r: Role| at(r) == Some(&Node::En(Ent::Asked));
    named(at(Role::Theme), &["Town"]) && named(at(Role::Quality), &["Big"]) && asked(Role::Amount)
        || matches!(at(Role::Theme), Some(Node::En(Ent::Desc { of: Some(o), .. })) if named(m.nodes.get(usize::from(o.0)), &["Town"]))
            && named(at(Role::Theme), &["Size"]) && asked(Role::Quality)
        // the same with the degree asked of the quality itself
        || crate::answers::extra::core(m, roles) == 2 && named(at(Role::Theme), &["Town"]) && named(at(Role::Quality), &["Big"])
            && matches!(at(Role::Quality), Some(Node::En(Ent::Desc { of: Some(o), .. })) if m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Asked)))
}

/// "Who protects the town?": the holder of the warden's trade. "How many houses are there?": the places of the kind.
fn warded_or_counted(q: &Query, reg: Register, m: &Message) -> Option<SpeechPlan> {
    use lingua::mcl::Act as MAct;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if m.act != MAct::AskWh || attrs.negative || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) {
        return None;
    }
    match legend::name_of(*concept) {
        "Protect" if at(Role::Agent) == Some(&Node::En(Ent::Asked))
            && matches!(at(Role::Theme), Some(Node::En(Ent::Entry(_))) | Some(Node::En(Ent::Desc { .. }))) => Some(has_trade(q, Concept::Guard, reg)),
        "Have" if at(Role::Amount) == Some(&Node::En(Ent::Asked)) && at(Role::Agent) == Some(&Node::En(Ent::Unknown)) => {
            let Some(Node::En(Ent::Desc { concept: kind, .. })) = at(Role::Theme) else { return None };
            let kinds = crate::concepts::place_kinds_of_mcl(*kind);
            let world = q.g.sim.world();
            let n = u32::try_from(world.places.iter().filter(|p| kinds.contains(&p.kind)).count()).ok()?;
            let what = lingua::concepts::from_mcl(*kind)?;
            (n > 0).then(|| sure(Say::new(Act::Assert, Concept::Have).agent(Np::Name(world.name.clone())).thing(Np::Bare(what)).qty(n), reg))
        }
        _ => None,
    }
}

/// The answer to a question of the town: what the content or the message asks, or none when it is not one of these.
pub(crate) fn reply(q: &Query, reg: Register, act: Act, c: Option<&Content>, m: Option<&Message>) -> Option<Answered> {
    // the holder of an office is told before the line is read as a question of a place
    if let Some(plan) = m.and_then(holder_asked).filter(|&c| c == Concept::Mayor).and_then(|_| leads(q, reg)) {
        return Some(Answered::of(plan, Vec::new()));
    }
    if m.is_some_and(size_asked) {
        return Some(Answered::of(count(q, reg), Vec::new()));
    }
    if let Some(plan) = m.and_then(|m| warded_or_counted(q, reg, m)) {
        return Some(Answered::of(plan, Vec::new()));
    }
    let wanted = match c.and_then(|c| want(act, c)) {
        // "What can I do there?" names its place in the message only (the content keeps no "there")
        Some(Want::Do) => Some(match elsewhere_id(q, m) {
            Some(id) => Want::DoAt(Arg::Thing { concept: Concept::Place, det: Det::The, referent: Some(id) }),
            None => Want::Do,
        }),
        other => other.filter(|_| !elsewhere(q, m)),
    };
    let Some(wanted) = wanted else {
        // "Who is the mayor?", "Who is the host?": the holder of an office or a trade, found in what the resident holds of
        // its town (and of itself) by the one query.
        let holder = m.and_then(holder_asked)?;
        // a trade's holder is told by `answers::people`
        return (holder == Concept::Mayor).then(|| leads(q, reg)).flatten().map(|plan| Answered::of(plan, Vec::new()));
    };
    let one = |plan: SpeechPlan| Answered::of(plan, Vec::new());
    Some(match wanted {
        Want::Place(kind) => one(place_of_kind(q, kind, reg)),
        Want::Trade(concept) => one(has_trade(q, concept, reg)),
        Want::WorksAt(kind) => one(who_works(q, kind, reg)),
        Want::Count => one(count(q, reg)),
        Want::Tell => tell(q, reg, true),
        Want::DoAt(at) => do_at(q, &at, reg),
        Want::Do if !says_here(m) => return None,
        Want::Do => tell(q, reg, false),
    })
}

#[cfg(test)]
mod tests {
    use lingua::mcl::Message;

    #[test]
    fn the_town_run_and_its_size_are_asked_of_the_town_only() {
        let ask = |nodes: &str| Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).expect("a message");
        // one who works there is not the one who runs it
        assert!(super::holder_asked(&ask("n0 Ev Labour agent:n1 place:n2 t:now | n1 En asked | n2 En D Town given")).is_none());
        assert!(super::size_asked(&ask("n0 Ev Be theme:n1 quality:n2 amount:n3 t:now a:state | n1 En D Town given | n2 En D Big | n3 En asked")));
        assert!(!super::size_asked(&ask("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Town given | n2 En asked")));
    }
}
