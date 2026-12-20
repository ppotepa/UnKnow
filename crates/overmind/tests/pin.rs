//! Pins the present behaviour of `overmind` before it moves onto MCL (lingua.md
//! 13.2, step 3S2p). The golden texts (`golden/overmind-pin-*.txt`) are what
//! `overmind` did on `main` when they were recorded; a step that moves one is
//! wrong. Nothing here reads the clock, a file (but the golden files) or the
//! network, and nothing is floating point: every draw is the game's own
//! `kernel::draw_below`, under a tag of this file.
//!
//! Six texts: the scenario of 6 personas over 40 days (one per seed, 3 seeds);
//! the matrix of every act against every kind of topic; the worlds of
//! `genesis` (`Society::from_world`, `past`, `web`) and exchanges on them; the
//! edge of earshot; the group functions; and the small ones (`Town`, `thanks`,
//! `strike`, `alone`).
mod support;
use support::*;

/// The speaker's own record carries the earshot its reading counted (3S9): every record of
/// the scenarios of seeds 1 to 3 (40 calls each) decodes and replays.
#[test]
fn every_record_of_the_scenarios_replays() {
    for seed in SEEDS {
        let mut soc = society(seed, PEOPLE);
        soc.minds.adjust(p(0), p(1), 30, 40, 30);
        soc.minds.adjust(p(1), p(0), 30, 20, 10);
        soc.minds.adjust(p(2), p(3), 20, -40, -30);
        REFUSED.with(|r| r.set(0));
        drive(&mut soc, seed, PEOPLE, DAYS, &mut String::new());
        assert_eq!(REFUSED.with(|r| r.get()), 0, "seed {seed}: records the replay refused");
    }
}

#[test]
fn the_scenario_of_the_first_seed() {
    scenario(SEEDS[0]);
}

#[test]
fn the_scenario_of_the_second_seed() {
    scenario(SEEDS[1]);
}

#[test]
fn the_scenario_of_the_third_seed() {
    scenario(SEEDS[2]);
}

/// Every act against every kind of topic, with the outcome and the tone turning, decided, applied and reacted to.
#[test]
fn every_act_against_every_topic() {
    let mut out = String::new();
    let seed = 7;
    let now = GameTime(12 * GameTime::DAY + 12 * GameTime::HOUR);
    let (a, v) = (p(2), Who::Person(p(3)));
    let held = deed("Steal", a, v, Stuff::Coins(5), PlaceId(2), 11);
    let fresh = deed("Attack", p(4), Who::Person(p(5)), Stuff::None, PlaceId(1), 12);
    let mut base = society(seed, PEOPLE);
    base.minds.learn_held(p(1), seen(&held, now));
    base.minds.learn_held(p(1), told_belief(&fresh, p(4), now, 60));
    base.minds.learn_held(p(0), told_belief(&held, p(2), now, 55));
    base.minds.adjust(p(1), p(0), 20, 25, 15);
    base.town.add_claim(&held, 40);
    base.town.add_claim(&fresh, 15);
    let mut i = 0u32;
    for act in Act::ALL {
        for variant in 0..9u32 {
            let mut body = String::new();
            let outcome = OUTCOMES[(i % 4) as usize];
            let tone = TONES[((i / 4) % 4) as usize];
            let topic = topic_of(variant, held.clone(), fresh.clone(), p(5));
            let mv = Move { actor: p(0), target: p(1), act, tone, topic: topic.clone() };
            let weight = Weight { power: 10 + (i % 7) as u16, resistance: 5 };
            let mut soc = base.clone();
            let mut tension = vec![Tension::ZERO; PEOPLE as usize];
            let deal = (act == Act::Offer).then_some(Deal { seller: p(0), buyer: p(1), item: Item::Bread, count: 1, coins: 3 });
            let near = [(p(4), 2u32)];
            let m = moment(now, seed, 2, Tension::ZERO, &mut tension, &near, deal);
            m.tension[1] = Tension { anxiety: Unit::from_percent((i % 5 * 10) as u8), irritability: Unit::from_percent((i % 3 * 15) as u8), suspicion: Unit::from_percent((i % 7 * 8) as u8) };
            let s = soc.situation(p(1), mv.clone(), read(&mv, variant == 4, 0), weight, outcome, &m);
            let mut rules = Rules;
            let ops = Policy::decide(&mut rules, &s);
            recorded(&mut body, &s, &ops, RecordPhase::Decide);
            let done = {
                let mut book = soc.book(m.tension);
                apply(&ops, &s, &mut book, now)
            };
            for d in &done {
                line(&mut body, format!("  done {}", done_text(d)));
            }
            let reply = reply_of(&done);
            let mut own = soc.situation(p(0), mv.clone(), read(&mv, variant == 4, 0), weight, outcome, &m);
            own.overheard = false;
            let react = Policy::react(&mut rules, &own, reply);
            recorded(&mut body, &own, &react, RecordPhase::React(reply));
            let done_own = {
                let mut book = soc.book(m.tension);
                apply(&react, &own, &mut book, now)
            };
            for d in &done_own {
                line(&mut body, format!("  own {}", done_text(d)));
            }
            line(&mut body, format!("  hash society {:016x} town {:016x}", soc.hash(), soc.town.hash()));
            let tail = format!("society {:016x} town {:016x}", soc.hash(), soc.town.hash());
            flush(&mut out, &format!("act {} variant {variant} outcome {outcome:?} tone {tone:?}", act.name()), &body, i < 9, &tail);
            i += 1;
        }
    }
    tally(&mut out);
    check("overmind-pin-matrix", &out);
}

/// The worlds of `genesis`: what `from_world` made, the deeds of `past`, and exchanges on it.
#[test]
fn the_societies_of_generated_worlds() {
    let mut out = String::new();
    for seed in SEEDS {
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let now = GameTime(40 * GameTime::DAY + 12 * GameTime::HOUR);
        let player = persona(seed, 99);
        let mut soc = Society::from_world(&world, player, now);
        let n = soc.people.len() as u32;
        line(&mut out, format!("world seed {seed} people {n} world {:016x}", world.hash()));
        line(&mut out, format!("from_world society {:016x} minds {:016x} town {:016x} rumours {}", soc.hash(), soc.minds.hash(), soc.town.hash(), soc.town.rumours().len()));
        for i in 0..n {
            line(&mut out, format!("  person {i} holds {} coins {} health {} trade {}", soc.minds.held_of(p(i)).len(), soc.goods[i as usize].coins, soc.health[i as usize], soc.trades.get(i as usize).map_or("-", |t| t.as_str())));
        }
        for r in soc.town.rumours() {
            line(&mut out, format!("  rumour {} {}", r.strength, r.claim.spell_view()));
        }
        let roots: Vec<Roots> = world.people.iter().map(|q| Roots { home: q.home, work: q.work }).collect();
        let mut minds = know::Minds::new(roots.len());
        for d in past(&roots, &mut minds, seed, now) {
            line(&mut out, format!("  past {} at {},{}", know::claim::Claim::of(d.claim()).spell_view(), d.at.x, d.at.y));
        }
        line(&mut out, format!("past minds {:016x}", minds.hash()));
        for i in 0..n.min(8) {
            for j in 0..n.min(8) {
                if i != j {
                    let (r, met) = soc.standing(p(i), p(j));
                    line(&mut out, format!("  standing {i}>{j} {}/{}/{} met {met} view {}", r.familiarity, r.liking, r.trust, soc.town.view(p(j))));
                }
            }
        }
        drive(&mut soc, seed, n, 24, &mut out);
    }
    check("overmind-pin-world", &out);
}

/// Overheard moves at the edge of earshot, and the reach of a voice.
#[test]
fn moves_overheard_at_the_edge_of_earshot() {
    let mut out = String::new();
    for senses in [2u8, 5, 9] {
        for steps in 0..=11u32 {
            let reaches: String = (0..4u64).map(|salt| if hears(5, p(3), steps, senses, salt) { 'y' } else { 'n' }).collect();
            line(&mut out, format!("hears senses {senses} steps {steps} {reaches}"));
        }
    }
    let now = GameTime(9 * GameTime::DAY + 12 * GameTime::HOUR);
    let (a, v) = (p(0), Who::Person(p(1)));
    let whole = deed("Steal", a, v, Stuff::Coins(6), PlaceId(2), 8);
    let mut soc = society(3, PEOPLE);
    soc.minds.learn_held(p(0), seen(&whole, now));
    for steps in 0..=10u32 {
        for senses_of in [p(2), p(3)] {
            let caught = group_catch_claim(&soc, &whole, senses_of, steps, now, 5, steps as u64);
            line(&mut out, format!("group_catch who {} steps {steps} {}", senses_of.0, spell(caught.as_ref())));
        }
    }
    let near = [(p(2), 1u32), (p(3), 3), (p(4), 6), (p(5), 9)];
    for seed in SEEDS {
        for round in 0..10u32 {
            let mut soc = society(seed, PEOPLE);
            soc.minds.learn_held(p(0), seen(&whole, now));
            let mut tension = vec![Tension::ZERO; PEOPLE as usize];
            let mut talk = Talk::new();
            let mv = Move { actor: p(0), target: p(1), act: if round % 2 == 0 { Act::Tell } else { Act::Gossip }, tone: Tone::Plain, topic: Some(whole.clone()) };
            let mut m = moment(GameTime(now.0 + u64::from(round) * 17), seed * 100 + u64::from(round), 2, Tension::ZERO, &mut tension, &near, None);
            let mut body = String::new();
            match soc.exchange(&mut Rules, &mut talk, mv, &mut m) {
                Some(ex) => {
                    for (who, _) in &ex.heard {
                        let heard = ex.log.iter().find(|(s, _)| s.me == *who && s.overheard).and_then(|(s, _)| s.heard.clone());
                        line(&mut body, format!("  overheard by {} {}", who.0, spell(heard.as_ref())));
                    }
                    describe(&mut body, &ex, &soc);
                }
                None => line(&mut body, "  none".to_string()),
            }
            let tail = format!("society {:016x} town {:016x}", soc.hash(), soc.town.hash());
            flush(&mut out, &format!("edge seed {seed} round {round}"), &body, round == 0, &tail);
        }
    }
    tally(&mut out);
    check("overmind-pin-edge", &out);
}

#[test]
fn the_group_functions() {
    let mut out = String::new();
    let half = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: half, discipline: half, sociability: half, warmth: half, neuroticism: half } };
    let day = 4;
    let claim = |actor: Who, thing: Stuff| deed("Steal", p(0), actor, thing, PlaceId(2), day);
    let now = GameTime(day as u64 * GameTime::DAY);
    let account = AccountId(11);
    let original = claim(Who::Person(p(2)), Stuff::Coins(8));
    let vague = claim(Who::Someone, Stuff::None);
    let blurred = claim(Who::Person(p(2)), Stuff::None);
    let rival = claim(Who::Person(p(3)), Stuff::Coins(8));

    let mut soc = Society::new(vec![persona; 4]);
    soc.minds.absorb_account_held(p(0), seen(&original, now), account, SourceId(7));
    soc.minds.learn_held(p(1), seen(&rival, now));
    for (label, from, to, orig, heard) in [
        ("held with account", p(0), p(1), &original, &original),
        ("same again", p(0), p(1), &original, &original),
        ("blurred", p(0), p(2), &original, &blurred),
        ("not held", p(2), p(1), &original, &original),
        ("to self", p(0), p(0), &original, &original),
        ("out of range", p(0), p(9), &original, &original),
        ("does not fit", p(0), p(3), &original, &rival),
    ] {
        let r = group_hear_claim(&mut soc, from, to, orig, heard, now);
        line(&mut out, format!("group_hear {label}: {}", r.as_ref().map_or_else(|| "none".to_string(), told_text)));
        line(&mut out, format!("  minds {:016x} account of 1 {:?} of 2 {:?}", soc.minds.hash(), soc.minds.account_of_claim(p(1), &original), soc.minds.account_of_claim(p(2), &original)));
    }
    // Corroboration: one witness repeated, then an independent one.
    let mut soc = Society::new(vec![persona; 4]);
    let account = AccountId(18);
    soc.minds.absorb_account_held(p(0), seen(&original, now), account, SourceId(20));
    soc.minds.absorb_account_held(p(3), seen(&original, now), account, SourceId(21));
    let confidence = |soc: &Society| soc.minds.held_account(p(2), &original, account).map(|b| b.confidence.0);
    for (label, from, to) in [("first to relay", p(0), p(1)), ("first to listener", p(0), p(2)), ("relay repeats", p(1), p(2)), ("other witness", p(3), p(2))] {
        let r = group_hear_claim(&mut soc, from, to, &original, &original, GameTime(now.0 + u64::from(from.0)));
        line(&mut out, format!("corroborate {label}: {} confidence {:?}", r.as_ref().map_or_else(|| "none".to_string(), told_text), confidence(&soc)));
    }
    // Correction, with an account and without.
    let mut soc = Society::new(vec![persona; 4]);
    let account = AccountId(12);
    soc.minds.absorb_account_held(p(1), seen(&original, now), account, SourceId(8));
    soc.minds.learn_held(p(2), seen(&original, now));
    soc.minds.learn_held(p(3), told_belief(&original, p(1), now, 70));
    let not_a_deed = feels(p(0), Feeling::from_code(1), p(1));
    let undated = know::claim::Claim::event("Steal").agent(Who::Person(p(0))).patient(Who::Someone);
    for (label, listener, report, acct) in [
        ("vague with account", p(1), &vague, Some(account)),
        ("vague without listener", p(2), &vague, Some(account)),
        ("vague without account", p(2), &vague, None),
        ("vague told only", p(3), &vague, None),
        ("rival", p(1), &rival, Some(account)),
        ("rival without account", p(2), &rival, None),
        ("same", p(1), &original, Some(account)),
        ("negated", p(1), &vague.not(), Some(account)),
        ("not a deed", p(1), &not_a_deed, Some(account)),
        ("undated without account", p(2), &undated, None),
        ("no such listener", p(9), &vague, Some(account)),
        ("other verb", p(1), &deed("Attack", p(0), Who::Someone, Stuff::None, PlaceId(2), day), Some(account)),
    ] {
        line(&mut out, format!("group_correction {label}: {}", spell(group_correction_claim(&soc, listener, report, acct).as_ref())));
    }
    check("overmind-pin-group", &out);
}

#[test]
fn the_town_the_hunt_the_thanks_and_what_is_done_alone() {
    let mut out = String::new();
    // Town: gather from minds, add, view.
    let now = GameTime(5 * GameTime::DAY);
    let mut soc = society(4, PEOPLE);
    let bad = deed("Attack", p(2), Who::Person(p(3)), Stuff::None, PlaceId(1), 3);
    let good = deed("Aid", p(2), Who::Person(p(4)), Stuff::None, PlaceId(1), 4);
    let private = deed("Steal", p(5), Who::Person(p(0)), Stuff::Coins(2), PlaceId(3), 4);
    for (who, f) in [(0, &bad), (1, &bad), (3, &bad), (1, &good), (4, &good), (5, &private)] {
        soc.minds.learn_held(p(who), seen(f, now));
    }
    let mut town = Town::gather(&soc.minds, PEOPLE as usize);
    line(&mut out, format!("gather rumours {} hash {:016x}", town.rumours().len(), town.hash()));
    for r in town.rumours() {
        line(&mut out, format!("  rumour {} {}", r.strength, r.claim.spell_view()));
    }
    for (label, f, by) in [("raise bad", &bad, 30i8), ("raise bad past the top", &bad, 100), ("lower good", &good, -20), ("lower good to nothing", &good, -100), ("add private", &private, 12), ("lower unknown", &deed("Insult", p(1), Who::Person(p(0)), Stuff::None, PlaceId(1), 1), -5), ("add new", &deed("Insult", p(1), Who::Person(p(0)), Stuff::None, PlaceId(1), 1), 25)] {
        let strength = town.add_claim(f, by);
        line(&mut out, format!("add {label} -> {strength} strength {} hash {:016x}", town.strength_of(f), town.hash()));
    }
    for i in 0..PEOPLE {
        line(&mut out, format!("view {i} {}", town.view(p(i))));
    }
    line(&mut out, format!("known_false bad {} private {}", soc.known_false_claim(&bad), soc.known_false_claim(&private)));
    let temper = |openness: u8| Temperament { openness: Unit::from_percent(openness), discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF };
    for (view, open) in [(-50i8, 0u8), (-20, 50), (0, 50), (30, 100), (50, 20)] {
        let r = impression(view, &temper(open));
        line(&mut out, format!("impression view {view} open {open} {}/{}/{}", r.familiarity, r.liking, r.trust));
    }

    // The hunt.
    for beast in [Beast::Boar, Beast::Squirrel] {
        for body in [1u8, 5, 10] {
            for (attack, guard) in [(0u8, 0u8), (3, 2), (6, 5)] {
                let mut tally = [0u32; 3];
                let mut wounds = Vec::new();
                for salt in 0..40u64 {
                    match strike(beast, body, attack, guard, 7, salt) {
                        Blow::Killed => tally[0] += 1,
                        Blow::Fled => tally[1] += 1,
                        Blow::Wounded(h) => {
                            tally[2] += 1;
                            wounds.push(h.to_string());
                        }
                    }
                }
                line(&mut out, format!("strike {} body {body} attack {attack} guard {guard} killed {} fled {} wounded {} [{}]", beast.name(), tally[0], tally[1], tally[2], wounds.join(",")));
            }
        }
    }
    for beast in [Beast::Boar, Beast::Squirrel] {
        for blow in [Blow::Killed, Blow::Fled, Blow::Wounded(9)] {
            let ops = blow.ops(p(0), beast);
            line(&mut out, format!("blow {blow:?} {}", beast.name()));
            op_lines(&mut out, "op", &ops);
        }
    }

    // Thanks.
    for to_me in [true, false] {
        line(&mut out, format!("thanks to_me {to_me}"));
        op_lines(&mut out, "op", &thanks_claim(p(1), p(2), &good, to_me));
    }

    // What a person decides alone.
    let mut soc = society(5, PEOPLE);
    soc.minds.learn_held(p(1), seen(&bad, now));
    let mut tension = vec![Tension { anxiety: Unit::from_percent(60), irritability: Unit::from_percent(30), suspicion: Unit::from_percent(20) }; PEOPLE as usize];
    let ops = [
        Op::Use { who: p(1), item: Item::Bread },
        Op::Use { who: p(1), item: Item::Knife },
        Op::Practise { who: p(1), skill: Skill::Speak },
        Op::Pay { from: p(1), to: p(2), n: 4 },
        Op::Pay { from: p(1), to: p(2), n: 4000 },
        Op::Give { from: p(1), to: p(2), item: Item::Bread, n: 1 },
        Op::Give { from: p(1), to: p(2), item: Item::Hide, n: 3 },
        Op::Take { who: p(1), item: Item::Meat, n: 4 },
        Op::Store { from: p(1), item: Item::Meat, n: 2, at: PlaceId(0) },
        Op::Wound { who: p(1), by: 12 },
        Op::believe(p(1), &bad.clone(), -15),
        Op::Relate { from: p(1), to: p(2), bond: Bond::Trust, by: 40 },
        Op::Tense { who: p(1), strand: Strand::Anxiety, by: -9 },
        Op::rumour(&bad.clone(), 8),
        Op::remember(p(1), &good.clone()),
        Op::tell(p(1), p(2), &bad.clone()),
        Op::tell(p(1), p(2), &private.clone()),
        Op::End,
    ];
    let near = [];
    let mut m = moment(now, 3, 1, Tension::ZERO, &mut tension, &near, None);
    let done = soc.alone(p(1), &ops, &mut m);
    for d in &done {
        line(&mut out, format!("alone {}", done_text(d)));
    }
    line(&mut out, format!("alone hash society {:016x} town {:016x} coins {} health {}", soc.hash(), soc.town.hash(), soc.goods[1].coins, soc.health[1]));
    check("overmind-pin-small", &out);
}
