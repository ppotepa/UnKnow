//! The one exit of a reply: the answer is checked against the question (switch `basis`, `covering.rs`), then at most one move of the
//! resident's own is added (switch `initiative`, `own_move.rs`).
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality};
use lingua::plan::Link;
use lingua::say::{Np, Say};
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, Role as MRole, Tense};
use lingua::speech_plan::{Analysis, Reading, SpeechPlan};

use super::covering::{cover, Cover};
use super::own_move::{self, OwnMove};
use lingua::response::Response;
use super::{PartId, ReplyPart, Role, Trade, Turn};
use crate::answer::Said;
use crate::answers::Said as _;
use crate::appraise::{Appraisal, Party};
use crate::basis::Basis;
use crate::speech::Ground;

/// The line the turn answers, as it was read, and what it means to the one who answers.
pub(crate) struct Heard<'a> {
    pub message: Option<&'a Message>,
    /// None with the switch `appraise` off.
    pub appraisal: Option<&'a Appraisal>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compose(turn: Turn, heard: &Heard, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Turn {
    let mut turn = turn;
    if tr.basis {
        covered(&mut turn, heard, me, asker, g, now, tr);
    }
    if tr.initiative && !tr.pressed {
        if let Some(own) = own_move::pick(&turn, heard, me, asker, ctx, g, now, tr) {
            add(&mut turn, own);
        }
    }
    if tr.appraise {
        met(&mut turn, heard);
    }
    if tr.idiolect {
        corrected(&mut turn, heard);
        grounded(&mut turn, heard);
    }
    shown(&mut turn);
    agreed(&mut turn, heard);
    filled(&mut turn, heard, tr);
    named_once(&mut turn);
    missed(&mut turn, heard, me, ctx);
    turn
}

/// A part that names nobody and nothing where it has to is no reply ("Someone doesn't attack.", "Is something?"): it is
/// left out, and a reply with no other part says that it does not know, or asks nothing and only takes the line in.
fn filled(turn: &mut Turn, heard: &Heard, tr: &Trade) {
    let tongue = crate::speech::default_tongue();
    let keep: Vec<bool> = turn.parts.iter()
        .map(|p| p.deed.is_some() || p.response.is_some() || carries_words(&p.said.plan) || !names_nothing(&tongue.said(&p.said.plan).0))
        .collect();
    if keep.iter().all(|k| *k) {
        return;
    }
    crate::trace::gate(tr.trace, "empty-participant");
    if keep.iter().any(|k| *k) {
        if !keep[turn.main] {
            turn.main = keep.iter().position(|k| *k).unwrap_or(0);
        }
        retain(turn, &keep);
        return;
    }
    let reg = turn.parts[turn.main].said.plan.register;
    let asked = heard.message.is_some_and(|m| matches!(m.act, MAct::AskIf | MAct::AskWh));
    let plan = if asked { Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).no().register(reg).said() } else { super::reaction::understood(reg) };
    *turn = Turn::one(plan, None, turn.latency);
}

/// "I'm lost, can you help me?": telling where the one lost is, is the help; no refusal of help follows it.
fn shown(turn: &mut Turn) {
    use lingua::say::Arg;
    let content = |p: &ReplyPart| p.said.plan.utt.content.clone();
    let told_where = turn.parts.iter().any(|p| p.said.plan.utt.act == Act::Assert
        && content(p).is_some_and(|c| c.pred == Concept::Be && !c.neg && c.agent == Arg::Addressee && c.place != Arg::None));
    if told_where {
        let keep: Vec<bool> = turn.parts.iter()
            .map(|p| p.said.plan.utt.act != Act::Refuse || !content(p).is_some_and(|c| c.pred == Concept::HelpV))
            .collect();
        if keep.iter().any(|k| *k) {
            retain(turn, &keep);
        }
    }
}

/// A plan of the speaker's own that nothing took ("I will try the lane first.") is agreed to, not merely seen.
fn agreed(turn: &mut Turn, heard: &Heard) {
    let [part] = turn.parts.as_mut_slice() else { return };
    let seen = part.said.plan.utt.act == Act::Exclaim && part.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::See);
    let meant = heard.message.is_some_and(|m| matches!(m.act, MAct::Assert | MAct::Offer | MAct::Promise) && m.nodes.iter().any(|n| {
        let Node::Ev { roles, attrs, .. } = n else { return false };
        !attrs.negative && (matches!(attrs.tense, Some((Tense::Future, _))) || matches!(attrs.modality, Modality::Can | Modality::Intend))
            && roles.iter().any(|(r, id)| *r == MRole::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)))
    }));
    if seen && meant {
        let reg = part.said.plan.register;
        part.said = Said::of(super::reaction::cancelled(reg), said_to(part));
    }
}

/// A bare "I don't know." to a question is worded by what was asked, read from its message and never its words: the
/// role left open, a cause, what is to come, the affairs of another. It stays a line not known and
/// claims nothing. For the rest the forms take turns with the plain one, by the resident and the place in the talk.
fn missed(turn: &mut Turn, heard: &Heard, me: PersonId, ctx: &Context) {
    let Some(asked) = heard.message.filter(|m| matches!(m.act, MAct::AskIf | MAct::AskWh)) else { return };
    let Some(part) = turn.parts.get_mut(turn.main).filter(|p| p.response.is_none()) else { return };
    let plan = &part.said.plan;
    if plan.utt.act != Act::Assert || plan.certainty != Certainty::DontKnow {
        return;
    }
    // "I don't know if someone saw that someone goes." repeats nothing: it is the plain not-known
    let empty = matches!(&part.said.op, lingua::mcl::Operation::Say { message, .. } if nobody_in(message) || garbled(message));
    if plan.utt.content.is_some() && !empty {
        return;
    }
    let reg = plan.register;
    if empty {
        part.said = Said::of(crate::answers::nonanswer::not_known(None, reg), said_to(part));
    }
    let pick = me.0 as usize + ctx.turn as usize;
    let Some(meaning) = miss(asked, pick) else { return };
    let Ok(m) = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {meaning}")) else { return };
    let Some(mut line) = crate::speech::default_tongue().plan_of(&m, reg) else { return };
    // still not known: the reply is counted so, and a speaker who has not the words says the plain "I don't know."
    line.certainty = Certainty::DontKnow;
    part.said = Said::of(line, said_to(part));
}

/// Whether a line holds a complement and names nobody and nothing anywhere.
fn nobody_in(m: &Message) -> bool {
    m.nodes.iter().filter(|n| matches!(n, Node::Ev { .. })).count() > 1 && m.nodes.iter().all(|n| !matches!(n, Node::En(e) if *e != Ent::Unknown))
}

/// Whether a clause said back makes something of a thing ("the rain will be a wind"): such a line does not read as what
/// was asked.
fn garbled(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Be"
        && roles.iter().any(|(r, id)| *r == MRole::Quality && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Entry(_)))))))
}

/// The meaning of the line said for a question not known; none for the plain "I don't know.".
fn miss(asked: &Message, pick: usize) -> Option<String> {
    const WHY: &str = "n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past neg | n1 En unknown | n2 En speaker | n3 Nx 0+0";
    const WE_SEE: &str = "n0 Ev See agent:n1 theme:n2 t:fut | n1 En speaker | n2 En unknown";
    const NOT_SAY: &str = "n0 Ev Say agent:n1 topic:n2 neg m:can | n1 En speaker | n2 Nx 0+0";
    let which = |thing: &str| format!("n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D {thing}");
    let Some(Node::Ev { roles, attrs, .. }) = asked.nodes.first() else { return None };
    let node = |id: u16| asked.nodes.get(usize::from(id));
    // the forms that name nothing take turns, so two misses running are never worded alike
    let turn = pick / 2;
    let in_turn = || match turn % 2 {
        1 => Some(NOT_SAY.to_string()),
        _ => None,
    };
    // an opinion, or what happens, is no person and no place to name
    if asked.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } if matches!(legend::name_of(*concept), "Think" | "Believe" | "Like" | "Mean" | "Happen"))) {
        return in_turn();
    }
    let open = roles.iter().find(|(_, id)| matches!(node(id.0.into()), Some(Node::En(Ent::Asked)))).map(|(r, _)| *r);
    let future = matches!(attrs.tense, Some((Tense::Future, _)));
    // of one's own deed or state nobody has to be asked for the cause
    let own = roles.iter().any(|(r, id)| matches!(r, MRole::Agent | MRole::Theme | MRole::Patient) && matches!(node(id.0.into()), Some(Node::En(Ent::Addressee))));
    let named = match open {
        _ if future => return (turn % 2 == 0).then(|| WE_SEE.to_string()),
        // a length of time asked is "how long", whatever role the reader gave it
        _ if asked.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Duration")) => which("Duration"),
        Some(MRole::Cause) if !own => WHY.to_string(),
        Some(MRole::Place) => which("Place"),
        Some(MRole::Time | MRole::Until) => which("Day"),
        Some(MRole::Amount) => which("Coin"),
        Some(MRole::Agent) => which("Person"),
        // "from whom" and "where from" are one message: neither is named
        _ => return in_turn(),
    };
    // what is asked is named at every other line only: the same question twice is not answered the same
    if turn % 2 == 0 { Some(named) } else { in_turn() }
}

/// Of two parts that do not know, the one that names what is not known says it for both.
fn named_once(turn: &mut Turn) {
    let unknown = |p: &ReplyPart| p.said.plan.utt.act == Act::Assert && p.said.plan.certainty == Certainty::DontKnow;
    if !turn.parts.iter().any(|p| unknown(p) && p.said.plan.utt.content.is_some()) {
        return;
    }
    let keep: Vec<bool> = turn.parts.iter().map(|p| !(unknown(p) && p.said.plan.utt.content.is_none() && p.response.is_none())).collect();
    retain(turn, &keep);
}

/// Whether the plan says its words as a name (the calendar's day, an hour): its message holds only unknowns there.
fn carries_words(plan: &SpeechPlan) -> bool {
    use lingua::say::Arg;
    plan.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.place].iter().any(|a| matches!(a, Arg::Name(_))))
}

/// Whether a statement or a question has nobody and nothing where it has to name one. Only those: a courtesy, a feeling,
/// a clarification and "I don't know ..." are never judged, "it" and "that" point at what was said, and a nobody of whom
/// something is denied is a quantity ("Nobody told me.").
fn names_nothing(m: &Message) -> bool {
    if m.certainty == lingua::mcl::Certainty::DontKnow || !matches!(m.act, MAct::Assert | MAct::AskIf | MAct::AskWh) {
        return false;
    }
    let at = |id: &lingua::mcl::NodeId| m.nodes.get(usize::from(id.0));
    let named = |c: lingua::mcl::Concept, name: &str| lingua::mcl::legend::name_of(c) == name;
    // a general noun with nothing said of it, however many: "a thing", "things", "a person"
    let general = |n: Option<&Node>, name: &str| match n {
        Some(Node::En(Ent::Kind(c))) => named(*c, name),
        Some(Node::En(Ent::Desc { concept, of: None, qualities, count: None, .. })) => named(*concept, name) && qualities.iter().all(|&q| named(q, "Plural")),
        _ => false,
    };
    let empty = |n: Option<&Node>| matches!(n, None | Some(Node::En(Ent::Unknown))) || general(n, "Thing");
    m.nodes.iter().any(|node| {
        let Node::Ev { concept, roles, attrs } = node else { return false };
        let role = |r: MRole| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| at(id));
        // "Is something?", "... that something is": nothing is said to be anything, anywhere
        let blank = named(*concept, "Be") && empty(role(MRole::Theme)) && empty(role(MRole::Quality)) && role(MRole::Place).is_none();
        match m.act {
            MAct::AskIf => blank,
            // "Who did something?"
            MAct::AskWh => named(*concept, "Do") && role(MRole::Agent) == Some(&Node::En(Ent::Asked)) && empty(role(MRole::Theme)),
            _ => {
                let doer = role(MRole::Agent);
                let nobody = matches!(doer, Some(Node::En(Ent::Unknown))) || general(doer, "Person");
                // denied of nobody in particular: with no one else in it, or over a deed the words cannot hold
                let lost_doer = attrs.negative && nobody && !named(*concept, "Be") && (roles.iter().any(|(_, id)| matches!(at(id), Some(Node::Ev { .. })))
                    || roles.iter().all(|(r, id)| *r == MRole::Agent || matches!(at(id), Some(Node::En(Ent::Unknown))) || general(at(id), "Person")));
                let thing_is = named(*concept, "Be") && general(role(MRole::Theme), "Thing");
                let things = general(role(MRole::Theme), "Thing") && matches!(role(MRole::Theme), Some(Node::En(Ent::Desc { qualities, .. })) if !qualities.is_empty());
                blank || lost_doer || thing_is || things
            }
        }
    })
}

/// What gives a ground is led as one: a sure answer to "why?" that names no cause in its own clause, and a part that says
/// the cause of the refusal before it.
fn grounded(turn: &mut Turn, heard: &Heard) {
    let tongue = crate::speech::default_tongue();
    // "why?" asks for the cause of its event
    let why = heard.message.is_some_and(|m| m.act == MAct::AskWh && role_of(m, MRole::Cause) == Some(Ent::Asked));
    if let Some(part) = turn.parts.get_mut(turn.main).filter(|p| why && p.link == Link::First && p.id.sentence == 0 && p.response.is_none()) {
        // what denies the premise of the question ("I'm not angry.") is no cause of it
        if gives_ground(&part.said.plan) && !heard.message.is_some_and(|m| contradicts(m, &tongue.said(&part.said.plan).0)) {
            part.link = Link::Reason;
        }
    }
    for at in 1..turn.parts.len() {
        let before = &turn.parts[at - 1];
        if before.said.plan.utt.act == Act::Refuse && before.why.as_ref().is_some_and(|cause| *cause == tongue.said(&turn.parts[at].said.plan).0) {
            turn.parts[at].link = Link::Reason;
        }
    }
}

/// A sure statement with no cause or link of its own, and no "I don't know".
fn gives_ground(plan: &SpeechPlan) -> bool {
    plan.utt.act == Act::Assert && plan.certainty == Certainty::Sure && plan.utt.content.as_ref()
        .is_some_and(|c| c.reason.is_none() && c.link.is_none() && !(c.neg && c.pred == Concept::Know))
}

/// A sure answer that turns round what the line told ("You are tired." - "No, I'm not tired.") is led as a correction.
fn corrected(turn: &mut Turn, heard: &Heard) {
    let Some(told) = heard.message.filter(|m| m.act == MAct::Assert) else { return };
    let Some(part) = turn.parts.get_mut(turn.main).filter(|p| p.link == Link::First && p.id.sentence == 0) else { return };
    if part.response.is_none() && contradicts(told, &crate::speech::default_tongue().said(&part.said.plan).0) {
        part.link = Link::Correction;
    }
}

/// Whether `answer` denies what `told` says, or says what `told` denies: the same event, of the same one (the speaker of
/// the line is the hearer of the answer), of the same quality, under the other sign.
fn contradicts(told: &Message, answer: &Message) -> bool {
    let (Some(Node::Ev { concept: a, attrs: x, .. }), Some(Node::Ev { concept: b, attrs: y, .. })) = (told.nodes.first(), answer.nodes.first()) else {
        return false;
    };
    let subject = |m: &Message| [MRole::Agent, MRole::Theme].into_iter().find_map(|r| role_of(m, r));
    let turned = |e: Ent| match e {
        Ent::Speaker => Ent::Addressee,
        Ent::Addressee => Ent::Speaker,
        other => other,
    };
    answer.act == MAct::Assert && a == b && x.negative != y.negative
        && subject(told).map(turned) == subject(answer) && subject(answer).is_some()
        && role_of(told, MRole::Quality) == role_of(answer, MRole::Quality)
}

fn role_of(m: &Message, role: MRole) -> Option<Ent> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    match m.nodes.get(usize::from(roles.iter().find(|(r, _)| *r == role)?.1 .0))? {
        Node::En(e) => Some(e.clone()),
        _ => None,
    }
}

/// Whether a part is the bare acknowledgement ("I see.").
fn bare(part: &ReplyPart) -> bool {
    part.said.plan.utt.act == Act::Exclaim && part.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::See)
}

fn said_to(part: &ReplyPart) -> Option<u8> {
    match &part.said.op {
        lingua::mcl::Operation::Say { to, .. } => *to,
        _ => None,
    }
}

/// Puts the resident's own move after the answer. A bare "I see." that stands alone gives way to it.
fn add(turn: &mut Turn, own: OwnMove) {
    let Some(main) = turn.parts.get(turn.main) else { return };
    let (reg, to) = (super::direct(main.said.plan.register), said_to(main));
    let tongue = crate::speech::default_tongue();
    let mut short = None;
    let (plan, basis) = match own {
        OwnMove::AskOpenRole(m) | OwnMove::AskBack(m) => (tongue.plan_of(&m, reg), Basis::Formula),
        OwnMove::Tie(plan) => (Some(plan), Basis::Inferred("bond")),
        OwnMove::AndYou(m) => {
            short = Some(Response::AndYou.words());
            (tongue.plan_of(&m, reg), Basis::Formula)
        }
        OwnMove::Related(plan) => (Some(plan), Basis::Inferred("news")),
        OwnMove::Need(plan) => (Some(plan), Basis::Inferred("need")),
    };
    let Some(plan) = plan.filter(|plan| turn.parts.iter().all(|p| p.said.plan != *plan)) else { return };
    let response = short.map(|text| super::ExplicitResponse { text, complete: true, revises_price: false, short: None });
    if turn.parts.len() == 1 && bare(&turn.parts[0]) {
        let part = &mut turn.parts[0];
        part.said = Said::of(plan, to);
        part.response = response;
        part.basis = basis;
        return;
    }
    let sentence = turn.parts.last().map_or(0, |p| p.id.sentence);
    let mut part = ReplyPart::main(Said::of(plan, to));
    part.role = Role::Extra;
    part.link = Link::Next;
    part.basis = basis;
    part.response = response;
    part.id = PartId::of(sentence, turn.parts.len());
    turn.parts.push(part);
}

/// No bare "I see." is said to a wrong told: with nothing better, it is called bad by one who did it and met with sorrow
/// otherwise.
fn met(turn: &mut Turn, heard: &Heard) {
    let Some(wrong) = heard.appraisal.and_then(|a| a.wrong) else { return };
    let at = turn.main;
    let Some(part) = turn.parts.get_mut(at).filter(|p| bare(p)) else { return };
    let (reg, to) = (part.said.plan.register, said_to(part));
    let plan = if wrong.by == Party::Speaker {
        Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Bad).register(super::direct(reg)).plan()
    } else {
        super::reaction::acknowledge(Quality::Bad, reg)
    };
    part.said = Said::of(plan, to);
    part.basis = Basis::Formula;
}

/// Whether a part is an answer that may be taken back: an answer to the first sentence, with no deed, no fixed words,
/// nothing told from memory and no lie.
fn replaceable(part: &ReplyPart) -> bool {
    part.id.sentence == 0 && !matches!(part.role, Role::Stock | Role::Price) && part.deed.is_none() && part.response.is_none()
        && part.source.is_none() && !matches!(part.basis, Basis::Lie(_) | Basis::Mem(_))
}

/// An answer that is off what was asked gives way to what the ladder says of the question, and the parts said beside it
/// go with it.
#[allow(clippy::too_many_arguments)]
fn covered(turn: &mut Turn, heard: &Heard, me: PersonId, asker: PersonId, g: &Ground, now: GameTime, tr: &Trade) {
    let Some(asked) = heard.message.filter(|m| matches!(m.act, MAct::AskIf | MAct::AskWh)) else { return };
    if turn.recalled.is_some() || !turn.lies.is_empty() {
        return;
    }
    let at = turn.main;
    let Some(main) = turn.parts.get(at).filter(|p| replaceable(p)) else { return };
    // "Where do I begin?" names no job: what the offer that is the matter of the talk holds answers it.
    if main.basis == Basis::World("offers") && crate::answers::offers::work_ask(asked).is_some() {
        return;
    }
    // "Did Jola give Malin the bread?": what was told of it answers whether it happened, by whatever names it is held.
    let tongue = crate::speech::default_tongue();
    let meant = tongue.said(&main.said.plan).0;
    let coverage = if told_whether(asked, main.basis) {
        super::covering::property_gap(asked, &meant).unwrap_or(Cover::Unchecked)
    } else {
        cover(asked, &meant)
    };
    if !matches!(coverage, Cover::OffEvent | Cover::DropsRole(_)) {
        return;
    }
    let reg = main.said.plan.register;
    let to = match &main.said.op {
        lingua::mcl::Operation::Say { to, .. } => *to,
        _ => None,
    };
    let old = crate::answers::nonanswer::not_known(None, reg);
    let new = match tongue.plan_of(asked, reg) {
        Some(q) => super::respond::ladder_or(me, asker, now, reg, g, tr, &q.utt, q.utt.content.as_ref(), old),
        None => old,
    };
    // Restating the question for the ladder cannot relax its original property.
    let new = if super::covering::property_gap(asked, &tongue.said(&new).0).is_some() {
        crate::answers::nonanswer::not_known(None, reg)
    } else {
        new
    };
    let part = &mut turn.parts[at];
    part.said = Said::of(new, to);
    part.event = None;
    part.basis = Basis::Inferred("uncovered");
    part.why = None;
    let keep: Vec<bool> = turn.parts.iter().enumerate()
        .map(|(i, p)| i == at || !(replaceable(p) && p.said.plan.utt.act == Act::Assert))
        .collect();
    retain(turn, &keep);
}

/// Whether the question is of whether something happened and the answer is what somebody told of it.
fn told_whether(asked: &Message, basis: Basis) -> bool {
    asked.act == MAct::AskIf && matches!(asked.nodes.first(), Some(Node::Ev { .. })) && basis.is_report()
}

/// Takes the parts not kept out of the turn; the main part is kept by the caller.
fn retain(turn: &mut Turn, keep: &[bool]) {
    turn.main = keep.iter().take(turn.main).filter(|k| **k).count();
    let mut at = 0;
    turn.parts.retain(|_| {
        at += 1;
        keep[at - 1]
    });
}

/// "What should I do?" from one who told of a wrong today: what is to be done about that wrong, never what the board asks.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn on_the_wrong_told(me: PersonId, asker: PersonId, heard: &Analysis, reading: &Reading, whole: bool,
    g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<SpeechPlan> {
    if !tr.basis || !matches!(reading.utt.act, Act::AskWh(_)) {
        return None;
    }
    let m = crate::speech::default_tongue().heard(reading).0;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let by_me = roles.iter().any(|(r, id)| *r == MRole::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)));
    if m.act != MAct::AskWh || legend::name_of(*concept) != "Do" || attrs.modality != Modality::Should || !by_me {
        return None;
    }
    crate::answers::hush::held_of(&g.soc.minds, me)
        .find(|h| h.teller == Some(asker) && h.acquired.day() == now.day() && h.claim.wrong() && h.claim.doer() != Some(asker))?;
    let told = crate::answers::statement::Told { me, asker, now, reg: super::register_for(me, asker, g), g, tr, heard, whole, bias };
    crate::answers::statement::heeds::taken_up(&told)
}

/// Whether parts are dropped as said already (`Organic.idiolect`).
fn says_once(tr: &Trade) -> bool {
    tr.idiolect
}

/// The turn as it leaves the decision (switch `idiolect`), with nothing said twice: see [`say_once`]. A line that asks to
/// hear it again is left as it is.
pub(in crate::reply) fn settle_manner(turn: &mut Turn, heard: &Analysis, tr: &Trade) {
    if !says_once(tr) || turn.recalled.is_some() {
        return;
    }
    let asked = heard.readings.first().is_some_and(|r| crate::answers::talk::want(r.utt.act, r.utt.content.as_ref()).is_some());
    let greeted = heard.sentences.iter().any(|r| r.utt.act == Act::Greet);
    say_once(turn, tr.again.filter(|_| !asked), greeted);
}

/// Whether a part says what the resident itself will do.
fn binds(part: &ReplyPart) -> bool {
    let m = crate::speech::default_tongue().said(&part.said.plan).0;
    m.act == MAct::Promise || matches!(m.nodes.first(), Some(Node::Ev { roles, attrs, .. }) if matches!(attrs.tense, Some((Tense::Future, _)))
        && roles.iter().any(|(r, id)| *r == MRole::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker))))
}

/// Whether two plans say the same: one plan, or one whole meaning, however its register differs.
fn means(a: &SpeechPlan, b: &SpeechPlan) -> bool {
    let tongue = crate::speech::default_tongue();
    a == b || {
        let ((x, lost_x), (y, lost_y)) = (tongue.said(a), tongue.said(b));
        lost_x.0.is_empty() && lost_y.0.is_empty() && x == y
    }
}

/// Drops a part that says what an earlier part says, and a part that is the resident's last reply (`again`) over again
/// while another part remains. A part with a deed, a stock or a price is never dropped, and what the resident binds itself
/// to ("I will pay you 13 coins.") may be said again, and so may the greeting that returns the greeting of this line.
fn say_once(turn: &mut Turn, again: Option<&SpeechPlan>, greeted: bool) {
    let fixed = |p: &ReplyPart| p.deed.is_some() || matches!(p.role, Role::Stock | Role::Price);
    let same = |a: &ReplyPart, b: &ReplyPart| means(&a.said.plan, &b.said.plan)
        && a.response.as_ref().map(|r| &r.text) == b.response.as_ref().map(|r| &r.text);
    let mut keep: Vec<bool> = turn.parts.iter().enumerate()
        .map(|(i, p)| fixed(p) || !turn.parts[..i].iter().any(|q| same(q, p)))
        .collect();
    if let Some(last) = again {
        // what is added of the same thing cannot stand for the answer ("I make wheat." for "I don't have wheat.")
        let thing = |p: &SpeechPlan| p.utt.content.as_ref().and_then(|c| match c.thing {
            lingua::say::Arg::Thing { concept, .. } => Some(concept),
            _ => None,
        });
        let added = |p: &ReplyPart| p.role == Role::Extra && thing(&p.said.plan).is_some() && thing(&p.said.plan) == thing(last);
        let new = turn.parts.iter().zip(&keep).any(|(p, k)| *k && !added(p) && !means(&p.said.plan, last));
        if new {
            for (p, k) in turn.parts.iter().zip(&mut keep) {
                *k &= fixed(p) || binds(p) || (greeted && p.said.plan.utt.act == Act::Greet) || !means(&p.said.plan, last);
            }
        }
    }
    if keep.iter().all(|k| *k) {
        return;
    }
    // the main part gone, the first part left that is no greeting carries the reply
    if !keep[turn.main] {
        let left = |greeting: bool| turn.parts.iter().zip(&keep).position(|(p, k)| *k && (greeting || p.said.plan.utt.act != Act::Greet));
        turn.main = left(false).or_else(|| left(true)).unwrap_or(0);
    }
    retain(turn, &keep);
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
