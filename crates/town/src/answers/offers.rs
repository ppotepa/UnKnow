//! The work the town offers, as the one asked may tell it (docs/lingua.md 22.16). The list of work of `opportunity.rs` holds
//! every piece of work whatever its origin (a request of the board, the leader's task, the shift, an offer made in talk), each
//! with its issuer, place, wants, pay and standing. This file reads the pieces the one asked may tell as messages with the
//! world's ids, each a row of one table (field, event, roles), and gives them to the one query (`query::ask`) as a source:
//!
//! | field | event and roles |
//! |---|---|
//! | the need | Need: the issuer needs a hand, or the thing wanted and how many (a request: the line of `news::work_line`) |
//! | where | Be: the job is at the place |
//! | the pay | Pay: the job pays coins |
//! | the standing | Take: whoever took the job (past) |
//! | whom to ask | Ask: the asker should ask the issuer |
//!
//! Nothing here words a line: every answer is a message the writer words, and no branch tells one origin from another.

use kernel::{PersonId, PlaceId};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::mcl::{select, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::news::{work_line, Ask};
use super::query::{Found, Query};
use crate::basis::Basis;
use crate::opportunity::{Channels, Opportunity, OpportunityStatus, Origin};

/// Whether the one asked may tell this offer: its issuer; one who backs the request or holds its wish; anyone, when it is
/// posted (a posting is public, `notice.rs`).
pub(crate) fn tells(q: &Query, op: &Opportunity) -> bool {
    if op.issuer == q.me {
        return true;
    }
    if op.channels.has(Channels::BOARD) {
        return true;
    }
    match op.origin {
        Origin::Request(rid) => q.g.requests.iter().any(|r| r.id == rid && (r.backs(q.me) || q.g.soc.minds.held_of(q.me).iter().any(|h| h.claim == r.want))),
        _ => false,
    }
}

/// The offers the one asked may tell and that still stand: not lapsed.
pub(crate) fn told<'a>(q: &'a Query, offers: &'a [Opportunity]) -> impl Iterator<Item = &'a Opportunity> {
    offers.iter().filter(move |op| op.status != OpportunityStatus::Lapsed && tells(q, op))
}

/// A person as the one asked says them: "you" for the asker, "I" for themself, else the name the world gives.
fn person(q: &Query, p: PersonId) -> Option<Np> {
    if p == q.asker {
        return Some(Np::Addressee);
    }
    if p == q.me {
        return Some(Np::Speaker);
    }
    q.g.sim.world().people.get(p.index()).map(|x| Np::Name(x.name.clone()))
}

/// The thing an item is said by.
fn item_np(item: world::items::Item) -> Option<Np> {
    lingua::concepts::from_mcl(crate::concepts::mcl_of_item(item)).map(Np::Bare)
}

/// The need of an offer as a line: what is wanted and how many, else a need of help (the wish of a request as `work_line`
/// says it).
pub(crate) fn need_line(q: &Query, op: &Opportunity) -> Option<Say> {
    let issuer = person(q, op.issuer)?;
    let thing = match op.wants.first() {
        Some(&(item, n)) => (item_np(item)?, Some(u32::from(n))),
        None => (Np::Bare(Concept::Help), None),
    };
    Some(Say::new(Act::Assert, Concept::Need).agent(issuer).thing(thing.0).qty_if(thing.1))
}

/// Offers are told to a visitor only: the list is shown by the game for the player's talk, so a talk between two residents
/// must not depend on it.
fn visitor(q: &Query) -> bool {
    q.asker.index() >= q.g.sim.bodies().len()
}

/// Who, as the world stands, needs a hand, and where: the one who stays at a place while the other worker keeps away from it,
/// as the board's work section says, else the one who proposed a road still open (no place).
pub(crate) fn hand_needed(me: PersonId, asker: PersonId, g: &crate::speech::Ground) -> Option<(PersonId, Option<PlaceId>)> {
    let world = g.sim.world();
    let short = world.people.iter().find_map(|p| {
        let stays = world.people.iter().find(|o| o.work == p.work && o.id != p.id && o.id != me && !g.sim.avoids(o.id, p.work))?;
        (p.id != asker && g.sim.avoids(p.id, p.work)).then_some((stays.id, Some(p.work)))
    });
    short.or_else(|| {
        g.projects
            .list()
            .iter()
            .find(|pr| !matches!(pr.state, crate::project::State::Done | crate::project::State::Abandoned(_)) && pr.proposer != me && pr.proposer != asker)
            .map(|pr| (pr.proposer, None))
    })
}

/// The opening the world's hearsay tells of ("Kana Brantham needs help."), as an offer told in this talk: it has no posting
/// of its own, so it is an opening of the winter hand, open, with the one who needs the help as its issuer and its place when
/// the world holds one. What the town does not hold of it (pay, task) is empty, and is sent to the issuer.
fn hearsay(q: &Query) -> Option<Opportunity> {
    let (issuer, place) = hand_needed(q.me, q.asker, q.g)?;
    Some(Opportunity { id: crate::opportunity::OpportunityId(0), city: Default::default(), origin: Origin::Shift, issuer, place, wants: Vec::new(), reward: 0, deadline: None, status: OpportunityStatus::Open, channels: Channels(0), day: q.now.day() as u32, text: String::new() })
}

/// The first offer of the list that stands open and that the one asked may tell to the asker: not their own.
pub(crate) fn first_posted(q: &Query) -> Option<Opportunity> {
    if !visitor(q) {
        return None;
    }
    told(q, q.tr.offers).find(|op| op.status == OpportunityStatus::Open && op.issuer != q.asker).cloned()
}

/// The opening this resident tells in talk: the first of the list, else the one the world's hearsay tells of.
pub(crate) fn first_to_tell(q: &Query) -> Option<Opportunity> {
    first_posted(q).or_else(|| if visitor(q) { hearsay(q) } else { None })
}

/// An offer told in one turn: who needs a hand or the thing wanted, where, and what it pays ("Kana Brantham needs help at
/// Sarner Goods for 4 coins."). A request is told as the book of requests tells it (`work_line`).
pub(crate) fn tell_line(q: &Query, op: &Opportunity, reg: lingua::marks::Register) -> Option<SpeechPlan> {
    if let Origin::Request(rid) = op.origin {
        let r = q.g.requests.iter().find(|r| r.id == rid)?;
        return Some(work_line(&Ask { me: q.me, asker: q.asker, now: q.now, reg, g: q.g, mentioned: &[] }, r));
    }
    let mut say = need_line(q, op)?;
    if let Some(p) = op.place {
        say = say.place(Np::site(q.g.sim.world().place(p).name.clone(), p.0));
    }
    if op.reward > 0 {
        say = say.coins(op.reward);
    }
    Some(say.certainty(Certainty::Sure).register(reg).plan())
}

/// The facts of one offer as lines to say, with the field each is the row of.
fn lines(q: &Query, op: &Opportunity, need: bool) -> Vec<Say> {
    let mut out: Vec<Say> = Vec::new();
    let job = Np::The(Concept::Job);
    if need {
        out.extend(need_line(q, op));
    }
    // What the told line names ("Kana needs help at the farm") is what "it" means after it: help, when no goods are wanted.
    let named = op.wants.is_empty().then_some(Np::Bare(Concept::Help));
    if let Some(p) = op.place {
        let name = q.g.sim.world().place(p).name.clone();
        for theme in std::iter::once(job.clone()).chain(named) {
            out.push(Say::new(Act::Assert, Concept::Be).agent(theme).place(Np::site(name.clone(), p.0)));
        }
    }
    if op.reward > 0 {
        out.push(Say::new(Act::Assert, Concept::Pay).agent(job.clone()).coins(op.reward));
    }
    if let OpportunityStatus::Taken(by) | OpportunityStatus::TakenByOther(by) = op.status {
        if let Some(who) = person(q, by) {
            out.push(Say::new(Act::Assert, Concept::Take).agent(who).thing(job.clone()).verb_group(Some(Tense::Past), None, Modality::None));
        }
    }
    if op.status == OpportunityStatus::Open {
        out.extend(whom_to_ask(q, op));
    }
    out
}

/// "You should ask Kana.": the one who gives the work, when that is neither of the two who talk.
fn whom_to_ask(q: &Query, op: &Opportunity) -> Option<Say> {
    let issuer = (op.issuer != q.asker && op.issuer != q.me).then(|| person(q, op.issuer)).flatten()?;
    Some(Say::new(Act::Assert, Concept::Ask).agent(Np::Addressee).patient(issuer).verb_group(None, None, Modality::Should))
}

/// The same as an answer, for what only the issuer can say.
pub(crate) fn issuer_line(q: &Query, op: &Opportunity, reg: lingua::marks::Register) -> Option<SpeechPlan> {
    Some(whom_to_ask(q, op)?.certainty(Certainty::Sure).register(reg).plan())
}

/// The facts of the offers the one asked may tell, as messages bound to the world's ids.
pub(crate) fn facts(q: &Query) -> Vec<Found> {
    let mut out = Vec::new();
    if !visitor(q) {
        return out;
    }
    let mut standing: Vec<Opportunity> = told(q, q.tr.offers).cloned().collect();
    if standing.is_empty() {
        standing.extend(hearsay(q));
    }
    for op in &standing {
        // A request says its wish as the book of requests does.
        let wish = match op.origin {
            Origin::Request(rid) => q.g.requests.iter().find(|r| r.id == rid).and_then(|r| {
                let a = Ask { me: q.me, asker: q.asker, now: q.now, reg: lingua::marks::Register::Plain, g: q.g, mentioned: &[] };
                work_line(&a, r).utt.content.and_then(|c| c.frame).and_then(|f| f.message)
            }),
            _ => None,
        };
        let wish = wish.and_then(|m| bound(*m, q));
        let need = wish.is_none();
        out.extend(wish.map(found));
        let says = lines(q, op, need);
        for say in says.into_iter().filter(Say::lossless) {
            if let Some(message) = bound(say.message(), q) {
                out.push(found(message));
            }
        }
    }
    out
}

/// The questions the job told in this talk is asked, by the event of the message and the role asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum WorkAsk {
    /// "What would I have to do?", "What do I need to bring?": the work itself.
    What,
    /// "Where do I begin?"
    Where,
    /// "When can I start?"
    When,
    /// "What does it pay?", "Will she pay me?"
    Pay,
    /// "Who do I work for?"
    Whom,
    /// "How do I get this job?", "Who should I ask?"
    How,
    /// "Who needs it?"
    Needs,
}

/// What a message asks of the job told, when it asks of one; read from the typed event and its roles, never from words.
pub(crate) fn work_ask(m: &Message) -> Option<WorkAsk> {
    let Some(Node::Ev { concept, attrs, .. }) = m.nodes.first() else { return None };
    let asked = |r: Role| matches!(select::role(m, NodeId(0), r), Some(Node::En(Ent::Asked)));
    let job = |r: Role| matches!(select::role(m, NodeId(0), r), Some(Node::En(Ent::Desc { concept, .. }))
        if matches!(lingua::concepts::from_mcl(*concept), Some(Concept::Job | Concept::Work)));
    // "it" of the offer told: nothing else it could be, or the help that was asked for
    let open = matches!(select::role(m, NodeId(0), Role::Theme), Some(Node::En(Ent::Unknown)))
        || matches!(select::role(m, NodeId(0), Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if lingua::concepts::from_mcl(*concept) == Some(Concept::Help));
    let speaker = matches!(select::role(m, NodeId(0), Role::Agent), Some(Node::En(Ent::Speaker)));
    let should = attrs.modality == Modality::Should;
    match lingua::concepts::from_mcl(*concept) {
        Some(Concept::Pay) => Some(WorkAsk::Pay),
        Some(Concept::Start) if asked(Role::Place) => Some(WorkAsk::Where),
        // "Where is it?", "Where is the job?" after the offer
        Some(Concept::Be) if asked(Role::Place) && (job(Role::Theme) || open) => Some(WorkAsk::Where),
        Some(Concept::Start) if asked(Role::Time) => Some(WorkAsk::When),
        // "What do you do?" asks the one asked for their own work
        Some(Concept::Do | Concept::Bring) if asked(Role::Theme) && !matches!(select::role(m, NodeId(0), Role::Agent), Some(Node::En(Ent::Addressee))) => Some(WorkAsk::What),
        Some(Concept::WorkV) if [Role::Beneficiary, Role::Recipient, Role::Goal, Role::Source].into_iter().any(asked) => Some(WorkAsk::Whom),
        // whom the asker is to ask is the way to the job
        Some(Concept::Ask) if asked(Role::Recipient) && speaker && should => Some(WorkAsk::How),
        Some(Concept::Need) if asked(Role::Agent) => Some(WorkAsk::Needs),
        // Getting has no concept of its own in the town's table: the event is the reader's `Get`, with the job for its theme.
        None if lingua::mcl::legend::concept("Get") == Some(*concept) && job(Role::Theme) => Some(WorkAsk::How),
        _ => None,
    }
}

/// What a message asks of this offer: a question of who needs a thing is one of it only when the thing is what the offer
/// wants, the help of an offer that wants no thing, or an "it" nothing else took.
pub(crate) fn asked_of(m: &Message, op: &Opportunity) -> Option<WorkAsk> {
    let what = work_ask(m)?;
    if what != WorkAsk::Needs {
        return Some(what);
    }
    let same = match select::role(m, NodeId(0), Role::Theme)? {
        Node::En(Ent::Unknown) => true,
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => {
            let kind = lingua::concepts::from_mcl(*concept);
            op.wants.first().map_or(kind == Some(Concept::Help), |&(item, _)| kind.is_some() && kind == lingua::concepts::from_mcl(crate::concepts::mcl_of_item(item)))
        }
        _ => false,
    };
    same.then_some(what)
}

/// Who the work is for, as the offer holds it: where the one who needs the help is, else that they need it.
pub(crate) fn employer_line(q: &Query, op: &Opportunity, reg: lingua::marks::Register) -> Option<SpeechPlan> {
    let who = person(q, op.issuer)?;
    let say = match op.place {
        Some(p) => Say::new(Act::Assert, Concept::Be).agent(who).place(Np::site(q.g.sim.world().place(p).name.clone(), p.0)),
        None => need_line(q, op)?,
    };
    Some(say.certainty(Certainty::Sure).register(reg).plan())
}

/// What the offer holds of what is asked, as a line: where the job is, what it pays. What it does not hold is no line, and is
/// sent to the issuer by the caller.
pub(crate) fn held_line(q: &Query, op: &Opportunity, what: WorkAsk, reg: lingua::marks::Register) -> Option<SpeechPlan> {
    let job = Np::The(Concept::Job);
    let say = match what {
        WorkAsk::Where => {
            let p = op.place?;
            Say::new(Act::Assert, Concept::Be).agent(job).place(Np::site(q.g.sim.world().place(p).name.clone(), p.0))
        }
        WorkAsk::Needs => need_line(q, op)?,
        WorkAsk::Pay if op.reward > 0 => Say::new(Act::Assert, Concept::Pay).agent(job).coins(op.reward),
        _ => return None,
    };
    Some(say.certainty(Certainty::Sure).register(reg).plan())
}

fn bound(m: Message, q: &Query) -> Option<Message> {
    crate::memory::bound(&m, q.me, q.asker)
}

fn found(message: Message) -> Found {
    Found { message, basis: Basis::World("offers"), certainty: Certainty::Sure }
}

#[cfg(test)]
#[path = "offers_tests.rs"]
mod tests;
