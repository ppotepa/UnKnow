//! A follow-up is answered from the line the resident said last (docs/lingua.md 22.23). The visitor's second question leans
//! on that line: "Where?", "When was that?", "Who did it?" ask for a role of the event just told; "Who told you?" and "How do
//! you know?" ask where the line comes from. Both are answered from the message of the resident's own last line (the plan
//! carries it, `frame.message`), as messages the writer words: no text is matched, and a line with content of its own is never
//! touched (`want_*` accept only the elliptical shapes).
//!
//! The reader gives the elliptical question as `AskWh` of the event `Happen` with one asked role and nothing else (the
//! contract of the reader's follow-up packet), or as the typed reading `story()` makes of "When was that?" (the same event in
//! the plan's own form); both are taken here.
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Register, Time};
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
use lingua::say::{Np, Say};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

use super::Said;
use kernel::PersonId;

pub struct Ask<'a> {
    pub asker: PersonId,
    pub reg: Register,
    /// The name of a person of the world, as the resident may say it.
    pub name_of: &'a dyn Fn(u32) -> Option<String>,
    /// The last line this resident said in this talk, as the plan that was worded.
    pub again: Option<&'a SpeechPlan>,
    /// The news told last in this talk: what "When was that?" is about after other lines.
    pub news: Option<&'a SpeechPlan>,
}

/// What a follow-up asks about the line said last.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Follow {
    /// A role of the event told: the place, the time, the doer, the cause, the amount.
    Role(Role),
    /// Where the line comes from: "Who told you?", "How do you know?"
    Source,
}

/// The roles a follow-up may ask for.
fn askable(role: Role) -> bool {
    matches!(role, Role::Agent | Role::Place | Role::Time | Role::Cause | Role::Amount)
}

/// The roles that say who did what to whom: they stay when one role of the event is answered.
fn core(role: Role) -> bool {
    matches!(role, Role::Agent | Role::Patient | Role::Theme | Role::Recipient | Role::Source | Role::Goal | Role::Topic | Role::Beneficiary | Role::Side)
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(id.0 as usize)
}

fn is(m: &Message, id: NodeId, e: Ent) -> bool {
    matches!(node(m, id), Some(Node::En(x)) if *x == e)
}

/// The follow-up a message of the reader's is: the elliptical question of one asked role, or a question of the source.
pub fn want_message(m: &Message) -> Option<Follow> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let name = legend::name_of(*concept);
    // "Do you believe it?": of a thing told to the one asked, whose source is the answer
    if m.act == MAct::AskIf {
        // "Did you see it yourself?": whether the news was seen is where it comes from
        if let ("See", [(Role::Agent, who), (Role::Theme, what)]) = (name, roles.as_slice()) {
            let past = matches!(attrs.tense, Some((Tense::Past, _)));
            return (past && !attrs.negative && is(m, *who, Ent::Addressee) && is(m, *what, Ent::Unknown)).then_some(Follow::Source);
        }
        let ("Believe", [(Role::Agent, who), (Role::Topic, what)]) = (name, roles.as_slice()) else { return None };
        let told_to_me = matches!(node(m, *what), Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Tell"
            && roles.iter().any(|(r, id)| *r == Role::Recipient && is(m, *id, Ent::Addressee)));
        return (is(m, *who, Ent::Addressee) && told_to_me).then_some(Follow::Source);
    }
    if m.act != MAct::AskWh {
        return None;
    }
    let present = !matches!(attrs.tense, Some((Tense::Past, _)));
    match (name, roles.as_slice()) {
        ("Happen", [(role, id)]) if askable(*role) && is(m, *id, Ent::Asked) => Some(Follow::Role(*role)),
        // "Where?": a place asked of nothing named ("Where is the smith?" names its theme)
        ("Be", [(Role::Theme, what), (Role::Place, at)]) if present && is(m, *what, Ent::Unknown) && is(m, *at, Ent::Asked) => Some(Follow::Role(Role::Place)),
        // "Who did it?" ("Who did the baking?" names its theme)
        ("Do", [(Role::Agent, who), (Role::Theme, what)]) if is(m, *who, Ent::Asked) && is(m, *what, Ent::Unknown) => Some(Follow::Role(Role::Agent)),
        ("Tell", [(Role::Agent, who), (Role::Recipient, whom)]) if is(m, *who, Ent::Asked) && is(m, *whom, Ent::Addressee) => Some(Follow::Source),
        ("Tell", [(Role::Agent, who), (Role::Recipient, whom), (Role::Topic, what)]) if is(m, *who, Ent::Asked) && is(m, *whom, Ent::Addressee) && is(m, *what, Ent::Unknown) => Some(Follow::Source),
        ("Know", [(Role::Agent, who), (Role::Source, from)]) if is(m, *who, Ent::Addressee) && is(m, *from, Ent::Asked) => Some(Follow::Source),
        // "How do you know?", with what is known left open
        ("Know", [(Role::Agent, who), (Role::Cause | Role::Source | Role::Instrument, from), (Role::Topic, what)] | [(Role::Agent, who), (Role::Topic, what), (Role::Cause | Role::Source | Role::Instrument, from)])
            if is(m, *who, Ent::Addressee) && is(m, *from, Ent::Asked) && is(m, *what, Ent::Unknown) => Some(Follow::Source),
        _ => None,
    }
}

/// "When was that?", "Where was that?": a past question of the time or place of "that", with nothing else said of it.
fn of_that(m: &Message) -> Option<Role> {
    if m.act != MAct::AskWh {
        return None;
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if legend::name_of(*concept) != "Be" || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let mut asked = None;
    for (role, id) in roles {
        match node(m, *id)? {
            Node::En(Ent::Asked) if matches!(role, Role::Time | Role::Place) => asked = Some(*role),
            Node::En(Ent::Unknown) => {}
            Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Thing" => {}
            _ => return None,
        }
    }
    asked
}
/// The follow-up a typed reading is, in the plan's own form (what `story()` makes of "When was that?").
pub fn want_content(act: Act, c: Option<&Content>) -> Option<Follow> {
    let Act::AskWh(wh) = act else { return None };
    let c = c?;
    let nothing_else = c.agent == Arg::None && c.patient == Arg::None && c.owner == Arg::None && c.place == Arg::None
        && c.time == Time::None && c.qty.is_none() && c.coins.is_none() && c.reason.is_none() && c.link.is_none() && !c.neg;
    let role = match wh {
        Wh::Who => Role::Agent,
        Wh::Where => Role::Place,
        Wh::When => Role::Time,
        Wh::Why => Role::Cause,
        Wh::HowMuch | Wh::HowMany => Role::Amount,
        Wh::What | Wh::Whose => return None,
    };
    let generic = |a: &Arg| matches!(a, Arg::None | Arg::Thing { concept: Concept::Thing, referent: None, .. });
    match c.pred {
        Concept::Happen if nothing_else && generic(&c.thing) => Some(Follow::Role(role)),
        Concept::Tell if wh == Wh::Who && c.agent == Arg::Asked && c.patient == Arg::Addressee && c.thing == Arg::None
            && c.place == Arg::None && c.time == Time::None => Some(Follow::Source),
        Concept::Know if wh == Wh::Why && c.agent == Arg::Addressee && c.thing == Arg::None && nothing_else_but_agent(c) => Some(Follow::Source),
        _ => None,
    }
}

fn nothing_else_but_agent(c: &Content) -> bool {
    c.patient == Arg::None && c.place == Arg::None && c.time == Time::None && c.reason.is_none() && c.link.is_none() && !c.neg
}

/// The message of a plan the resident said, when it said an event as an assertion.
fn said_message(plan: &SpeechPlan) -> Option<&Message> {
    if !matches!(plan.utt.act, Act::Assert) {
        return None;
    }
    plan.utt.content.as_ref()?.frame.as_ref()?.message.as_deref()
}

/// The event of a told line and the one it was told by: the line is the event itself, or a report of it ("Fana said that ...").
struct Told<'m> {
    m: &'m Message,
    event: usize,
    teller: Option<NodeId>,
}

fn told(m: &Message) -> Option<Told<'_>> {
    match m.nodes.first()? {
        Node::Ev { .. } => Some(Told { m, event: 0, teller: None }),
        Node::Op { op: lingua::mcl::Op::Says, args } if args.len() == 2 => {
            let event = args[1].0 as usize;
            matches!(m.nodes.get(event), Some(Node::Ev { .. })).then_some(Told { m, event, teller: Some(args[0]) })
        }
        _ => None,
    }
}

/// The node an event holds in a role, when it is something (not an unknown).
fn filler(t: &Told, role: Role) -> Option<NodeId> {
    let Some(Node::Ev { roles, .. }) = t.m.nodes.get(t.event) else { return None };
    roles.iter().find(|(r, id)| *r == role && !matches!(node(t.m, *id), Some(Node::En(Ent::Unknown | Ent::Asked)))).map(|(_, id)| *id)
}

/// Copies a node and what it reaches into `out`, keeping of an event only the roles `keep` allows. `at` is the slot of the
/// copy when it must be a given one (the root).
fn copy(src: &Message, id: NodeId, out: &mut Vec<Node>, at: Option<usize>, keep: &dyn Fn(Role) -> bool) -> Option<NodeId> {
    let slot = match at {
        Some(slot) => slot,
        None => {
            out.push(Node::Nx { start: 0, len: 0 });
            out.len() - 1
        }
    };
    if out.len() > 40 {
        return None;
    }
    let made = match src.nodes.get(id.0 as usize)? {
        Node::Ev { concept, roles, attrs } => {
            let mut kept = Vec::new();
            for (role, to) in roles {
                if keep(*role) {
                    kept.push((*role, copy(src, *to, out, None, &|_| true)?));
                }
            }
            Node::Ev { concept: *concept, roles: kept, attrs: *attrs }
        }
        Node::Op { op, args } => {
            let mut made = Vec::new();
            for to in args {
                made.push(copy(src, *to, out, None, &|_| true)?);
            }
            Node::Op { op: *op, args: made }
        }
        other => other.clone(),
    };
    out[slot] = made;
    Some(NodeId(slot as u8))
}

/// The event of a told line said as a whole statement with the one role that was asked for and the roles that say who did
/// what to whom: "Vad Venner helped Fana Haskley at Venn Joinery." for "Where?".
fn restated(t: &Told, role: Role, reg: Register) -> Option<SpeechPlan> {
    let mut nodes = vec![Node::Nx { start: 0, len: 0 }];
    let keep = |r: Role| core(r) || r == role;
    match t.teller {
        // A report stays a report: what was only heard is not said as the resident's own claim.
        Some(teller) => {
            let who = copy(t.m, teller, &mut nodes, None, &|_| true)?;
            let event = copy(t.m, NodeId(t.event as u8), &mut nodes, None, &keep)?;
            nodes[0] = Node::Op { op: lingua::mcl::Op::Says, args: vec![who, event] };
        }
        None => {
            copy(t.m, NodeId(t.event as u8), &mut nodes, Some(0), &keep)?;
        }
    }
    let m = Message {
        act: if t.teller.is_some() { MAct::Report } else { MAct::Assert },
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: if t.m.certainty == lingua::mcl::Certainty::DontKnow { lingua::mcl::Certainty::Sure } else { t.m.certainty },
        source: Source::None,
        nodes,
        names: t.m.names.clone(),
    }
    .canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

/// "I don't know when.": what is not known, from the clause told with the asked role left open.
fn not_known(plan: &SpeechPlan, follow: Follow, reg: Register) -> Option<SpeechPlan> {
    let mut c = plan.utt.content.clone()?;
    let wh = match follow {
        Follow::Role(Role::Agent) => Wh::Who,
        Follow::Role(Role::Place) => Wh::Where,
        Follow::Role(Role::Time) => Wh::When,
        Follow::Role(Role::Cause) => Wh::Why,
        Follow::Role(_) => Wh::HowMuch,
        Follow::Source => return None,
    };
    match follow {
        Follow::Role(Role::Agent) => c.agent = Arg::None,
        Follow::Role(Role::Place) => c.place = Arg::None,
        Follow::Role(Role::Time) => c.time = Time::None,
        Follow::Role(Role::Cause) => c.reason = None,
        _ => {
            c.qty = None;
            c.coins = None;
        }
    }
    // The clause keeps its tense; the whole message is made again from its parts.
    if let Some(frame) = c.frame.as_mut() {
        frame.message = None;
    }
    c.link = None;
    Say::of_content(Act::AskWh(wh), &c).not_known().map(|p| SpeechPlan { register: reg, ..p })
}

/// The name of whoever told a line, as the report of it names them.
fn teller_np(a: &Ask, t: &Told, who: NodeId) -> Option<Np> {
    match node(t.m, who)? {
        Node::En(Ent::Name(k)) => t.m.names.get(*k as usize).cloned().map(Np::Name),
        Node::En(Ent::Person(p)) if *p == a.asker.0 => Some(Np::Addressee),
        Node::En(Ent::Person(p)) => (a.name_of)(*p).map(Np::Name),
        Node::En(Ent::Addressee) => Some(Np::Addressee),
        Node::En(Ent::Speaker) => Some(Np::Speaker),
        _ => None,
    }
}

/// "Fana Haskley told me.", "I saw it.": where the line said last comes from, by what the line itself says of it.
fn source_of(a: &Ask, plan: &SpeechPlan, t: &Told) -> Option<SpeechPlan> {
    use lingua::mcl::Certainty as C;
    let past = |s: Say| s.verb_group(Some(Tense::Past), None, Modality::None).register(a.reg).said();
    if let Some(who) = t.teller {
        let np = teller_np(a, t, who)?;
        return Some(past(Say::new(Act::Assert, Concept::Tell).agent(np).patient(Np::Speaker)));
    }
    match &t.m.source {
        Source::Saw => Some(past(Say::new(Act::Assert, Concept::See).agent(Np::Speaker).thing(Np::Third(2)))),
        // What one did oneself was not seen: the older arms answer.
        Source::Did => None,
        _ if t.m.certainty == C::DontKnow || plan.certainty == lingua::marks::Certainty::DontKnow => {
            let mut again = plan.clone();
            again.register = Register::Plain;
            Some(again)
        }
        _ => None,
    }
}

/// The answer to a follow-up, from the line this resident said last. None when the last line is no event told, when the
/// question is not a follow-up, or when the event is a state ("The smith is Alta Garr."): the older arms answer those.
pub fn answer(a: &Ask, act: Option<Act>, c: Option<&Content>, m: Option<&Message>) -> Option<SpeechPlan> {
    if let (Some(role), Some(news)) = (m.and_then(of_that), a.news) {
        let t = told(said_message(news)?)?;
        return match filler(&t, role) {
            Some(_) => restated(&t, role, a.reg),
            None => not_known(news, Follow::Role(role), a.reg),
        };
    }
    let follow = m.and_then(want_message).or_else(|| want_content(act?, c))?;
    // "Who did it?" after news: the deed is in the news when the last line carries no event of its own
    let plan = a.again.filter(|p| said_message(p).is_some()).or(a.news.filter(|_| follow == Follow::Role(Role::Agent))).or(a.again)?;
    if follow == Follow::Source {
        // of the line said last, or, where that is no news ("I didn't lie to you."), of the news told before it
        return [Some(plan), a.news].into_iter().flatten().find_map(|p| source_of(a, p, &told(said_message(p)?)?));
    }
    let msg = said_message(plan)?;
    let t = told(msg)?;
    match follow {
        Follow::Source => None,
        Follow::Role(role) => {
            let Some(Node::Ev { concept, .. }) = t.m.nodes.get(t.event) else { return None };
            let verb = lingua::concepts::Concept::ALL.iter().copied().find(|k| k.mcl() == *concept)?;
            if !verb.is_verb() || matches!(verb, Concept::Be | Concept::Have | Concept::Know | Concept::Want | Concept::Need | Concept::Cost | Concept::Own) {
                return None;
            }
            match filler(&t, role) {
                Some(_) => restated(&t, role, a.reg),
                None => not_known(plan, follow, a.reg),
            }
        }
    }
}

#[cfg(test)]
mod tests;
