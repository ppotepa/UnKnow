//! What the visitor confides or tells of themself, met as a person would (docs/lingua.md 22.23): a feeling said with its
//! cause, a wrong regretted, a secret, and a wish or an offer held out on a condition. Each is a rule
//! over the shape of the message.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register};
use lingua::mcl::gist::Gist;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::heeds::{asks, offered, put, sells};
use world::About;
use super::{side, Reaction, Told};
use crate::answers::people::LIKED_AT;
use crate::answers::Said as _;
use crate::basis::Basis;
use crate::reply::reaction::acknowledge;

/// Character from which one feels for the troubled and asks what happened, and under which one only calls it bad.
const FEELS_FOR: u8 = 50;
const COLD: u8 = 30;
/// Honesty from which one tells the other to make good a wrong done to somebody else.
const UPRIGHT: u8 = 60;

pub(super) fn react(t: &Told, m: &Message) -> Option<Reaction> {
    if !matches!(m.act, MAct::Assert | MAct::Request | MAct::Offer) {
        return None;
    }
    secret(t, m)
        .or_else(|| regret(t, m))
        .or_else(|| suffered(t, m)).or_else(|| fallen_out(m))
        .or_else(|| feeling(t, m))
        .or_else(|| held_out(t, m))
        .or_else(|| left_out(t, m))
        // a good word on the talk is returned even with a part of it open
        .or_else(|| super::kind_word(t, m))
}

/// "Nobody here talks to me.": what nobody does for the speaker is a trouble of theirs, met with sorrow.
fn left_out(t: &Told, m: &Message) -> Option<Reaction> {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return None };
    let nobody = match at(m, roles, Role::Agent) {
        Some(Node::En(Ent::Desc { concept, of: None, .. })) => legend::name_of(*concept) == "Person",
        _ => false,
    };
    let me = [Role::Recipient, Role::Patient, Role::Theme].into_iter().any(|r| is_speaker(at(m, roles, r)));
    (attrs.negative && nobody && me && !matches!(attrs.tense, Some((Tense::Past, _))))
        .then(|| plain(vec![acknowledge(Quality::Bad, t.reg)]))
}

fn plain(plans: Vec<SpeechPlan>) -> Reaction {
    Reaction { plans, basis: Basis::Formula, words: None }
}

fn at<'a>(m: &'a Message, roles: &[(Role, NodeId)], role: Role) -> Option<&'a Node> {
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

fn is_speaker(n: Option<&Node>) -> bool {
    matches!(n, Some(Node::En(Ent::Speaker)))
}

fn concept_of(n: Option<&Node>) -> Option<lingua::mcl::Concept> {
    match n? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    }
}

fn character(t: &Told) -> world::Character {
    t.g.sim.world().people.get(t.me.index()).map_or_else(world::Character::default, |p| p.character)
}

fn liked(t: &Told) -> bool {
    t.g.soc.minds.relation(t.me, t.asker).liking >= LIKED_AT
}

/// A clear disclosure can be acknowledged. Helpable states go to `infer::meet`.
pub(super) fn feeling(t: &Told, m: &Message) -> Option<Reaction> {
    if t.tr.infer && crate::infer::offer_in(m).is_some_and(|o| o != crate::infer::Offer::Help) {
        return None;
    }
    let (joined, clauses) = match m.nodes.first()? {
        Node::Op { op: Op::After | Op::Because | Op::And | Op::Before, args } => (true, args.as_slice()),
        Node::Ev { .. } => (false, &[NodeId(0)][..]),
        _ => return None,
    };
    let visible = || clauses.iter().filter_map(|id| m.nodes.get(usize::from(id.0)));
    let states: Vec<_> = visible().filter_map(|n| {
        let Node::Ev { concept, roles, attrs } = n else { return None };
        let subject = match legend::name_of(*concept) {
            "Feel" => Role::Agent,
            "Be" if joined => Role::Theme,
            _ => return None,
        };
        let quality = concept_of(at(m, roles, Role::Quality))?;
        (!attrs.negative && is_speaker(at(m, roles, subject))).then_some((quality, roles, attrs))
    }).collect();
    let (first, roles, attrs) = *states.first()?;
    if states.len() == 1 && legend::name_of(first) == "Rude" {
        return Some(plain(vec![acknowledge(Quality::Fine, t.reg)]));
    }
    let direction = |quality| match legend::name_of(quality) {
        "Happy" | "Relieved" => Some(true),
        "Sad" | "Afraid" | "Angry" | "Lost" | "Hurt" => Some(false),
        _ => side(quality),
    };
    let positive = direction(first)?;
    if states.iter().any(|s| direction(s.0) != Some(positive)) {
        return None;
    }
    if positive {
        let harmful_cause = visible().any(|node| {
            let Node::Ev { concept, roles, attrs } = node else { return false };
            let mut deed = Gist::new(legend::name_of(*concept));
            deed.patient = world::Who::Someone;
            !attrs.negative && is_speaker(at(m, roles, Role::Agent)) && deed.gravity() > 0
        });
        return (!harmful_cause).then(|| plain(vec![acknowledge(Quality::Good, t.reg)]));
    }
    let mut plans = vec![acknowledge(Quality::Bad, Register::Plain)];
    // Nothing to ask where a cause was told or the fear is of what is to come.
    let alone = !joined && roles.len() == 2 && legend::name_of(first) != "Afraid"
        && !matches!(attrs.tense, Some((Tense::Future, _)));
    if alone && character(t).empathy >= FEELS_FOR {
        plans.extend(asks(t, "n0 Ev Happen topic:n1 t:past | n1 En asked"));
    }
    Some(plain(plans))
}

/// "I should not have said that.", "I am not proud of it.": what the speaker did and wishes undone. A wrong to the one told
/// is forgiven or held against by how the speaker is liked; of a wrong to another the upright say to make it good.
fn regret(t: &Told, m: &Message) -> Option<Reaction> {
    let regretted = m.nodes.iter().any(|n| {
        let Node::Ev { concept, roles, attrs } = n else { return false };
        let undone = attrs.negative && attrs.modality == Modality::Should && matches!(attrs.tense, Some((Tense::Past, _)))
            && is_speaker(at(m, roles, Role::Agent));
        let ashamed = concept_of(at(m, roles, Role::Quality)).is_some_and(|q| {
            matches!((legend::name_of(q), attrs.negative), ("Proud", true) | ("Ashamed", false))
        }) && (is_speaker(at(m, roles, Role::Agent)) || is_speaker(at(m, roles, Role::Theme))) && legend::name_of(*concept) != "Have";
        undone || ashamed
    });
    if !regretted {
        return None;
    }
    let to_me = m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Addressee)));
    let own = character(t);
    let plan = if to_me && (!liked(t) || own.empathy < COLD) {
        Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Bad).register(t.reg).said()
    } else if !to_me && own.honesty >= UPRIGHT {
        put(t, "Assert", "n0 Ev Apologize agent:n1 t:now m:should | n1 En addressee", None).unwrap_or_else(|| acknowledge(Quality::Fine, t.reg))
    } else {
        acknowledge(Quality::Fine, t.reg)
    };
    Some(plain(vec![plan]))
}

/// "Keep this to yourself.", "I have a secret.": promised by one who likes the speaker or holds to its own, else refused.
fn secret(t: &Told, m: &Message) -> Option<Reaction> {
    // a thing kept aside is no secret: the keeping is asked bare, with nothing else in the line
    let bare = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.modality == Modality::None);
    let asked = m.nodes.iter().any(|n| {
        let Node::Ev { concept, roles, attrs } = n else { return false };
        match legend::name_of(*concept) {
            "Keep" => bare && !attrs.negative && matches!(at(m, roles, Role::Agent), Some(Node::En(Ent::Addressee)))
                && matches!(at(m, roles, Role::Theme), Some(Node::En(Ent::Unknown)) | None),
            "Have" => is_speaker(at(m, roles, Role::Agent)) && matches!(at(m, roles, Role::Theme), Some(Node::En(Ent::Entry(k))) if is_entry(*k, "secret")),
            _ => false,
        }
    });
    if !asked {
        return None;
    }
    if liked(t) || character(t).loyalty >= UPRIGHT {
        let line = Say::new(Act::Assert, Concept::Tell).agent(Np::Speaker).thing(Np::Dummy).verb_group(Some(Tense::Future), None, Modality::None);
        return Some(plain(vec![line.negated(true).register(t.reg).said()]));
    }
    // the refusal, then why: it is somebody not known
    let mut plans = vec![put(t, "Assert", "n0 Ev Promise agent:n1 recipient:n2 topic:n3 neg m:can | n1 En speaker | n2 En addressee | n3 Nx 0+0", None)?];
    plans.push(Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Addressee).negated(true).register(t.reg).said());
    Some(plain(plans))
}

/// Whether the entry of the world's files is the one of this word.
fn is_entry(key: u32, word: &str) -> bool {
    let g = worldgraph::graph();
    g.by_key(key).is_some_and(|n| g.node(n).id.ends_with(word))
}

/// "I had a quarrel with my neighbour.": a quarrel or a loss of the speaker's own is met with sorrow; of a thing lost it is
/// also asked where, which the reaction to what is told does (`statement::sympathy`).
fn fallen_out(m: &Message) -> Option<Reaction> {
    let fell = m.nodes.iter().any(|n| {
        let Node::Ev { concept, roles, attrs } = n else { return false };
        let what = match legend::name_of(*concept) {
            "Have" => match at(m, roles, Role::Theme) {
                Some(Node::En(Ent::Entry(k))) if is_entry(*k, "quarrel") => Some("Quarrel"),
                other => concept_of(other).map(legend::name_of),
            },
            other => Some(other),
        };
        !attrs.negative && matches!(attrs.tense, Some((Tense::Past, _))) && (what == Some("Quarrel") || what == Some("Lose") && super::lost_someone(m))
            && is_speaker(at(m, roles, Role::Agent))
    });
    fell.then(|| plain(vec![acknowledge(Quality::Bad, Register::Plain)]))
}

/// "My purse was taken last night.": a wrong done to the speaker is met with sorrow and a question of the matter.
fn suffered(t: &Told, m: &Message) -> Option<Reaction> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let mut harm = Gist::new(legend::name_of(*concept));
    harm.patient = world::Who::Someone;
    let mine = |n: Option<&Node>| match n {
        Some(Node::En(Ent::Desc { of: Some(h), .. })) => is_speaker(m.nodes.get(usize::from(h.0))),
        other => is_speaker(other),
    };
    let victim = !is_speaker(at(m, roles, Role::Agent))
        && [Role::Theme, Role::Patient, Role::Source].into_iter().any(|r| mine(at(m, roles, r)));
    if !(harm.wrong() && victim) {
        return None;
    }
    let mut plans = vec![acknowledge(Quality::Bad, Register::Plain)];
    plans.extend(asks(t, "n0 Ev Be theme:n1 place:n2 t:past | n1 En addressee | n2 En asked"));
    Some(plain(plans))
}

/// "I'd like a pot if you have one.", "I can mend fences if you need it.": the wish or the offer held out is answered,
/// whatever it hangs on.
fn held_out(t: &Told, m: &Message) -> Option<Reaction> {
    let Some(Node::Op { op: Op::If(_), args }) = m.nodes.first() else { return None };
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    match node(args.get(1)?)? {
        Node::Op { op: Op::Wants, args } if is_speaker(node(args.first()?)) => {
            let Node::Ev { roles, .. } = node(args.get(1)?)? else { return None };
            Some(wished(t, at(m, roles, Role::Theme), t.reg))
        }
        Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Want" && is_speaker(at(m, roles, Role::Agent)) => {
            Some(wished(t, at(m, roles, Role::Theme), t.reg))
        }
        // an offer of work: each thing the speaker can do
        Node::Op { op: Op::And, args } => args.first().and_then(node).and_then(|n| offer(t, m, n)),
        other => offer(t, m, other),
    }
}

fn offer(t: &Told, m: &Message, n: &Node) -> Option<Reaction> {
    let Node::Ev { concept, roles, attrs } = n else { return None };
    // a hand offered against a danger is no offer of work: it is warned of
    if matches!(legend::name_of(*concept), "Try" | "Kill" | "Hunt" | "Fight") && is_speaker(at(m, roles, Role::Agent)) {
        return Some(plain(vec![Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Dangerous).register(t.reg).said()]));
    }
    (!attrs.negative && attrs.modality == Modality::Can && is_speaker(at(m, roles, Role::Agent)))
        .then(|| offered(t, concept_of(at(m, roles, Role::Theme))))
}

/// A wish to have a thing: whether the one told has it to sell, or which is meant.
fn wished(t: &Told, theme: Option<&Node>, reg: Register) -> Reaction {
    let ware = concept_of(theme).filter(|c| sells(t, *c)).and_then(lingua::concepts::from_mcl);
    match ware.and_then(|w| crate::reply::kind_for(w, t.me, t.g, true).map(|stock| (w, stock))) {
        Some((ware, stock)) => {
            let line = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(ware)).register(reg);
            let line = if crate::reply::own_things(t.g, t.me, stock).is_empty() { line.no() } else { line };
            Reaction { plans: vec![line.said()], basis: Basis::World("stock"), words: None }
        }
        None => {
            let words = lingua::response::Response::Agreed;
            Reaction { plans: vec![words.plan(reg)], basis: Basis::Formula, words: Some(words) }
        }
    }
}
