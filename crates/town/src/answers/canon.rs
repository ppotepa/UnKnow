//! What a resident says of what lies beyond the town: the king, the sea, the dragons, the tales of the grandfathers
//! (packet Z2b, docs/lingua.md 22.16). The words only: the beliefs are read by `answers::query` (source 2), through the
//! message of each claim that is `Claim::beyond`, and the names come from the entry of the canon the belief points at.
//!
//! A resident holds what it holds: one belief gives one sentence, and one who holds nothing of it says nothing here, so
//! the ladder (`answers::fallback`) goes on to say that it does not know, or whom to ask. It never gives a direction or a
//! name it does not hold. A tale of the canon is said as a tale ("I heard that ..."); a belief that a king exists, without the
//! entry, is said as "There is a king." and no name follows.
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use lingua::mcl::{Act as MAct, Certainty as MCertainty, Ent, Message, Modality, Node, Role, Source as MSource, Tense};

use super::query::{self, Query};
use super::Said;
use crate::basis::Basis;
use crate::reply::Turn;

/// The things of the canon a line can ask after; the world's canon decides which of them exist.
const KINDS: [Concept; 7] =
    [Concept::King, Concept::Dragon, Concept::Sea, Concept::Capital, Concept::Mountains, Concept::Grandfather, Concept::Legend];

fn canonical(a: &Arg) -> bool {
    matches!(a, Arg::Thing { concept, .. } if KINDS.contains(concept))
}

/// True for a question that names a thing of the canon: "Who is the king?", "Where is the sea?", "Do dragons exist?",
/// "Have you heard of dragons?". Only a first look; `query::canon_asked` binds it to this world's canon.
pub(crate) fn asks(act: Act, c: Option<&Content>) -> bool {
    let told = act == Act::Request && c.is_some_and(|c| c.pred == Concept::Tell && c.agent == Arg::Addressee);
    (matches!(act, Act::AskWh(_) | Act::AskIf) || told)
        && c.is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].into_iter().any(canonical))
}

fn root_name(m: &Message) -> Option<&'static str> {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => Some(lingua::mcl::legend::name_of(*concept)),
        _ => None,
    }
}

fn role_node(m: &Message, role: Role) -> Option<&Node> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

/// The kind a question names, as the language says it.
fn kind_of(m: &Message) -> Option<Concept> {
    m.nodes.iter().find_map(|n| match n {
        Node::En(Ent::Kind(k) | Ent::Desc { concept: k, .. }) => lingua::concepts::from_mcl(*k),
        _ => None,
    })
}

/// The parts of a turn, each resting on its own ground; the first is the main one.
pub(super) fn turn(parts: Vec<(SpeechPlan, Basis)>) -> Turn {
    let mut turn = Turn::of(parts.iter().map(|(plan, _)| plan.clone()).collect(), 0, None, 0);
    for (part, (_, basis)) in turn.parts.iter_mut().zip(parts) {
        part.basis = basis;
    }
    turn
}

/// "I have never seen a dragon.": the one who answers holds no sight of their own of it.
fn never_seen(kind: Concept, reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::See).agent(Np::Speaker).thing(Np::A(kind))
        .verb_group(Some(Tense::Past), None, Modality::None).no().register(reg).said()
}

/// "I do not know the name.": a thing is held to be, and what it is called is not held.
fn name_not_known(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(Concept::Name)).no().register(reg).said()
}

/// "I have never heard of dragons.": the question "Have you heard of dragons?" turned about, when nothing is held of the kind.
fn never_heard(m: &Message, reg: Register) -> Option<SpeechPlan> {
    if root_name(m) != Some("Hear") || !m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Kind(_)))) {
        return None;
    }
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = MCertainty::Sure;
    said.speaker = Ent::Speaker;
    said.addressee = Ent::Addressee;
    said.source = MSource::None;
    let mut agent = None;
    if let Some(Node::Ev { roles, attrs, .. }) = said.nodes.first_mut() {
        attrs.negative = true;
        agent = roles.iter().find(|(r, _)| *r == Role::Agent).map(|(_, id)| usize::from(id.0));
    }
    said.nodes[agent?] = Node::En(Ent::Speaker);
    let mut plan = crate::speech::default_tongue().plan_of(&said, reg)?;
    plan.certainty = Certainty::Sure;
    Some(plan)
}

/// Start at the first known beginning, resume the selected legend, or ask for another.
/// The cursor records delivery only. The narrator still has to hold each fact now.
pub(crate) fn tale(q: &Query, reg: Register, at: Option<(crate::reply::TaleCursor, bool)>) -> Option<Turn> {
    if !q.tr.canon || at.is_some_and(|(cursor, _)| !cursor.shared(q.me, q.asker)) { return None; }
    let canon = &q.g.sim.world().canon;
    let mut held: Vec<(u32, usize, &know::Held)> = crate::answers::hush::held_of(&q.g.soc.minds, q.me).filter(|h| h.claim.beyond() && h.claim.asserts())
        .filter_map(|h| crate::canon_claims::tale_part(canon, h.claim.message()).map(|(legend, at)| (legend.0, at, h))).collect();
    held.sort_by_key(|(legend, at, _)| (*legend, *at));
    let resume = at.filter(|(_, another)| !another).map(|(cursor, _)| cursor);
    let legend = match resume {
        Some(cursor) => cursor.legend,
        None => held.iter().find(|(id, slot, _)| *slot == 0 && at.is_none_or(|(cursor, _)| *id > cursor.legend))?.0,
    };
    let story = canon.tale_of(world::canon::CanonId(legend))?;
    if story.facts.len() > u64::BITS as usize { return None; }
    let mut parts = Vec::new();
    for slot in 0..story.facts.len() {
        if parts.len() == crate::reply::PARTS { break; }
        if resume.is_some_and(|cursor| cursor.heard & (1_u64 << slot) != 0) { continue; }
        let Some((_, _, h)) = held.iter().find(|(id, i, _)| *id == legend && *i == slot) else {
            if !resume.is_some_and(|cursor| cursor.unknown_end) {
                parts.push((end_not_known(reg), Basis::Tale { legend, episode: None }));
            }
            break;
        };
        let Some(plan) = query::canon_found(q, h).and_then(|f| query::said_unasked(q, &f, reg)) else { break };
        parts.push((plan, Basis::Tale { legend, episode: Some(slot as u8) }));
    }
    (!parts.is_empty()).then(|| turn(parts))
}

/// "I don't know the end."
fn end_not_known(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(Concept::End)).no().register(reg).said()
}

/// The answer from the beliefs of the canon, or none when the resident holds nothing that answers. It may be a turn of two
/// parts, the main one first (a sight asked after: "I have never seen a dragon." and then the tale held; a king that is, whose
/// name is not held); `respond_one` of `reply.rs` passes one plan only, so that arm says the main part today.
pub(crate) fn reply(q: &Query, m: &Message, reg: Register, told: &[u64]) -> Option<Turn> {
    if !q.tr.canon {
        return None;
    }
    let mut found: Vec<query::Found> = query::ask(q, m).into_iter().filter(|f| matches!(f.basis, Basis::Canon(_))).collect();
    // Asked of "your" kin, what is held of another's ("their parent") is no answer.
    if m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(Ent::Desc { of: Some(o), .. }) if m.nodes.get(usize::from(o.0)) == Some(&lingua::mcl::Node::En(Ent::Addressee)))) {
        found.retain(|f| !f.message.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(Ent::Desc { of: Some(o), .. })
            if matches!(f.message.nodes.get(usize::from(o.0)), Some(lingua::mcl::Node::En(Ent::Person(p))) if *p != q.me.0))));
    }
    // What is held twice, surer and less sure, is said once: the surest comes first.
    let mut seen: Vec<(Vec<lingua::mcl::Node>, Vec<String>)> = Vec::new();
    found.retain(|f| {
        let of = (f.message.nodes.clone(), f.message.names.clone());
        let new = !seen.contains(&of);
        seen.push(of);
        new
    });
    let when = query::asked_role(m) == Some(Role::Time);
    let said = |f: &query::Found| if when { query::said_plan(q, f, reg) } else { query::said_unasked(q, f, reg) };
    // "Is there a legend about this place?": the tale held, as when asked to tell one
    if m.act == MAct::AskIf && root_name(m) == Some("Be") && !matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative)
        && matches!(role_node(m, Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if lingua::mcl::legend::name_of(*concept) == "Legend") {
        let none = || Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(Concept::Legend)).no().register(reg).said();
        return tale(q, reg, None).or_else(|| Some(turn(vec![(none(), Basis::Inferred("nothing-held"))])));
    }
    // "Have you ever seen a dragon?": what one saw is said; else that one has not, and the tale when it is held.
    if root_name(m) == Some("See") && matches!(role_node(m, Role::Agent), Some(Node::En(Ent::Addressee))) {
        if let Some(own) = found.iter().find(|f| query::agent_is(&f.message, q.me)) {
            return Some(turn(vec![(said(own)?, own.basis)]));
        }
        let mut parts = vec![(never_seen(kind_of(m)?, reg), Basis::Inferred("nothing-seen"))];
        if let Some(plan) = found.first().and_then(|f| said(f).map(|p| (p, f.basis))) {
            parts.push(plan);
        }
        return Some(turn(parts));
    }
    // "Tell me about the king.", "What do you know about dragons?", "Tell me a legend.": as much as is held, the surest first.
    if matches!(root_name(m), Some("Tell" | "Know")) {
        if kind_of(m) == Some(Concept::Legend) {
            return tale(q, reg, None);
        }
        let parts: Vec<(SpeechPlan, Basis)> = found.iter().filter_map(|f| said(f).map(|p| (p, f.basis)))
            .filter(|(p, _)| super::telling::key_of(p).is_none_or(|k| !told.contains(&k))).take(crate::reply::PARTS).collect();
        return (!parts.is_empty()).then(|| turn(parts));
    }
    match found.first() {
        Some(f) => {
            let mut parts = vec![(said(f)?, f.basis)];
            // "Who is the king?" with only that there is one held: no name is made up.
            if root_name(&f.message) == Some("Exist") && root_name(m) == Some("Be") && matches!(role_node(m, Role::Theme), Some(Node::En(Ent::Asked))) {
                parts.push((name_not_known(reg), Basis::Inferred("nothing-held")));
            }
            Some(turn(parts))
        }
        None => never_heard(m, reg).map(|plan| turn(vec![(plan, Basis::Inferred("nothing-held"))])),
    }
}
