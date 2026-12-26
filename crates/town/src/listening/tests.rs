use crate::test_tongue::tongue;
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
use world::{Bio, Character, Params, PlaceKind, Sheet, Skill, Temperament};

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
    crate::test_tongue::tongue()
        .analyze(text, &LanguageContext::everything())
        .readings
        .into_iter()
        .next()
        .expect("a reading")
}

fn mcl_of(text: &str) -> Message {
    tongue().heard(&read_line(text)).0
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
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: &[] };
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
        needs: None,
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
    assert!(cur + 6 <= open_boring, "fatigue must lower listening: {open_boring} -> {cur}");

    // Hunger >= 70 lowers listening sharply on non-food talk.
    living.set_hunger(smith, 85);
    let g_hungry = Ground {
        sim: &sim,
        soc: &soc,
        needs: None,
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

mod slow {
    use super::*;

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
            if sim.bodies()[host.index()].inside() == Some(inn) {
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
                ..at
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
            needs: life.needs.as_ref(),
            living: life.living(),
            projects: life.projects(),
            stands: resident_stands(&sim),
            quote: None, requests: &[],
        };
        let neg_reading = read_line(&format!("{first_a} does not give {first_b} the bread today."));
        let plan = doubt_reply(host, player, &neg_reading, 75, true, &g, sim.now(), Register::Plain)
            .expect("witnessed belief contradicts incoming denial");
        let realized = crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text;
        assert!(!realized.trim().is_empty() && realized != "I see.", "{realized}");
    }
}
