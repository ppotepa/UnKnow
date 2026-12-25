use know::fx::GistForms;
use super::*;
use crate::journal::Journal;
use world::social::{asks_feeling, deed, About};
use know::fx::Belief;
use world::{Evidence, Params, Who, Stuff, Moment, Site};

fn noon(seed: u64) -> Game {
    let mut g = Game::start(&Params { seed, size: 44, people: 16, scenario: world::Scenario::Town, tile_cm: world::TILE_CM, tempo: world::Tempo::DEFAULT }, Journal::on("test"));
    g.sim.advance(6 * 3600);
    g.prejot();
    g
}

/// Deeds, feelings, a debt, a question and blurred parts of some.
fn set(a: PersonId, b: PersonId) -> Vec<Gist> {
    let place = PlaceId(1);
    let mut out = vec![
        deed("Kill", a, Who::Beast(world::beast::BOAR), Stuff::None, place, 3),
        deed("Give", a, Who::Person(b), Stuff::Item(world::items::Item::Meat as u8), place, 4),
        deed("Attack", b, Who::Person(a), Stuff::None, place, 2),
        asks_feeling(a, b),
        Gist::new("Feel").agent(Who::Person(a)).patient(Who::Person(b)),
        Gist::new("Feel").agent(Who::Person(b)).patient(Who::Person(a)),
        Gist::new("Owe").agent(Who::Person(b)).patient(Who::Person(a)),
    ];
    let blurred: Vec<Gist> = out.iter().take(3).map(|f| Gist { place: Site::Unknown, time: Moment::Unknown, ..*f }).collect();
    out.extend(blurred);
    out
}

fn give(g: &mut Game, who: PersonId, f: Gist, percent: u8) {
    let belief = Belief { claim: f, confidence: Unit::from_percent(percent), evidence: Evidence::Witnessed, teller: Some(PersonId(0)), via: None, hops: 1, acquired: g.sim.now(), worn: 0 };
    g.soc.minds.learn(who, belief);
}

/// `topics` and `known_people` as they were on frames: the oracles.
fn old_topics(g: &Game, who: PersonId, act: Act) -> Vec<(String, Pick)> {
    let names = g.mind_names();
    let today = g.sim.now().day() as u32;
    let mine = g.soc.minds.beliefs(g.player);
    let mut items = Vec::new();
    match act {
        Act::Ask | Act::Insist => {
            items.push(("what is new".to_string(), Pick::Topic(None)));
            if act == Act::Ask {
                items.push(("who do people heed?".to_string(), Pick::Town));
            }
            for p in old_known_people(g) {
                if p != who {
                    items.push((format!("about {}", names.short(p)), Pick::Topic(Some(overmind::claim_of(&world::social::asks_feeling(who, p))))));
                }
            }
            for b in mine.iter().filter(|b| !b.claim.is_feeling() && b.claim.verb != "Owe") {
                items.push((format!("is it true: {}", names.label(&b.claim, today)), Pick::Topic(Some(overmind::claim_of(&b.claim)))));
            }
        }
        Act::Tell | Act::Gossip | Act::Warn => {
            for b in mine {
                items.push((names.label(&b.claim, today), Pick::Topic(Some(overmind::claim_of(&b.claim)))));
            }
            let boast = g.hunt_claim();
            if act == Act::Tell && g.soc.minds.holds(g.player, &boast).is_none() && g.sim.world().lair.is_some() {
                items.push(("I killed the boar".to_string(), Pick::Topic(Some(overmind::claim_of(&boast)))));
            }
            if items.is_empty() {
                items.push(("(nothing yet)".to_string(), Pick::Topic(None)));
            }
        }
        _ => items.push(("-".to_string(), Pick::Topic(None))),
    }
    items
}

fn old_known_people(g: &Game) -> Vec<PersonId> {
    let mut out: Vec<PersonId> = (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| g.soc.minds.relation(g.player, p).familiarity > 0).collect();
    for b in g.soc.minds.beliefs(g.player) {
        let named = [b.claim.doer(), b.claim.done_to()];
        out.extend(named.into_iter().flatten().filter(|p| *p != g.player && p.index() < g.sim.bodies().len()));
    }
    out.retain(|&p| g.known.named(p));
    out.sort();
    out.dedup();
    out
}

fn rows(items: Vec<Item>) -> Vec<(String, Pick)> {
    items.into_iter().map(|i| (i.label, i.pick)).collect()
}

fn same_pick(a: &Pick, b: &Pick) -> bool {
    match (a, b) {
        (Pick::Topic(x), Pick::Topic(y)) => x == y,
        (Pick::Town, Pick::Town) => true,
        _ => false,
    }
}

fn compare(a: &[(String, Pick)], b: &[(String, Pick)]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.0, y.0);
        assert!(same_pick(&x.1, &y.1), "{}", x.0);
    }
}

fn acts() -> [Act; 6] {
    [Act::Ask, Act::Insist, Act::Tell, Act::Gossip, Act::Warn, Act::Greet]
}

/// A game whose player holds a spread of beliefs and has named some people.
fn stocked(seed: u64) -> (Game, PersonId, PersonId) {
    let mut g = noon(seed);
    let (a, b) = (PersonId(1), PersonId(2));
    for (i, f) in set(a, b).into_iter().enumerate() {
        if i % 3 != 2 {
            let me = g.player;
            give(&mut g, me, f, 60 + i as u8);
        }
    }
    for p in [a, b, PersonId(3)] {
        g.known.introduce(p, crate::known::How::Greeted, 0);
    }
    (g, a, b)
}

#[test]
fn the_menu_rows_equal_the_frame_form_over_seeds_and_every_act() {
    let mut offered = 0;
    for seed in 1..=3 {
        let (g, a, b) = stocked(seed);
        for act in acts() {
            for who in [a, b] {
                let (new, old) = (rows(g.topics(who, act)), old_topics(&g, who, act));
                offered += new.len();
                compare(&new, &old);
            }
        }
        assert_eq!(g.known_people(), old_known_people(&g));
        assert!(!g.known_people().is_empty());
    }
    assert!(offered > 50, "{offered}");
}

#[test]
fn words_claim_and_label_claim_equal_their_frame_forms() {
    let (mut g, a, b) = stocked(2);
    for (i, f) in set(a, b).into_iter().enumerate() {
        if i % 2 == 0 {
            give(&mut g, a, f, 75);
        }
        let c = overmind::claim_of(&f);
        assert_eq!(g.mind_names().label(&f, 5), g.mind_names().label_claim(&c, 5));
        for act in [Act::Tell, Act::Warn, Act::Ask, Act::Gossip] {
            assert_eq!(g.words(a, b, act, Tone::Plain, Some(f), None), g.words_claim(a, b, act, Tone::Plain, Some(&c), None));
            assert_eq!(g.words(a, b, act, Tone::Firm, Some(f), Some(b)), g.words_claim(a, b, act, Tone::Firm, Some(&c), Some(b)));
        }
    }
    assert_eq!(g.words(a, b, Act::Ask, Tone::Plain, None, Some(b)), g.words_claim(a, b, Act::Ask, Tone::Plain, None, Some(b)));
}

/// The same moves made through the frame form and through the twin leave the same talk, lines,
/// chat and chronicle.
#[test]
fn make_move_claim_equals_make_move() {
    for seed in 1..=3 {
        let (mut old, a, b) = stocked(seed);
        let (mut new, ..) = stocked(seed);
        let who = (0..old.player.0).map(PersonId).find(|&p| old.sim.bodies()[p.index()].inside().is_none()).unwrap();
        old.begin_talk(who);
        new.begin_talk(who);
        assert!(old.conv.is_some());
        let topics: Vec<Option<Gist>> = [None].into_iter().chain(set(a, b).into_iter().map(Some)).collect();
        for (i, t) in topics.iter().enumerate() {
            let act = [Act::Tell, Act::Ask, Act::Warn, Act::Gossip][i % 4];
            if old.conv.is_none() {
                break;
            }
            let (x, y) = (old.make_move(act, Tone::Plain, *t), new.make_move_claim(act, Tone::Plain, t.as_ref().map(overmind::claim_of).as_ref()));
            assert_eq!(x, y);
            let (c, d) = (old.conv.as_ref(), new.conv.as_ref());
            assert_eq!((c.map(|c| (c.said.clone(), c.line.clone(), c.reply)), c.is_some()), (d.map(|c| (c.said.clone(), c.line.clone(), c.reply)), d.is_some()));
        }
        assert_eq!(old.hash(), new.hash());
        assert_eq!(old.journal.lines_from(0), new.journal.lines_from(0));
        assert_eq!(old.lines.today().len(), new.lines.today().len());
        assert!(old.journal.lines_from(0).len() > 5);
    }
}

/// 1,000 calls of `menu()` at the topic stage with 40 beliefs: the new and the frame form, in
/// release: `cargo test -p app-game --features probe --release -- --ignored --nocapture menu_time`.
#[test]
#[ignore]
fn menu_time() {
    let (mut g, a, b) = stocked(1);
    for k in 0..40u32 {
        let f = deed("Give", a, Who::Person(b), Stuff::Item(world::items::Item::Meat as u8), PlaceId(1), 10 + k);
        let me = g.player;
        give(&mut g, me, f, 70);
    }
    g.begin_talk(a);
    let c = g.conv.as_mut().unwrap();
    c.stage = Stage::Topic;
    c.act = Act::Tell;
    let t = std::time::Instant::now();
    let mut n = 0;
    for _ in 0..1000 {
        n += g.menu().len();
    }
    let new = t.elapsed();
    let t = std::time::Instant::now();
    for _ in 0..1000 {
        n += old_topics(&g, a, Act::Tell).len();
    }
    println!("menu x1000: {new:?} on claims, {:?} on frames ({n})", t.elapsed());
}
