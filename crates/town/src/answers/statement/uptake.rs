//! What a resident adds to a told line that nothing before took up (overmind.md 19, C5 and C8): its own tie to the one
//! spoken of, a question about the one thing the line leaves open, or a word on a remark. Character and bond decide
//! whether it adds anything.

use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::marks::{Quality, Register};
use lingua::mcl::gist::Stance;
use lingua::mcl::rungs::Facet;
use lingua::mcl::{dict, legend, Ent, Message, Node, NodeId, Role, Tense};
use lingua::concepts::Concept;
use lingua::say::{Np, Say};
use lingua::speech_plan::{LanguageContext, Reading, SpeechPlan};

use super::{event, is_trade, negative, side, Reaction, Told};
use crate::basis::Basis;
use crate::idiolect::{bearing_toward, Talk, Warmth};
use crate::speech::Ground;

/// Whether the one told says something of its own to this listener.
pub(super) fn forthcoming(t: &Told) -> bool {
    let b = bearing_toward(t.me, t.asker, t.g);
    b.talk != Talk::Terse && b.warmth != Warmth::Cold
}

fn node<'a>(m: &'a Message, roles: &[(Role, NodeId)], role: Role) -> Option<&'a Node> {
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

/// "The smith is my friend.": what the one told thinks of the person spoken of.
pub(super) fn tie(t: &Told, m: &Message) -> Option<Reaction> {
    let plan = tie_plan(t.me, t.asker, t.now, t.reg, t.g, m)?;
    Some(Reaction { plans: vec![plan], basis: Basis::Inferred("bond"), words: None })
}

/// The line of [`tie`], for the resident's own move as well (`reply/own_move.rs`).
pub(crate) fn tie_plan(me: PersonId, asker: PersonId, now: GameTime, reg: Register, g: &Ground, m: &Message) -> Option<SpeechPlan> {
    // a dislike of a person is met with one's own tie to them; any other denial says no tie
    let likes = matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Like");
    let bearing = bearing_toward(me, asker, g);
    if bearing.talk == Talk::Terse || bearing.warmth == Warmth::Cold || negative(m) && !likes {
        return None;
    }
    let (roles, _) = event(m)?;
    let people = &g.sim.world().people;
    let name = [Role::Theme, Role::Patient].into_iter().find_map(|r| match node(m, roles, r)? {
        Node::En(Ent::Name(k)) => m.names.get(usize::from(*k)).cloned(),
        Node::En(Ent::Desc { concept, of: None, .. }) if is_trade(*concept) => people.iter()
            // only one the listener has met: a name is said from what it knows, never from the town's books
            .find(|p| p.id != me && p.id != asker && crate::concepts::mcl_of_trade(&p.trade) == Some(*concept)
                && g.soc.minds.relation(me, p.id).familiarity > 0)
            .map(|p| p.name.clone()),
        _ => None,
    })?;
    let ask = crate::answers::people::Ask { me, asker, now, reg, g };
    let plan = crate::answers::people::likes(&ask, &name);
    // nobody asked: a liking that would be refused is left unsaid, and with none either way the tie is that it knows them
    let plan = match plan.utt.content.as_ref().map(|c| c.pred) {
        Some(Concept::Like) if plan.certainty != lingua::marks::Certainty::DontKnow => plan,
        _ if people.iter().any(|p| p.name == name && g.soc.minds.relation(me, p.id).familiarity > 0) =>
            Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Name(name)).register(reg).plan(),
        _ => return None,
    };
    (plan.utt.act != Act::Refuse).then_some(plan)
}

/// "Kana owes me five coins.", "I live at the inn.": a debt or a home told whole is taken to memory.
pub(super) fn told_of_self(t: &Told, r: &Reading, m: &Message) -> Option<Reaction> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let whole = !attrs.negative && matches!(attrs.tense, None | Some((Tense::Now, _))) && matches!(legend::name_of(*concept), "Owe" | "Live")
        && roles.iter().any(|(_, id)| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)))
        && !roles.iter().any(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Unknown | Ent::Asked))));
    // what goes to the facts of the visitor is said to be taken in, by one who says more than "I see."
    let kept = || forthcoming(t) && crate::player_facts::read(r, None).iter()
        .any(|s| matches!(s.kind, crate::player_facts::Kind::Trade | crate::player_facts::Kind::Origin | crate::player_facts::Kind::Kin));
    if !whole && !kept() {
        return None;
    }
    let words = lingua::response::Response::Learnt;
    Some(Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Told(t.asker), words: Some(words) })
}

/// A question of the resident's own, once in a talk for its verb; none when it cannot be worded.
fn put(t: &Told, question: &Message, verb: lingua::mcl::Concept, ctx: &mut Context) -> Option<Reaction> {
    if ctx.deed_asked(verb) {
        return None;
    }
    let tongue = crate::speech::default_tongue();
    let plan: SpeechPlan = tongue.plan_of(question, crate::reply::direct(t.reg))?;
    if tongue.realize(&plan, &LanguageContext::everything()).text.trim().is_empty() {
        return None;
    }
    ctx.note_deed_asked(verb);
    Some(Reaction { plans: vec![plan], basis: Basis::Formula, words: None })
}

/// What the speaker says of themself with one thing left open: where they work at their trade, where their kin are.
pub(super) fn asked_back(t: &Told, m: &Message, ctx: &mut Context) -> Option<Reaction> {
    if negative(m) || !bearing_toward(t.me, t.asker, t.g).asks {
        return None;
    }
    let (roles, attrs) = event(m)?;
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return None };
    let name = legend::name_of(*concept);
    let person = legend::concept("Person")?;
    let present = attrs.tense.is_none_or(|(tense, _)| tense == Tense::Now);
    let speaker = |r: Role| matches!(node(m, roles, r), Some(Node::En(Ent::Speaker)));
    let mine = |n: Option<&Node>| matches!(n, Some(Node::En(Ent::Desc { of: Some(h), .. })) if matches!(m.nodes.get(usize::from(h.0)), Some(Node::En(Ent::Speaker))));
    let kin = |r: Role| match node(m, roles, r) {
        Some(Node::En(Ent::Desc { concept, .. })) if dict::is_a(*concept, person) => Some(*concept),
        _ => None,
    };
    let trade = present && name == "Be" && speaker(Role::Theme)
        && matches!(node(m, roles, Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if is_trade(*concept));
    let relative = if !present {
        None
    } else if (name == "Have" && speaker(Role::Agent)) || (name == "Be" && mine(node(m, roles, Role::Theme))) {
        kin(Role::Theme)
    } else {
        None
    };
    // "My father was a hunter.": where the one spoken of worked
    let former = match (present, name, node(m, roles, Role::Quality)) {
        (false, "Be", Some(Node::En(Ent::Desc { concept, .. }))) if mine(node(m, roles, Role::Theme)) && is_trade(*concept) => kin(Role::Theme),
        _ => None,
    };
    let nodes = if trade {
        "n0 Ev Labour agent:n1 place:n2 t:now a:state | n1 En addressee | n2 En asked".to_string()
    } else if let Some(of) = former {
        format!("n0 Ev Labour agent:n1 place:n2 t:past | n1 En D {} of:n3 given | n2 En asked | n3 En addressee", legend::name_of(of))
    } else {
        let of = legend::name_of(relative?);
        format!("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D {of} of:n3 given | n2 En asked | n3 En addressee")
    };
    let question = Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).ok()?.canonical();
    question.validate().ok()?;
    let Some(Node::Ev { concept: verb, .. }) = question.nodes.first() else { return None };
    put(t, &question, *verb, ctx)
}

/// "It's a nice day.", "That's a good price.": a remark on a thing with one side is met with the same side.
pub(super) fn remark(t: &Told, m: &Message) -> Option<Reaction> {
    if !forthcoming(t) {
        return None;
    }
    let (roles, attrs) = event(m)?;
    if !matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Be") {
        return None;
    }
    let Node::En(Ent::Desc { concept: theme, .. }) = node(m, roles, Role::Theme)? else { return None };
    if legend::concept("Person").is_some_and(|p| dict::is_a(*theme, p)) {
        return None;
    }
    let good = match node(m, roles, Role::Quality)? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => side(*concept)?,
        _ => return None,
    };
    let quality = if good != attrs.negative { Quality::Good } else { Quality::Bad };
    Some(Reaction { plans: vec![crate::reply::reaction::acknowledge(quality, t.reg)], basis: Basis::Formula, words: None })
}

/// Rule 3: a past deed the resident did not know of is asked about: where it was done, or who did it.
pub(super) fn deed_asked(t: &Told, r: &Reading, msg: &Message, ctx: &mut Context) -> Option<Reaction> {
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
    let hearing = crate::hear::Hearing { listener: t.me, speaker: t.asker, trust: 0, now: t.now, known: &met, places: &t.g.sim.world().places, likely: None };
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
    let question = said_question(msg, role)?;
    put(t, &question, verb, ctx)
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
    m.act = lingua::mcl::Act::AskWh;
    m.certainty = lingua::mcl::Certainty::Sure;
    let m = m.canonical();
    m.validate().ok()?;
    Some(m)
}
