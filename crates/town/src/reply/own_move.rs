//! One move of the resident's own at the end of a reply (switch `initiative`): a question about the part of a told deed
//! that was left open, the visitor's question asked back, a tie to the one spoken of, something known about the matter,
//! or a need of its own. At most one, the first that gives; a question only from one who asks, anything else from one
//! whose character adds; none from the terse, the cold, the curt or the one who must go.
use kernel::{draw_below, stream, GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::marks::{Certainty, Register};
use lingua::mcl::{dict, implied};
use lingua::mcl::{legend, Act as MAct, Concept, Ent, Message, Modality, Node, Role, Tense};
use lingua::speech_plan::SpeechPlan;

use super::compose::Heard;
use super::{Trade, Turn};
use crate::answers::statement::{listener_side, speaker_side};
use crate::idiolect::{bearing_toward, Talk, Warmth};
use crate::player_facts::Kind;
use crate::speech::Ground;

pub(crate) enum OwnMove {
    /// A part of a told event that was left open.
    AskOpenRole(Message),
    /// What the visitor asked of the resident, asked of the visitor.
    AskBack(Message),
    Tie(SpeechPlan),
    Related(SpeechPlan),
    Need(SpeechPlan),
}

/// The draw of an addition, apart from every other.
const SALT: u64 = 0x0E30_17ED;
/// The interest from which a thing held on the matter is told unasked.
const RELATED_FROM: u8 = 50;
/// The wariness from which nothing is told unasked.
const WARY_FROM: i32 = 60;
/// Whether the turn leaves room for a move: nothing done, refused, asked again or already asked in it.
fn open_for_more(turn: &Turn) -> bool {
    turn.recalled.is_none() && turn.lies.is_empty() && !turn.parts.is_empty() && turn.parts.len() < super::PLAN_CAP
        && turn.parts.iter().all(|p| {
            let plan = &p.said.plan;
            p.deed.is_none() && plan.register != Register::Curt
                && !matches!(plan.utt.act, Act::Refuse | Act::Clarify | Act::AskIf | Act::AskWh(_) | Act::Farewell | Act::Greet)
        })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pick(turn: &Turn, heard: &Heard, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<OwnMove> {
    let m = heard.message?;
    // for the visitor's lines only, and never after an affront
    if asker.index() < g.sim.bodies().len() || !open_for_more(turn) || !matches!(m.act, MAct::Assert | MAct::Report | MAct::AskIf | MAct::AskWh)
        || heard.appraisal.and_then(|a| a.slight).is_some_and(crate::slight::Kind::affront)
    {
        return None;
    }
    let bearing = bearing_toward(me, asker, g);
    if bearing.talk == Talk::Terse || bearing.warmth == Warmth::Cold {
        return None;
    }
    // A question comes from the talk alone: what was left open in it, or what the visitor asked or told of themselves. None
    // follows a bare "I don't know.", which gave it no subject.
    let waits = g.quote.is_some_and(|q| q.me == me && q.asker == asker) || heard.appraisal.is_some_and(|a| a.wrong.is_some());
    if !bare_unknown(turn) {
        if bearing.asks {
            if let Some(q) = open_role(m, ctx) {
                return Some(OwnMove::AskOpenRole(q));
            }
            if let Some(q) = ask_back(m, names_itself(turn, me, g), ctx, tr) {
                return Some(OwnMove::AskBack(q));
            }
        }
        if (bearing.asks || bearing.adds > 0) && !waits {
            if let Some(q) = returned(m, ctx).or_else(|| reason_of(m, ctx)) {
                return Some(OwnMove::AskBack(q));
            }
        }
    }
    let seed = g.sim.world().params.seed;
    if draw_below(seed, stream::TALK, u64::from(me.0), SALT ^ u64::from(asker.0), now.0, 100) >= u32::from(bearing.adds) {
        return None;
    }
    let reg = super::direct(turn.plan().register);
    let told = matches!(m.act, MAct::Assert | MAct::Report);
    if told {
        if let Some(plan) = crate::answers::statement::tie_plan(me, asker, now, reg, g, m) {
            return Some(OwnMove::Tie(plan));
        }
    }
    if let Some(plan) = related(m, heard, me, asker, g, now, reg, tr) {
        return Some(OwnMove::Related(plan));
    }
    // its own need is said once in a talk, of work alone, and is no part of another matter: a denial, a need or a job just
    // told, or a price that waits for its answer
    let need = legend::concept("Need")?;
    let other_matter = g.quote.is_some_and(|q| q.me == me && q.asker == asker)
        || turn.parts.iter().any(|p| p.said.plan.utt.content.as_ref().is_some_and(|c| c.neg || c.pred == lingua::concepts::Concept::Need || c.coins.is_some()));
    if !of_work(m) || other_matter || ctx.deed_asked(need) {
        return None;
    }
    let ask = crate::answers::news::Ask { me, asker, now, reg, g, mentioned: &[] };
    let plan = crate::answers::news::own_need(&ask)?;
    ctx.note_deed_asked(need);
    Some(OwnMove::Need(plan))
}

/// Whether the answer says only that it is not known, with nothing it is about.
fn bare_unknown(turn: &Turn) -> bool {
    turn.parts.iter().all(|p| p.said.plan.certainty == Certainty::DontKnow && p.said.plan.utt.content.is_none())
}

/// An event of a line, with its roles.
type Held<'a> = (Concept, &'a [(Role, lingua::mcl::NodeId)]);

/// The root event of a line when it says how one is (feeling, or a state of the legend), said plainly (no "can", no
/// "should").
fn state(m: &Message) -> Option<Held<'_>> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let how = implied::is_state(*concept) || legend::name_of(*concept) == "Feel";
    (attrs.modality == Modality::None && !attrs.negative && how).then_some((*concept, roles.as_slice()))
}

/// Whether a feeling of the legend is named in the line.
fn names_a_feeling(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
        if legend::get(*concept).is_some_and(|e| e.class == legend::Class::Feeling)))
}

/// Whether the doer of the event, or what is said to be so, is `who`.
fn of_one(m: &Message, roles: &[(Role, lingua::mcl::NodeId)], who: Ent) -> bool {
    roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Theme) && m.nodes.get(usize::from(id.0)) == Some(&Node::En(who.clone())))
}

/// The visitor asked how the resident is: the same is asked of the visitor, once in a talk. A question that
/// names the visitor ("Do you like me?") is not turned round.
fn returned(m: &Message, ctx: &mut Context) -> Option<Message> {
    if !matches!(m.act, MAct::AskIf | MAct::AskWh) || m.nodes.iter().any(|n| *n == Node::En(Ent::Speaker)) {
        return None;
    }
    let (concept, roles) = state(m)?;
    // "How do you feel?" asks for the feeling; any other state has to name one, or give a bad side.
    let how = legend::name_of(concept) == "Feel" || names_a_feeling(m) || listener_side(m) == Some(false);
    if !how || !of_one(m, roles, Ent::Addressee) || ctx.deed_asked(concept) {
        return None;
    }
    ctx.note_deed_asked(concept);
    Some(m.clone())
}

/// The visitor told of a bad state or feeling of their own: why that is so is asked, once in a talk.
fn reason_of(m: &Message, ctx: &mut Context) -> Option<Message> {
    if m.act != MAct::Assert {
        return None;
    }
    let (concept, roles) = state(m)?;
    // A bad side of the dictionary, or a feeling it gives no good side to.
    let side = speaker_side(m);
    let bad = side == Some(false) || (side.is_none() && names_a_feeling(m));
    if !bad || !of_one(m, roles, Ent::Speaker) || roles.iter().any(|(r, _)| *r == Role::Cause) || ctx.deed_asked(concept) {
        return None;
    }
    let mut q = m.clone();
    for n in &mut q.nodes {
        match n {
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            _ => {}
        }
    }
    let asked = lingua::mcl::NodeId(u8::try_from(q.nodes.len()).ok()?);
    let Some(Node::Ev { roles, .. }) = q.nodes.first_mut() else { return None };
    roles.push((Role::Cause, asked));
    q.nodes.push(Node::En(Ent::Asked));
    q.act = MAct::AskWh;
    let q = q.canonical();
    q.validate().ok()?;
    ctx.note_deed_asked(concept);
    Some(q)
}

/// The question of the first part of a told deed that was left open, once in a talk for its verb. Of a wrong every part
/// is asked in turn; of any other deed only who or what the line itself leaves unknown.
fn open_role(m: &Message, ctx: &mut Context) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != MAct::Assert || attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) || ctx.deed_asked(*concept) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    // one's own deed is asked about where the statement is answered (`answers/statement/uptake.rs`)
    if at(Role::Agent) == Some(&Node::En(Ent::Speaker)) {
        return None;
    }
    let name = legend::name_of(*concept);
    let mut deed = lingua::mcl::gist::Gist::new(name);
    deed.patient = world::Who::Someone;
    let wrong = world::About::wrong(&deed);
    let unknown = roles.iter().any(|(r, _)| matches!(r, Role::Agent | Role::Theme) && at(*r) == Some(&Node::En(Ent::Unknown)));
    if !wrong && !unknown {
        return None;
    }
    let nodes = crate::answers::statement::heeds::open_part(m)?;
    let q = Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).ok()?;
    q.validate().ok()?;
    ctx.note_deed_asked(*concept);
    Some(q)
}

/// Whether the answer gives the resident's own name: what was asked is its name, however the line was read.
fn names_itself(turn: &Turn, me: PersonId, g: &Ground) -> bool {
    let own = g.sim.world().people.get(me.index()).map(|p| p.name.as_str());
    let said = crate::speech::default_tongue().said(turn.plan()).0;
    matches!(said.names.as_slice(), [name] if Some(name.as_str()) == own) && said.nodes.contains(&Node::En(Ent::Speaker))
}

/// The visitor asked the resident's name, work or home: the same is asked back of one of whom it is not held.
fn ask_back(m: &Message, named_itself: bool, ctx: &mut Context, tr: &Trade) -> Option<Message> {
    if !matches!(m.act, MAct::AskWh) || !m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Addressee))) {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if attrs.modality != Modality::None {
        return None;
    }
    let asks_after_the_hearer = roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    let asked_thing = roles.iter().any(|(_, id)| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked)));
    let named = |name: &str| m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } | Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == name));
    let kind = if named("Name") || named_itself {
        Kind::Name
    } else if named("Job") || (legend::name_of(*concept) == "Do" && asks_after_the_hearer && asked_thing) {
        Kind::Trade
    } else if matches!(legend::name_of(*concept), "Live" | "Come") && asks_after_the_hearer && asked_thing {
        Kind::Origin
    } else {
        return None;
    };
    if tr.facts.iter().any(|f| f.said.kind == kind) || ctx.deed_asked(*concept) {
        return None;
    }
    // a question of its own that the visitor let pass is not followed by another
    let marker = |k: Kind| legend::concept(match k { Kind::Name => "Name", Kind::Trade => "Job", _ => "Home" });
    if [Kind::Name, Kind::Trade, Kind::Origin].into_iter().any(|k| marker(k).is_some_and(|c| ctx.deed_asked(c)) && !tr.facts.iter().any(|f| f.said.kind == k)) {
        return None;
    }
    if let Some(c) = marker(kind) {
        ctx.note_deed_asked(c);
    }
    let plan = match kind {
        Kind::Name => super::naming::ask_name(Register::Plain),
        _ => crate::player_facts::question_plan(kind)?,
    };
    ctx.note_deed_asked(*concept);
    Some(crate::speech::default_tongue().said(&plan).0)
}

/// Whether the line speaks of the thing or the person too: the two share a thing, a kind, a place or a person.
fn on_the_matter(line: &Message, claim: &Message, g: &Ground) -> bool {
    let people = &g.sim.world().people;
    line.nodes.iter().any(|n| match n {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => claim.nodes.iter()
            .any(|c| matches!(c, Node::En(Ent::Desc { concept: x, .. } | Ent::Kind(x)) if x == concept)),
        Node::En(Ent::Name(k)) => line.names.get(usize::from(*k)).and_then(|name| people.iter().find(|p| p.name == *name))
            .is_some_and(|p| claim.nodes.contains(&Node::En(Ent::Person(p.id.0)))),
        _ => false,
    })
}

/// A belief on the matter of the line that interests the resident and that this listener has not been told.
#[allow(clippy::too_many_arguments)]
fn related(m: &Message, heard: &Heard, me: PersonId, asker: PersonId, g: &Ground, now: GameTime, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let interest = heard.appraisal.map_or_else(|| crate::interest::interest_in_message(me, m, g), |a| a.interest);
    if interest < RELATED_FROM || tr.suspicion >= WARY_FROM {
        return None;
    }
    let ask = crate::answers::news::Ask { me, asker, now, reg, g, mentioned: &[] };
    crate::answers::hush::held_of(&g.soc.minds, me)
        .filter(|h| h.teller != Some(asker) && on_the_matter(m, h.claim.message(), g))
        .find_map(|h| crate::answers::news::belief_line(&ask, h).filter(|plan| !tr.reports.contains(&crate::answers::news::report_id(plan))))
}

/// Whether the line is about work, and asks neither what one should do nor where something is.
fn of_work(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    let where_is = roles.iter().any(|(r, id)| *r == Role::Place && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked)));
    attrs.modality != Modality::Should && !where_is
        && m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } | Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
            if of_trade(*concept)))
}

/// A trade, or work and its kinds.
fn of_trade(c: Concept) -> bool {
    legend::get(c).is_some_and(|e| e.class == legend::Class::Trade) || legend::concept("Work").is_some_and(|work| dict::is_a(c, work))
}

#[cfg(test)]
#[path = "own_move_tests.rs"]
mod tests;
