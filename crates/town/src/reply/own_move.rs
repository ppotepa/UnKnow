//! One move of the resident's own at the end of a reply (switch `initiative`). The talk gives the candidates, ranked: a
//! question about the open part of what was told, the visitor's question turned back, who has what is lacking, one more
//! thing held on the same subject, a need of its own. The best one above the threshold of the resident's sociability,
//! curiosity and liking is made, at most one a reply; none from the terse or the cold, after a miss, a refusal, a
//! farewell or a bare "I don't know.".
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::{from_mcl, Concept as Word};
use lingua::marks::{Certainty, Register};
use lingua::mcl::{dict, implied};
use lingua::mcl::{legend, Act as MAct, Concept, Ent, Message, Modality, Node, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::compose::Heard;
use super::{Trade, Turn};
use crate::answers::statement::{listener_side, speaker_side};
use crate::answers::Said as _;
use crate::idiolect::{bearing_toward, Talk, Warmth};
use crate::player_facts::Kind;
use crate::speech::Ground;
use crate::trace::{reply_kind, ReplyKind};

pub(crate) enum OwnMove {
    /// A part of a told event that was left open.
    AskOpenRole(Message),
    /// What the visitor asked of the resident, asked of the visitor.
    AskBack(Message),
    Tie(SpeechPlan),
    /// The visitor's question turned back in two words: the message is what is asked, "And you?" what is said.
    AndYou(Message),
    Related(SpeechPlan),
    Need(SpeechPlan),
}

/// The wariness from which nothing is told unasked.
const WARY_FROM: i32 = 60;

/// A kind of move the talk gives room for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Move {
    /// The open part of an event or a state the visitor told.
    Open,
    /// The visitor's question about the resident, turned back.
    Turned,
    /// After a lack: who has it.
    Offer,
    /// One more thing held on the same subject, said as an addition.
    Related,
    /// A tie of one's own to the one spoken of.
    Tie,
    /// A need of its own.
    Need,
}

impl Move {
    /// How much the move is worth, against the threshold of the one who would make it.
    fn worth(self) -> i32 {
        match self {
            Move::Open => 90,
            Move::Turned => 80,
            Move::Offer => 75,
            Move::Related => 72,
            Move::Tie => 70,
            Move::Need => 66,
        }
    }
}

/// What a move has to be worth: less for the sociable, the curious and those who like the one they talk to.
fn threshold(sociability: u8, curiosity: u8, liking: i8) -> i32 {
    (85 - (i32::from(sociability) + i32::from(curiosity)) / 5 - i32::from(liking) / 4).clamp(40, 90)
}

/// The moves a line gives room for, the best first. `lack`: the answer says no to what was asked or wanted.
fn moves(m: &Message, lack: bool) -> Vec<Move> {
    let told = matches!(m.act, MAct::Assert | MAct::Report);
    let mut out = Vec::new();
    if told && (opens(m) || states_trouble(m)) {
        out.push(Move::Open);
    }
    if about_the_resident(m) {
        out.push(Move::Turned);
    }
    if lack && ware(m).is_some() {
        out.push(Move::Offer);
    }
    if subject(m).is_some() {
        out.push(Move::Related);
    }
    if told {
        out.push(Move::Tie);
    }
    if of_work(m) {
        out.push(Move::Need);
    }
    out
}

/// Whether the turn leaves room for a move: nothing done, refused, asked again or already asked in it.
fn open_for_more(turn: &Turn) -> bool {
    turn.recalled.is_none() && turn.lies.is_empty() && !turn.parts.is_empty() && turn.parts.len() < super::PLAN_CAP
        && turn.parts.iter().all(|p| {
            let plan = &p.said.plan;
            p.deed.is_none() && plan.register != Register::Curt
                && !matches!(plan.utt.act, Act::Refuse | Act::Clarify | Act::AskIf | Act::AskWh(_) | Act::Farewell | Act::Greet)
        })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pick(turn: &Turn, heard: &Heard, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<OwnMove> {
    let m = heard.message?;
    // for the visitor's lines only, never after an affront, a miss or a bare "I don't know."
    if asker.index() < g.sim.bodies().len() || !open_for_more(turn) || !matches!(m.act, MAct::Assert | MAct::Report | MAct::AskIf | MAct::AskWh)
        || heard.appraisal.and_then(|a| a.slight).is_some_and(crate::slight::Kind::affront)
        || not_known(turn) || courtesy(turn)
        || turn.parts.iter().any(|p| matches!(reply_kind(&p.said.plan, p.basis), ReplyKind::NotFollowed | ReplyKind::WordNotUnderstood))
    {
        return None;
    }
    let bearing = bearing_toward(me, asker, g);
    if bearing.talk == Talk::Terse || bearing.warmth == Warmth::Cold {
        return None;
    }
    let person = g.sim.world().people.get(me.index())?;
    let sociability = (u32::from(person.temperament.sociability.0) * 100 / 65_535) as u8;
    let least = threshold(sociability, person.character.curiosity, g.soc.minds.relation(me, asker).liking);
    // a price or a wrong that waits for its answer is not left for a matter of the resident's own
    let waits = g.quote.is_some_and(|q| q.me == me && q.asker == asker) || heard.appraisal.is_some_and(|a| a.wrong.is_some());
    let plan = turn.plan();
    let lack = plan.utt.content.as_ref().is_some_and(|c| c.neg);
    // after its own name nothing is added
    let named = names_itself(turn, me, g);
    let reg = super::direct(plan.register);
    for kind in moves(m, lack).into_iter().filter(|k| k.worth() >= least) {
        let made = match kind {
            Move::Open => open_role(m, ctx).map(OwnMove::AskOpenRole)
                .or_else(|| (!waits).then(|| reason_of(m, ctx).or_else(|| own_event(m, ctx))).flatten().map(OwnMove::AskBack)),
            // a question is not turned after a denial: it would take the contrary for granted
            // "And you?" answers to a fact of oneself, not to a need or an offer
            Move::Turned if waits || lack || trading(turn) => None,
            Move::Turned => {
                // a question whose answer is held as a fact of the visitor's has its own way of being asked
                match asked_kind(m, named) {
                    Some(Kind::Name) => ask_back(m, named, ctx, tr).map(OwnMove::AskBack),
                    Some(_) => ask_back(m, named, ctx, tr).map(OwnMove::AndYou),
                    None => returned(m, ctx, tr).map(OwnMove::AndYou),
                }
            }
            Move::Offer | Move::Related | Move::Need if named => None,
            Move::Offer => ware(m).and_then(|item| seller(item, me, asker, reg, g, tr)).map(OwnMove::Related),
            Move::Related => related(m, heard, turn, me, asker, g, now, reg, tr).map(OwnMove::Related),
            Move::Tie => crate::answers::statement::tie_plan(me, asker, now, reg, g, m).map(OwnMove::Tie),
            Move::Need if waits => None,
            Move::Need => need(turn, me, asker, ctx, g, now, reg).map(OwnMove::Need),
        };
        if made.is_some() {
            return made;
        }
    }
    None
}

/// Its own need, once in a talk, and no part of another matter: a denial, a need or a job just told, or a price.
fn need(turn: &Turn, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, reg: Register) -> Option<SpeechPlan> {
    let marker = legend::concept("Need")?;
    let other = turn.parts.iter().any(|p| p.said.plan.utt.content.as_ref().is_some_and(|c| c.neg || c.pred == Word::Need || c.coins.is_some()));
    if other || ctx.deed_asked(marker) {
        return None;
    }
    let ask = crate::answers::news::Ask { me, asker, now, reg, g, mentioned: &[] };
    let plan = crate::answers::news::own_need(&ask)?;
    ctx.note_deed_asked(marker);
    Some(plan)
}

/// Whether any part of the answer says it is not known.
fn not_known(turn: &Turn) -> bool {
    turn.parts.iter().any(|p| {
        let plan = &p.said.plan;
        plan.certainty == Certainty::DontKnow
            || plan.utt.content.as_ref().is_some_and(|c| c.pred == Word::Know && c.neg && c.agent == lingua::say::Arg::Speaker)
    })
}

/// Whether the answer tells a need or names a price: no fact of oneself to be matched.
fn trading(turn: &Turn) -> bool {
    turn.parts.iter().any(|p| p.said.plan.utt.act == Act::Offer
        || p.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Word::Need || c.coins.is_some()))
}

/// Whether the reply is a courtesy: thanks, sorrow, pardon or assent, after which nothing of one's own is put.
fn courtesy(turn: &Turn) -> bool {
    turn.parts.iter().any(|p| match p.said.plan.utt.act {
        Act::Thank | Act::Apologize | Act::Accept | Act::Greet | Act::Farewell | Act::Praise => true,
        // "Never mind!", "My pleasure!"; a bare "I see." gives way to a move
        Act::Exclaim => p.said.plan.utt.content.as_ref().is_some_and(|c| c.pred != Word::See),
        _ => false,
    })
}

/// An event of a line, with its roles.
type Held<'a> = (Concept, &'a [(Role, lingua::mcl::NodeId)]);

/// The root event of a line when it says how one is (feeling, or a state of the legend), said plainly (no "can", no
/// "should").
fn state(m: &Message) -> Option<Held<'_>> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let how = implied::is_state(*concept) || legend::name_of(*concept) == "Feel";
    (attrs.modality == Modality::None && !attrs.negative && how).then_some((*concept, roles.as_slice()))
}

/// Whether a feeling of the legend is named in the line.
fn names_a_feeling(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
        if legend::get(*concept).is_some_and(|e| e.class == legend::Class::Feeling)))
}

/// Whether the doer of the event, or what is said to be so, is `who`.
fn of_one(m: &Message, roles: &[(Role, lingua::mcl::NodeId)], who: Ent) -> bool {
    roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Theme) && m.nodes.get(usize::from(id.0)) == Some(&Node::En(who.clone())))
}

/// The event of a line and its roles: the first one, so that "the work you do" has its relative clause.
fn event(m: &Message) -> Option<(Concept, &[(Role, lingua::mcl::NodeId)], &lingua::mcl::Attrs)> {
    m.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, roles, attrs } => Some((*concept, roles.as_slice(), attrs)),
        _ => None,
    })
}

/// Whether the line names a concept of the legend, as a thing or as an event.
fn names(m: &Message, wanted: &[&str]) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } | Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
        if wanted.contains(&legend::name_of(*concept))))
}

/// Whether kin or other people in general are named.
fn names_people(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
        if legend::get(*concept).is_some_and(|e| e.class == legend::Class::Person)))
}

/// Whether the line asks about the resident's own self: its work, home, origin, family, likings, health, age or what it
/// did. Nothing else is turned back: not whether it is sure, nor what it sells.
fn about_the_resident(m: &Message) -> bool {
    if !matches!(m.act, MAct::AskIf | MAct::AskWh) || m.nodes.iter().any(|n| *n == Node::En(Ent::Speaker))
        || !m.nodes.iter().any(|n| *n == Node::En(Ent::Addressee))
    {
        return false;
    }
    let Some((concept, _, attrs)) = event(m) else { return false };
    if attrs.negative || !matches!(attrs.modality, Modality::None | Modality::Intend) {
        return false;
    }
    let root = legend::name_of(concept);
    if matches!(attrs.tense, Some((Tense::Past, _))) {
        return root == "Do";
    }
    matches!(root, "Do" | "Work" | "Live" | "Come" | "Like" | "Feel")
        || names(m, &["Work", "Job", "Home", "Family", "Age", "Old"])
        || names_people(m)
        || names_a_feeling(m) || listener_side(m).is_some()
}

/// The visitor's question about the resident turned back, once in a talk for its verb. Not where the answer of the
/// visitor is held already.
fn returned(m: &Message, ctx: &mut Context, tr: &Trade) -> Option<Message> {
    if !about_the_resident(m) {
        return None;
    }
    let (concept, ..) = event(m)?;
    let held = |kind: Kind| tr.facts.iter().any(|f| f.said.kind == kind);
    if (names_a_feeling(m) && held(Kind::State)) || (names_people(m) && held(Kind::Kin)) || ctx.deed_asked(concept) {
        return None;
    }
    ctx.note_deed_asked(concept);
    Some(m.clone())
}

/// Whether the visitor told of a bad state or feeling of their own.
fn states_trouble(m: &Message) -> bool {
    let Some((_, roles)) = state(m) else { return false };
    // a bad side of the dictionary, or a feeling it gives no good side to
    let side = speaker_side(m);
    let bad = side == Some(false) || (side.is_none() && names_a_feeling(m));
    // a feeling or a quality is concrete enough to ask why of; a name one calls oneself is not
    let concrete = names_a_feeling(m) || m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
        if legend::get(*concept).is_some_and(|e| e.class == legend::Class::Quality)));
    bad && concrete && of_one(m, roles, Ent::Speaker) && !roles.iter().any(|(r, _)| *r == Role::Cause)
}

/// The part left open of an event of the visitor's own, when the line tells one: where, for what is gone by; why, for
/// what is under way to somewhere, meant or to come.
fn open_part_of_own(m: &Message) -> Option<Role> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != MAct::Assert || attrs.negative || !matches!(attrs.modality, Modality::None | Modality::Intend)
        || implied::is_state(*concept) || matches!(legend::name_of(*concept), "Feel" | "Like") || !of_one(m, roles, Ent::Speaker)
    {
        return None;
    }
    let has = |r: Role| roles.iter().any(|(x, _)| *x == r);
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    let ahead = has(Role::Goal) || attrs.modality == Modality::Intend || matches!(attrs.tense, Some((Tense::Future, _)));
    if past && !has(Role::Place) && !has(Role::Goal) && !has(Role::Source) {
        Some(Role::Place)
    } else {
        ((past || ahead) && !has(Role::Cause)).then_some(Role::Cause)
    }
}

/// Whether the visitor told something of their own with a part to ask about.
fn opens(m: &Message) -> bool {
    open_part_of_own(m).is_some() || (m.act == MAct::Assert && matches!(m.nodes.first(), Some(Node::Ev { attrs, roles, .. })
        if matches!(attrs.tense, Some((Tense::Past, _))) && !of_one(m, roles, Ent::Speaker)))
}

/// The line said back as a question of one of its roles, with the two who talk changed about.
fn asked_back(m: &Message, role: Role) -> Option<Message> {
    let mut q = m.clone();
    for n in &mut q.nodes {
        match n {
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            _ => {}
        }
    }
    let asked = lingua::mcl::NodeId(u8::try_from(q.nodes.len()).ok()?);
    let Some(Node::Ev { roles, .. }) = q.nodes.first_mut() else { return None };
    roles.push((role, asked));
    q.nodes.push(Node::En(Ent::Asked));
    q.act = MAct::AskWh;
    let q = q.canonical();
    q.validate().ok()?;
    Some(q)
}

/// "I lost my purse.": where, or why, once in a talk for its verb.
fn own_event(m: &Message, ctx: &mut Context) -> Option<Message> {
    let role = open_part_of_own(m)?;
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return None };
    if ctx.deed_asked(*concept) {
        return None;
    }
    let q = asked_back(m, role)?;
    ctx.note_deed_asked(*concept);
    Some(q)
}

/// The visitor told of a bad state or feeling of their own: why that is so is asked, once in a talk.
fn reason_of(m: &Message, ctx: &mut Context) -> Option<Message> {
    let (concept, _) = state(m)?;
    if m.act != MAct::Assert || !states_trouble(m) || ctx.deed_asked(concept) {
        return None;
    }
    let q = asked_back(m, Role::Cause)?;
    ctx.note_deed_asked(concept);
    Some(q)
}

/// The question of the first part of a told deed that was left open, once in a talk for its verb. Of a wrong every part
/// is asked in turn; of any other deed only who or what the line itself leaves unknown.
fn open_role(m: &Message, ctx: &mut Context) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != MAct::Assert || attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) || ctx.deed_asked(*concept) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    // one's own deed is asked about where the statement is answered (`answers/statement/uptake.rs`)
    if at(Role::Agent) == Some(&Node::En(Ent::Speaker)) {
        return None;
    }
    let name = legend::name_of(*concept);
    let mut deed = lingua::mcl::gist::Gist::new(name);
    deed.patient = world::Who::Someone;
    let wrong = world::About::wrong(&deed);
    let unknown = roles.iter().any(|(r, _)| matches!(r, Role::Agent | Role::Theme) && at(*r) == Some(&Node::En(Ent::Unknown)));
    // an unknown doer of no deed in particular ("Who did something?") is no open question
    if !wrong && (!unknown || matches!(name, "Do" | "Be" | "Happen" | "Meet")) {
        return None;
    }
    let nodes = crate::answers::statement::heeds::open_part(m)?;
    let q = Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).ok()?;
    q.validate().ok()?;
    ctx.note_deed_asked(*concept);
    Some(q)
}

/// Whether the answer gives the resident's own name: what was asked is its name, however the line was read.
fn names_itself(turn: &Turn, me: PersonId, g: &Ground) -> bool {
    let own = g.sim.world().people.get(me.index()).map(|p| p.name.as_str());
    let said = crate::speech::default_tongue().said(turn.plan()).0;
    matches!(said.names.as_slice(), [name] if Some(name.as_str()) == own) && said.nodes.contains(&Node::En(Ent::Speaker))
}

/// Which fact of a person a question after the resident's asks for: its name, its trade or where it is from.
fn asked_kind(m: &Message, named_itself: bool) -> Option<Kind> {
    if !matches!(m.act, MAct::AskWh) || !m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Addressee))) {
        return None;
    }
    let (concept, roles, attrs) = event(m)?;
    if attrs.modality != Modality::None || matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    // "What is the work you do?": the work is said first, and what one does with it after
    let relative = names(m, &["Do"]) && names(m, &["Work"]);
    let root = if relative { "Do" } else { legend::name_of(concept) };
    let asks_after_the_hearer = relative || roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    let asked_thing = roles.iter().any(|(_, id)| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked)));
    let named = |name: &str| m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } | Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == name));
    // "What kind of work do you do?" asks the work, though no role of it is the asked one
    let of_work_done = root == "Do" && m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if of_trade(*concept)));
    if named("Name") || named_itself {
        Some(Kind::Name)
    } else if named("Job") || (asks_after_the_hearer && (of_work_done || (asked_thing && matches!(root, "Do" | "Work")))) {
        Some(Kind::Trade)
    } else if matches!(root, "Live" | "Come") && asks_after_the_hearer && asked_thing {
        Some(Kind::Origin)
    } else {
        None
    }
}

/// The visitor asked the resident's name, work or home: the same is asked back of one of whom it is not held.
fn ask_back(m: &Message, named_itself: bool, ctx: &mut Context, tr: &Trade) -> Option<Message> {
    let kind = asked_kind(m, named_itself)?;
    let concept = &event(m)?.0;
    if tr.facts.iter().any(|f| f.said.kind == kind) || ctx.deed_asked(*concept) {
        return None;
    }
    // a question of its own that the visitor let pass is not followed by another
    let marker = |k: Kind| legend::concept(match k { Kind::Name => "Name", Kind::Trade => "Job", _ => "Home" });
    if [Kind::Name, Kind::Trade, Kind::Origin].into_iter().any(|k| marker(k).is_some_and(|c| ctx.deed_asked(c)) && !tr.facts.iter().any(|f| f.said.kind == k)) {
        return None;
    }
    if let Some(c) = marker(kind) {
        ctx.note_deed_asked(c);
    }
    let plan = match kind {
        Kind::Name => super::naming::ask_name(Register::Plain),
        _ => crate::player_facts::question_plan(kind)?,
    };
    ctx.note_deed_asked(*concept);
    Some(crate::speech::default_tongue().said(&plan).0)
}

/// The kind of a good the line names.
fn ware(m: &Message) -> Option<Word> {
    m.nodes.iter().find_map(|n| match n {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => from_mcl(*concept).filter(|&c| super::kind_of(c).is_some()),
        _ => None,
    })
}

/// What the question or the statement is about: the theme, or the one the asked thing is of; never the two who talk, nor
/// what is theirs.
fn subject(m: &Message) -> Option<&Ent> {
    let (_, roles, _) = event(m)?;
    let node = |id: &lingua::mcl::NodeId| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    };
    [Role::Theme, Role::Agent, Role::Patient, Role::Goal, Role::Place].into_iter().find_map(|wanted| {
        let e = node(&roles.iter().find(|(r, _)| *r == wanted)?.1)?;
        match e {
            Ent::Name(_) | Ent::Person(_) | Ent::Place(_) | Ent::Kind(_) => Some(e),
            Ent::Desc { of: None, .. } => Some(e),
            // "Mara's trade" is about Mara
            Ent::Desc { of: Some(of), .. } => node(of).filter(|o| matches!(o, Ent::Name(_) | Ent::Person(_) | Ent::Place(_))),
            _ => None,
        }
    })
}

/// Whether deeds or news are what was asked of: only then is a deed added.
fn of_deeds(m: &Message) -> bool {
    event(m).is_some_and(|(c, _, attrs)| matches!(attrs.tense, Some((Tense::Past, _))) || legend::name_of(c) == "Happen")
        || names(m, &["News"])
}

/// Whether a held deed has the subject as its doer or what it is done to.
fn shares(claim: &Message, line: &Message, about: &Ent, g: &Ground) -> bool {
    let Some((_, roles, _)) = event(claim) else { return false };
    let people = &g.sim.world().people;
    roles.iter().filter(|(r, _)| matches!(r, Role::Agent | Role::Theme | Role::Patient)).any(|(_, id)| {
        let Some(Node::En(e)) = claim.nodes.get(usize::from(id.0)) else { return false };
        match (about, e) {
            (Ent::Name(k), Ent::Person(p)) => line.names.get(usize::from(*k)).is_some_and(|n| people.get(*p as usize).is_some_and(|x| x.name == *n)),
            (Ent::Desc { concept: a, .. } | Ent::Kind(a), Ent::Desc { concept: b, .. } | Ent::Kind(b)) => a == b,
            _ => about == e,
        }
    })
}

/// "Mara sells bread.": another who trades in the thing, when the resident does not.
fn seller(item: Word, me: PersonId, asker: PersonId, reg: Register, g: &Ground, tr: &Trade) -> Option<SpeechPlan> {
    let trades_in = dict::related(item.mcl(), dict::Rel::SoldBy);
    let sells = |p: &world::Person| crate::concepts::mcl_of_trade(&p.trade).is_some_and(|t| trades_in.contains(&t));
    let people = &g.sim.world().people;
    if people.get(me.index()).is_none_or(sells) {
        return None;
    }
    let who = people.iter().find(|p| p.id != asker && sells(p))?;
    let plan = Say::new(Act::Assert, Word::Sell).agent(Np::Name(who.name.clone())).thing(Np::Bare(item)).register(reg).said();
    (!tr.reports.contains(&crate::answers::news::report_id(&plan))).then_some(plan)
}

/// One more thing on what was asked about that this listener has not been told: of a person its trade, of a place who
/// works there, of a good who sells it; a deed only where deeds or news were asked.
#[allow(clippy::too_many_arguments)]
fn related(m: &Message, heard: &Heard, turn: &Turn, me: PersonId, asker: PersonId, g: &Ground, now: GameTime, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    if tr.suspicion >= WARY_FROM || heard.appraisal.is_some_and(|a| a.wrong.is_some()) {
        return None;
    }
    let about = subject(m)?;
    let answer = crate::speech::default_tongue().said(turn.plan()).0;
    let said = crate::answers::news::report_id(turn.plan());
    let unheard = |plan: &SpeechPlan| {
        let id = crate::answers::news::report_id(plan);
        id != said && !tr.reports.contains(&id)
    };
    if of_deeds(m) {
        let ask = crate::answers::news::Ask { me, asker, now, reg, g, mentioned: &[] };
        return crate::answers::hush::held_of(&g.soc.minds, me)
            .filter(|h| h.teller != Some(asker) && shares(h.claim.message(), m, about, g))
            .find_map(|h| crate::answers::news::belief_line(&ask, h).filter(&unheard));
    }
    let world = g.sim.world();
    let other = |p: &&world::Person| p.id != me && p.id != asker;
    // the answer that gave the fact has nothing to add
    let given = |concept: Concept| answer.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept: c, .. } | Ent::Kind(c)) if *c == concept));
    let person = match about {
        Ent::Name(k) => m.names.get(usize::from(*k)).and_then(|name| world.people.iter().find(|p| p.name == *name)),
        Ent::Person(p) => world.people.get(*p as usize),
        _ => None,
    };
    if let Some(p) = person.filter(other) {
        let concept = crate::concepts::mcl_of_trade(&p.trade)?;
        let word = from_mcl(concept).filter(|_| !given(concept))?;
        let plan = Say::new(Act::Assert, Word::Be).agent(Np::Name(p.name.clone())).thing(Np::A(word)).register(reg).said();
        return Some(plan).filter(&unheard);
    }
    let place = match about {
        Ent::Name(k) => m.names.get(usize::from(*k)).and_then(|name| world.places.iter().find(|p| p.name == *name)),
        Ent::Place(p) => world.places.get(*p as usize),
        _ => None,
    };
    if let Some(place) = place {
        let worker = world.people.iter().filter(other).find(|p| p.work == place.id)?;
        let plan = Say::new(Act::Assert, Word::WorkV).agent(Np::Name(worker.name.clone())).place(Np::Name(place.name.clone())).register(reg).said();
        return Some(plan).filter(&unheard);
    }
    match about {
        Ent::Desc { concept, .. } | Ent::Kind(concept) => from_mcl(*concept).filter(|&c| super::kind_of(c).is_some())
            .and_then(|item| seller(item, me, asker, reg, g, tr)).filter(&unheard),
        _ => None,
    }
}

/// Whether the line is about work or the town, and asks neither what one should do nor where something is.
fn of_work(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    let where_is = roles.iter().any(|(r, id)| *r == Role::Place && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked)));
    attrs.modality != Modality::Should && !where_is
        && m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } | Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
            if of_trade(*concept) || legend::name_of(*concept) == "Town"))
}

/// A trade, or work and its kinds.
fn of_trade(c: Concept) -> bool {
    legend::get(c).is_some_and(|e| e.class == legend::Class::Trade) || legend::concept("Work").is_some_and(|work| dict::is_a(c, work))
}

#[cfg(test)]
#[path = "own_move_tests.rs"]
mod tests;
