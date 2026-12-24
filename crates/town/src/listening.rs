//! Dynamic per-member listening level (0 to 100) and aloud doubt on contrary beliefs (stage 9, 9S5).

use crate::memory::{Ev, Kind as MemoryKind, Memory};
use crate::speech::Ground;
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register};
use lingua::say::Arg;
use lingua::speech_plan::{LanguageContext, Reading, SpeechPlan};
use lingua::mcl::{dict, legend};
use lingua::mcl::{self, Attrs, Ent, Message, Modality, Node, Role, Source};
use world::{Activity, Evidence};

pub struct ListenTurn<'a> {
    pub listener: PersonId,
    pub speaker: PersonId,
    pub prev: Option<u8>, // None on talk open, Some(prev_engagement) on subsequent turns
    pub addressed: bool,
    pub streak: u32,      // turns in a row in this Conv
    pub msg: Option<&'a Message>,
    pub profile_reads: bool,
    pub has_unknown: bool,
    pub g: &'a Ground<'a>,
}

/// Computes the new listening level `0..=100` (docs/lingua.md 16.5):
/// - Start (when `prev` is `None`) or target blend:
///   - `base = (patience_toward + willing_toward + curiosity) / 3` (all in 0..=100)
///   - `+ (interest_in_message - 25) / 2` (up to +37 when fascinated by the topic!)
///   - `+ relation.liking / 5 + relation.familiarity as i32 / 10`
///   - `+ if addressed { 12 } else { -10 }`
///   - `- if busy { 15 } else { 0 } - if hunger >= 70 { 18 } else { 0 } - if late { 15 } else { 0 } - anxiety_pct / 5`
///   - `- if !profile_reads || has_unknown { 15 } else { 0 }`
/// - Multiply by fatigue over `streak`: for `streak > 1`, apply `* (100 - ((streak - 1).min(8) * step)) / 100`, the step being `2 + (100 - sociability) / 25` percent.
/// - When `prev = Some(p)`: smooth `new = (i32::from(p) * 2 + target * 3) / 5`, clamped `0..=100`.
pub fn compute(t: &ListenTurn) -> u8 {
    with_bonus(t, |_, _, _| 0)
}

/// Gives a small attention bonus for a familiar topic or a recent shared event.
pub fn in_context(
    t: &ListenTurn,
    focus: &[mcl::Concept],
    memory: Option<&Memory>,
    now: GameTime,
) -> u8 {
    selective(t, focus, memory, now, Stakes::default())
}

/// Pair- and topic-specific stakes matched by the caller before processing the turn.
#[derive(Clone, Copy, Default)]
pub struct Stakes {
    pub unfinished: bool,
    pub emotional: u8,
}

pub fn selective(
    t: &ListenTurn,
    focus: &[mcl::Concept],
    memory: Option<&Memory>,
    now: GameTime,
    stakes: Stakes,
) -> u8 {
    let Some(msg) = t.msg.filter(|m| {
        t.listener != t.speaker
            && t.profile_reads
            && !t.has_unknown
            && m.validate().is_ok()
            && !m.nodes.iter().any(|node| matches!(node, Node::Nx { .. }))
    }) else {
        return compute(t);
    };
    let context = context_bonus(t, msg, focus, memory, now);
    with_bonus(t, |hunger, late, anxiety| {
        attention_bonus(msg, context, stakes, hunger, late, anxiety)
    })
}

fn attention_bonus(
    msg: &Message,
    context: i32,
    stakes: Stakes,
    hunger: u8,
    late: bool,
    anxiety: i32,
) -> i32 {
    let strongest_cue = context
        .max(if stakes.unfinished { 12 } else { 0 })
        .max(i32::from(stakes.emotional.min(14)));
    // Use the onset values of direct interest for hunger and anxiety.
    let scale = |value: i32, onset| (value.clamp(onset, 100) - onset) * 8 / (100 - onset);
    let pressures = [
        scale(i32::from(hunger), 40),
        if late { 8 } else { 0 },
        scale(anxiety, 35),
    ];
    if pressures == [0; 3] {
        return strongest_cue;
    }

    let topic = |name| legend::concept(name).expect("listening need in the legend");
    let food = topic("Food");
    let needs = [topic("Hunger"), topic("Rest"), topic("Safety")];
    let mut matched = [false; 3];
    let mut consider = |concept| {
        for (index, &need) in needs.iter().enumerate() {
            matched[index] = matched[index] || (pressures[index] != 0
                && (concept == need || dict::relations(concept).contains(&(dict::Rel::Eases, need))));
        }
        matched[0] = matched[0] || (pressures[0] != 0 && dict::is_a(concept, food));
        matched[2] |= matches!(
            legend::name_of(concept),
            "Safe" | "Dangerous" | "Attack" | "Kill" | "Steal" | "Boar" | "Wolf" | "Danger"
        );
    };
    for node in &msg.nodes {
        match node {
            Node::Ev { concept, .. } => consider(*concept),
            Node::En(Ent::Desc {
                concept, qualities, ..
            }) => {
                consider(*concept);
                qualities.iter().copied().for_each(&mut consider);
            }
            _ => {}
        }
    }

    let mut relevant = 0;
    let mut competing = 0;
    for (matches, pressure) in matched.into_iter().zip(pressures) {
        let strongest = if matches {
            &mut relevant
        } else {
            &mut competing
        };
        *strongest = (*strongest).max(pressure);
    }
    relevant.max(strongest_cue - competing)
}

const MAX_CONTEXT_BONUS: i32 = 8;
const RECENT_TURN_MINUTES: u64 = 10;
const RECENT_TURN_BONUS: u64 = 6;

fn concrete_topics(message: &Message) -> impl Iterator<Item = mcl::Concept> + '_ {
    message.nodes.iter().filter_map(|node| {
        let Node::En(Ent::Desc { concept, .. }) = node else {
            return None;
        };
        let row = legend::get(*concept)?;
        use legend::Class::*;
        (matches!(row.class, Thing | Place | Material | Animal | Trade)
            && !matches!(
                row.name,
                "Thing" | "Place" | "Animal" | "Material" | "Trade"
            ))
        .then_some(*concept)
    })
}

fn context_bonus(
    t: &ListenTurn,
    msg: &Message,
    focus: &[mcl::Concept],
    memory: Option<&Memory>,
    now: GameTime,
) -> i32 {
    if concrete_topics(msg).any(|concept| focus.contains(&concept)) {
        return MAX_CONTEXT_BONUS;
    }
    let Some(memory) = memory.filter(|_| concrete_topics(msg).next().is_some()) else {
        return 0;
    };
    let now = now.0 / 60;
    let day = GameTime::DAY / 60;
    memory
        .of(t.listener)
        .into_iter()
        .filter_map(|record| {
            if !concrete_topics(&record.msg).any(|topic| concrete_topics(msg).any(|c| c == topic)) {
                return None;
            }
            let at = u64::from(record.day) * day + u64::from(record.last);
            let age = now.checked_sub(at)?;
            if record.kind == MemoryKind::Move && record.ev == Ev::Heard
                && record.msg.speaker == Ent::Person(t.speaker.0)
                && record.msg.addressee == Ent::Person(t.listener.0)
            {
                return Some((RECENT_TURN_MINUTES.saturating_sub(age) * RECENT_TURN_BONUS / RECENT_TURN_MINUTES) as i32);
            }
            if !matches!(record.kind, MemoryKind::Trade | MemoryKind::Deed) {
                return None;
            }
            if age >= day {
                return None;
            }
            let Some(Node::Ev { roles, .. }) = record.msg.nodes.first() else {
                return None;
            };
            let involved = |who: PersonId| {
                roles.iter().any(|(role, id)| {
                    matches!(
                        role,
                        Role::Agent | Role::Patient | Role::Recipient | Role::Source | Role::Theme
                    ) && record.msg.nodes.get(id.0 as usize) == Some(&Node::En(Ent::Person(who.0)))
                })
            };
            (involved(t.speaker) && involved(t.listener))
            .then_some(((day - age) * MAX_CONTEXT_BONUS as u64 / day) as i32)
        })
        .max()
        .unwrap_or(0)
}

fn with_bonus(t: &ListenTurn, bonus: impl FnOnce(u8, bool, i32) -> i32) -> u8 {
    let patience = crate::reply::patience_toward(t.listener, t.speaker, t.g).clamp(0, 100);
    let willing = i32::from(crate::reply::willing_toward(t.listener, t.speaker, t.g)).clamp(0, 100);
    let curiosity = t
        .g
        .sim
        .world()
        .people
        .get(t.listener.index())
        .map_or(50, |p| i32::from(p.character.curiosity))
        .clamp(0, 100);
    let base = (patience + willing + curiosity) / 3;

    let topic_interest = match t.msg {
        Some(m) => i32::from(crate::interest::interest_in_message(t.listener, m, t.g)),
        None => 25,
    };

    let rel = t.g.soc.minds.relation(t.listener, t.speaker);
    let busy = crate::turns::busy_toward_visitor(t.listener, t.speaker, t.g);
    let hunger = t.g.living.map_or(0, |l| l.hunger(t.listener));
    let hour = t.g.sim.now().hour();
    let late = !(5..21).contains(&hour);
    let tension_anx = i32::from(t.g.sim.tension(t.listener).anxiety.0) * 100 / 65535;
    let anxiety_pct = t
        .g
        .soc
        .affect_of(t.listener, t.g.sim.tension(t.listener))
        .map_or(tension_anx, |a| {
            i32::from(a.percent(overmind::affect::Channel::Anxiety)).max(tension_anx)
        });

    let mut target = base
        + (topic_interest - 25) / 2
        + i32::from(rel.liking) / 5
        + i32::from(rel.familiarity) / 10
        + if t.addressed { 12 } else { -10 }
        - if busy { 15 } else { 0 }
        - if hunger >= 70 { 18 } else { 0 }
        - if late { 15 } else { 0 }
        - anxiety_pct / 5
        - if !t.profile_reads || t.has_unknown { 15 } else { 0 };
    target = (target + bonus(hunger, late, anxiety_pct)).clamp(0, 100);

    if t.streak > 1 {
        let sociability = t.g.sim.world().people.get(t.listener.index()).map_or(50, |p| i32::from(p.temperament.sociability.0) * 100 / 65535);
        let step = if crate::turns::is_visitor(t.speaker, t.g) { 2 + (100 - sociability).clamp(0, 100) / 25 } else { 6 };
        let drop = ((t.streak - 1).min(8) as i32) * step;
        target = target * (100 - drop) / 100;
    }

    let out = match t.prev {
        Some(p) => (i32::from(p) * 2 + target * 3) / 5,
        None => target,
    };
    out.clamp(0, 100) as u8
}

fn direct_stock_denied(reading: &Reading) -> Option<Concept> {
    if let Some(c) = reading.utt.content.as_ref() {
        if c.pred == Concept::Have && c.agent == Arg::Addressee && (c.neg || c.qty == Some(0)) {
            if let Arg::Thing { concept, .. } = c.thing {
                return Some(concept);
            }
        }
    }
    let (m, _) = crate::speech::default_tongue().heard(reading);
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else {
        return None;
    };
    if legend::name_of(*concept) != "Have" {
        return None;
    }
    let agent_is_addressee = roles
        .iter()
        .any(|(r, id)| *r == Role::Agent && matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Addressee))));
    if !agent_is_addressee {
        return None;
    }
    let zero_qty = roles
        .iter()
        .any(|(r, id)| *r == Role::Amount && matches!(m.nodes.get(id.0 as usize), Some(Node::Nu { n: 0, .. })));
    for &(r, id) in roles {
        if r == Role::Theme {
            if let Some(Node::En(Ent::Desc { concept: tc, count, .. })) = m.nodes.get(id.0 as usize) {
                if attrs.negative || zero_qty || *count == Some(0) {
                    return crate::concepts::things_of_mcl(*tc)
                        .first()
                        .copied()
                        .map(crate::concepts::eng_of_thing);
                }
            }
        }
    }
    None
}

fn wide_incoming_claim(
    reading: &Reading,
    listener: PersonId,
    speaker: PersonId,
    known: &dyn Fn(&str) -> Option<PersonId>,
) -> Option<Claim> {
    let (m, lost) = crate::speech::default_tongue().heard(reading);
    if !lost.0.is_empty() || !matches!(m.act, mcl::Act::Assert | mcl::Act::Report) {
        return None;
    }
    let mut nodes = m.nodes.clone();
    for node in &mut nodes {
        match node {
            Node::En(Ent::Speaker) => *node = Node::En(Ent::Person(speaker.0)),
            Node::En(Ent::Addressee) => *node = Node::En(Ent::Person(listener.0)),
            Node::En(Ent::Name(k)) => {
                let name = m.names.get(usize::from(*k))?;
                let who = known(name)?;
                *node = Node::En(Ent::Person(who.0));
            }
            Node::Ev { attrs, .. } => {
                *attrs = Attrs {
                    tense: None,
                    aspect: attrs.aspect,
                    negative: attrs.negative,
                    modality: Modality::None,
                };
            }
            _ => {}
        }
    }
    let norm = Message {
        act: mcl::Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: Source::None,
        nodes,
        names: Vec::new(),
    }
    .canonical();
    Claim::try_from_message_wide(&norm).ok()
}

pub(crate) fn plan_for_contrary_held(
    held: &know::Held,
    listener: PersonId,
    speaker: PersonId,
    g: &Ground,
    reg: Register,
) -> SpeechPlan {
    let reg = crate::reply::direct(reg);
    let mut msg = held.claim.message().clone();
    let world = g.sim.world();
    for i in 0..msg.nodes.len() {
        let replacement = match &msg.nodes[i] {
            Node::En(Ent::Person(id)) if *id == listener.0 => Some(Node::En(Ent::Speaker)),
            Node::En(Ent::Person(id)) if *id == speaker.0 => Some(Node::En(Ent::Addressee)),
            Node::En(Ent::Person(id)) => {
                if let Some(p) = world.people.get(*id as usize) {
                    let valid_name = !p.name.is_empty()
                        && p.name.len() <= 24
                        && p.name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                        && p.name.bytes().all(|b| b.is_ascii_alphabetic() || matches!(b, b' ' | b'\'' | b'-'));
                    if valid_name
                        && (msg.names.len() < mcl::MAX_NAMES || msg.names.contains(&p.name))
                    {
                        let idx = match msg.names.iter().position(|n| n == &p.name) {
                            Some(k) => k,
                            None => {
                                msg.names.push(p.name.clone());
                                msg.names.len() - 1
                            }
                        };
                        Some(Node::En(Ent::Name(idx as u8)))
                    } else {
                        crate::concepts::mcl_of_trade(&p.trade).map(|tc| {
                            Node::En(Ent::Desc {
                                concept: tc,
                                count: None,
                                qualities: Vec::new(),
                                of: None,
                                given: true,
                            })
                        })
                    }
                } else {
                    None
                }
            }
            Node::En(Ent::Place(pid)) => world.places.get(*pid as usize).map(|pl| {
                Node::En(Ent::Desc {
                    concept: crate::concepts::mcl_of_place_kind(pl.kind),
                    count: None,
                    qualities: Vec::new(),
                    of: None,
                    given: true,
                })
            }),
            _ => None,
        };
        if let Some(rep) = replacement {
            msg.nodes[i] = rep;
        }
    }
    msg.act = mcl::Act::Assert;
    msg.certainty = if held.evidence >= Evidence::Witnessed && held.confidence >= Unit::from_percent(80) {
        mcl::Certainty::Sure
    } else {
        mcl::Certainty::Think
    };
    let canon = msg.canonical();
    if canon.validate().is_ok() {
        let tongue = crate::speech::default_tongue();
        if let Some(p) = tongue.plan_of(&canon, reg) {
            let text = tongue.realize(&p, &LanguageContext::everything()).text;
            if !text.trim().is_empty() {
                return p;
            }
        }
    }
    Say::new(Act::Assert, Concept::Be)
        .agent(Np::Addressee)
        .quality(Quality::Right)
        .no()
        .register(reg)
        .plan()
}

/// When `listening >= 60` and the speaker asserts something (`Act::Assert`) that directly contradicts
/// either:
/// (a) what `listener` holds in `g.soc.minds.contradicting_held(listener, &incoming_claim)` (with held confidence >= 60%), OR
/// (b) `listener`'s own direct stock when `speaker` tells `listener` `"You have no <good>."` / `"You don't have <good>."` while `listener` actually holds stock of `<good>` at hand/workplace!
/// Returns an aloud doubt `SpeechPlan`.
#[allow(clippy::too_many_arguments)]
pub fn doubt_reply(
    listener: PersonId,
    speaker: PersonId,
    reading: &Reading,
    listening: u8,
    wide: bool,
    g: &Ground,
    now: GameTime,
    reg: Register,
) -> Option<SpeechPlan> {
    if listening < 60 || reading.utt.act != Act::Assert {
        return None;
    }

    // (b) Direct stock contradiction ("You have no bread." / "You don't have bread.").
    if let Some(concept) = direct_stock_denied(reading) {
        if let Some(kind) = crate::reply::kind_for(concept, listener, g, true) {
            let stock: u32 = crate::reply::own_things(g, listener, kind)
                .iter()
                .map(|m| u32::from(m.1))
                .sum();
            if stock > 0 {
                let have_clause = Say::new(Act::Assert, Concept::Have)
                    .agent(Np::Speaker)
                    .thing(Np::Bare(concept))
                    .qty(stock);
                let plan = Say::new(Act::Assert, Concept::Be)
                    .agent(Np::Addressee)
                    .quality(Quality::Right)
                    .no()
                    .because(have_clause)
                    .register(crate::reply::direct(reg))
                    .plan();
                return Some(plan);
            }
        }
    }

    // Direct workplace open contradiction ("The inn is shut." while listener is at work inside it).
    if let Some(c) = reading.utt.content.as_ref() {
        if c.pred == Concept::Be && c.quality == Some(Quality::Shut) && !c.neg {
            if let Arg::Thing { concept, .. } = c.agent {
                if let Some(wp) = crate::reply::workplace(g.sim.world(), &g.stands, listener) {
                    let working = g
                        .sim
                        .bodies()
                        .get(listener.index())
                        .is_some_and(|b| b.activity == Activity::Work);
                    let same_kind = g
                        .sim
                        .world()
                        .places
                        .get(wp.index())
                        .is_some_and(|pl| crate::concepts::mcl_of_place_kind(pl.kind) == concept.mcl());
                    if working && same_kind {
                        return Some(
                            Say::new(Act::Assert, Concept::Be)
                                .agent(Np::The(concept))
                                .quality(Quality::Shut)
                                .no()
                                .register(crate::reply::direct(reg))
                                .plan(),
                        );
                    }
                }
            }
        }
    }

    // (a) Contradicted belief held in `g.soc.minds` with confidence >= 60%.
    let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, listener);
    let trust = g.soc.minds.relation(listener, speaker).trust;
    let h = crate::hear::Hearing {
        listener,
        speaker,
        trust,
        now,
        known: &known,
        places: &g.sim.world().places,
        likely: None,
    };
    let incoming = crate::hear::normalise_with(reading, &h, wide, listening)
        .ok()
        .map(|heard| heard.held.claim)
        .or_else(|| wide.then(|| wide_incoming_claim(reading, listener, speaker, &known)).flatten())?;
    let held = g.soc.minds.contradicting_held(listener, &incoming)?;
    if held.confidence < Unit::from_percent(60) {
        return None;
    }
    Some(plan_for_contrary_held(held, listener, speaker, g, reg))
}

#[cfg(test)]
mod tests;
