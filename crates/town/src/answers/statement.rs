//! What a resident says to a statement of the visitor's that no older rule took (docs/lingua.md 22.23): the reaction the
//! resident's own knowledge decides, in this order.
//!
//! 1. A present statement about the listener, the town or the world is put to the query as the yes-or-no question with the
//!    same content (`query::ask`): a record that agrees is confirmed (the record said back to a remark about the listener;
//!    "I know." of a fact of the town), a record that contradicts is the correction ("I am not tired.").
//!    Where the query holds nothing, the same statement as a question goes through the whole dispatch of a typed question,
//!    dry (`weigh`): an answer that denies what was said is the correction.
//! 2. A statement that values the listener, or what is theirs, by a quality or a verb with a good or a bad side (the
//!    dictionary's ladder to Good and Bad, `lingua::mcl::dict`) is thanked, or met curtly.
//! 3. A statement the resident already holds (a belief that covers the claim, a record of the memory) is known: "I know.",
//!    and who told it when that is known.
//! 4. A past deed the visitor tells of themself is asked about, as the town asks about any claim (`Claim::question`):
//!    where, or who, and never twice in one talk. The answer to it is a fragment the talk completes (`speech/expect.rs`).
//!
//! No rule names a concept or a word: the classes are a record that agrees or contradicts, a held claim, a deed and the
//! roles its event takes.
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register, Time};
use lingua::mcl::gist::{Gist, Stance};
use lingua::mcl::rungs::Facet;
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::{Analysis, LanguageContext, Reading, SpeechPlan};
use world::About;

use super::query::{self, Found, Query};
use super::Said as _;
use crate::basis::Basis;
use crate::reply::Trade;
use crate::speech::Ground;

/// The one who answers, the one told, and what the town gives to a reply.
pub(crate) struct Told<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
    /// The line as analysed, and what the reply to it was given, so that the statement can be put as a question to the
    /// same dispatch (`weigh`).
    pub heard: &'a Analysis,
    pub whole: bool,
    pub bias: i8,
}

/// What is said to the statement, part by part, and what it rests on.
pub(crate) struct Reaction {
    pub plans: Vec<SpeechPlan>,
    pub basis: Basis,
    /// The fixed words the first sentence is said with, when the language has them for it.
    pub words: Option<lingua::response::Response>,
}

/// What a told line is met with before any doubt or bare acknowledgement: distrust, an affront or praise, news of a third
/// person, and the speaker's own sorrow or gladness.
pub(crate) fn told(t: &Told, r: &Reading, ctx: &mut Context) -> Option<Reaction> {
    let (msg, _) = crate::speech::default_tongue().heard(r);
    if msg.validate().is_err() {
        return None;
    }
    if distrusts(&msg) {
        let reply = crate::answers::social::trusts(t.me, t.asker, t.g, t.reg);
        return Some(Reaction { plans: vec![reply.plan], basis: reply.basis, words: reply.words });
    }
    affront::react(t, r, &msg, ctx)
        .or_else(|| third::react(t, r, &msg))
        .or_else(|| witnessed(t, &msg))
        .or_else(|| bid_on_condition(t, &msg))
        .or_else(|| sympathy(t, &msg))
}

/// "I saw it.": the claim the speaker told before is believed the more for it.
fn witnessed(t: &Told, msg: &Message) -> Option<Reaction> {
    let words = lingua::response::Response::Believed;
    (t.tr.claimed && crate::speech::saw_it(msg)).then(|| Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Told(t.asker), words: Some(words) })
}

/// "I would buy it if it was cheaper.": a purchase of the speaker's under a condition, of a thing the line does not name.
fn bid_on_condition(t: &Told, m: &Message) -> Option<Reaction> {
    if !matches!(m.nodes.first(), Some(Node::Op { op: lingua::mcl::Op::If(_), .. })) {
        return None;
    }
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let buys = |n: &Node| {
        let Node::Ev { concept, roles, .. } = n else { return false };
        let has = |r: Role, e: Ent| roles.iter().any(|(x, id)| *x == r && node(id) == Some(&Node::En(e.clone())));
        lingua::mcl::legend::name_of(*concept) == "Buy" && has(Role::Agent, Ent::Speaker) && has(Role::Theme, Ent::Unknown)
    };
    let words = lingua::response::Response::WhichItem;
    m.nodes.iter().any(buys).then(|| Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) })
}

/// "I don't trust you.": the trust of the one addressed, denied by the speaker.
fn distrusts(m: &Message) -> bool {
    let Some(Node::Op { op: lingua::mcl::Op::Not, args }) = m.nodes.first() else { return false };
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Ev { roles, .. }) = args.first().and_then(|id| node(id)) else { return false };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(id));
    let Some(trust) = lingua::mcl::legend::concept("Trust") else { return false };
    matches!(role(Role::Agent), Some(Node::En(Ent::Speaker)))
        && matches!(role(Role::Theme), Some(Node::En(Ent::Desc { concept, of: Some(h), .. })) if *concept == trust && matches!(node(h), Some(Node::En(Ent::Addressee))))
}

/// "I am sorry to hear that." or "I am glad." for what the speaker tells of their own that is bad or good.
fn sympathy(t: &Told, msg: &Message) -> Option<Reaction> {
    if msg.act != MAct::Assert || negative(msg) {
        return None;
    }
    // A loss is left to the older reaction, which is as sorry and asks where it was lost.
    if matches!(msg.nodes.first(), Some(Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Lose") {
        return None;
    }
    // A deed the town judges is no loss or luck of the one who did it.
    if let Some(Node::Ev { concept, .. }) = msg.nodes.first() {
        if Gist::new(lingua::mcl::legend::name_of(*concept)).gravity() > 0 {
            return None;
        }
    }
    let quality = if speaker_side(msg)? { Quality::Good } else { Quality::Bad };
    Some(Reaction { plans: vec![crate::reply::reaction::acknowledge(quality, t.reg)], basis: Basis::Formula, words: None })
}

/// The reaction to a told line, or none: then the bare acknowledgement stands.
pub(crate) fn react(t: &Told, r: &Reading, ctx: &mut Context) -> Option<Reaction> {
    let (msg, _) = crate::speech::default_tongue().heard(r);
    if msg.act != MAct::Assert || msg.validate().is_err() {
        return None;
    }
    // What a statement is weighed against: the query's records, then the dispatch of its question, then a relation of one filler.
    let weighed = || check(t, &msg).or_else(|| weigh::through_dispatch(t, r, &msg, ctx)).or_else(|| correct::correction(t, &msg));
    // A statement that values the listener: a good side is thanked, whatever the self model holds of it (a compliment is never
    // echoed or denied); a bad side is weighed as its question and only a denial of it stands, else it is met curtly.
    let reaction = match listener_side(&msg) {
        Some(true) => valued(t, &msg).or_else(weighed),
        Some(false) => weighed().filter(denies).or_else(|| valued(t, &msg)),
        None => weighed(),
    };
    reaction.or_else(|| known(t, r, &msg)).or_else(|| deed_asked(t, r, &msg, ctx)).or_else(|| news_heard(t, &msg))
}

pub(super) fn event(m: &Message) -> Option<(&Vec<(Role, NodeId)>, &lingua::mcl::Attrs)> {
    match m.nodes.first() {
        Some(Node::Ev { roles, attrs, .. }) => Some((roles, attrs)),
        _ => None,
    }
}

fn mentions(m: &Message, is: impl Fn(&Ent) -> bool) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(e) if is(e)))
}

/// The same line with its sign turned: what a record that contradicts it would say.
fn flipped(m: &Message) -> Message {
    let mut out = m.clone();
    if let Some(Node::Ev { attrs, .. }) = out.nodes.first_mut() {
        attrs.negative = !attrs.negative;
    }
    out
}

pub(super) fn negative(m: &Message) -> bool {
    event(m).is_some_and(|(_, attrs)| attrs.negative)
}

/// Rule 1: what is told of the listener, the town or the world is checked against what the query holds.
fn check(t: &Told, msg: &Message) -> Option<Reaction> {
    let (_, attrs) = event(msg)?;
    let present = attrs.tense.is_none_or(|(tense, _)| tense == Tense::Now) && attrs.modality == Modality::None;
    let open = mentions(msg, |e| matches!(e, Ent::Unknown | Ent::Asked));
    if !present || open || weigh::describes(msg) || mentions(msg, |e| *e == Ent::Speaker) {
        return None;
    }
    let about_listener = mentions(msg, |e| *e == Ent::Addressee);
    let q = Query { me: t.me, asker: t.asker, now: t.now, g: t.g, tr: t.tr };
    let mut question = msg.clone();
    question.act = MAct::AskIf;
    let mut found: Vec<Found> = query::ask(&q, &question);
    found.extend(query::ask(&q, &flipped(&question)));
    // The record that settles it: the first of those that say the same or the opposite, the resident's own sight first.
    let (record, said) = found.into_iter().find_map(|f| query::said_unasked(&q, &f, t.reg).map(|p| (f, p)))?;
    // A record that describes its subject otherwise is not the line told: another trade of theirs corrects it, another
    // quality says nothing of it.
    match otherwise(msg, &record.message) {
        Some(true) => return Some(Reaction { plans: vec![said], basis: record.basis, words: None }),
        Some(false) => return None,
        None => {}
    }
    let agrees = negative(&record.message) == negative(msg);
    // A statement about the town or the world that is true is known; one about the listener is confirmed by the record said back.
    let plans = if agrees && !about_listener { vec![know(t.reg)] } else { vec![said] };
    Some(Reaction { plans, basis: record.basis, words: None })
}

/// Whether an answer describes the subject of a told line otherwise than the line did: `Some(true)` when both name a trade,
/// which corrects the line; `Some(false)` when the answer says something else or nothing of the kind, which settles nothing.
pub(super) fn otherwise(told: &Message, held: &Message) -> Option<bool> {
    let told = described(told)?;
    match described(held) {
        Some(held) if held == told || dict::is_a(held, told) => None,
        Some(held) => Some(is_trade(told) && is_trade(held)),
        None => Some(false),
    }
}

/// What the clause says its subject is.
fn described(m: &Message) -> Option<lingua::mcl::Concept> {
    let (roles, _) = event(m)?;
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Quality)?;
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Desc { concept, .. }) => Some(*concept),
        Node::En(Ent::Kind(c)) => Some(*c),
        _ => None,
    }
}

fn is_trade(c: lingua::mcl::Concept) -> bool {
    lingua::mcl::legend::get(c).is_some_and(|e| e.class == lingua::mcl::legend::Class::Trade)
}

mod affront;
mod correct;
mod third;
mod weigh;

/// Which side a concept stands on: good when the dictionary's ladder leads from it to Good, or from its opposite to Bad;
/// bad the other way round. `None` where the data gives no side (a mood such as Kind and Cruel has none yet).
fn side(c: lingua::mcl::Concept) -> Option<bool> {
    let anchor = |name: &str| lingua::mcl::legend::concept(name);
    let (good, bad) = (anchor("Good")?, anchor("Bad")?);
    let leads = |c, to| dict::is_a(c, to);
    let opposites = dict::related(c, Rel::Opposite);
    let up = leads(c, good) || opposites.iter().any(|&o| leads(o, bad));
    let down = leads(c, bad) || opposites.iter().any(|&o| leads(o, good));
    (up != down).then_some(up)
}

/// The sides the line gives to `whose` (the listener or the speaker): of the verb, and of the qualities said of them or of
/// what is theirs.
fn sides_of(m: &Message, whose: &Ent) -> Vec<bool> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return Vec::new() };
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let is_whose = |n: Option<&Node>| matches!(n, Some(Node::En(e)) if e == whose);
    // Whose the thing is: theirs, or of theirs ("your place").
    let theirs = |n: Option<&Node>| match n {
        Some(Node::En(Ent::Desc { of: Some(h), .. })) => is_whose(node(h)),
        other => is_whose(other),
    };
    let about = roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Patient | Role::Theme | Role::Topic) && theirs(node(id)));
    if !about {
        return Vec::new();
    }
    let mut found: Vec<Option<bool>> = vec![side(*concept)];
    for (role, id) in roles {
        match node(id) {
            Some(Node::En(Ent::Desc { concept, qualities, .. })) => {
                found.extend(qualities.iter().map(|&q| side(q)));
                if *role == Role::Quality {
                    found.push(side(*concept));
                }
            }
            Some(Node::En(Ent::Kind(c))) if *role == Role::Quality => found.push(side(*c)),
            _ => {}
        }
    }
    found.into_iter().flatten().map(|s| s != attrs.negative).collect()
}

/// The one side the line gives to the listener, when it gives one and no other.
pub(crate) fn listener_side(m: &Message) -> Option<bool> {
    one_side(m, &Ent::Addressee)
}

/// The same of what the speaker says of themselves or of what is theirs.
pub(crate) fn speaker_side(m: &Message) -> Option<bool> {
    one_side(m, &Ent::Speaker)
}

fn one_side(m: &Message, whose: &Ent) -> Option<bool> {
    let sides = sides_of(m, whose);
    let first = *sides.first()?;
    (sides.iter().all(|&s| s == first) && !mentions(m, |e| matches!(e, Ent::Unknown | Ent::Asked))).then_some(first)
}

/// Whether what is said denies something: a negated clause or a refusal.
fn denies(r: &Reaction) -> bool {
    r.plans.first().is_some_and(|p| p.utt.act == Act::Refuse || p.utt.content.as_ref().is_some_and(|c| c.neg))
}

/// A statement that values the listener or what is theirs: the good side is thanked, the bad side met with sorrow. The
/// reply moves nothing by itself (no relation is changed here: that is the engine's own operation, not this reply's).
fn valued(t: &Told, msg: &Message) -> Option<Reaction> {
    let sides = sides_of(msg, &Ent::Addressee);
    let first = *sides.first()?;
    if sides.iter().any(|&s| s != first) || mentions(msg, |e| matches!(e, Ent::Unknown | Ent::Asked)) {
        return None;
    }
    let plan = if first {
        lingua::response::Response::Appreciate.plan(t.reg)
    } else {
        crate::reply::reaction::acknowledge(Quality::Bad, t.reg)
    };
    Some(Reaction { plans: vec![plan], basis: Basis::Formula, words: None })
}

/// "I know.": the statement is held already.
pub(super) fn know(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).register(reg).said()
}

/// "You told me.", "Mira told me.": who the statement was had from.
fn told_me(reg: Register, by: Np) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Tell).agent(by).patient(Np::Speaker).time(Time::Earlier).register(reg).said()
}

/// Rule 2: a belief that covers the claim, or a record of the memory that covers the line.
fn known(t: &Told, r: &Reading, msg: &Message) -> Option<Reaction> {
    // A line with a part that was not taken in ("I came from the city.") is not the one held, however its other parts agree.
    if mentions(msg, |e| *e == Ent::Unknown) {
        return None;
    }
    let people = &t.g.sim.world().people;
    let met = crate::hear::met(people, &t.g.soc.minds, t.me);
    let hearing = crate::hear::Hearing { listener: t.me, speaker: t.asker, trust: 0, now: t.now, known: &met, likely: None };
    let claim = crate::hear::normalise_with(r, &hearing, t.tr.wide_memory, 100).ok()?.held.claim;
    let by = |teller: PersonId| if teller == t.asker { Some(Np::Addressee) } else { people.get(teller.index()).map(|p| Np::Name(p.name.clone())) };
    let said = |teller: Option<PersonId>, basis: Basis| {
        let mut plans = vec![know(t.reg)];
        plans.extend(teller.and_then(by).map(|np| told_me(t.reg, np)));
        Some(Reaction { plans, basis, words: None })
    };
    // What this very line put into the resident's mind (the town keeps a told line before it is answered) is not yet known.
    let line = t.tr.heard.unwrap_or(t.now);
    let before = |held: &know::Held| !(held.teller == Some(t.asker) && held.acquired >= line);
    if let Some(held) = t.g.soc.minds.held(t.me, &claim).filter(|h| before(h)) {
        let teller = held.teller.filter(|&p| p != t.me);
        return said(teller, teller.map_or(Basis::Inferred("known"), Basis::Told));
    }
    let bound = crate::memory::bound(msg, t.asker, t.me)?;
    let record = t.tr.memory?.of(t.me).into_iter().find(|m| m.msg.covers(&bound))?;
    said(record.from.filter(|&p| p != t.me), Basis::Mem(record.fp))
}

/// What the speaker only heard and the listener holds nothing of is news to them.
fn news_heard(t: &Told, msg: &Message) -> Option<Reaction> {
    let words = lingua::response::Response::Learnt;
    (msg.certainty == lingua::mcl::Certainty::Heard)
        .then(|| Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Told(t.asker), words: Some(words) })
}

/// Rule 3: a past deed the resident did not know of is asked about: where it was done, or who did it.
fn deed_asked(t: &Told, r: &Reading, msg: &Message, ctx: &mut Context) -> Option<Reaction> {
    let (roles, attrs) = event(msg)?;
    if attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let doer = roles.iter().find(|(role, _)| *role == Role::Agent).and_then(|(_, id)| msg.nodes.get(usize::from(id.0)));
    if !matches!(doer, Some(Node::En(Ent::Speaker))) {
        return None;
    }
    let people = &t.g.sim.world().people;
    let met = crate::hear::met(people, &t.g.soc.minds, t.me);
    let hearing = crate::hear::Hearing { listener: t.me, speaker: t.asker, trust: 0, now: t.now, known: &met, likely: None };
    let claim = crate::hear::normalise_with(r, &hearing, t.tr.wide_memory, 100).ok()?.held.claim;
    let role = match claim.question().gist().mode {
        Stance::Asks(Facet::Place) => Role::Place,
        Stance::Asks(Facet::Agent) => Role::Agent,
        _ => return None,
    };
    // Once in a talk: a question of this kind of deed was put, answered or not (the talk's own derived state).
    let verb = match msg.nodes.first() {
        Some(Node::Ev { concept, .. }) => *concept,
        _ => return None,
    };
    if ctx.deed_asked(verb) {
        return None;
    }
    let question = said_question(msg, role)?;
    let tongue = crate::speech::default_tongue();
    let plan = tongue.plan_of(&question, crate::reply::direct(t.reg))?;
    if tongue.realize(&plan, &LanguageContext::everything()).text.trim().is_empty() {
        return None;
    }
    ctx.note_deed_asked(verb);
    Some(Reaction { plans: vec![plan], basis: Basis::Formula, words: None })
}

/// The told deed as the question of one role, said by the resident to the visitor: "you" for who told it, the thing as known.
fn said_question(told: &Message, role: Role) -> Option<Message> {
    let mut m = told.clone();
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                Ent::Desc { given, .. } => *given = true,
                _ => {}
            }
        }
    }
    let asked = NodeId(u8::try_from(m.nodes.len()).ok()?);
    m.nodes.push(Node::En(Ent::Asked));
    let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() else { return None };
    // Only what names the deed stays (the doer, the verb, the thing); the time the visitor gave does not ride along.
    roles.retain(|(r, _)| *r != role && !matches!(r, Role::Time | Role::Until));
    roles.push((role, asked));
    m.act = MAct::AskWh;
    m.certainty = lingua::mcl::Certainty::Sure;
    let m = m.canonical();
    m.validate().ok()?;
    Some(m)
}

#[cfg(test)]
#[path = "statement_tests.rs"]
mod tests;
