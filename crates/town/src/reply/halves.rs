//! Two things asked in one line, "Did you go to the farm or stay home?": a line whose answer as a whole is that nothing is
//! known is answered by each half as typed alone. A half that holds is the answer, said once; both denied is "Neither.";
//! one denied, that denial; neither known, one "I don't know.". A who- or what-question with an answer offered ("Who is that
//! for, the guards?") has its open question answered.
use super::*;
use lingua::marks::Certainty;
use lingua::mcl::{Act as MAct, Ent, Message, Node, NodeId, Op, Role};
use lingua::response::Response;

/// The answer of the line's halves; none for a line that is no such question, or that is answered as it stands.
pub(super) fn answer(heard: &Analysis, mut reply: impl FnMut(&Analysis, &Reading) -> Option<Turn>) -> Option<Turn> {
    let offered = offered(heard);
    let halves = if offered.is_some() { Vec::new() } else { split(heard) };
    if offered.is_none() && halves.is_empty() {
        return None;
    }
    let alone = |r: &Reading| Analysis { readings: vec![r.clone()], sentences: vec![r.clone()], unsupported: None, missing: Vec::new(), ..heard.clone() };
    if let Some(open) = offered {
        return reply(&alone(&open), &open);
    }
    // what an arm of its own answers as one (a choice between two liked things, the cheaper of two) is left to it
    let whole = heard.readings.first()?;
    // a bare "Yes." or "No." to two things says nothing of either
    // a taste told where no liking was asked ("Do you keep sheep for wool or meat?" met with "I like meat.") is no answer
    let liking = halves.iter().any(|(_, m)| matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if matches!(lingua::mcl::legend::name_of(*concept), "Like" | "Want" | "Love" | "Prefer")));
    let astray = |t: &Turn| !liking && t.plan().utt.content.as_ref().is_some_and(|c| matches!(c.pred, Concept::Like | Concept::Want) && !c.neg);
    if reply(heard, whole).is_some_and(|t| !weak(&t) && !denies(&t) && !astray(&t) && t.plan().utt.content.is_some()) {
        return None;
    }
    // a half is answered only by what speaks of its own event and time, from something held; else it is not known
    let answers: Vec<(Turn, Message)> = halves.into_iter().filter_map(|(r, m)| {
        let turn = reply(&alone(&r), &r).filter(|t| t.deed().is_none() && !astray(t))?;
        (weak(&turn) || answers_it(&turn, &r)).then_some((turn, m))
    }).collect();
    if let Some((turn, m)) = answers.iter().find(|(t, _)| !weak(t) && !denies(t)) {
        return Some(spelled(turn, m, false));
    }
    let denied: Vec<&(Turn, Message)> = answers.iter().filter(|(t, _)| denies(t)).collect();
    match denied.as_slice() {
        [(first, _), _, ..] => {
            let mut turn = Turn::one(Response::Neither.plan(first.plan().register), None, first.latency).with_basis(crate::basis::Basis::Formula);
            turn.parts[0].response = Some(ExplicitResponse { text: Response::Neither.words(), complete: false, revises_price: false, short: None });
            Some(turn)
        }
        [(one, m)] => Some(spelled(one, m, true)),
        [] => answers.into_iter().next().map(|(t, _)| t).or_else(|| {
            let not_known = answers::nonanswer::not_known(None, Register::Plain);
            Some(Turn::one(not_known, None, 2).with_basis(crate::basis::Basis::Formula))
        }),
    }
}

/// A bare "Yes." or "No." does not say which half: the half is said as so, or as not so.
fn spelled(turn: &Turn, half: &Message, not: bool) -> Turn {
    let plan = turn.plan();
    match stated(half, plan.register, not).filter(|_| plan.utt.content.is_none()) {
        Some(said) => Turn::one(said, None, turn.latency).with_basis(crate::basis::Basis::Formula),
        None => turn.clone(),
    }
}

/// Whether the answer says nothing of what was asked.
fn weak(t: &Turn) -> bool {
    let p = t.plan();
    p.utt.act == Act::Clarify || p.certainty == Certainty::DontKnow
        || p.utt.act == Act::Exclaim && p.utt.content.as_ref().is_some_and(|c| c.pred == Concept::See)
}

fn denies(t: &Turn) -> bool {
    let p = t.plan();
    !weak(t) && (p.utt.act == Act::Refuse || p.utt.content.as_ref().is_some_and(|c| c.neg))
}

/// Whether the answer is about the half's own event and roles, of the past when the half is and only then: a denial of a
/// half that lost what it asked is no answer. A bare "Yes." or "No." of a fact is of the half as asked.
fn answers_it(t: &Turn, half: &Reading) -> bool {
    // "Is X a Y?" read back without its Y: no "no" to that is about what was asked
    if denies(t) && half.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.quality.is_none() && c.thing == Arg::None
        && c.patient == Arg::None && c.place == Arg::None && c.owner == Arg::None) {
        return false;
    }
    let (Some(said), Some(asked)) = (t.plan().utt.content.as_ref(), half.utt.content.as_ref()) else { return true };
    let past = super::reaction::in_the_past;
    // advice on what the asker should do, and a deed of the one asked in the half's own time or later, answer the half
    if asked.agent == Arg::Speaker {
        return true;
    }
    if said.agent == Arg::Speaker {
        return past(asked) || !past(said);
    }
    let family = |c: Concept| if matches!(c, Concept::Be | Concept::Have | Concept::Live | Concept::Stay) { Concept::Be } else { c };
    family(said.pred) == family(asked.pred) && past(said) == past(asked)
}

/// A question of who or what with its answer offered after it: the open question.
fn offered(heard: &Analysis) -> Option<Reading> {
    let [open, guess] = heard.sentences.as_slice() else { return None };
    let offers = guess.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { .. }));
    (matches!(open.utt.act, Act::AskWh(_)) && open.utt.act == guess.utt.act && offers).then(|| open.clone())
}

/// The two halves of a yes-or-no question of "or", each as a reading of its own with its message; the second takes from the
/// first who does it, where it names nobody.
fn split(heard: &Analysis) -> Vec<(Reading, Message)> {
    let read = || -> Option<Vec<(Reading, Message)>> {
        let [r] = heard.sentences.as_slice() else { return None };
        if r.utt.act != Act::AskIf {
            return None;
        }
        let tongue = crate::speech::default_tongue();
        let m = tongue.heard(r).0;
        let Some(Node::Op { op: Op::Or, args }) = m.nodes.first() else { return None };
        let [first, second] = args.as_slice() else { return None };
        [(*first, None), (*second, Some(*first))].into_iter().map(|(id, from)| {
            let half = half(&m, id, from)?;
            let mut plan = tongue.plan_of(&half, Register::Plain)?;
            // "Is it morning?" typed alone asks what "it" is, a time named as the thing: so is each half of the hour
            if let (Some(c), Some(hour)) = (plan.utt.content.as_mut(), hour_of(&half)) {
                (c.agent, c.thing, c.time) = (Arg::Third(2), Arg::Thing { concept: hour, det: lingua::marks::Det::Bare, referent: None }, lingua::marks::Time::None);
            }
            // the clock and the sky are asked by the message, as a line typed alone keeps it
            if let Some(c) = plan.utt.content.as_mut().filter(|c| c.frame.is_none()) {
                c.frame = Some(lingua::speech_plan::Frame { tense: None, aspect: None, modality: lingua::mcl::Modality::None, act: None, message: Some(Box::new(half.clone())) });
            }
            Some((Reading { utt: plan.utt, confidence: r.confidence, certainty: r.certainty }, half))
        }).collect()
    };
    read().unwrap_or_default()
}

/// The time of day a half says "it" is.
fn hour_of(half: &Message) -> Option<Concept> {
    let Some(Node::Ev { concept, roles, .. }) = half.nodes.first() else { return None };
    if lingua::mcl::legend::name_of(*concept) != "Be" {
        return None;
    }
    // of "it" only: what tomorrow is, is no question for the clock
    let it = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| half.nodes.get(usize::from(id.0)));
    if !matches!(it, Some(Node::En(Ent::Unknown))) && !matches!(it, Some(Node::En(Ent::Desc { concept, .. })) if lingua::mcl::legend::name_of(*concept) == "Day") {
        return None;
    }
    let said = roles.iter().find(|(r, _)| *r == Role::Quality)?.1;
    let Some(Node::En(Ent::Desc { concept, .. })) = half.nodes.get(usize::from(said.0)) else { return None };
    let time = lingua::mcl::legend::get(*concept).is_some_and(|e| e.class == lingua::mcl::legend::Class::Time);
    lingua::concepts::from_mcl(*concept).filter(|_| time)
}

/// The event `id` of the message as a message of its own.
fn half(m: &Message, id: NodeId, from: Option<NodeId>) -> Option<Message> {
    let mut nodes = Vec::new();
    copy(m, id, &mut nodes)?;
    let lacks = |nodes: &[Node]| matches!(nodes.first(), Some(Node::Ev { roles, .. }) if !roles.iter().any(|(r, _)| *r == Role::Agent || *r == Role::Theme));
    if lacks(&nodes) {
        let Node::Ev { roles, .. } = m.nodes.get(usize::from(from?.0))? else { return None };
        let (role, who) = roles.iter().find(|(r, _)| *r == Role::Agent).or_else(|| roles.iter().find(|(r, _)| *r == Role::Theme))?;
        let who = copy(m, *who, &mut nodes)?;
        let Some(Node::Ev { roles, .. }) = nodes.first_mut() else { return None };
        roles.push((*role, who));
    }
    let out = Message { nodes, ..m.clone() }.canonical();
    out.validate().ok()?;
    Some(out)
}

fn copy(from: &Message, id: NodeId, out: &mut Vec<Node>) -> Option<NodeId> {
    let at = out.len();
    out.push(Node::Nx { start: 0, len: 0 });
    let mut node = from.nodes.get(usize::from(id.0))?.clone();
    match &mut node {
        Node::En(Ent::Desc { of: Some(of), .. }) => *of = copy(from, *of, out)?,
        Node::Ev { roles, .. } => {
            for (_, to) in roles {
                *to = copy(from, *to, out)?;
            }
        }
        Node::Op { args, .. } => {
            for to in args {
                *to = copy(from, *to, out)?;
            }
        }
        _ => {}
    }
    out[at] = node;
    Some(NodeId(u8::try_from(at).ok()?))
}

/// The half said as so by the one asked: "You worked." is "I worked.".
fn stated(half: &Message, reg: Register, not: bool) -> Option<lingua::speech_plan::SpeechPlan> {
    let mut m = half.clone();
    m.act = MAct::Assert;
    m.certainty = lingua::mcl::Certainty::Sure;
    for node in &mut m.nodes {
        match node {
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            _ => {}
        }
    }
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        attrs.negative = not;
    }
    crate::speech::default_tongue().plan_of(&m, reg)
}

