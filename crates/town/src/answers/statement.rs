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
use lingua::mcl::gist::Gist;
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::{Analysis, Reading, SpeechPlan};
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
    let (mut msg, _) = crate::speech::default_tongue().heard(r);
    // what the deed told of amounts to (`wrongdoing.rs`)
    if t.tr.appraise {
        msg = crate::wrongdoing::normalise(&msg, t.asker, t.me, t.g);
    }
    if msg.validate().is_err() {
        return None;
    }
    if distrusts(&msg) {
        let reply = crate::answers::social::trusts(t.me, t.asker, t.g, t.reg);
        return Some(Reaction { plans: vec![reply.plan], basis: reply.basis, words: reply.words });
    }
    affront::react(t, r, &msg, ctx)
        .or_else(|| third::react(t, r, &msg))
        .or_else(|| debt_told(t, &msg))
        .or_else(|| mine::react(t, &msg))
        .or_else(|| witnessed(t, &msg))
        .or_else(|| bid_on_condition(t, &msg))
        .or_else(|| sympathy(t, &msg))
        .or_else(|| kind_word(t, &msg))
}

/// "I hope you feel better.", "It was nice talking to you.": a good wish for the listener, or a good word on the talk, is
/// thanked.
fn kind_word(t: &Told, m: &Message) -> Option<Reaction> {
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let good = |n: Option<&Node>| matches!(n, Some(Node::En(Ent::Desc { concept, .. })) if matches!(lingua::mcl::legend::name_of(*concept), "Good" | "Better"));
    let kind = match m.nodes.first()? {
        Node::Op { op: lingua::mcl::Op::Wants, args } if args.len() == 2 => node(&args[0]) == Some(&Node::En(Ent::Speaker))
            && matches!(node(&args[1]), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Theme) && node(id) == Some(&Node::En(Ent::Addressee)))
                && roles.iter().any(|(r, id)| *r == Role::Quality && good(node(id)))),
        Node::Ev { concept, roles, attrs } => lingua::mcl::legend::name_of(*concept) == "Seem" && !attrs.negative
            && roles.iter().any(|(r, id)| *r == Role::Quality && good(node(id)))
            && roles.iter().any(|(r, id)| *r == Role::Topic && matches!(node(id), Some(Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Talk")),
        _ => false,
    };
    kind.then(|| Reaction { plans: vec![Say::bare(Act::Thank).register(t.reg).said()], basis: Basis::Formula, words: None })
}

/// "I owe you 2 coins.": the resident keeps its own ledger; a debt it does not hold is denied.
fn debt_told(t: &Told, m: &Message) -> Option<Reaction> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let is = |r: Role, e: Ent| roles.iter().any(|(x, id)| *x == r && m.nodes.get(usize::from(id.0)) == Some(&Node::En(e.clone())));
    if m.act != MAct::Assert || attrs.negative || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) || lingua::mcl::legend::name_of(*concept) != "Owe"
        || !is(Role::Agent, Ent::Speaker) || !is(Role::Recipient, Ent::Addressee)
    {
        return None;
    }
    if t.tr.debts.iter().any(|d| d.by == t.asker && d.to == t.me && d.state != crate::answers::families::DebtState::Kept) {
        return Some(Reaction { plans: vec![know(t.reg)], basis: Basis::Formula, words: None });
    }
    let words = lingua::response::Response::NothingOwed { mine: false };
    Some(Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) })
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

/// Whether what the line's event takes is a person: one named, or of a kind of person.
fn lost_someone(m: &Message) -> bool {
    let Some(person) = lingua::mcl::legend::concept("Person") else { return false };
    let Some((roles, _)) = event(m) else { return false };
    roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Patient)).any(|(_, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Name(_) | Ent::Person(_))) => true,
        Some(Node::En(Ent::Desc { concept, .. })) => dict::is_a(*concept, person),
        _ => false,
    })
}

/// "I am sorry to hear that." or "I am glad." for what the speaker tells of their own that is bad or good.
fn sympathy(t: &Told, msg: &Message) -> Option<Reaction> {
    if msg.act != MAct::Assert || negative(msg) {
        return None;
    }
    // "Today I'm exhausted.": what somebody can help with is met with that help (`infer::meet`)
    if t.tr.infer && crate::infer::offer_in(msg).is_some_and(|o| o != crate::infer::Offer::Help) {
        return None;
    }
    // A thing lost is left to the older reaction, which is as sorry and asks where; a person lost is only mourned.
    let lost = matches!(msg.nodes.first(), Some(Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Lose");
    if lost && !lost_someone(msg) {
        return None;
    }
    // A deed the town judges is no loss or luck of the one who did it. A loss is borne, not done: the town weighs it, and
    // the one who bears it is still mourned with.
    if let Some(Node::Ev { concept, .. }) = msg.nodes.first() {
        if !lost && Gist::new(lingua::mcl::legend::name_of(*concept)).gravity() > 0 {
            return None;
        }
    }
    let quality = if speaker_side(msg)? { Quality::Good } else { Quality::Bad };
    // sorrow is never curt: "Too bad." is no comfort
    let reg = if quality == Quality::Bad { Register::Plain } else { t.reg };
    Some(Reaction { plans: vec![crate::reply::reaction::acknowledge(quality, reg)], basis: Basis::Formula, words: None })
}

/// The reaction to a told line, or none: then the bare acknowledgement stands.
pub(crate) fn react(t: &Told, r: &Reading, ctx: &mut Context) -> Option<Reaction> {
    let (msg, _) = crate::speech::default_tongue().heard(r);
    // a promise is a promise however its act was read
    if msg.validate().is_ok() {
        if let Some(said) = stance::promise(t, &msg) {
            return Some(said);
        }
    }
    if msg.act != MAct::Assert || msg.validate().is_err() {
        return None;
    }
    // What a statement is weighed against: the query's records, then the dispatch of its question, then a relation of one filler.
    let weighed = || check(t, &msg).or_else(|| weigh::through_dispatch(t, r, &msg, ctx)).or_else(|| correct::correction(t, &msg));
    // A statement that values the listener: a good side is thanked, whatever the self model holds of it (a compliment is never
    // echoed or denied); a bad side is weighed as its question and only a denial of it stands, else it is met curtly.
    let mine = of_my_work(t, &msg);
    let reaction = match listener_side(&mine) {
        Some(true) => valued(t, &mine).or_else(weighed),
        Some(false) => weighed().filter(denies).or_else(|| valued(t, &mine)),
        None => weighed(),
    };
    concealing(t, &msg).or_else(|| charged(t, &msg)).or(reaction).or_else(|| held::known(t, r, &msg)).or_else(|| stance::lack(t, &msg)).or_else(|| short_of(t, &msg)).or_else(|| stance::disputed(t, &msg))
        .or_else(|| uptake::tie(t, &msg))
        .or_else(|| uptake::deed_asked(t, r, &msg, ctx)).or_else(|| uptake::asked_back(t, &msg, ctx))
        .or_else(|| stance::journey(t, &msg, ctx)).or_else(|| news_heard(t, &msg)).or_else(|| uptake::told_of_self(t, r, &msg))
        .or_else(|| stance::judged(t, &msg)).or_else(|| uptake::remark(t, &msg)).or_else(|| stance::coming(t, &msg))
}

/// "I think you are hiding something from me.": granted by one who has just refused to say, else denied.
fn concealing(t: &Told, msg: &Message) -> Option<Reaction> {
    let root = match msg.nodes.first()? {
        Node::Op { op: lingua::mcl::Op::Believes, args } => msg.nodes.get(usize::from(args.last()?.0))?,
        node => node,
    };
    let Node::Ev { concept, roles, attrs } = root else { return None };
    let you = roles.iter().any(|(r, id)| *r == Role::Agent && msg.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    if attrs.negative || !you || lingua::mcl::legend::name_of(*concept) != "Conceal" {
        return None;
    }
    if !t.tr.again.is_some_and(|p| p.utt.act == Act::Refuse) {
        return Some(Reaction { plans: vec![Say::bare(Act::Refuse).register(t.reg).said()], basis: Basis::SelfModel, words: None });
    }
    let plans = vec![crate::answers::nonanswer::not_told(t.me, t.asker, t.g)];
    Some(Reaction { plans, basis: Basis::SelfModel, words: None })
}

/// "You said you had no bread.": a charge of a word on a ware, met with what the counter holds.
fn charged(t: &Told, msg: &Message) -> Option<Reaction> {
    let Some(Node::Op { op: lingua::mcl::Op::Says, args }) = msg.nodes.first() else { return None };
    let at = |id: &NodeId| msg.nodes.get(usize::from(id.0));
    if args.first().and_then(at) != Some(&Node::En(Ent::Addressee)) {
        return None;
    }
    let Some(Node::Ev { concept, roles, .. }) = args.get(1).and_then(at) else { return None };
    if lingua::mcl::legend::name_of(*concept) != "Have" {
        return None;
    }
    let (_, theme) = roles.iter().find(|(r, _)| *r == Role::Theme)?;
    let Some(Node::En(Ent::Desc { concept, .. })) = at(theme) else { return None };
    let ware = lingua::concepts::from_mcl(*concept)?;
    let stock = crate::reply::kind_for(ware, t.me, t.g, true)?;
    let line = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(ware)).register(t.reg);
    let line = if crate::reply::own_things(t.g, t.me, stock).is_empty() { line.no() } else { line };
    Some(Reaction { plans: vec![line.said()], basis: Basis::World("stock"), words: None })
}

/// "Nice shop." said where the listener works: the place spoken of as known is theirs.
fn of_my_work(t: &Told, msg: &Message) -> Message {
    let mut out = msg.clone();
    let Some(work) = t.g.sim.world().people.get(t.me.index()).map(|p| p.work) else { return out };
    let Ok(holder) = u8::try_from(out.nodes.len()) else { return out };
    let at = super::place::Ask { me: t.me, asker: t.asker, now: t.now, reg: t.reg, g: t.g };
    // only what is said of a quality is praise or blame ("I was here yesterday." speaks of no one's place)
    if !event(msg).is_some_and(|(roles, _)| roles.iter().any(|(r, _)| *r == Role::Quality)) {
        return out;
    }
    let Some(place) = lingua::mcl::legend::concept("Place") else { return out };
    // only a place: a ware sold there is not spoken of as theirs
    let found = out.nodes.iter().position(|n| matches!(n, Node::En(Ent::Desc { concept, of: None, given: true, .. })
        if dict::is_a(*concept, place) && lingua::concepts::from_mcl(*concept).is_some_and(|c| super::place::meant(&at,
            &lingua::say::Arg::Thing { concept: c, det: lingua::marks::Det::The, referent: None }) == Some(work))));
    if let Some(i) = found {
        if let Node::En(Ent::Desc { of, .. }) = &mut out.nodes[i] {
            *of = Some(NodeId(holder));
        }
        out.nodes.push(Node::En(Ent::Addressee));
    }
    out
}

/// "We are out of bread.": a ware said to be lacking is met with whether the one told has it.
fn short_of(t: &Told, msg: &Message) -> Option<Reaction> {
    let (roles, attrs) = event(msg)?;
    let past = matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)));
    if !attrs.negative || past || !matches!(msg.nodes.first(), Some(Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Have") {
        return None;
    }
    let (_, theme) = roles.iter().find(|(r, _)| *r == Role::Theme)?;
    let Some(Node::En(Ent::Desc { concept, .. })) = msg.nodes.get(usize::from(theme.0)) else { return None };
    let ware = lingua::concepts::from_mcl(*concept)?;
    let stock = crate::reply::kind_for(ware, t.me, t.g, true)?;
    let line = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(ware)).register(t.reg);
    let line = if crate::reply::own_things(t.g, t.me, stock).is_empty() { line.no() } else { line };
    Some(Reaction { plans: vec![line.said()], basis: Basis::World("stock"), words: None })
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
mod confided;
mod correct;
mod held;
mod mine;
mod stance;
pub(crate) mod heeds;
mod third;
mod uptake;
pub(crate) use uptake::tie_plan;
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

/// What the speaker only heard and the listener holds nothing of is news to them.
fn news_heard(t: &Told, msg: &Message) -> Option<Reaction> {
    let words = lingua::response::Response::Learnt;
    // A sight of the speaker's own that nothing held covers is news as much as what they only heard.
    let saw = matches!(msg.nodes.first(), Some(Node::Ev { concept, roles, attrs }) if lingua::mcl::legend::name_of(*concept) == "See"
        && !attrs.negative && matches!(attrs.tense, Some((Tense::Past, _)))
        && roles.iter().any(|(x, id)| *x == Role::Agent && msg.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker))));
    (msg.certainty == lingua::mcl::Certainty::Heard || (saw && uptake::forthcoming(t)))
        .then(|| Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Told(t.asker), words: Some(words) })
}

#[cfg(test)]
#[path = "statement_tests.rs"]
mod tests;
