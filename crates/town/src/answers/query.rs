//! One query over what the one who answers holds (docs/lingua.md 22.16). The question is a message with an asked role;
//! the answer is a record of any store whose event is the same, whose every given role agrees, and whose asked role is
//! filled. Nothing is guessed: no record, no answer, and the older arm or the ladder says what it did before.
//!
//! The sources, in a fixed order that settles ties: (0) `selfmodel`, the one who answers as messages; (1) the memory of
//! events (`Memory`, kinds deed, trade, talk and sight, as done, got or seen); (2) the beliefs of `Minds::held_of`, (3)
//! what the player said of themself (`PlayerFacts`), (4) the open requests of the board, (5) the chain and the episodes.
//! The sources 0 and 1 are read only with `Trade.basis` on; the requests (4) are read as they were before this file had a
//! contract: "Who posted the notice?", "Who will kill the boar?", "How much does the notice pay?", told only by one who
//! backs the request or holds its wish as a belief. The beliefs of what lies beyond the town are read by `believed`; the
//! other beliefs (2) and what the visitor said of themself (3) by `held`; the source 5 is not read yet.
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{Act as MAct, Certainty as MCertainty, Concept as MConcept, Ent, Message, Modality, Node, NodeId, Role, Source as MSource, Tense};

use super::modes::Family;
use crate::basis::Basis;
use crate::memory::{self, Ev, Kind, Profile};
use crate::reply::{Trade, Turn};
use crate::request::Request;
use crate::speech::Ground;

mod held;
mod beyond;
mod semantic;
mod names;
mod complete;
mod near;
pub(crate) use near::{eaten_or_drunk, near, wants_either, Near};
use beyond::{believed, forebear_of, forebear_of_me};
pub(crate) use beyond::{canon_asked, canon_found, certainty_of};
/// The one asked, the asker and the moment, with what the town gives to a reply.
pub(crate) struct Query<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
}

/// One answer found: the record as a message with the world's ids, what it rests on, how sure, the day it is of, and the
/// teller when it was told.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    pub message: Message,
    pub basis: Basis,
    pub certainty: Certainty,
}

/// A record that says something of the question: how much of it, the rank and the source it stands under, its canonical text, and
/// the record found.
#[derive(Clone, Debug)]
pub(crate) struct Cand {
    pub cover: Coverage,
    rank: u8,
    source: u8,
    text: String,
    pub found: Found,
}

impl Cand {
    /// The best of two: the one that covers more of the question, then the surer, then by the source, then by its text.
    fn order(&self, other: &Cand) -> std::cmp::Ordering {
        (self.cover.order(), self.rank, self.source, &self.text).cmp(&(other.cover.order(), other.rank, other.source, &other.text))
    }
}

/// Whether some candidate answers the question as it was asked.
fn answered(found: &[Cand]) -> bool {
    found.iter().any(|c| c.cover.is_whole())
}

const SELF: u8 = 0;
const MEMORY: u8 = 1;
const CANON: u8 = 2;
const OFFERS: u8 = 3;
const REQUESTS: u8 = 4;

fn rank(c: Certainty) -> u8 {
    match c {
        Certainty::Sure => 0,
        Certainty::Think => 1,
        Certainty::Heard => 2,
        Certainty::Guess => 3,
        Certainty::DontKnow => 4,
    }
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// The root event of a message: its concept, roles and attributes.
fn event(m: &Message) -> Option<(MConcept, &Vec<(Role, NodeId)>, &lingua::mcl::Attrs)> {
    match m.nodes.first() {
        Some(Node::Ev { concept, roles, attrs }) => Some((*concept, roles, attrs)),
        _ => None,
    }
}

/// The role a question asks for: a question word's message has exactly one.
pub(super) fn asked_role(m: &Message) -> Option<Role> {
    if m.act != MAct::AskWh {
        return None;
    }
    let (_, roles, _) = event(m)?;
    let mut asked = roles.iter().filter(|(_, id)| matches!(node(m, *id), Some(Node::En(Ent::Asked)))).map(|(r, _)| *r);
    let role = asked.next()?;
    asked.next().is_none().then_some(role)
}

fn mentions(m: &Message, is: impl Fn(&Ent) -> bool) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(e) if is(e)))
}

/// The family of answers a question belongs to: about the one asked (`Own`), or about another person (`People`).
pub(crate) fn family_of(m: &Message) -> Option<Family> {
    let yes_no = m.act == MAct::AskIf;
    if !yes_no {
        asked_role(m)?;
    }
    if mentions(m, |e| *e == Ent::Addressee) {
        Some(Family::Own)
    } else if mentions(m, |e| matches!(e, Ent::Person(_) | Ent::Name(_))) {
        Some(Family::People)
    } else {
        None
    }
}

/// Who or what a slot holds, with the two who talk bound to their ids.
#[derive(Clone, PartialEq, Debug)]
enum Who {
    Person(u32),
    Place(u32),
    Thing(u32),
    Name(String),
    Kind(MConcept),
    /// An entry of the world's canon.
    Canon(u32),
    /// An entry of the world's files named in a line ("a hunter"): it agrees with that entry alone, never with a person or a place.
    Entry(u32),
    Open,
}

fn who(q: &Query, m: &Message, e: &Ent) -> Who {
    match e {
        Ent::Speaker => Who::Person(q.asker.0),
        Ent::Addressee => Who::Person(q.me.0),
        Ent::Person(p) => Who::Person(*p),
        Ent::Place(p) => Who::Place(*p),
        Ent::Thing(t) => Who::Thing(*t),
        Ent::Name(k) => m.names.get(usize::from(*k)).cloned().map_or(Who::Open, Who::Name),
        // "the Brantham house" is that house
        Ent::Desc { concept, of, given, .. } => of.filter(|_| *given)
            .and_then(|of| crate::hear::spots::described(&q.g.sim.world().places, m, *concept, Some(of)))
            .map_or(Who::Kind(*concept), |p| Who::Place(p.0)),
        Ent::Kind(concept) => Who::Kind(*concept),
        Ent::Canon(id) => Who::Canon(*id),
        Ent::Entry(k) => Who::Entry(*k),
        Ent::Record(_) | Ent::Unknown | Ent::Asked => Who::Open,
    }
}

fn tense(a: &lingua::mcl::Attrs) -> Tense {
    a.tense.map_or(Tense::Now, |(t, _)| t)
}

/// Whether the record answers the question: the same event, the same sign and tense, every role the question gives
/// agrees, and the asked role is filled.
fn matches(q: &Query, question: &Message, record: &Message) -> bool {
    covers(q, question, record).is_some_and(|c| c.is_whole())
}

/// What a record of the tense asked covers of the question; none when it says nothing of it.
fn covers(q: &Query, question: &Message, record: &Message) -> Option<Coverage> {
    let (Some((_, _, qattrs)), Some((_, _, rattrs))) = (event(question), event(record)) else { return None };
    (tense(qattrs) == tense(rattrs)).then(|| coverage(q, question, record, &|_| true)).flatten()
}

use semantic::{agrees, coverage, roles_agree, Coverage};
pub(crate) use semantic::general;
pub(crate) use names::unknown_name;

fn push(found: &mut Vec<Cand>, source: u8, f: Found) {
    push_covering(found, source, f, Coverage::whole());
}

fn push_covering(found: &mut Vec<Cand>, source: u8, f: Found, cover: Coverage) {
    let rank = rank(f.certainty);
    push_ranked(found, rank, source, f, cover);
}

fn push_ranked(found: &mut Vec<Cand>, rank: u8, source: u8, f: Found, cover: Coverage) {
    found.push(Cand { cover, rank, source, text: f.message.spell(), found: f });
}

/// The records of the memory that answer, as sure as they are strong now.
fn remembered(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some(memory) = q.tr.memory else { return };
    let world = q.g.sim.world();
    let profile = world.people.get(q.me.index()).map_or_else(Profile::plain, Profile::of);
    let at = q.now.day() * 1440 + q.now.second_of_day() / 60;
    for rec in memory.of(q.me) {
        if !matches!(rec.kind, Kind::Deed | Kind::Trade | Kind::Talk | Kind::Sight) || !matches!(rec.ev, Ev::Did | Ev::Got | Ev::Saw) {
            continue;
        }
        let age = at.saturating_sub(u64::from(rec.day) * 1440 + u64::from(rec.last));
        let strength = u64::from(rec.strength) * memory::decay(age, u64::from(profile.keep[rec.kind as usize])) >> 8;
        let certainty = match strength {
            150.. => Certainty::Sure,
            60..=149 => Certainty::Think,
            1..=59 => Certainty::Guess,
            0 => continue,
        };
        if let Some(cover) = covers(q, question, &rec.msg) {
            push_covering(found, MEMORY, Found { message: rec.msg.clone(), basis: Basis::Mem(rec.fp), certainty }, cover);
        }
    }
}

fn is_beast_kill(r: &Request) -> bool {
    let g = r.want.gist();
    matches!(g.verb, "Kill" | "Hunt") && matches!(g.patient, world::Who::Beast(_) | world::Who::SomeBeast)
}

/// True when the one asked may tell of the request: they back it, or hold its wish as a belief.
fn knows(q: &Query, r: &Request) -> bool {
    r.open() && (r.backs(q.me) || q.g.soc.minds.held_of(q.me).iter().any(|h| h.claim == r.want))
}

/// A person as said by the one asked: "you" for the asker, else the name the world gives.
fn person(q: &Query, p: PersonId) -> Option<Np> {
    if p == q.asker {
        return Some(Np::Addressee);
    }
    if p == q.me {
        return Some(Np::Speaker);
    }
    q.g.sim.world().people.get(p.index()).map(|x| Np::Name(x.name.clone()))
}

/// What the open requests of the board say: who posted a notice, who agreed to the kill, what it pays.
fn requested(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    for r in q.g.requests.iter().filter(|r| knows(q, r)) {
        let past = Some(Tense::Past);
        let told = [
            // who asked the one asked: the author of the request, said of the resident ("Yora asked me.")
            person(q, r.author).filter(|_| r.author != q.me).map(|p| Say::new(Act::Assert, Concept::Ask).agent(p).patient(Np::Speaker).verb_group(past, None, Modality::None)),
            person(q, r.author).map(|p| Say::new(Act::Assert, Concept::Post).agent(p).thing(Np::A(Concept::Notice)).verb_group(past, None, Modality::None)),
            if is_beast_kill(r) {
                r.terms.iter().rev().find(|t| t.answer == crate::report::Answer::Agree).and_then(|t| person(q, t.taker))
                    .map(|p| Say::new(Act::Assert, Concept::Kill).agent(p).patient(Np::The(Concept::Boar)).verb_group(Some(Tense::Future), None, Modality::None))
            } else { None },
            Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward()))),
        ];
        for say in told.into_iter().flatten().filter(Say::lossless) {
            let Some(message) = crate::memory::bound(&say.message(), q.me, q.asker) else { continue };
            if let Some(cover) = covers(q, question, &message) {
                push_covering(found, REQUESTS, Found { message, basis: Basis::World("requests"), certainty: Certainty::Sure }, cover);
            }
        }
    }
}

/// True when the event of the message has this person for its agent.
pub(crate) fn agent_is(m: &Message, who: PersonId) -> bool {
    let Some((_, roles, _)) = event(m) else { return false };
    roles.iter().find(|(r, _)| *r == Role::Agent).and_then(|(_, id)| node(m, *id)).is_some_and(|n| *n == Node::En(Ent::Person(who.0)))
}

/// "Who did it?": the doer of a deed nothing names. Only the talk says which; no record of any deed answers it.
fn doer_of_nothing(m: &Message) -> bool {
    let Some((c, roles, _)) = event(m) else { return false };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id));
    m.act == MAct::AskWh && lingua::mcl::legend::name_of(c) == "Do" && at(Role::Agent) == Some(&Node::En(Ent::Asked))
        && at(Role::Theme) == Some(&Node::En(Ent::Unknown))
}

/// "Does anyone here sell meat?": "here" and "in town" name the town of the talk, which narrows no seller out.
fn anyone_in_town(q: &Query, m: &Message) -> Option<Message> {
    let (c, roles, attrs) = event(m)?;
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id));
    let here = q.g.stands.iter().find(|s| s.who == q.me).and_then(|s| s.place);
    let town = match at(Role::Place)? {
        Node::En(Ent::Place(p)) => here.is_some_and(|h| h.0 == *p),
        Node::En(Ent::Desc { concept, .. }) => lingua::mcl::legend::name_of(*concept) == "Town",
        _ => false,
    };
    let anyone = matches!(at(Role::Agent), Some(Node::En(Ent::Desc { concept, .. })) if lingua::mcl::legend::name_of(*concept) == "Person");
    if !(town && anyone && m.act == MAct::AskIf && lingua::mcl::legend::name_of(c) == "Sell" && !attrs.negative && attrs.modality == Modality::None) {
        return None;
    }
    let mut out = m.clone();
    if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
        roles.retain(|(r, _)| *r != Role::Place);
    }
    Some(out.canonical())
}

/// Every answer the sources give to the question as it was asked, best first: by certainty, then source, then the text of the record.
pub(crate) fn ask(q: &Query, question: &Message) -> Vec<Found> {
    candidates(q, question).into_iter().filter(|c| c.cover.is_whole()).map(|c| c.found).collect()
}

/// Every record of the sources that says something of the question, the one that covers most of it first ([`Coverage`]).
/// "What kind of wood do you sell?" is asked as "What do you sell?", and only what is of the kind answers it.
pub(crate) fn candidates(q: &Query, question: &Message) -> Vec<Cand> {
    let Some((plain, kind)) = super::restated::unwrapped(question) else { return gathered(q, question) };
    let of_kind = |m: &Message| {
        let filler = asked_role(&plain).and_then(|role| event(m)?.1.iter().find(|(r, _)| *r == role).and_then(|(_, id)| node(m, *id)));
        matches!(filler, Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if semantic::same_kind(kind, *concept))
    };
    gathered(q, &plain).into_iter().filter(|c| c.cover.asked && of_kind(&c.found.message)).collect()
}

fn gathered(q: &Query, question: &Message) -> Vec<Cand> {
    let widened = anyone_in_town(q, question);
    let question = widened.as_ref().unwrap_or(question);
    if doer_of_nothing(question) || of_nothing(question) {
        return Vec::new();
    }
    // A question word asks one role; a yes-or-no question asks none and is answered by the record that says it.
    let canon_question = q.tr.canon && canon_asked(q.g, question);
    let yes_no = q.tr.basis && question.act == MAct::AskIf && !held::unsaid(question);
    if asked_role(question).is_none() && !canon_question && !yes_no {
        return Vec::new();
    }
    if asks_how_one_is(question) {
        return Vec::new();
    }
    let mut found: Vec<Cand> = Vec::new();
    if canon_question {
        believed(q, question, &mut found);
    }
    if q.tr.basis {
        for message in super::selfmodel::facts(q.me, q.asker, q.now, q.g) {
            if let Some(cover) = covers(q, question, &message) {
                push_covering(&mut found, SELF, Found { message, basis: Basis::SelfModel, certainty: Certainty::Sure }, cover);
            }
        }
        for message in super::townmodel::facts(q) {
            if let Some(cover) = covers(q, question, &message) {
                push_covering(&mut found, SELF, Found { message, basis: Basis::World("town"), certainty: Certainty::Sure }, cover);
            }
        }
        remembered(q, question, &mut found);
        held::held(q, question, &mut found);
    }
    requested(q, question, &mut found);
    for f in super::offers::facts(q) {
        if let Some(cover) = covers(q, question, &f.message) {
            push_covering(&mut found, OFFERS, f, cover);
        }
    }
    if !answered(&found) && q.tr.basis {
        complete::no(q, question, &mut found);
        // "When should I come?" asks for advice: what is held of a coming or a leaving is no answer to it
        let advice = matches!(question.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.modality == lingua::mcl::Modality::Should);
        if !answered(&found) && !advice {
            complete::neighbour(q, question, &mut found);
        }
    }
    // "Why did you become a potter?": what gives no cause is no answer to it
    found.retain(|c| crate::reply::covering::gives_a_cause(question, &c.found.message));
    found.sort_by(Cand::order);
    found
}

/// "What is it that keeps you up?", read as "what is something": a question of being that gives neither who nor what it is about.
/// Everything held would answer it, so nothing does. So it is of a state that is had toward a thing not named.
fn of_nothing(m: &Message) -> bool {
    let Some((c, roles, _)) = event(m) else { return false };
    // "Do you like that?", of a thing the reader has no name for: whatever one likes would answer it
    let held = |r: Role| roles.iter().any(|(x, id)| *x == r && node(m, *id) == Some(&Node::En(Ent::Unknown)));
    if m.act == MAct::AskIf && lingua::mcl::legend::name_of(c) != "Be" && (lingua::mcl::legend::name_of(c) == "Like" || lingua::mcl::implied::is_state(c)) && (held(Role::Theme) || held(Role::Patient)) {
        return true;
    }
    let mut open = false;
    lingua::mcl::legend::name_of(c) == "Be" && roles.iter().filter(|(r, _)| *r != Role::Time).all(|(_, id)| match node(m, *id) {
        Some(Node::En(Ent::Unknown)) => { open = true; true }
        Some(Node::En(Ent::Asked)) => true,
        _ => false,
    }) && open
}

/// "How are you?", "What are you?": the state and the trade of the one addressed are answered from the body and the work, not by
/// a trait of theirs.
fn asks_how_one_is(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let is = |role: Role, ent: Ent| roles.iter().any(|(r, id)| *r == role && m.nodes.get(usize::from(id.0)) == Some(&Node::En(ent.clone())));
    m.act == MAct::AskWh && lingua::mcl::legend::name_of(*concept) == "Be" && attrs.aspect != Some(lingua::mcl::Aspect::Habit)
        && is(Role::Theme, Ent::Addressee) && is(Role::Quality, Ent::Asked)
}

/// The plan that says a record to the asker: the ids of the two who talk back to "I" and "you".
pub(crate) fn said_plan(q: &Query, f: &Found, reg: Register) -> Option<SpeechPlan> {
    let mut m = f.message.clone();
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Person(p) if *p == q.me.0 => *e = Ent::Speaker,
                Ent::Person(p) if *p == q.asker.0 => *e = Ent::Addressee,
                _ => {}
            }
        }
    }
    if matches!(f.basis, Basis::Held(_) | Basis::Told(_)) {
        held::named(q, &mut m);
    }
    held::day_counted(&mut m, q.now.day());
    m.act = MAct::Assert;
    m.certainty = f.certainty;
    m.speaker = Ent::Speaker;
    m.addressee = Ent::Addressee;
    // An entry of the canon is named by the entry, else by its kind; a tale is said as one is told ("I heard that ..."), and so is
    // a belief that came by hearsay only.
    let canon = &q.g.sim.world().canon;
    let exists = event(&m).is_some_and(|(c, _, _)| lingua::mcl::legend::name_of(c) == "Exist");
    for i in 0..m.nodes.len() {
        let Node::En(Ent::Canon(id)) = m.nodes[i] else { continue };
        let Some(entry) = canon.entry(world::canon::CanonId(id)) else { return None };
        let kind = lingua::mcl::legend::concept(entry.concept)?;
        // A forebear of one who is here is said by kin, not by name: "my grandfather" of the one who answers, else "the
        // grandfather of <that person>".
        let forebear = if forebear_of_me(q, id) { Some(q.me) } else { forebear_of(q, id) };
        // "Osla is my parent." already says the kin: the entry keeps its name there.
        let kin_said = event(&m).is_some_and(|(c, roles, _)| lingua::mcl::legend::name_of(c) == "Be"
            && roles.iter().any(|(r, id)| *r == Role::Quality && matches!(node(&m, *id), Some(Node::En(Ent::Desc { concept, of: Some(_), .. })) if *concept == kind)));
        if let (false, Some(who)) = (exists || kin_said, forebear) {
            let of = NodeId(u8::try_from(m.nodes.len()).ok()?);
            m.nodes.push(Node::En(if who == q.me { Ent::Speaker } else if who == q.asker { Ent::Addressee } else { Ent::Person(who.0) }));
            m.nodes[i] = Node::En(Ent::Desc { concept: kind, count: None, qualities: Vec::new(), of: Some(of), given: true });
            continue;
        }
        // That something exists says the kind, never the name: a name is told only by a belief that says more.
        m.nodes[i] = match (&entry.name, exists, m.names.len() < lingua::mcl::MAX_NAMES) {
            (Some(name), false, true) => {
                m.names.push(name.clone());
                Node::En(Ent::Name((m.names.len() - 1) as u8))
            }
            // The world has one of it: "the sea", and "there is a sea" only of its being.
            _ => Node::En(Ent::Desc { concept: kind, count: None, qualities: Vec::new(), of: None, given: !exists }),
        };
    }
    // A tale or hearsay says where it comes from: "I heard that dragons live at the mountain."; the source stays none and the
    // certainty `Heard` words it.
    let tale = m.source == MSource::Legend || (f.certainty == Certainty::Heard && matches!(f.basis, Basis::Canon(_)));
    if tale {
        m.certainty = MCertainty::Heard;
    }
    // What came by telling keeps its teller ("You told me that ..."); any other source is said by the certainty.
    if !matches!(f.basis, Basis::Held(_) | Basis::Told(_)) {
        m.source = MSource::None;
    }
    // A tale says where it comes from in the word "heard": the plain wording of a voice that hedges by "I believe" would say
    // "I have been told", so a tale is told warmly, which has the one wording for every voice.
    let reg = if tale && matches!(reg, Register::Plain | Register::Polite) { Register::Warm } else { reg };
    let mut plan = crate::speech::default_tongue().plan_of(&m, reg)?;
    plan.certainty = f.certainty;
    Some(plan)
}

/// The record said to one who did not ask when: no day number is said.
pub(crate) fn said_unasked(q: &Query, f: &Found, reg: Register) -> Option<SpeechPlan> {
    let mut f = f.clone();
    held::undate(&mut f.message, q.now.day());
    said_plan(q, &f, reg)
}

pub(crate) use held::{answer, answer_early, beliefs, ever, found_of};
#[cfg(test)]
pub(crate) use held::may_tell;

/// The best answer of those `keep` lets stand: the same, for a family that reads only some of the sources.
pub(crate) fn answer_from(q: &Query, question: &Message, reg: Register, keep: impl Fn(&Found) -> bool) -> Option<Turn> {
    let mut found = ask(q, question).into_iter().find(keep)?;
    if asked_role(question) != Some(Role::Time) {
        held::undate(&mut found.message, q.now.day());
    }
    let plan = said_plan(q, &found, reg)?;
    // A record that contradicts the yes-or-no question is said under a no ("No. Alta Garr is a smith.").
    let parts = if found.message.act == MAct::Correct { vec![Say::bare(Act::Refuse).register(reg).plan(), plan] } else { vec![plan] };
    let main = parts.len() - 1;
    let mut turn = Turn::of(parts, main, None, 0);
    // "I heard it was Elna, not Wiric.": a record of another agent or place stands against what was asked
    let against = held::denied(q, question, &found.message).and_then(|message| {
        said_plan(q, &Found { message, basis: found.basis, certainty: found.certainty }, reg)
    });
    if let Some(against) = against {
        let mut part = Turn::of(vec![against], 0, None, 0);
        if let Some(mut part) = part.parts.pop() {
            part.link = lingua::plan::Link::Contrast;
            turn.parts.push(part);
        }
    }
    Some(turn.with_basis(found.basis))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::report::Answer;
    use crate::request::Terms;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::acts::Wh;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        requests: Vec<Request>,
    }

    /// A town with its boar, a request to kill it backed by the first two people, agreed to by the third.
    fn town() -> Town {
        let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        soc.minds.cap_held(0);
        let mut stands = resident_stands(&sim);
        stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
        let ids: Vec<PersonId> = sim.world().people.iter().map(|p| p.id).collect();
        let want = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
        let terms = vec![Terms { taker: ids[2], with: ids[0], reward: 13, day: 70, mark: 0, answer: Answer::Agree }];
        let r = Request { id: 1, want, author: ids[0], backers: vec![(ids[0], 8), (ids[1], 5)], day: 70, mark: 0, terms, done: None, by: None, lapsed: false, false_claim: false, gone: None };
        Town { sim, soc, projects: Projects::new(), stands, requests: vec![r] }
    }

    fn found(t: &Town, me: PersonId, question: &Message) -> Vec<Found> {
        let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &t.requests };
        let asker = PersonId(t.sim.world().people.len() as u32);
        ask(&Query { me, asker, now: t.sim.now(), g: &g, tr: &Trade::OLD }, question)
    }

    fn ids(t: &Town) -> Vec<PersonId> {
        t.sim.world().people.iter().map(|p| p.id).collect()
    }

    fn poster() -> Message {
        Say::new(Act::AskWh(Wh::Who), Concept::Post).agent(Np::Asked).thing(Np::A(Concept::Notice))
            .verb_group(Some(Tense::Past), None, Modality::None).message()
    }

    #[test]
    fn who_posted_the_notice_is_the_author() {
        // "Who posted the notice?"
        let t = town();
        let f = found(&t, ids(&t)[1], &poster());
        assert_eq!(f.len(), 1);
        assert!(f[0].message.spell().contains("Post"), "{}", f[0].message.spell());
        assert_eq!(f[0].basis, Basis::World("requests"));
    }

    #[test]
    fn who_will_kill_the_boar_is_the_one_who_agreed() {
        // "Who will kill the boar?"
        let t = town();
        let question = Say::new(Act::AskWh(Wh::Who), Concept::Kill).agent(Np::Asked).patient(Np::The(Concept::Boar))
            .verb_group(Some(Tense::Future), None, Modality::None).message();
        let f = found(&t, ids(&t)[0], &question);
        let name = t.sim.world().people[2].name.clone();
        assert!(f.first().is_some_and(|f| f.message.names.contains(&name)));
    }

    #[test]
    fn the_notice_pays_what_it_pays_to_one_who_backs_it() {
        // "How much does the notice pay?"
        let t = town();
        let question = Say::new(Act::AskWh(Wh::HowMuch), Concept::Pay).agent(Np::The(Concept::Notice)).message();
        let f = found(&t, ids(&t)[1], &question);
        assert!(f.first().is_some_and(|f| memory::amounts(&f.message).1 == 13), "{:?}", f.iter().map(|f| f.message.spell()).collect::<Vec<_>>());
    }

    #[test]
    fn who_asked_one_who_was_asked_is_the_author_of_the_request() {
        // "Who asked you?": the doer asked, the one asked as the patient, with or without the deed named
        let t = town();
        let asked = |named: bool| {
            let s = Say::new(Act::AskWh(Wh::Who), Concept::Ask).agent(Np::Asked).patient(Np::Addressee).verb_group(Some(Tense::Past), None, Modality::None);
            if named { s.thing(Np::A(Concept::Notice)) } else { s }
        };
        let f = found(&t, ids(&t)[1], &asked(false).message());
        assert_eq!(f.len(), 1, "{:?}", f.iter().map(|f| f.message.spell()).collect::<Vec<_>>());
        assert!(f[0].message.names.contains(&t.sim.world().people[0].name));
        assert_eq!(f[0].basis, Basis::World("requests"));
    }

    #[test]
    fn one_who_knows_nothing_of_it_gives_an_empty_list() {
        // "Who posted the notice?" asked of one who backs nothing and holds no belief of it
        let t = town();
        assert!(found(&t, ids(&t)[5], &poster()).is_empty());
        // and a question that is none of the board's
        let build = Say::new(Act::AskWh(Wh::Who), Concept::Build).agent(Np::Asked).message();
        assert!(found(&t, ids(&t)[1], &build).is_empty());
    }
}
