//! A stance on a told line that nothing else takes up, by what the message is about (docs/lingua.md 22.23): a lack or a
//! promise or a journey of the speaker's own, a doubt of what was said, a place or a thing judged, and what is coming.
use know::context::Context;
use lingua::acts::{Act, Wh};
use lingua::marks::Quality;
use lingua::mcl::{dict, legend, Act as MAct, Certainty, Concept, Ent, Message, Modality, Node, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::{LanguageContext, SpeechPlan};

use super::heeds::sells;
use super::{event, side, Reaction, Told};
use crate::answers::Said as _;
use crate::basis::Basis;

fn said(plan: SpeechPlan) -> Reaction {
    Reaction { plans: vec![plan], basis: Basis::Formula, words: None }
}

/// The event's name and what fills a role of it.
fn name(m: &Message) -> &'static str {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => legend::name_of(*concept),
        _ => "",
    }
}

/// Whether a concept is of a kind, as the dictionary has it (`docs/mcl-dict-*.tsv`).
fn kind_of(c: Concept, kind: &str) -> bool {
    legend::concept(kind).is_some_and(|k| dict::is_a(c, k))
}

/// Whether the message's event is of a kind.
fn moves(m: &Message, kind: &str) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if kind_of(*concept, kind))
}

fn at(m: &Message, role: Role) -> Option<&Node> {
    let (roles, _) = event(m)?;
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

fn mine(m: &Message, role: Role) -> bool {
    matches!(at(m, role), Some(Node::En(Ent::Speaker)))
}

/// The concept of a described filler that is no person.
fn thing(m: &Message, role: Role) -> Option<Concept> {
    let Some(Node::En(Ent::Desc { concept, .. })) = at(m, role) else { return None };
    (!legend::concept("Person").is_some_and(|p| dict::is_a(*concept, p))).then_some(*concept)
}

/// The line said back from the listener's side with its sign turned: "You are dull." is denied as "I am not dull.".
pub(super) fn denial(t: &Told, m: &Message) -> Option<SpeechPlan> {
    // one called dishonest denies the lying
    if matches!(at(m, Role::Quality), Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if legend::name_of(*concept) == "Dishonest") {
        return super::heeds::put(t, "Assert", "n0 Ev Lie agent:n1 recipient:n2 t:now neg | n1 En speaker | n2 En unknown", None);
    }
    let mut out = m.clone();
    for node in &mut out.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    let Some(Node::Ev { attrs, .. }) = out.nodes.first_mut() else { return None };
    attrs.negative = !attrs.negative;
    out.act = MAct::Assert;
    out.certainty = Certainty::Sure;
    let out = out.canonical();
    out.validate().ok()?;
    let tongue = crate::speech::default_tongue();
    let plan = tongue.plan_of(&out, t.reg)?;
    (!tongue.realize(&plan, &LanguageContext::everything()).text.trim().is_empty()).then_some(plan)
}

/// What the speaker has not got, when it is nothing the listener deals in, is met with sorrow and not with the
/// listener's own stock.
pub(super) fn lack(t: &Told, m: &Message) -> Option<Reaction> {
    let (_, attrs) = event(m)?;
    if !attrs.negative || name(m) != "Have" || !(mine(m, Role::Agent) || mine(m, Role::Theme)) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: wanted, .. })) = at(m, Role::Theme) else { return None };
    (!sells(t, *wanted)).then(|| said(crate::reply::reaction::acknowledge(Quality::Bad, t.reg)))
}

/// A promise made to the listener is thanked by one who trusts the speaker, and held to by one who does not.
pub(super) fn promise(t: &Told, m: &Message) -> Option<Reaction> {
    let (_, attrs) = event(m)?;
    // "I promise I will help you." is read as the deed, said as a promise
    if attrs.negative || !(m.act == MAct::Promise || name(m) == "Promise") || !mine(m, Role::Agent) {
        return None;
    }
    if t.g.soc.minds.relation(t.me, t.asker).trust < 0 {
        let words = lingua::response::Response::AwaitsPromise;
        return Some(Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) });
    }
    Some(said(Say::bare(Act::Thank).register(t.reg).said()))
}

/// A way the speaker has come raises its matter: what they came for, asked once in the talk.
pub(super) fn journey(t: &Told, m: &Message, ctx: &mut Context) -> Option<Reaction> {
    let (roles, attrs) = event(m)?;
    let way = moves(m, "Go") || moves(m, "Come");
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    if attrs.negative || !way || !past || !mine(m, Role::Agent) || roles.iter().any(|(r, _)| *r == Role::Purpose)
        || !crate::idiolect::bearing_toward(t.me, t.asker, t.g).asks
    {
        return None;
    }
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return None };
    if ctx.deed_asked(*concept) {
        return None;
    }
    let way = lingua::concepts::from_mcl(*concept)?;
    let plan = Say::new(Act::AskWh(Wh::Why), way).agent(Np::Addressee).verb_group(Some(lingua::mcl::Tense::Past), None, Modality::None).register(crate::reply::direct(t.reg)).plan();
    if crate::speech::default_tongue().realize(&plan, &LanguageContext::everything()).text.trim().is_empty() {
        return None;
    }
    ctx.note_deed_asked(*concept);
    Some(said(plan))
}

/// "That is not true.": a doubt of what was last said is stood by.
pub(super) fn disputed(t: &Told, m: &Message) -> Option<Reaction> {
    let (_, attrs) = event(m)?;
    let doubted = matches!(at(m, Role::Quality), Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if kind_of(*concept, "True"));
    if !attrs.negative || name(m) != "Be" || !doubted || !matches!(at(m, Role::Theme), Some(Node::En(Ent::Unknown))) {
        return None;
    }
    Some(said(Say::new(Act::Assert, lingua::concepts::Concept::Be).agent(Np::Dummy).quality(Quality::Right).register(t.reg).said()))
}

/// A place or a ware of the listener's judged. Good is agreed to. What is not good is denied by one who holds to its own
/// (loyalty, or the ware it sells), and granted by one who does not.
pub(super) fn judged(t: &Told, m: &Message) -> Option<Reaction> {
    let (_, attrs) = event(m)?;
    if name(m) != "Be" {
        return None;
    }
    let subject = thing(m, Role::Theme)?;
    let Some(Node::En(Ent::Desc { concept: quality, .. } | Ent::Kind(quality))) = at(m, Role::Quality) else { return None };
    let ware = sells(t, subject);
    let place = legend::concept("Place").is_some_and(|p| dict::is_a(subject, p));
    if !ware && !place {
        return None;
    }
    let good = side(*quality).map(|s| s != attrs.negative);
    let loyal = t.g.sim.world().people.get(t.me.index()).is_some_and(|p| p.character.loyalty >= 50);
    if good != Some(true) && (ware || loyal) {
        return denial(t, m).map(said);
    }
    Some(said(Say::bare(Act::Accept).register(t.reg).said()))
}

/// "Winter is coming.": what comes to everyone is agreed to.
pub(super) fn coming(t: &Told, m: &Message) -> Option<Reaction> {
    let (_, attrs) = event(m)?;
    let ahead = !matches!(attrs.tense, Some((Tense::Past, _)));
    if attrs.negative || !ahead || // what comes this way: a coming or a happening, not a going
        !moves(m, "Come") || moves(m, "Go") || thing(m, Role::Agent).or_else(|| thing(m, Role::Theme)).is_none() {
        return None;
    }
    Some(said(Say::bare(Act::Accept).register(t.reg).said()))
}

/// A wrong or an insult answered in a whole clause when the line cannot be said back.
pub(super) fn rude(t: &Told) -> SpeechPlan {
    Say::new(Act::Assert, lingua::concepts::Concept::Be).agent(Np::Dummy).quality(Quality::Rude).register(t.reg).said()
}
