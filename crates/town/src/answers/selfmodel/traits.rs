//! What a person is like: a quality of the legend (brave, clever, friendly, kind, lazy, ...) read from one number of the
//! person, a trait of temperament, a side of the character or an attribute of the sheet (decision 368). A row pairs a quality with the number
//! that says it and the side of the middle on which it holds; the opposites the dictionary gives (`Rel::Opposite`) follow
//! without a row of their own. Every quality of the table is a fact, positive on its side of the middle and negated on the
//! other, so that a yes-or-no question about it is always answered; a self-description names only the good ones that hold
//! well past the middle, and a bad quality or a denied good one is told only to one who asks after it.
use kernel::Unit;
use lingua::mcl::dict::{self, Rel};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Ent, Message, Node};
use lingua::say::{Np, Say};
use overmind::Persona;
use world::Attribute;

use super::Cx;
use crate::answers::own::Ask;
use crate::answers::Said;
use crate::speech::default_tongue;
use lingua::speech_plan::SpeechPlan;

/// The strength from which a quality is told in a description: a third of the range (the strength runs 0 to 100).
pub(crate) const TOLD_AT: i32 = 33;

/// One person as the table reads them: the mind and the character.
#[derive(Clone, Copy)]
pub(crate) struct Whose<'a> {
    persona: &'a Persona,
    character: &'a world::Character,
}

/// The person `who` as the table reads them.
pub(crate) fn whose<'a>(g: &'a crate::speech::Ground<'a>, who: kernel::PersonId) -> Option<Whose<'a>> {
    Some(Whose { persona: g.soc.people.get(who.index())?, character: &g.sim.world().people.get(who.index())?.character })
}

/// A number of the person, from -100 (the lowest) to 100 (the highest), the middle of its range at 0.
type Number = fn(&Whose) -> i32;

/// A quality of the legend, the number that says it, whether a high number (else a low one) holds it, and whether said of
/// another it is a reproach.
struct Row {
    quality: &'static str,
    number: Number,
    high: bool,
    reproach: bool,
}

const fn row(quality: &'static str, number: Number, high: bool) -> Row {
    Row { quality, number, high, reproach: false }
}

const fn reproach(quality: &'static str, number: Number, high: bool) -> Row {
    Row { quality, number, high, reproach: true }
}

/// A trait of temperament, a fraction from 0 to 1.
fn unit(u: Unit) -> i32 {
    (i32::from(u.0) * 200 + 32767) / 65535 - 100
}

/// A side of the character, from 0 to 100.
fn side(v: u8) -> i32 {
    i32::from(v) * 2 - 100
}

/// An attribute of the sheet, from 1 to 10.
fn attribute(p: &Whose, a: Attribute) -> i32 {
    (i32::from(p.persona.sheet.attribute(a)) * 2 - 11) * 100 / 9
}

/// The table. Each row says what its number means:
const ROWS: [Row; 17] = [
    // Nerve is steadiness, neuroticism from the other end: one who is steady meets danger without shaking.
    row("Brave", |p| attribute(p, Attribute::Nerve), true),
    // Wits is quickness of mind.
    row("Clever", |p| attribute(p, Attribute::Wits), true),
    // Sociability is how readily one seeks and keeps company.
    row("Friendly", |p| unit(p.persona.temperament.sociability), true),
    // The temperament's warmth is the number the simulation uses for how a resident treats others (its liking of a person
    // it meets, `overmind::rules`), so it is the one number of kindness and gentleness alike. The sheet's attribute Warmth
    // (a skill root, for speech) is left unused here so that the two never contradict each other.
    row("Kind", |p| unit(p.persona.temperament.warmth), true),
    row("Gentle", |p| unit(p.persona.temperament.warmth), true),
    // Discipline is how well one keeps to rules and duties: manners are rules kept.
    row("Polite", |p| unit(p.persona.temperament.discipline), true),
    // Low discipline is shirking one's duties.
    reproach("Lazy", |p| unit(p.persona.temperament.discipline), false),
    // The character: what one keeps to, waits for, asks after, holds to and tells on.
    row("Honest", |p| side(p.character.honesty), true),
    row("Patient", |p| side(p.character.patience), true),
    row("Curious", |p| side(p.character.curiosity), true),
    row("Loyal", |p| side(p.character.loyalty), true),
    row("Cautious", |p| side(p.character.risk), false),
    reproach("Talkative", |p| side(p.character.gossip), true),
    reproach("Suspicious", |p| side(p.character.suspicion), true),
    reproach("Stubborn", |p| side(p.character.control), true),
    reproach("Strict", |p| unit(p.persona.temperament.warmth), false),
    // A good person keeps to the truth and means others well.
    row("Good", |p| (side(p.character.honesty) + unit(p.persona.temperament.warmth)) / 2, true),
];

/// How far from the middle a side of another's character must stand to be spoken of.
const STANDS_OUT: i32 = 24;

/// The sides of a character others see, the clearest first, each with whether it is a reproach.
pub(crate) fn seen(p: Whose) -> Vec<(&'static str, bool)> {
    let mut out: Vec<(i32, &'static str, bool)> = ROWS.iter().filter(|r| r.quality != "Good")
        .map(|r| (if r.high { (r.number)(&p) } else { -(r.number)(&p) }, r.quality, r.reproach))
        .filter(|&(by, ..)| by >= STANDS_OUT).collect();
    out.sort_by_key(|&(by, ..)| std::cmp::Reverse(by));
    out.into_iter().map(|(_, quality, bad)| (quality, bad)).collect()
}

/// A quality the table says of the person: its name in the legend, whether it holds, whether it is said plainly (the number
/// is clearly on one side) or only as what the resident thinks (the number is in the middle band), and the strength.
pub(crate) struct Trait {
    pub quality: &'static str,
    pub holds: bool,
    pub sure: bool,
    pub strength: i32,
}

/// Whether the quality is a bad one (a side of the dictionary: `KindOf Bad`).
fn is_bad(quality: &str) -> bool {
    legend::concept(quality).zip(legend::concept("Bad")).is_some_and(|(q, b)| dict::is_a(q, b))
}

/// What the number `side` (positive when it is on the side of the quality) makes of a quality: a good quality is plain
/// when clearly on either side and thought in the middle band; a bad one (the opposite of a good row, or a bad row) holds
/// only when clearly at its end, and then is only thought, never plainly said; in the middle it is denied.
fn band(quality: &str, side: i32) -> (bool, bool) {
    if is_bad(quality) {
        (side >= TOLD_AT, side < TOLD_AT)
    } else {
        (side > 0, side.abs() >= TOLD_AT)
    }
}

/// Every quality of the table and its dictionary opposites, in the order of the table.
pub(crate) fn traits_of(p: Whose) -> Vec<Trait> {
    let mut out = Vec::new();
    for row in &ROWS {
        let score = (row.number)(&p);
        let side = if row.high { score } else { -score };
        let strength = score.abs();
        let (holds, sure) = band(row.quality, side);
        out.push(Trait { quality: row.quality, holds, sure, strength });
        let Some(concept) = legend::concept(row.quality) else { continue };
        for opposite in dict::related(concept, Rel::Opposite) {
            let name = legend::name_of(opposite);
            if !ROWS.iter().any(|r| r.quality == name) {
                let (holds, sure) = band(name, -side);
                out.push(Trait { quality: name, holds, sure, strength });
            }
        }
    }
    out
}

/// "I am brave." or "I am not brave.", as the reader gives "Are you brave?" its answer.
fn message(quality: &str, holds: bool, sure: bool) -> Option<Message> {
    let neg = if holds { "" } else { " neg" };
    let certainty = if sure { "Sure" } else { "Think" };
    let text = format!("mcl1 Assert sp:speaker ad:addressee c:{certainty} s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state{neg} | n1 En speaker | n2 En D {quality}");
    let m = Message::parse(&text).ok()?;
    m.validate().ok()?;
    Some(m)
}

pub(super) fn add(out: &mut Vec<Message>, cx: &Cx) {
    let Some(me) = whose(cx.g, cx.me) else { return };
    for t in traits_of(me) {
        if let Some(m) = message(t.quality, t.holds, t.sure).and_then(|m| crate::memory::bound(&m, cx.me, cx.asker)) {
            out.push(m);
        }
    }
}

/// The qualities a self-description names: the good ones that hold plainly, from `TOLD_AT`, at most three, the clearest first
/// (ties in the order of the table).
pub(crate) fn told(p: Whose) -> Vec<&'static str> {
    let good = legend::concept("Good");
    let mut held: Vec<(i32, usize, &'static str)> = traits_of(p)
        .into_iter()
        .enumerate()
        .filter(|(_, t)| t.holds && t.sure && t.strength >= TOLD_AT)
        .filter(|(_, t)| legend::concept(t.quality).zip(good).is_some_and(|(q, g)| dict::is_a(q, g)))
        .map(|(i, t)| (-t.strength, i, t.quality))
        .collect();
    held.sort_unstable();
    held.into_iter().take(3).map(|(_, _, q)| q).collect()
}

/// The quality a yes-or-no question about the one asked names, and the kind it is said of: "Are you brave?", "Are you an
/// honest man?".
fn asked(m: &Message) -> Option<(&'static str, Option<lingua::mcl::Concept>)> {
    use lingua::mcl::{Act as MAct, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative || legend::name_of(*concept) != "Be" {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if !matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, .. })) = at(Role::Quality) else { return None };
    let (quality, of) = match qualities.as_slice() {
        [q] if matches!(legend::name_of(*concept), "Person" | "Man" | "Woman") => (*q, Some(*concept)),
        [] => (*concept, None),
        _ => return None,
    };
    let name = legend::name_of(quality);
    ROWS.iter().map(|r| r.quality).chain(ROWS.iter().filter_map(|r| legend::concept(r.quality)).flat_map(|c| dict::related(c, Rel::Opposite)).map(legend::name_of))
        .find(|q| *q == name && (of.is_some() || !matches!(*q, "Good" | "Bad"))).map(|q| (q, of))
}

/// "Are you brave?": the answer the number gives, "I am brave." or "I am not brave.". Its own want of honesty nobody tells.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if asks_like(m) {
        return describe(a);
    }
    let (quality, of) = asked(m)?;
    let t = traits_of(whose(a.g, a.me)?).into_iter().find(|t| t.quality == quality)?;
    if quality == "Honest" && !t.holds {
        return Some(crate::answers::nonanswer::not_told(a.me, a.asker, a.g));
    }
    let plain = message(t.quality, t.holds, t.sure)?;
    let tongue = default_tongue();
    // "I am an honest man.": the kind the question named is kept
    let kind = of.and_then(|kind| {
        let mut said = plain.clone();
        let Some(Node::En(Ent::Desc { concept, qualities, .. })) = said.nodes.get_mut(2) else { return None };
        qualities.push(std::mem::replace(concept, kind));
        tongue.plan_of(&said, a.reg).filter(|p| tongue.preserves_plan(&said, p))
    });
    kind.or_else(|| tongue.plan_of(&plain, a.reg))
}

/// What it says of itself when asked what it is like: the clearest good quality it has ("I am clever."), else its trade ("I am
/// a shopkeeper."). The writer joins no two qualities of one subject ("I am clever and polite." has no message), so one is told.
pub(crate) fn describe(a: &Ask) -> Option<SpeechPlan> {
    if let Some(quality) = told(whose(a.g, a.me)?).first() {
        return default_tongue().plan_of(&message(quality, true, true)?, a.reg);
    }
    let world = a.g.sim.world();
    let trade = crate::concepts::mcl_of_trade(&world.people.get(a.me.index())?.trade).and_then(lingua::concepts::from_mcl)?;
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(trade)).register(a.reg).said())
}

/// Whether the line asks what the one asked is like: the quality of the addressee asked, as a lasting state ("What are you
/// like?", "What kind of person are you?"). "How are you?" is the same event as a passing state.
fn asks_like(m: &Message) -> bool {
    use lingua::mcl::{Act as MAct, Aspect, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    m.act == MAct::AskWh && !attrs.negative && legend::name_of(*concept) == "Be" && attrs.aspect == Some(Aspect::Habit)
        && matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) && matches!(at(Role::Quality), Some(Node::En(Ent::Asked)))
}
