//! Tests of the town's social life without a window.

use know::fx::Belief;
use know::fx::GistForms;
use crate::*;
use kernel::{PersonId, Unit};
use overmind::{Persona, Society};
use sim::Sim;
use world::social::deed;
use world::{beast, Params, Who, Sheet, Skill, Temperament, Stuff};
use crate::report::Act;

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// A small town with a wild, its people and their life, at 06:00.
fn town(seed: u64) -> (Sim, Society, Board, Life) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let life = Life::new(&sim, &mut soc);
    (sim, soc, board, life)
}

#[test]
fn private_group_turn_reaches_only_its_addressee() {
    use crate::conversation::GroupEvent;
    let (mut sim, mut soc, mut board, mut life) = town(1);
    let (speaker, target, bystander) = (PersonId(0), PersonId(1), PersonId(2));
    let place = life.place_of(speaker, &sim).unwrap();
    let now = sim.now();
    let claim = deed("Attack", speaker, Who::Person(target), Stuff::None, place, now.day() as u32);
    soc.minds.learn(speaker, Belief {
        claim, evidence: world::Evidence::Witnessed, confidence: Unit::ONE,
        teller: None, via: None, acquired: now, hops: 0, worn: 0,
    });
    life.enable_group_conversations();
    let inside = sim.bodies()[speaker.index()].inside.is_some();
    let id = life.start_group(place, inside, speaker, target, now, Cause::Snap).unwrap();
    assert!(life.join_group(id, bystander, Cause::None));
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    assert!(life.group_turn(id, ::talk::Move {
        actor: speaker, target, act: ::talk::Act::Tell, tone: ::talk::Tone::Plain, topic: Some(know::claim::Claim::from_gist(&claim)),
    }, true, &mut cx));
    let reports = life.take();
    let heard: Vec<_> = reports.iter().filter_map(|report| match report.what {
        What::Group(GroupEvent::Hear { who, .. }) => Some(who),
        _ => None,
    }).collect();
    assert_eq!(heard, [target]);
    assert!(cx.soc.minds.holds(target, &claim).is_some());
    assert!(cx.soc.minds.holds(bystander, &claim).is_none());
    let player = PersonId(cx.sim.bodies().len() as u32);
    assert!(life.join_group(id, player, Cause::None));
    let remote = ::talk::Move {
        actor: speaker, target: player, act: ::talk::Act::Tell, tone: ::talk::Tone::Plain, topic: Some(know::claim::Claim::from_gist(&claim)),
    };
    assert!(!life.group_turn(id, remote.clone(), true, &mut cx));
    life.set_group_player_earshot(vec![(speaker, 2)]);
    assert!(life.group_turn(id, remote, true, &mut cx));
    assert!(cx.soc.minds.holds(player, &claim).is_some());
}

#[test]
fn private_group_turn_is_overheard_by_a_member_with_overhear_on() {
    use crate::conversation::GroupEvent;
    let (mut sim, mut soc, mut board, mut life) = town(1);
    life.set_organic(crate::features::Organic { overhear: true, ..Default::default() });
    let (speaker, target, bystander) = (PersonId(0), PersonId(1), PersonId(2));
    let place = life.place_of(speaker, &sim).unwrap();
    let now = sim.now();
    let claim = deed("Attack", speaker, Who::Person(target), Stuff::None, place, now.day() as u32);
    soc.minds.learn(speaker, Belief {
        claim, evidence: world::Evidence::Witnessed, confidence: Unit::ONE,
        teller: None, via: None, acquired: now, hops: 0, worn: 0,
    });
    life.enable_group_conversations();
    let inside = sim.bodies()[speaker.index()].inside.is_some();
    let id = life.start_group(place, inside, speaker, target, now, Cause::Snap).unwrap();
    assert!(life.join_group(id, bystander, Cause::None));
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    assert!(life.group_turn(id, ::talk::Move {
        actor: speaker, target, act: ::talk::Act::Tell, tone: ::talk::Tone::Plain, topic: Some(know::claim::Claim::from_gist(&claim)),
    }, true, &mut cx));
    let reports = life.take();
    let heard: Vec<_> = reports.iter().filter_map(|report| match report.what {
        What::Group(GroupEvent::Hear { who, .. }) => Some(who),
        _ => None,
    }).collect();
    // The telling is still told to its addressee alone ...
    assert_eq!(heard, [target]);
    let told = cx.soc.minds.holds(target, &claim).expect("the addressee holds it");
    // ... and the member who stood by overheard it, with loss and less confidence.
    let over = cx.soc.minds.holds(bystander, &claim).expect("a group member overhears the telling");
    assert!(over.confidence.0 < told.confidence.0, "{:?} < {:?}", over.confidence, told.confidence);
    assert_eq!(over.evidence, world::Evidence::Hearsay);
    assert_eq!(over.teller, Some(speaker));
    let e = life.chat().overheard.entries().last().copied().expect("logged");
    assert_eq!((e.listener, e.speaker), (bystander, speaker));
}

#[test]
fn a_third_resident_can_correct_a_group_report_without_the_player() {
    group_witness_case(false);
    group_witness_case(true);
}

fn group_witness_case(witness_leaves: bool) {
    use crate::conversation::GroupEvent;
    let (mut sim, mut soc, mut board, mut life) = town(1);
    let (speaker, target, witness) = (PersonId(0), PersonId(1), PersonId(2));
    let place = PlaceId(0);
    let now = sim.now();
    let precise = deed("Kill", speaker, Who::Beast(0), Stuff::None, place, now.day() as u32);
    let vague = precise.patient(Who::SomeBeast);
    let eyewitness = |claim| Belief {
        claim, evidence: world::Evidence::Witnessed, confidence: Unit::ONE,
        teller: None, via: None, acquired: now, hops: 0, worn: 0,
    };
    soc.minds.learn(speaker, eyewitness(vague));
    soc.minds.learn(witness, eyewitness(precise));
    life.enable_group_conversations();
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    assert!(life.begin_public_telling(speaker, target, &Claim::from_gist(&vague), Cause::Snap, &mut cx));
    assert!(life.group_pending(0));
    assert!(cx.soc.minds.holds(speaker, &precise).is_none());
    // The listener's departure should not cancel a response between residents.
    let player = PersonId(cx.sim.bodies().len() as u32);
    assert!(life.join_group(0, player, Cause::None));
    assert!(life.leave_group(0, player, Cause::None));
    if witness_leaves {
        assert!(life.leave_group(0, witness, Cause::None));
    }
    // Let the response be due without changing the fixture's positions.
    life.conversations.active[0].next_turn = now;
    life.tick_groups(&mut cx);
    let reports = life.take();
    assert_eq!(reports.iter().any(|r| matches!(r.what, What::Group(GroupEvent::Turn {
        ordinal: 2, speaker: who, target: addressed, ..
    }) if who == witness && addressed == speaker)), !witness_leaves);
    assert_eq!(cx.soc.minds.holds(speaker, &precise).is_some(), !witness_leaves);
}

#[test]
fn signed_evidence_reopens_only_the_route_it_explains() {
    for other in [true, false] {
        let (mut sim, mut soc, mut board, mut life) = town(1);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let worker = cx.sim.world().people.iter().find(|p| p.work != p.home && cx.soc.goods[p.id.index()].count(world::items::Item::Bread) > 0).unwrap().id;
        let witness = PersonId((worker.0 + 1) % 16);
        let case = life.open_dispute(worker, witness, PersonId(16), Cause::Snap, &mut cx).unwrap();
        let notice = |board: &Board| board.notes.iter().any(|n| n.source == Source::Hands(case.work, worker));
        assert!(notice(cx.board));
        assert!(cx.sim.avoids(worker, case.work));
        assert!(!case.read(&mut life, true, Cause::Snap, &mut cx));
        if other {
            let frame = deed("Attack", PersonId(12), Who::Person(worker), Stuff::None, case.work, 60);
            cx.soc.minds.learn(worker, Belief { claim: frame, evidence: world::Evidence::Witnessed, confidence: Unit::ONE, hops: 0, worn: 0, teller: None, via: None, acquired: cx.sim.now() });
            life.stay_away(worker, case.work, 63, 1, frame, &mut cx);
        }
        let stock = cx.sim.stores();
        assert!(case.read(&mut life, false, Cause::Snap, &mut cx));
        assert!(cx.sim.avoids(worker, case.work));
        assert!(case.read(&mut life, true, Cause::Snap, &mut cx));
        assert_eq!(case.persuaded(cx.sim, &cx.soc.minds), !other);
        assert_eq!(notice(cx.board), other);
        assert_eq!(cx.sim.stores(), stock);
        assert!(case.read(&mut life, true, Cause::Snap, &mut cx));
        assert_eq!(life.take().iter().filter(|r| matches!(r.what, What::Act(Act::Review { .. }))).count(), 1);
    }
}

#[test]
fn a_blurred_animal_is_neither_a_murder_nor_a_specific_bounty() {
    use world::About;
    for victim in [Who::Beast(beast::BOAR), Who::SomeBeast, Who::Unspecified, Who::Unknown, Who::Someone, Who::Person(PersonId(4))] {
        let kill = deed("Kill", PersonId(3), victim, Stuff::None, PlaceId(2), 60);
        let human = matches!(victim, Who::Person(_) | Who::Someone);
        assert_eq!(threat_claim(&Claim::from_gist(&kill)) == 100, human);
        assert_eq!(kill.wrong(), human);
        assert_eq!(kill.is_hunt(), matches!(victim, Who::Beast(_) | Who::SomeBeast));
    }
}

#[test]
fn calm_talk_uses_the_informed_person_on_either_side() {
    for speaker in [PersonId(0), PersonId(1)] {
        let (mut sim, mut soc, mut board, mut life) = town(1);
        soc.minds = know::Minds::new(soc.people.len());
        let claim = deed("Attack", PersonId(13), Who::Person(PersonId(14)), Stuff::None, kernel::PlaceId(0), 60);
        let now = sim.now();
        soc.minds.learn(speaker, Belief { claim, confidence: Unit::ONE, evidence: world::Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let step = life.happening(&sim::Timed { at: now, what: sim::Happening::Talk { a: PersonId(0), b: PersonId(1), heated: false } }, None, &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
        assert_eq!(step.speaker, Some(speaker));
        assert!(step.told.is_some());
        let telling = step.reports.iter().find(|r| matches!(r.what, What::Told { from, to, .. } if from == speaker && to != speaker)).unwrap();
        assert_eq!(telling.because[1], Cause::Source(speaker, Box::new(Claim::from_gist(&claim))));
    }
}

#[test]
fn life_hash_distinguishes_warning_recipients_destinations_and_days() {
    let (sim, _, _, mut life) = town(1);
    let claim = deed("Attack", PersonId(1), Who::Person(PersonId(2)), Stuff::None, kernel::PlaceId(0), 60);
    life.plans[0].push(Plan { intent: Intent::Warn { claim: Claim::from_gist(&claim) }, mark: 7, until: sim.now(), told: vec![PersonId(1)], sought: Some(Goal::Person(PersonId(3))) });
    let first = life.hash();
    life.plans[0][0].told[0] = PersonId(2);
    assert_ne!(first, life.hash());
    let second = life.hash();
    life.plans[0][0].sought = Some(Goal::Person(PersonId(4)));
    assert_ne!(second, life.hash());
    let third = life.hash();
    life.days.today.incidents.push((1, kernel::PlaceId(0)));
    assert_ne!(third, life.hash());
}

#[test]
fn domain_hash_covers_board_sources_and_excludes_reader_ui() {
    let (mut sim, mut soc, mut board, mut life) = town(1);
    life.morning(&mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
    assert!(!board.notes.is_empty());
    let first = domain_hash(&sim, &soc, &life, &board);
    board.notes[0].read = !board.notes[0].read;
    board.size += 1;
    assert_eq!(first, domain_hash(&sim, &soc, &life, &board));
    board.notes[0].source = Source::Warning(12345);
    assert_ne!(first, domain_hash(&sim, &soc, &life, &board));
}

#[test]
fn recording_is_optional_and_does_not_change_domain_state() {
    let go = |record| {
        let (mut sim, mut soc, mut board, mut life) = town(1);
        life.record_choices(record);
        run(&mut sim, &mut soc, &mut board, &mut life, 6 * 60);
        let hash = domain_hash(&sim, &soc, &life, &board);
        let records = life.take_records();
        assert!(life.take_records().is_empty());
        (hash, records)
    };
    let (a, off) = go(false);
    let (b, on) = go(true);
    assert_eq!(a, b);
    assert!(off.is_empty());
    assert!(!on.is_empty());
    for line in on { assert!(ChoiceRecord::decode(&line).unwrap().replay(&mut Rules)); }
}

/// Runs whole minutes as the binaries do; gives every report.
fn run(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, minutes: u32) -> Vec<Report> {
    let mut all = Vec::new();
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim, soc, board };
        for t in &timed {
            all.extend(life.happening(t, None, &mut cx).reports);
        }
        all.extend(life.tick(&mut cx));
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            all.extend(life.morning(&mut cx));
        }
    }
    all
}

fn names(sim: &Sim) -> SpeechNames<'_> {
    SpeechNames { world: sim.world() }
}

#[test]
fn each_person_has_their_own_vector_from_temperament_and_seed() {
    let t = persona().temperament;
    let a = Vector::of(&t, 1, PersonId(0));
    assert_eq!(a, Vector::of(&t, 1, PersonId(0)));
    assert_ne!(a, Vector::of(&t, 1, PersonId(1)));
    assert!(a.weight.iter().all(|&w| w <= 100) && a.bias.iter().all(|&b| (-10..=10).contains(&b)));
}

#[test]
fn an_attack_on_oneself_presses_on_safety_most() {
    let (sim, soc, _, _) = town(1);
    let who = PersonId(2);
    let f = attack_claim(&sim, beast::BOAR, who, sim.world().places[0].entry, sim.now().day() as u32);
    let p = press_claim(who, &f, &sim, &soc);
    assert!(p[Drive::Safety as usize] >= 70, "{p:?}");
    assert!(p[Drive::Safety as usize] > p[Drive::Curiosity as usize]);
    assert_eq!(threat_claim(&f), 100);
}

#[test]
fn intents_are_spelt_in_one_line() {
    let (sim, _, _, _) = town(1);
    let n = names(&sim);
    let f = deed("Attack", PersonId(1), Who::Person(PersonId(2)), Stuff::None, sim.world().places[0].id, 60);
    let warn = Intent::Warn { claim: Claim::from_gist(&f) };
    assert!(warn.spell(&n).starts_with("warn kin attack("), "{}", warn.spell(&n));
    let avoid = Intent::Avoid { place: sim.world().places[0].id, until: 64 };
    assert!(avoid.spell(&n).starts_with("avoid ") && avoid.spell(&n).ends_with(" until:d64"), "{}", avoid.spell(&n));
    assert_eq!(Intent::Nothing.spell(&n), "nothing");
}

#[test]
fn rules_choose_nothing_alone_when_nothing_presses() {
    let t = persona().temperament;
    let f = deed("Attack", PersonId(1), Who::Person(PersonId(2)), Stuff::None, kernel::PlaceId(0), 60);
    let w = Weighing { who: PersonId(0), claim: Claim::from_gist(&f), press: [0; 5], pressure: [50; 5], vector: Vector::of(&t, 1, PersonId(0)), options: vec![Intent::Post { claim: Claim::from_gist(&f) }, Intent::Nothing], own: false, roll: 7 };
    let c = Rules.choose(&w);
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].intent, Intent::Nothing);
}

#[test]
fn the_same_seed_gives_the_same_life() {
    let go = || {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let reports = run(&mut sim, &mut soc, &mut board, &mut life, 2 * 24 * 60);
        (reports.len(), life.hash(), soc.hash(), sim.hash())
    };
    let a = go();
    assert!(a.0 > 100);
    assert_eq!(a, go());
}

#[test]
fn people_form_intents_and_some_carry_them_out() {
    let (mut sim, mut soc, mut board, mut life) = town(1);
    let reports = run(&mut sim, &mut soc, &mut board, &mut life, 3 * 24 * 60);
    let intents = reports.iter().filter(|r| matches!(r.what, What::Intent { .. })).count();
    let acts = reports.iter().filter(|r| matches!(r.what, What::Act(_))).count();
    assert!(intents > 10 && acts > 5, "{intents} intents, {acts} acts");
    let mut marks: Vec<u32> = reports.iter().map(|r| r.mark).collect();
    let n = marks.len();
    marks.dedup();
    assert_eq!(marks.len(), n, "each report has its own mark");
}

/// Runs until the first request is up; gives its id.
fn first_request(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life) -> u32 {
    for _ in 0..12 {
        if let Some(r) = life.requests().first() {
            return r.id;
        }
        run(sim, soc, board, life, 30);
    }
    panic!("no request went up");
}

#[test]
fn a_second_wish_for_the_same_thing_backs_the_first_request() {
    let (mut sim, mut soc, mut board, mut life) = town(3);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.morning(&mut cx);
    run(&mut sim, &mut soc, &mut board, &mut life, 6 * 60);
    assert_eq!(life.requests().len(), 1, "{:?}", life.requests());
    let r = &life.requests()[0];
    assert!(r.backers.len() >= 3 && r.reward() == r.backers.iter().map(|b| b.1).sum::<u16>(), "{:?}", r.backers);
    let entries: Vec<&Note> = board.notes.iter().filter(|n| n.section == Section::Requests).collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].reward, r.reward());
}

#[test]
fn a_kill_claimed_and_paid_but_belied_next_morning_is_found_out() {
    let (mut sim, mut soc, mut board, mut life) = town(3);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.morning(&mut cx);
    let id = first_request(&mut sim, &mut soc, &mut board, &mut life);
    let liar = PersonId(sim.bodies().len() as u32);
    let author = life.request(id).unwrap().author;
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    let (answer, _) = life.take_up(liar, author, id, life.request(id).unwrap().reward(), Cause::None, &mut cx);
    assert_eq!(answer, Answer::Agree);
    // The author believes the claim of a kill that did not happen.
    let day = cx.sim.now().day() as u32;
    let claim = world::Gist::new("Kill").agent(Who::Person(liar)).patient(Who::Beast(beast::BOAR)).on(world::Moment::Day(day));
    let now = cx.sim.now();
    cx.soc.minds.learn(author, Belief { claim, confidence: Unit::from_percent(70), evidence: world::Evidence::Told, teller: Some(liar), via: None, hops: 1, acquired: now, worn: 0 });
    let before = cx.soc.goods[liar.index()].coins;
    let paid = life.settle(&mut cx);
    assert!(paid.iter().any(|r| matches!(r.what, What::Act(Act::Done { by, .. }) if by == liar)));
    assert!(cx.soc.goods[liar.index()].coins > before);
    let trust = cx.soc.minds.relation(author, liar).trust;
    // The next morning the boar is seen at the fields again.
    let reports = run(&mut sim, &mut soc, &mut board, &mut life, 24 * 60);
    let found = reports.iter().find(|r| matches!(r.what, What::Act(Act::FoundOut { liar: l, .. }) if l == liar)).expect("found out");
    assert!(matches!(found.because[0], Cause::Source(..)));
    assert!(soc.minds.relation(author, liar).trust < trust);
    let r = life.request(id).unwrap();
    assert!(r.open() && r.terms_of(liar).unwrap().answer == Answer::Lied);
    assert!(board.notes.iter().any(|n| n.source == Source::Request(id)), "the request is up again");
}

#[test]
fn every_store_has_its_keepers_hours() {
    for seed in 1..=4u64 {
        // Genesis makes one store, so a second one is added: a copy of the first, kept by another
        // keeper of the town, who moves their work there, routine and all.
        let sim = Sim::new(genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() }));
        let soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut world = sim.world().clone();
        let first = world.places.iter().find(|p| p.kind == world::PlaceKind::Store).unwrap().clone();
        let second = kernel::PlaceId(world.places.len() as u32);
        let other = world.people.iter().position(|p| p.work != first.id && is_keeper(&soc, p.id)).expect("a second keeper");
        world.places.push(world::Place { id: second, name: format!("{} II", first.name), ..first.clone() });
        let person = &mut world.people[other];
        let old = person.work;
        person.work = second;
        for slot in person.routine.iter_mut().filter(|s| s.place == old) {
            slot.place = second;
        }
        let sim = Sim::new(world);
        let soc = Society::from_world(sim.world(), persona(), sim.now());
        let world = sim.world();
        for store in [first.id, second] {
            let keeper = world.people.iter().find(|p| p.work == store && is_keeper(&soc, p.id)).expect("the keeper of the store");
            let at_store: Vec<usize> = (0..keeper.routine.len()).filter(|&i| keeper.routine[i].activity == world::Activity::Work && keeper.routine[i].place == store).collect();
            let (open, close) = (keeper.routine[at_store[0]].minute / 60, keeper.routine[at_store[at_store.len() - 1] + 1].minute.div_ceil(60));
            assert_eq!(store_hours(world, &soc, store), Some((open as u8, close as u8)), "seed {seed}: store {}", store.0);
        }
    }
}

/// A town with the affect model on.
fn felt_town(seed: u64) -> (Sim, Society, Board, Life) {
    let (sim, mut soc, board, mut life) = town(seed);
    life.set_affect(true, &mut soc);
    (sim, soc, board, life)
}

#[test]
fn a_quarrel_raises_hostility_between_the_two() {
    let (mut sim, mut soc, mut board, mut life) = felt_town(1);
    let (a, b, bystander) = (PersonId(0), PersonId(1), PersonId(2));
    let now = sim.now();
    let quarrel = sim::Timed { at: now, what: sim::Happening::Talk { a, b, heated: true } };
    life.happening(&quarrel, None, &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
    for (me, other) in [(a, b), (b, a)] {
        let r = soc.relation_view(me, other).unwrap();
        assert!(r.hostility > Unit::ZERO, "{me:?} holds hostility toward {other:?}");
        assert!(r.resentment > Unit::ZERO);
    }
    // Nobody else holds anything toward either, and neither toward the bystander.
    for (me, other) in [(bystander, a), (bystander, b), (a, bystander), (b, bystander)] {
        let r = soc.relation_view(me, other).unwrap();
        assert_eq!((r.hostility, r.fear), (Unit::ZERO, Unit::ZERO), "{me:?} toward {other:?}");
    }
    // A calm talk raises none.
    let (mut sim, mut soc, mut board, mut life) = felt_town(1);
    let calm = sim::Timed { at: now, what: sim::Happening::Talk { a, b, heated: false } };
    life.happening(&calm, None, &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
    assert_eq!(soc.relation_view(a, b).unwrap().hostility, Unit::ZERO);
}

#[test]
fn a_broken_promise_raises_hostility_in_the_promisee() {
    use crate::commitment::{Condition, Ledger, Offer, Resolution};
    let (mut sim, mut soc, mut board, _life) = felt_town(1);
    let (promiser, promisee) = (PersonId(1), PersonId(0));
    soc.goods[promiser.index()].add(world::items::Item::Bread, 1);
    let offer = Offer {
        id: kernel::CommitmentId(1), guest: promiser, host: promisee, home: kernel::PlaceId(3),
        condition: Condition::Deliver { payer: promiser, item: world::items::Item::Bread, count: 1, by: kernel::GameTime(1000) },
        contributions: Vec::new(),
    };
    let mut ledger = Ledger::default();
    ledger.accept(&mut soc.goods, offer).unwrap();
    ledger.settle(&mut soc.goods, kernel::CommitmentId(1), kernel::GameTime(500), Resolution::Breached).unwrap();
    let pact = ledger.get(kernel::CommitmentId(1)).unwrap().clone();
    assert_eq!(soc.relation_view(promisee, promiser).unwrap().hostility, Unit::ZERO);
    assert!(crate::commitment::feel_pact(&mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board }, &pact));
    assert!(soc.relation_view(promisee, promiser).unwrap().hostility > Unit::ZERO, "the promisee holds it against the promiser");
    assert_eq!(soc.relation_view(promiser, promisee).unwrap().hostility, Unit::ZERO, "not the other way");
}

#[test]
fn the_clock_dates_social_events() {
    let (mut sim, mut soc, mut board, mut life) = felt_town(1);
    run(&mut sim, &mut soc, &mut board, &mut life, 180);
    let (a, b) = (PersonId(0), PersonId(1));
    let quarrel = sim::Timed { at: sim.now(), what: sim::Happening::Talk { a, b, heated: true } };
    life.happening(&quarrel, None, &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
    let minute = (sim.now().0 / kernel::GameTime::MINUTE) as u32;
    let met = soc.relation_view(a, b).unwrap().last_met;
    assert!(met > 0, "last_met is dated");
    assert!(met <= minute && minute - met <= 1, "last_met {met} is the minute of the event {minute}");
}

#[test]
fn hostility_does_not_run_away_in_thirty_days() {
    // Seed 8: the quarrels of every seed 1 to 20 reach 50 percent hostility at some day (checked after 5S5), but
    // the three snapshots catch it only on some seeds; seed 4 caught none once the character traits moved the draws.
    let (mut sim, mut soc, mut board, mut life) = felt_town(8);
    let folk = sim.bodies().len() as u32;
    let mut curve = Vec::new();
    for day in 1..=30 {
        run(&mut sim, &mut soc, &mut board, &mut life, 24 * 60);
        life.take();
        if day % 10 == 0 {
            let mut hostile = 0u32;
            for me in 0..folk {
                for other in (0..folk).filter(|&o| o != me) {
                    hostile += u32::from(soc.relation_view(PersonId(me), PersonId(other)).unwrap().hostility >= Unit::from_percent(50));
                }
            }
            curve.push(hostile);
        }
    }
    // One in five of the ordered pairs is a generous bound: the town quarrels, it does not fall apart.
    let pairs = folk * (folk - 1);
    assert!(curve.iter().all(|&h| h * 5 <= pairs), "hostile pairs by day 10, 20, 30: {curve:?} of {pairs}");
    assert!(curve[2] > 0, "the quarrels do reach the relation: {curve:?}");
}

#[test]
fn a_quarrels_resentment_fades() {
    let (mut sim, mut soc, mut board, mut life) = felt_town(1);
    let (a, b) = (PersonId(0), PersonId(1));
    let quarrel = sim::Timed { at: sim.now(), what: sim::Happening::Talk { a, b, heated: true } };
    life.happening(&quarrel, None, &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board });
    let r = soc.relation_view(a, b).unwrap().resentment;
    assert!(r > Unit::ZERO);
    assert!(soc.stirred(a), "resentment alone keeps a person stirred, so that it is recovered");
    soc.recover_feelings(a, 30 * 24 * 60);
    let after = soc.relation_view(a, b).unwrap().resentment;
    assert!(after < r && after.0 >= r.0 / 3, "about a half after its half-life: {} -> {}", r.0, after.0);
    soc.recover_feelings(a, 12 * 30 * 24 * 60);
    assert_eq!(soc.relation_view(a, b).unwrap().resentment, Unit::ZERO, "a year later it is gone");
}

// --- The eight needs (packet 5S7) ---

/// Rest and cold move by their rates each hour: tiredness rises 4 points awake and falls 10 asleep, cold
/// rises by the season's rate outdoors and falls 6 indoors; neither leaves 0 to 100.
#[test]
fn tiredness_and_cold_rise_and_fall_at_their_rates() {
    use crate::drive::{Needs, COLD_FALL, COLD_RISE, REST_FALL, REST_RISE};
    let (mut sim, _soc, _board, _life) = town(1);
    let n = sim.world().people.len();
    let mut needs = Needs::new(n, sim.now());
    let (mut slept, mut woke, mut out, mut inn) = (0, 0, 0, 0);
    for _ in 0..48 {
        let (r, c): (Vec<u8>, Vec<u8>) = (0..n as u32).map(|i| (needs.rest(PersonId(i)), needs.cold(PersonId(i)))).unzip();
        for _ in 0..60 {
            sim.advance(60);
        }
        needs.step(&sim);
        let season = match sim.now().season() {
            kernel::Season::Spring => 0,
            kernel::Season::Summer => 1,
            kernel::Season::Autumn => 2,
            kernel::Season::Winter => 3,
        };
        for (i, b) in sim.bodies().iter().enumerate().take(n) {
            let who = PersonId(i as u32);
            let (nr, nc) = (needs.rest(who), needs.cold(who));
            if b.activity == world::Activity::Sleep {
                slept += 1;
                assert_eq!(nr, r[i].saturating_sub((REST_FALL / 100) as u8), "asleep: rest falls");
            } else {
                woke += 1;
                assert_eq!(nr, (r[i] + (REST_RISE / 100) as u8).min(100), "awake: rest rises");
            }
            if b.inside.is_some() {
                inn += 1;
                assert_eq!(nc, c[i].saturating_sub((COLD_FALL / 100) as u8), "indoors: cold falls");
            } else {
                out += 1;
                assert_eq!(nc, (c[i] + (COLD_RISE[season] / 100) as u8).min(100), "outdoors: cold rises");
            }
        }
    }
    assert!(slept > 0 && woke > 0 && out > 0 && inn > 0, "{slept} {woke} {out} {inn}");
}

/// Above the line a tired person leans toward doing nothing, and the same frame that moves a rested
/// person leaves them idle; below it nothing changes. A hungry person's food drive carries the hunger.
#[test]
fn a_threshold_changes_the_choice_of_intent() {
    use crate::drive::{Needs, PRESSING};
    let t = persona().temperament;
    let f = deed("Attack", PersonId(1), Who::Person(PersonId(2)), Stuff::None, kernel::PlaceId(0), 60);
    let post = Intent::Post { claim: Claim::from_gist(&f) };
    let (sim, _soc, _board, _life) = town(1);
    let mut needs = Needs::new(sim.world().people.len(), sim.now());
    let who = PersonId(0);
    let pick = |needs: &Needs, hunger: u8| {
        let (mut pressure, mut vector) = ([50u8; 5], Vector::of(&t, 1, who));
        needs.press(who, &mut pressure, &mut vector, hunger, 20);
        let w = Weighing { who, claim: Claim::from_gist(&f), press: [0, 0, 0, 60, 0], pressure, vector, options: vec![post.clone(), Intent::Nothing], own: false, roll: 7 };
        (Rules.choose(&w)[0].intent.clone(), pressure)
    };
    needs.set(who, u16::from(PRESSING - 1) * 100, 0);
    let (rested, _) = pick(&needs, 0);
    assert_eq!(rested, post, "just under the line the frame still moves them");
    needs.set(who, u16::from(PRESSING) * 100, 0);
    let (tired, _) = pick(&needs, 0);
    assert_eq!(tired, Intent::Nothing, "at the line a tired person lets it be");
    assert_eq!(pick(&needs, 100).1[1], 100, "the food drive carries the hunger");
}

#[test]
fn the_self_page_names_each_need_in_plain_words() {
    use crate::drive::{needs_line, visitor_levels, wealth_need, Need};
    for (fine, bad) in ["fed", "rested", "warm", "safe", "among friends", "well thought of", "up to date", "comfortable in coins"]
        .into_iter()
        .zip(["hungry", "tired", "cold", "afraid", "lonely", "overlooked", "hungry for news", "short of coins"])
    {
        assert!(needs_line([0; 8]).contains(fine), "{fine}");
        assert!(needs_line([100; 8]).contains(bad), "{bad}");
    }
    assert_eq!(Need::ALL.len(), 8);
    assert!(wealth_need(0) > wealth_need(10) && wealth_need(20) == 0, "every coin held eases poverty");
    let late = visitor_levels(23, 0, 0, 100, 5, 80, 60, 40);
    let early = visitor_levels(7, 0, 0, 100, 5, 80, 60, 40);
    assert!(late[Need::Rest as usize] > early[Need::Rest as usize], "the day wears on the visitor");
}

/// The kept needs make runs on seeds 1 to 3 over 10 days with the living world on repeat exactly.
#[test]
fn the_needs_are_deterministic_on_seeds_1_to_3_for_10_days() {
    let go = |seed: u64| {
        let (mut sim, mut soc, mut board, mut life) = town(seed);
        life.set_living(&sim);
        run(&mut sim, &mut soc, &mut board, &mut life, 10 * 24 * 60);
        (life.hash(), soc.hash(), sim.hash())
    };
    for seed in 1..=3 {
        assert_eq!(go(seed), go(seed), "seed {seed}");
    }
}
