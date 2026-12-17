//! Dynamic per-member listening level (0 to 100) and aloud doubt on contrary beliefs (stage 9, 9S5).

use crate::speech::Ground;
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use lingua::english::say::{Np, Say};
use lingua::english::{
    Act, Arg, Concept, Engine, LanguageContext, LanguageEngine, Quality, Reading, Register, SpeechPlan,
};
use lingua::mcl::legend;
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
    target = target.clamp(0, 100);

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

fn plan_for_contrary_held(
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
            quote: None,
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
            quote: None,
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
            quote: None,
        };
        let neg_reading = read_line(&format!("{first_a} does not give {first_b} the bread today."));
        let plan = doubt_reply(host, player, &neg_reading, 75, true, &g, sim.now(), Register::Plain)
            .expect("witnessed belief contradicts incoming denial");
        let realized = Engine.realize(&plan, &LanguageContext::everything()).text;
        assert!(!realized.trim().is_empty() && realized != "I see.", "{realized}");
    }
}
