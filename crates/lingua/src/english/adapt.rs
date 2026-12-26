//! Adapters between a present English reading and MCL (packet 2L9).
//!
//! * [`reading_to_mcl`] turns a reading into a valid message and lists what it could not carry.
//! * [`mcl_to_plan`] turns a message into the speech plan the present realizer can say, and lists
//!   what the plan leaves out. No plan comes back for an act, a shape or an event the English
//!   side has no word for.
//!
//! Each loss is one of a few short names (the same name is listed once for each time it
//! happens): `pronoun` (he, she, they, we, it with no referent), `name`, `concept`,
//! `predicate` (a noun used as a verb), `role` (no role of the event's signature takes it),
//! `qty`, `coins`, `owner`, `quality`, `possessive`, `until`, `cue`, `question word`, `asked`,
//! `not convertible` (the reading gave no valid message); and, the other way, `act`, `operator`,
//! `shape`, `record`, `id kind`, `tense`, `attribute`, `time`, `source`, `description`.

use super::lexicon;
use super::{
    Act, Arg, Certainty, Concept as EConcept, Content, Det, Quality, Reading, Register, SpeechPlan, Time, Utterance,
    Wh,
};
use crate::mcl::legend::{self, Class};
use crate::mcl::{
    self, Attrs, Aspect, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense,
};

mod build;
mod read_back;
#[cfg(test)]
mod said_tests;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod exist_tests;

pub use crate::speech_plan::Lost;

pub(crate) fn to_legend(c: EConcept) -> Option<Concept> {
    let id = c.mcl();
    legend::get(id).map(|_| id)
}

pub(crate) fn from_legend(c: Concept) -> Option<EConcept> {
    // the concepts of the questions villagers ask (5L3b) and of the news and the board (5L3c) read back too; the rest of `MORE` do not
    const ASKED: [EConcept; 88] = [
        // the trades a town is asked for ("Is there a weaver in town?")
        EConcept::Newcomer,
        EConcept::Host,
        EConcept::Keeper,
        EConcept::Clerk,
        EConcept::Acolyte,
        EConcept::Weaver,
        EConcept::Potter,
        EConcept::Tailor,
        EConcept::Cooper,
        EConcept::Basketmaker,
        // a command to be gone, and the smith's hearth asked after ("Is the forge far?")
        EConcept::Leave,
        EConcept::Forge,
        EConcept::Fight,
        EConcept::Steal,
        EConcept::Flour,
        EConcept::Grain,
        EConcept::Season,
        EConcept::Family,
        EConcept::Like,
        EConcept::Love,
        EConcept::Dislike,
        EConcept::Distance,
        EConcept::Duration,
        EConcept::Happen,
        EConcept::Talk,
        EConcept::NoticeBoard,
        EConcept::News,
        EConcept::Year,
        // the words of the requests and of the week (docs/lingua.md 22.15)
        EConcept::Post,
        EConcept::Notice,
        EConcept::Reward,
        EConcept::Monday,
        EConcept::Tuesday,
        EConcept::Wednesday,
        EConcept::Thursday,
        EConcept::Friday,
        EConcept::Saturday,
        EConcept::Sunday,
        // the words of the legends and of the canon (docs/lingua.md 22.16)
        EConcept::Dragon,
        EConcept::King,
        EConcept::Sea,
        EConcept::Capital,
        EConcept::Mountains,
        EConcept::Legend,
        EConcept::Exist,
        EConcept::Grandfather,
        EConcept::Grandmother,
        EConcept::Refuse,
        // the harm a resident holds of another, said back from a belief ("Yora attacked Wila.")
        EConcept::Attack,
        // a beast killed for a price ("I will kill the boar for 13 coins.")
        EConcept::Kill,
        EConcept::Meat,
        // the four beasts, kinds of Animal
        EConcept::Boar,
        EConcept::Wolf,
        EConcept::Deer,
        EConcept::Squirrel,
        EConcept::East,
        EConcept::South,
        EConcept::West,
        // the weather of the day, as a theme ("It is cold today.") and as what is asked about ("Will it rain?")
        EConcept::Weather,
        EConcept::Rain,
        // what a player asks after or says of themself
        EConcept::Well,
        EConcept::Mill,
        EConcept::Lamp,
        EConcept::Spear,
        EConcept::City,
        EConcept::Hill,
        EConcept::Miller,
        EConcept::Soldier,
        EConcept::Hunter,
        EConcept::Wife,
        EConcept::Husband,
        EConcept::Son,
        EConcept::Daughter,
        EConcept::Reason,
        EConcept::Number,
        EConcept::Horse,
        EConcept::Colour,
        EConcept::Month,
        EConcept::Lair,
        EConcept::End,
        // where and when one was born, said back from a claim
        EConcept::Born,
        // a pastime, a part of the day, and a beast nobody has made out
        EConcept::Pastime,
        EConcept::Afternoon,
        EConcept::Break,
        EConcept::Father,
        EConcept::Mother,
        EConcept::Sister,
        EConcept::Animal,
    ];
    EConcept::ALL.into_iter().chain(ASKED).find(|e| e.mcl() == c)
}

use crate::mcl::good_name;

pub(super) fn quality_concept(q: Quality) -> Option<&'static str> {
    q.mcl().map(legend::name_of)
}

fn quality_of(name: &str) -> Option<Quality> {
    // "Are you sure?", "Really?": the plan has no word for sure, the message names it.
    if name == "Sure" {
        return Some(Quality::Sure);
    }
    Quality::from_mcl(legend::concept(name)?)
}

pub(super) fn is_day_word(c: EConcept) -> bool {
    matches!(c, EConcept::Morning | EConcept::Day | EConcept::Evening | EConcept::Night)
}

/// The marker of a plural with no number (docs/lingua.md 19.6): the legend's `Plural` as a quality of a description.
pub(super) fn plural_quality() -> Option<Concept> {
    legend::concept("Plural")
}

/// Whether a noun group of a plan is a plural with no number said: a count noun of a thing, an animal, a person or a place,
/// bare or with "some" or "any", that no number counts and that nobody owns (`Det::Bare` of a count noun is plural in the plan already).
pub(super) fn is_plural_group(c: EConcept, det: Det, qty: Option<u32>) -> bool {
    qty.is_none()
        && matches!(det, Det::Bare | Det::Some)
        && !lexicon::entry(c).mass
        && !is_day_word(c)
        && to_legend(c).is_some_and(|l| matches!(legend::entry(l).class, Class::Thing | Class::Animal | Class::Person | Class::Place))
}

/// "something", "anything", "someone", "anyone" read as a count noun with "some": a thing or a person left open.
/// A plural that was said ("some things", "some people") is read as `Det::Bare`, so this is the open pronoun alone.
pub(super) fn is_open_pronoun(c: EConcept, det: Det, qty: Option<u32>) -> bool {
    det == Det::Some && qty.is_none() && matches!(c, EConcept::Thing | EConcept::Person)
}

pub(super) fn nx() -> Node {
    Node::Nx { start: 0, len: 0 }
}

pub(super) fn desc(concept: Concept) -> Ent {
    Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }
}

/// One given night is the current night in the time construction.
/// "three days ago": that many days, earlier than now.
pub(super) fn days_ago(n: u8) -> Ent {
    Ent::Desc { concept: EConcept::Earlier.mcl(), count: Some(u16::from(n)), qualities: Vec::new(), of: None, given: true }
}

pub(super) fn tonight() -> Ent {
    Ent::Desc { concept: EConcept::Night.mcl(), count: Some(1), qualities: Vec::new(), of: None, given: true }
}

// ----------------------------------------------------------------------- reading to MCL

struct Bld {
    nodes: Vec<Node>,
    names: Vec<String>,
    lost: Vec<&'static str>,
    /// The main event and the roles asked about, for fixing the question.
    main: Option<NodeId>,
    /// For the composer only (never sent): the town's own words as names ("a short walk", "Harlley house"),
    /// and "he", "she" and "it" as the persons and the thing they stand for.
    free: bool,
}

/// A controlled verb can take a person as its direct object, such as the recipient of Aid.
pub(super) fn infinitive_person_object(verb: EConcept, object: &Arg) -> bool {
    let person = match object {
        Arg::Speaker | Arg::Addressee | Arg::Name(_) | Arg::Third(0 | 1 | 3) => true,
        Arg::Thing { concept, .. } => super::lexicon::is_person(*concept),
        _ => false,
    };
    let Some(concept) = to_legend(verb) else { return false };
    let signature = legend::signature(concept);
    let allows = |role| signature.may.contains(&role) || signature.needs.iter().any(|roles| roles.contains(&role));
    person && !allows(Role::Theme) && (allows(Role::Recipient) || allows(Role::Patient))
}

pub(crate) fn mcl_act(a: Act) -> mcl::Act {
    match a {
        Act::Greet => mcl::Act::Greet,
        Act::Farewell => mcl::Act::Farewell,
        Act::Thank => mcl::Act::Thank,
        Act::Praise => mcl::Act::Praise,
        Act::Apologize => mcl::Act::Apologise,
        Act::Assert => mcl::Act::Assert,
        Act::AskWh(_) => mcl::Act::AskWh,
        Act::AskIf => mcl::Act::AskIf,
        Act::Request => mcl::Act::Request,
        Act::Offer => mcl::Act::Offer,
        Act::Promise => mcl::Act::Promise,
        Act::Propose => mcl::Act::Propose,
        Act::Accept => mcl::Act::Accept,
        Act::Refuse => mcl::Act::Refuse,
        Act::Clarify => mcl::Act::Clarify,
        Act::Exclaim => mcl::Act::Exclaim,
        Act::Warn => mcl::Act::Warn,
    }
}

/// Makes the question ask exactly one thing, by the question word when the clause does not.
fn fix_question(b: &mut Bld, wh: Wh) -> bool {
    let found = b.asked_nodes();
    if found.len() > 1 {
        for i in &found[1..] {
            b.nodes[*i] = Node::En(Ent::Unknown);
        }
        b.lose("asked");
    }
    if !found.is_empty() {
        return true;
    }
    let Some(main) = b.main else { return false };
    let Node::Ev { concept, .. } = b.nodes[main.0 as usize].clone() else { return false };
    let sig = legend::signature(concept);
    let long = match &b.nodes[main.0 as usize] {
        Node::Ev { roles, .. } => roles.iter().any(|(r, n)| {
            *r == Role::Time && matches!(&b.nodes[n.0 as usize], Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Duration")
        }),
        _ => false,
    };
    let ok = |r: Role| crate::english::any_deed(r) || (r == Role::Amount && long) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
    let role = match wh {
        Wh::When => Role::Time,
        Wh::HowMuch | Wh::HowMany => Role::Amount,
        Wh::Where => Role::Place,
        Wh::Who => Role::Agent,
        Wh::What => [Role::Theme, Role::Patient, Role::Topic].into_iter().find(|r| ok(*r)).unwrap_or(Role::Theme),
        Wh::Why => Role::Cause,
        Wh::Whose => return false,
    };
    // a reason may be asked of any event
    if role != Role::Cause && !ok(role) {
        return false;
    }
    let id = b.push(Node::En(Ent::Asked));
    if let Node::Ev { roles, .. } = &mut b.nodes[main.0 as usize] {
        roles.retain(|(r, _)| *r != role);
        roles.push((role, id));
    }
    true
}

/// A reading as a valid message, and what it could not carry.
pub fn reading_to_mcl(r: &Reading) -> (Message, Lost) {
    to_mcl(r, false)
}

/// The message of a reading for the composer alone: free text as names, "he", "she", "it" kept.
pub(super) fn reading_to_mcl_free(r: &Reading) -> (Message, Lost) {
    to_mcl(r, true)
}

fn to_mcl(r: &Reading, free: bool) -> (Message, Lost) {
    if let Some(m) = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()) {
        return ((**m).clone(), Lost(Vec::new()));
    }
    let mut b = Bld { nodes: Vec::new(), names: Vec::new(), lost: Vec::new(), main: None, free };
    let root = b.push(nx());
    let mut act = mcl_act(r.utt.act);
    let mut source = Source::None;
    match &r.utt.content {
        None => b.nodes[root.0 as usize] = Node::En(Ent::Unknown),
        Some(c) if !matches!(c.source, Arg::None) => {
            // Reported speech: "the baker said the bread is ready".
            let holder = b.arg(&c.source, None, None).unwrap_or(root);
            let inner = b.push(nx());
            let mut plain = c.clone();
            plain.source = Arg::None;
            b.proposition(&plain, inner);
            b.nodes[root.0 as usize] = Node::Op { op: Op::Says, args: vec![holder, inner] };
            if act == mcl::Act::Assert {
                act = mcl::Act::Report;
            }
            source = match b.nodes.get(holder.0 as usize) {
                Some(Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Unknown | Ent::Speaker | Ent::Addressee))) => Source::Told(e.clone()),
                _ => Source::Told(Ent::Unknown),
            };
        }
        Some(c) => {
            b.proposition(c, root);
            if let Some(a) = c.frame.as_ref().and_then(|f| f.act) {
                act = a;
            }
        }
    }
    if let Act::AskWh(wh) = r.utt.act {
        if !fix_question(&mut b, wh) {
            act = mcl::Act::AskIf;
            b.lose("question word");
            for i in b.asked_nodes() {
                b.nodes[i] = Node::En(Ent::Unknown);
            }
        }
    } else {
        for i in b.asked_nodes() {
            b.nodes[i] = Node::En(Ent::Unknown);
        }
    }
    if r.utt.cue.is_some() {
        b.lose("cue");
    }
    let m = Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: r.certainty,
        source,
        nodes: b.nodes,
        names: b.names,
    }
    .canonical();
    let mut lost = Lost(b.lost);
    if m.validate().is_ok() || (free && m.nodes.len() <= mcl::MAX_NODES) {
        return (m, lost);
    }
    // The reading gave no valid message: only its act and its certainty stay.
    lost.0.push("not convertible");
    let fallback = Message {
        act: m.act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: m.certainty,
        source: Source::None,
        nodes: vec![if m.act == mcl::Act::AskWh { Node::En(Ent::Asked) } else { Node::En(Ent::Unknown) }],
        names: Vec::new(),
    };
    let fallback = if fallback.validate().is_ok() { fallback } else { Message { act: mcl::Act::AskIf, ..fallback } };
    (fallback, lost)
}

// ----------------------------------------------------------------------- MCL to a plan

struct Rd<'a> {
    m: &'a Message,
    lost: Vec<&'static str>,
    asked: Option<Wh>,
    /// The amount of the description `thing_arg` read last.
    count: Option<u16>,
    /// The plan holds no word for a part of the message (an event with no concept of the English side, which stands as the general
    /// `Do`, a kind said as what a thing is, joined statements) and so carries the message beside it.
    standin: bool,
    /// The plan is a reading and not a line to say: every concept of the English side stands in it, and a person, a trade and
    /// what is told about stand in the slots the older reader puts them in, where the town's answerers look for them.
    heard: bool,
}

impl Rd<'_> {
    fn concept(&self, c: Concept) -> Option<EConcept> {
        if self.heard { crate::concepts::from_mcl(c) } else { from_legend(c) }
    }
}

/// Whether the plan of a message stands in for part of it (an event with no concept of the English side, joined statements):
/// the message is then all it says.
pub(crate) fn is_standin(m: &Message) -> bool {
    super::speech::reducible(m).is_some()
        || m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } if from_legend(*concept).is_none()))
}

/// The concept a plan holds for an event of the legend that the English side has no variant for: the general `Do`,
/// when the lexicon has a verb of the event (a row of the lexicon names it); the exact event stays in the message the plan carries.
fn standin(c: Concept) -> Option<EConcept> {
    use super::entry::{ENTRIES, VERB_OVERLAY};
    let says = |e: &&super::entry::Entry| e.cat == super::morph::Cat::Verb && e.concept == Some(c);
    (ENTRIES.iter().filter(says).next().is_some() || VERB_OVERLAY.iter().filter(says).next().is_some()).then_some(EConcept::Do)
}

fn plan_act(a: mcl::Act) -> Option<Act> {
    Some(match a {
        mcl::Act::Greet => Act::Greet,
        mcl::Act::Farewell => Act::Farewell,
        mcl::Act::Thank => Act::Thank,
        mcl::Act::Praise => Act::Praise,
        mcl::Act::Apologise => Act::Apologize,
        mcl::Act::Assert | mcl::Act::Report | mcl::Act::Announce => Act::Assert,
        mcl::Act::AskIf => Act::AskIf,
        mcl::Act::Request => Act::Request,
        mcl::Act::Offer => Act::Offer,
        mcl::Act::Promise => Act::Promise,
        mcl::Act::Propose => Act::Propose,
        mcl::Act::Accept => Act::Accept,
        mcl::Act::Refuse => Act::Refuse,
        mcl::Act::Clarify => Act::Clarify,
        mcl::Act::Exclaim => Act::Exclaim,
        mcl::Act::Warn => Act::Warn,
        _ => return None,
    })
}

/// A message as the speech plan the present realizer can say, and what the plan leaves out.
/// No plan for an act the English side has none for, a root that is not an event (or a
/// negation, a report or a reason of one), an event with no English concept, or an operator.
pub fn mcl_to_plan(m: &Message) -> (Option<SpeechPlan>, Lost) {
    to_plan(m, false)
}

/// A message a construction read, as the reader's own plan of the line ([`Rd::heard`]).
pub(crate) fn mcl_to_heard(m: &Message) -> Option<SpeechPlan> {
    to_plan(m, true).0
}

fn to_plan(m: &Message, heard: bool) -> (Option<SpeechPlan>, Lost) {
    let mut rd = Rd { m, lost: Vec::new(), asked: None, count: None, standin: false, heard };
    let order = || (heard && m.act == mcl::Act::Order).then_some(Act::Request);
    let Some(act) = plan_act(m.act).or_else(|| (m.act == mcl::Act::AskWh).then_some(Act::AskWh(Wh::What))).or_else(order) else {
        return (None, Lost(vec!["act"]));
    };
    if m.act == mcl::Act::Announce || m.act == mcl::Act::Report {
        rd.lose("act");
    }
    if !matches!(m.source, Source::None | Source::Told(_)) {
        rd.lose("source");
    }
    let Some(root) = m.nodes.first() else { return (None, Lost(vec!["shape"])) };
    let mut certainty = m.certainty;
    let content = match root {
        Node::En(Ent::Unknown) | Node::Nx { .. } => {
            if matches!(root, Node::Nx { .. }) {
                rd.lose("shape");
            }
            None
        }
        Node::En(_) => {
            rd.lose("shape");
            None
        }
        Node::Ev { .. } => match rd.content(NodeId(0)) {
            Some(c) => Some(c),
            None => return (None, Lost(rd.lost)),
        },
        // Statements of one event that differ in the filler of one role, joined (`speech::joined_values`): the plan holds the
        // first event and carries the message, from which the one clause of the fillers is worded.
        Node::Op { op: Op::And, args } if super::speech::reducible(m).is_some() => match rd.content(args[0]) {
            Some(c) => {
                rd.standin = true;
                // the plan names the first event alone: a caller that cannot have the message worded says one sentence each
                rd.lose("joined");
                Some(c)
            }
            None => return (None, Lost(rd.lost)),
        },
        // "Do you mean Ada or Bran?": the names are worded from the message
        Node::Op { op: Op::Or, .. } if super::constructions::set_lines::which_of_names(m).is_some() => Some(Content::new(EConcept::Be)),
        Node::Op { op: Op::Wants, .. } => match rd.content(NodeId(0)) {
            Some(c) => Some(c),
            None => return (None, Lost(rd.lost)),
        },
        Node::Op { op: Op::Not, args } if args.len() == 1 => match rd.content(args[0]) {
            Some(mut c) => {
                c.neg = !c.neg;
                Some(c)
            }
            None => return (None, Lost(rd.lost)),
        },
        Node::Op { op: Op::Says, args } if args.len() == 2 => {
            let mut ignore = None;
            let holder = rd.thing_arg(args[0], &mut ignore);
            match rd.content(args[1]) {
                Some(mut c) => {
                    c.source = holder;
                    certainty = Certainty::Heard;
                    Some(c)
                }
                None => return (None, Lost(rd.lost)),
            }
        }
        Node::Op { op: Op::Because, args } if args.len() == 2 => {
            let effect = rd.content(args[0]);
            let cause = rd.content(args[1]);
            match (effect, cause) {
                (Some(mut e), Some(c)) => {
                    e.reason = Some(Box::new(c));
                    Some(e)
                }
                _ => return (None, Lost(rd.lost)),
            }
        }
        Node::Op { .. } => {
            rd.lose("operator");
            return (None, Lost(rd.lost));
        }
        Node::Nu { .. } => {
            rd.lose("shape");
            None
        }
    };
    let act = match (act, rd.asked) {
        (Act::AskWh(_), Some(w)) => Act::AskWh(w),
        (Act::AskWh(_), None) => {
            // The question's word follows the role asked; an asked role of a plain argument is read as who or what.
            let w = ask_word(m, content.as_ref());
            Act::AskWh(w)
        }
        (a, _) => a,
    };
    // an order to do what the plan has no word for is heard as a thing said: nobody can be asked to do "it"
    let act = if heard && rd.standin && matches!(m.act, mcl::Act::Order | mcl::Act::Request) && content.as_ref().is_some_and(|c| c.pred == EConcept::Do) { Act::Assert } else { act };
    let mut content = content;
    if rd.standin {
        // The plan names the event only as `Do`: it carries the message, from which the line is worded and read back.
        if let Some(c) = content.as_mut() {
            let f = c.frame.get_or_insert(super::Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None });
            f.message = Some(Box::new(m.clone()));
        }
    }
    let plan = SpeechPlan {
        utt: Utterance { act, content, cue: None },
        certainty,
        register: Register::Plain,
        emoji: false,
    };
    (Some(plan), Lost(rd.lost))
}

/// The question word of a question whose asked part is an argument of the content.
fn ask_word(m: &Message, c: Option<&Content>) -> Wh {
    let asked_in = |a: &Arg| *a == Arg::Asked;
    match c {
        Some(c) if asked_in(&c.place) => Wh::Where,
        Some(c) if asked_in(&c.agent) => Wh::Who,
        Some(c) if asked_in(&c.patient) => Wh::Who,
        Some(c) if asked_in(&c.owner) => Wh::Whose,
        _ => {
            let _ = m;
            Wh::What
        }
    }
}

#[cfg(test)]
mod tests;
