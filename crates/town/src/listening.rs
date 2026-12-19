//! Dynamic per-member listening level (0 to 100) and aloud doubt on contrary beliefs (stage 9, 9S5).

use crate::memory::{Ev, Kind as MemoryKind, Memory};
use crate::speech::Ground;
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use lingua::english::say::{Np, Say};
use lingua::english::{
    Act, Arg, Concept, Engine, LanguageContext, LanguageEngine, Quality, Reading, Register, SpeechPlan,
};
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
/// - Multiply by fatigue over `streak`: for `streak > 1`, apply `* (100 - ((streak - 1).min(8) * 6)) / 100`.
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
    let busy = t
        .g
        .sim
        .bodies()
        .get(t.listener.index())
        .is_some_and(|b| b.activity == Activity::Work)
        || crate::reply::pledged(t.listener, t.g);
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
        let drop = ((t.streak - 1).min(8) * 6) as i32;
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
    let (m, _) = lingua::english::speech::heard(reading);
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
    let (m, lost) = lingua::english::speech::heard(reading);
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
        if let Some(p) = lingua::english::speech::plan_of_message(&canon, reg) {
            let text = Engine.realize(&p, &LanguageContext::everything()).text;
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
mod tests {
    use super::*;
    use crate::features::Organic;
    use crate::handle::Stand;
    use crate::living::{seller_of, Living};
    use crate::project::Projects;
    use crate::speech::{resident_stands, Utter, Volume};
    use crate::{Board, Ctx, Life};
    use know::Held;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Bio, Character, Params, PlaceKind, Pos, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament {
                openness: h,
                discipline: h,
                sociability: h,
                warmth: h,
                neuroticism: h,
            },
        }
    }

    fn read_line(text: &str) -> Reading {
        Engine
            .analyze(text, &LanguageContext::everything())
            .readings
            .into_iter()
            .next()
            .expect("a reading")
    }

    fn mcl_of(text: &str) -> Message {
        lingua::english::speech::heard(&read_line(text)).0
    }

    #[test]
    fn stakes_compete_and_emotion_is_capped() {
        let bread = mcl_of("Do you have bread?");
        let stakes = |unfinished, emotional| Stakes {
            unfinished,
            emotional,
        };
        assert_eq!(attention_bonus(&bread, 8, stakes(false, 0), 0, false, 0), 8);
        let repeated = Message::parse(concat!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | ",
            "n0 Op And n1 n4 | n1 Ev Have agent:n2 theme:n3 | ",
            "n2 En speaker | n3 En D Bread x1 | n4 Ev Have agent:n5 theme:n6 | ",
            "n5 En addressee | n6 En D Bread x2"
        )).unwrap();
        repeated.validate().unwrap();
        assert_eq!(attention_bonus(&repeated, 0, stakes(false, 0), 100, false, 0), 8);
        assert_eq!(attention_bonus(&bread, 8, stakes(true, 4), 0, false, 0), 12);
        assert_eq!(
            attention_bonus(&bread, 8, stakes(true, 255), 0, false, 0),
            14
        );
    }

    #[test]
    fn a_matching_need_does_not_compete_with_its_own_topic() {
        let bread = mcl_of("Do you have bread?");
        let bed = mcl_of("Do you have a bed?");
        let wolf = mcl_of("Did you see a wolf?");
        let stakes = Stakes {
            unfinished: true,
            emotional: 0,
        };
        assert_eq!(attention_bonus(&bread, 0, stakes, 100, false, 0), 12);
        assert_eq!(attention_bonus(&bed, 0, stakes, 0, true, 0), 12);
        assert_eq!(attention_bonus(&wolf, 0, stakes, 0, false, 100), 12);
        assert_eq!(attention_bonus(&bed, 8, stakes, 100, true, 100), 8);
        assert_eq!(
            attention_bonus(&bread, 0, Stakes::default(), 100, true, 100),
            8
        );
    }

    #[test]
    fn unrelated_pressure_diverts_only_the_strongest_contextual_cue() {
        let axe = mcl_of("Do you have an axe?");
        let stakes = Stakes {
            unfinished: true,
            emotional: 14,
        };
        assert_eq!(attention_bonus(&axe, 8, stakes, 100, true, 100), 6);
        assert_eq!(
            attention_bonus(&axe, 4, Stakes::default(), 100, true, 100),
            0
        );
        assert_eq!(
            attention_bonus(&axe, 0, Stakes::default(), 100, true, 100),
            0
        );
    }

    #[test]
    fn only_a_concrete_shared_topic_raises_attention() {
        let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
        let soc = Society::from_world(sim.world(), persona(), sim.now());
        let projects = Projects::new();
        let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: &[] };
        let listener = PersonId(0);
        let speaker = PersonId(16);
        let bread = mcl_of("Do you have bread?");
        let axe = mcl_of("Do you have an axe?");
        let focus = [legend::concept("Bread").unwrap()];
        let day = GameTime::DAY;
        let now = GameTime(day + 3600);
        let mut turn = ListenTurn { listener, speaker, prev: None, addressed: true, streak: 1,
            msg: Some(&bread), profile_reads: true, has_unknown: false, g: &g };
        let mut memory = Memory::new();
        let record = |other, item| crate::memory::trade(listener, other, true, item, 1, 2,
            crate::memory::When { day: 1, minute: 60 }, &crate::memory::Profile::plain()).unwrap();

        let base = compute(&turn);
        let strong_stakes = Stakes { unfinished: true, emotional: 255 };
        assert_eq!(selective(&turn, &focus, None, now, strong_stakes), (base + 14).min(100));
        let focused = in_context(&turn, &focus, None, now);
        assert!(focused > base && focused <= base + 8);
        memory.note(listener, record(PersonId(17), "Bread"));
        memory.note(listener, record(speaker, "Axe"));
        assert_eq!(in_context(&turn, &[], Some(&memory), now), base);
        memory.note(listener, record(speaker, "Bread"));
        assert_eq!(in_context(&turn, &[], Some(&memory), now), focused);
        assert_eq!(in_context(&turn, &focus, Some(&memory), now), focused);
        let faded = in_context(&turn, &[], Some(&memory), GameTime(now.0 + day / 2));
        assert!(base < faded && faded < focused);
        assert_eq!(in_context(&turn, &[], Some(&memory), GameTime(now.0 + day)), base);

        turn.prev = Some(base);
        turn.streak = 8;
        let tired = compute(&turn);
        let tired_focused = in_context(&turn, &focus, Some(&memory), now);
        assert!(tired < tired_focused && tired_focused - tired < focused - base);

        turn.has_unknown = true;
        assert_eq!(in_context(&turn, &focus, Some(&memory), now), compute(&turn));
        turn.has_unknown = false;
        turn.profile_reads = false;
        assert_eq!(in_context(&turn, &focus, Some(&memory), now), compute(&turn));
        turn.profile_reads = true;
        turn.msg = Some(&axe);
        assert_eq!(in_context(&turn, &focus, None, now), compute(&turn));

        let generic = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Thing").unwrap();
        turn.msg = Some(&generic);
        assert_eq!(in_context(&turn, &[legend::concept("Thing").unwrap()], Some(&memory), now), compute(&turn));
        let stakes = Stakes {
            unfinished: true,
            emotional: 14,
        };
        turn.msg = Some(&bread);
        turn.has_unknown = true;
        assert_eq!(
            selective(&turn, &focus, Some(&memory), now, stakes),
            compute(&turn)
        );
        turn.has_unknown = false;
        turn.speaker = listener;
        assert_eq!(
            selective(&turn, &focus, Some(&memory), now, stakes),
            compute(&turn)
        );
        turn.speaker = speaker;
        let mut invalid = bread.clone();
        invalid
            .nodes
            .resize(mcl::MAX_NODES + 1, Node::En(Ent::Unknown));
        turn.msg = Some(&invalid);
        assert_eq!(
            selective(&turn, &focus, Some(&memory), now, stakes),
            compute(&turn)
        );
        turn.msg = None;
        assert_eq!(selective(&turn, &focus, Some(&memory), now, stakes), compute(&turn));
    }

    #[test]
    fn listening_falls_with_fatigue_hunger_and_uninteresting_topics_and_rises_with_trade_interest() {
        let mut world = genesis::generate(&Params {
            seed: 1,
            size: 44,
            people: 16,
            ..Params::default()
        });
        let workshop = world
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::Workshop)
            .expect("workshop")
            .id;
        let smith = PersonId(0);
        let speaker = PersonId(16);
        if let Some(b) = world.bios.get_mut(0) {
            *b = Bio::default();
        }
        world.people[0].character = Character::MID;
        world.people[0].trade = "smith".to_string();
        world.people[0].work = workshop;

        let mut sim = Sim::new(world);
        let hours_until_noon = (12 + 24 - sim.now().hour()) % 24;
        sim.advance(hours_until_noon * 3600);
        let soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut living = Living::seed(sim.world(), 1);
        living.set_hunger(smith, 0);
        let projects = Projects::new();
        let stands = resident_stands(&sim);

        let boring_msg = mcl_of("Do you have a letter?");
        let trade_msg = mcl_of("Do you sell axes?");

        let g_fed = Ground {
            sim: &sim,
            soc: &soc,
            living: Some(&living),
            projects: &projects,
            stands: stands.clone(),
            quote: None, requests: &[],
        };

        let open_boring = compute(&ListenTurn {
            listener: smith,
            speaker,
            prev: None,
            addressed: true,
            streak: 1,
            msg: Some(&boring_msg),
            profile_reads: true,
            has_unknown: false,
            g: &g_fed,
        });
        let open_trade = compute(&ListenTurn {
            listener: smith,
            speaker,
            prev: None,
            addressed: true,
            streak: 1,
            msg: Some(&trade_msg),
            profile_reads: true,
            has_unknown: false,
            g: &g_fed,
        });
        assert!(
            open_trade >= open_boring + 15,
            "trade topic ({open_trade}) must exceed uninteresting topic ({open_boring})"
        );

        // Fatigue over a long streak lowers listening monotonically.
        let mut cur = open_boring;
        for streak in 2..=7 {
            let next = compute(&ListenTurn {
                listener: smith,
                speaker,
                prev: Some(cur),
                addressed: true,
                streak,
                msg: Some(&boring_msg),
                profile_reads: true,
                has_unknown: false,
                g: &g_fed,
            });
            assert!(next <= cur, "streak {streak}: {next} > {cur}");
            cur = next;
        }
        assert!(cur + 12 <= open_boring, "fatigue must lower listening: {open_boring} -> {cur}");

        // Hunger >= 70 lowers listening sharply on non-food talk.
        living.set_hunger(smith, 85);
        let g_hungry = Ground {
            sim: &sim,
            soc: &soc,
            living: Some(&living),
            projects: &projects,
            stands,
            quote: None, requests: &[],
        };
        let hungry_boring = compute(&ListenTurn {
            listener: smith,
            speaker,
            prev: None,
            addressed: true,
            streak: 1,
            msg: Some(&boring_msg),
            profile_reads: true,
            has_unknown: false,
            g: &g_hungry,
        });
        assert!(
            hungry_boring + 15 <= open_boring,
            "hunger ({hungry_boring}) must drop below fed ({open_boring})"
        );
    }

    #[test]
    fn attentive_host_doubts_you_have_no_bread_when_holding_loaves() {
        let world = genesis::generate(&Params {
            seed: 1,
            size: 44,
            people: 16,
            ..Params::default()
        });
        let mut board = Board::on_square(&world);
        let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::Tavern)
            .expect("inn")
            .id;
        let host = seller_of(&world, &jobs, inn).expect("host");
        let player = PersonId(world.people.len() as u32);

        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        life.set_organic(Organic::all());

        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        // Boost liking/familiarity so the host is attentive (listening >= 60).
        soc.minds.adjust(host, player, 60, 40, 20);

        let at = resident_stands(&sim)[host.index()];
        life.set_visitors(
            vec![Stand {
                who: player,
                place: at.place,
                tile: Pos::new(at.tile.x + 1, at.tile.y),
            }],
            50,
        );

        let id = life.next_line_id();
        let from = life.chat().visitors()[0];
        let u = Utter {
            id,
            speaker: player,
            from,
            text: "You have no bread.".to_string(),
            volume: Volume::Say,
            to: Some(host),
        };
        {
            let mut cx = Ctx {
                sim: &mut sim,
                soc: &mut soc,
                board: &mut board,
            };
            life.say(u, &mut cx);
        }
        let mut replies = Vec::new();
        for _ in 0..15 {
            sim.advance(1);
            let mut cx = Ctx {
                sim: &mut sim,
                soc: &mut soc,
                board: &mut board,
            };
            life.tick(&mut cx);
            replies.extend(
                life.take_speech()
                    .into_iter()
                    .filter(|s| s.0.utter.to == Some(player))
                    .map(|s| s.0.utter.text),
            );
        }
        assert!(!replies.is_empty(), "expected an aloud doubt reply");
        let text = &replies[0];
        assert_ne!(text, "I see.", "attentive host must doubt false stock denial: {text}");
        assert!(
            text.to_lowercase().contains("loaf") || text.to_lowercase().contains("loaves") || text.to_lowercase().contains("bread"),
            "doubt reply should mention bread/loaves: {text}"
        );

        // Also check (a) contradicted Held belief in `soc.minds`.
        let other_a = PersonId((host.0 + 1) % sim.world().people.len() as u32);
        let other_b = PersonId((host.0 + 2) % sim.world().people.len() as u32);
        soc.minds.adjust(host, other_a, 60, 0, 0);
        soc.minds.adjust(host, other_b, 60, 0, 0);
        let first_a = sim.world().people[other_a.index()]
            .name
            .split_whitespace()
            .next()
            .unwrap()
            .to_string();
        let first_b = sim.world().people[other_b.index()]
            .name
            .split_whitespace()
            .next()
            .unwrap()
            .to_string();
        let pos_claim = know::claim::build::deed(
            "Give",
            other_a,
            lingua::mcl::gist::Who::Person(other_b),
            lingua::mcl::gist::Stuff::Item(0),
            inn,
            sim.now().day() as u32,
        );
        soc.minds.learn_held(
            host,
            Held::own(pos_claim, Evidence::Witnessed, Unit::from_percent(90), sim.now()),
        );
        let g = Ground {
            sim: &sim,
            soc: &soc,
            living: life.living(),
            projects: life.projects(),
            stands: resident_stands(&sim),
            quote: None, requests: &[],
        };
        let neg_reading = read_line(&format!("{first_a} does not give {first_b} the bread today."));
        let plan = doubt_reply(host, player, &neg_reading, 75, true, &g, sim.now(), Register::Plain)
            .expect("witnessed belief contradicts incoming denial");
        let realized = Engine.realize(&plan, &LanguageContext::everything()).text;
        assert!(!realized.trim().is_empty() && realized != "I see.", "{realized}");
    }
}
