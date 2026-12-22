//! What the one who answers is like: a quality of the legend (brave, clever, friendly, kind, lazy, ...) read from one number
//! of the person, a trait of temperament or an attribute of the sheet (decision 368). A row pairs a quality with the number
//! that says it and the side of the middle on which it holds; the opposites the dictionary gives (`Rel::Opposite`) follow
//! without a row of their own. Every quality of the table is a fact, positive on its side of the middle and negated on the
//! other, so that a yes-or-no question about it is always answered; a self-description names only the good ones that hold
//! well past the middle, and a bad quality or a denied good one is told only to one who asks after it.
use kernel::Unit;
use lingua::mcl::dict::{self, Rel};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Message};
use lingua::say::{Np, Say};
use overmind::Persona;
use world::Attribute;

use super::Cx;
use crate::answers::own::Ask;
use crate::speech::default_tongue;
use lingua::speech_plan::SpeechPlan;

/// The strength from which a quality is told in a description: a third of the range (the strength runs 0 to 100).
pub(crate) const TOLD_AT: i32 = 33;

/// A number of the person, from -100 (the lowest) to 100 (the highest), the middle of its range at 0.
type Number = fn(&Persona) -> i32;

/// A quality of the legend, the number that says it, and whether a high number (else a low one) holds it.
struct Row {
    quality: &'static str,
    number: Number,
    high: bool,
}

/// A trait of temperament, a fraction from 0 to 1.
fn unit(u: Unit) -> i32 {
    (i32::from(u.0) * 200 + 32767) / 65535 - 100
}

/// An attribute of the sheet, from 1 to 10.
fn attribute(p: &Persona, a: Attribute) -> i32 {
    (i32::from(p.sheet.attribute(a)) * 2 - 11) * 100 / 9
}

/// The table. Each row says what its number means:
const ROWS: [Row; 7] = [
    // Nerve is steadiness, neuroticism from the other end: one who is steady meets danger without shaking.
    Row { quality: "Brave", number: |p| attribute(p, Attribute::Nerve), high: true },
    // Wits is quickness of mind.
    Row { quality: "Clever", number: |p| attribute(p, Attribute::Wits), high: true },
    // Sociability is how readily one seeks and keeps company.
    Row { quality: "Friendly", number: |p| unit(p.temperament.sociability), high: true },
    // Warmth is the care one shows others.
    Row { quality: "Kind", number: |p| unit(p.temperament.warmth), high: true },
    // The attribute Warmth is the same care as it shows in manner: a soft hand.
    Row { quality: "Gentle", number: |p| attribute(p, Attribute::Warmth), high: true },
    // Discipline is how well one keeps to rules and duties: manners are rules kept.
    Row { quality: "Polite", number: |p| unit(p.temperament.discipline), high: true },
    // Low discipline is shirking one's duties.
    Row { quality: "Lazy", number: |p| unit(p.temperament.discipline), high: false },
];

/// A quality the table says of the person: its name in the legend, whether it holds, and how strongly (0 to 100).
pub(crate) struct Trait {
    pub quality: &'static str,
    pub holds: bool,
    pub strength: i32,
}

/// Every quality of the table and its dictionary opposites, in the order of the table.
pub(crate) fn traits_of(p: &Persona) -> Vec<Trait> {
    let mut out = Vec::new();
    for row in &ROWS {
        let score = (row.number)(p);
        let side = if row.high { score } else { -score };
        let strength = score.abs();
        out.push(Trait { quality: row.quality, holds: side > 0, strength });
        let Some(concept) = legend::concept(row.quality) else { continue };
        for opposite in dict::related(concept, Rel::Opposite) {
            if !ROWS.iter().any(|r| r.quality == legend::name_of(opposite)) {
                out.push(Trait { quality: legend::name_of(opposite), holds: side <= 0, strength });
            }
        }
    }
    out
}

/// "I am brave." or "I am not brave.", as the reader gives "Are you brave?" its answer.
fn message(quality: &str, holds: bool) -> Option<Message> {
    let neg = if holds { "" } else { " neg" };
    let text = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state{neg} | n1 En speaker | n2 En D {quality}");
    let m = Message::parse(&text).ok()?;
    m.validate().ok()?;
    Some(m)
}

pub(super) fn add(out: &mut Vec<Message>, cx: &Cx) {
    let Some(persona) = cx.g.soc.people.get(cx.me.index()) else { return };
    for t in traits_of(persona) {
        if let Some(m) = message(t.quality, t.holds).and_then(|m| crate::memory::bound(&m, cx.me, cx.asker)) {
            out.push(m);
        }
    }
}

/// The qualities a self-description names: the good ones that hold, from `TOLD_AT`, the two strongest (ties in the order of
/// the table).
pub(crate) fn told(p: &Persona) -> Vec<&'static str> {
    let good = legend::concept("Good");
    let mut held: Vec<(i32, usize, &'static str)> = traits_of(p)
        .into_iter()
        .enumerate()
        .filter(|(_, t)| t.holds && t.strength >= TOLD_AT)
        .filter(|(_, t)| legend::concept(t.quality).zip(good).is_some_and(|(q, g)| dict::is_a(q, g)))
        .map(|(i, t)| (-t.strength, i, t.quality))
        .collect();
    held.sort_unstable();
    held.into_iter().take(2).map(|(_, _, q)| q).collect()
}

/// The quality a yes-or-no question about the one asked names: "Are you brave?".
fn asked(m: &Message) -> Option<&'static str> {
    use lingua::mcl::{Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative || legend::name_of(*concept) != "Be" {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if !matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept, count: None, .. })) = at(Role::Quality) else { return None };
    let name = legend::name_of(*concept);
    ROWS.iter().map(|r| r.quality).chain(ROWS.iter().filter_map(|r| legend::concept(r.quality)).flat_map(|c| dict::related(c, Rel::Opposite)).map(legend::name_of)).find(|q| *q == name)
}

/// "Are you brave?": the answer the number gives, "I am brave." or "I am not brave.".
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let quality = asked(m)?;
    let persona = a.g.soc.people.get(a.me.index())?;
    let t = traits_of(persona).into_iter().find(|t| t.quality == quality)?;
    default_tongue().plan_of(&message(t.quality, t.holds)?, a.reg)
}


/// What it says of itself when asked what it is like: the trade, with the two strongest good qualities that hold well past
/// the middle ("I am a friendly kind shopkeeper."); the trade alone when none does. A line of this kind is the reader's to give
/// (`What are you like?` has no reading yet), so nothing calls this but the dispatch that reads one.
#[allow(dead_code)]
pub(crate) fn describe(a: &Ask) -> Option<SpeechPlan> {
    use lingua::mcl::{Ent, Node};
    let world = a.g.sim.world();
    let trade = crate::concepts::mcl_of_trade(&world.people.get(a.me.index())?.trade).and_then(lingua::concepts::from_mcl)?;
    let persona = a.g.soc.people.get(a.me.index())?;
    let qualities: Vec<_> = told(persona).into_iter().filter_map(legend::concept).collect();
    let mut m = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(trade)).message();
    for node in &mut m.nodes {
        if let Node::En(Ent::Desc { qualities: q, .. }) = node {
            q.clone_from(&qualities);
        }
    }
    m.validate().ok()?;
    default_tongue().plan_of(&m, a.reg)
}
