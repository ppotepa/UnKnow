//! Scripted plays of stage 6, packet D3, without a window: talk between
//! townspeople seen and overheard, what the player catches by distance and
//! skill, the words in the chronicle, strangers told apart, and the pointer.

use know::fx::GistForms;
use crate::bubbles::{band_for, partial, Band};
use crate::game::Game;
use crate::journal::Journal;
use crate::pointer::Goal;
use kernel::{PersonId, Unit};
use know::fx::Belief;
use world::{Evidence, Gist, Params, Pos, Sheet, Skill};

const DEMO: Params = Params { seed: 1, size: 44, people: 16, scenario: world::Scenario::Town, tile_cm: world::TILE_CM, tempo: world::Tempo::DEFAULT };

/// The demo town at noon, with a chronicle kept.
fn noon() -> Game {
    let mut g = Game::start(&DEMO, Journal::on("test"));
    g.sim.advance(6 * 3600);
    g.prejot();
    g
}

fn outdoors(g: &Game) -> Vec<PersonId> {
    (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside().is_none()).collect()
}

/// Two people outdoors within three tiles of one another.
fn pair(g: &Game) -> (PersonId, PersonId) {
    let out = outdoors(g);
    for &a in &out {
        for &b in &out {
            if a != b && g.tile_of(a).steps_to(g.tile_of(b)) <= 3 {
                return (a, b);
            }
        }
    }
    panic!("nobody stands near anybody");
}

/// Gives `a` a fresh deed that `b` does not hold, and gives it back.
fn news(g: &mut Game, a: PersonId, b: PersonId) -> Gist {
    let victim = outdoors(g).into_iter().find(|&p| p != a && p != b).unwrap();
    let frame = *town::attack_claim(&g.sim, world::beast::BOAR, victim, g.tile_of(a), g.sim.now().day() as u32).gist();
    let belief = Belief { claim: frame, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
    g.soc.minds.learn(a, belief);
    frame
}

/// Puts the player where `want` is the band of a talk between `a` and `b`,
/// on a tile near them. False when no such tile is found.
fn stand_in(g: &mut Game, a: PersonId, b: PersonId, claim: Gist, want: Band) -> bool {
    let probe = crate::bubbles::Talk { speaker: a, other: b, claim: overmind::claim_of(&claim), sentence: String::new(), born: 0, until: 1, began: g.sim.now(), mark: 0, event: None, caught: Band::Out };
    let at = g.tile_of(a);
    for r in 0i32..=16 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let p = Pos::new(at.x + dx, at.y + dy);
                g.stand_on(p);
                if g.band(&probe) == want {
                    return true;
                }
            }
        }
    }
    false
}

/// A telling in the player's view at the given band: the game, the frame as
/// told and the talk's tellers.
fn overhear(want: Band) -> (Game, Gist, PersonId, PersonId) {
    let mut g = noon();
    let (a, b) = pair(&g);
    let claim = news(&mut g, a, b);
    assert!(stand_in(&mut g, a, b, claim, want), "no place to hear {want:?}");
    let told = g.pass_on(a, b, None).expect("a telling");
    (g, told, a, b)
}

/// What the player holds that came by overhearing.
fn caught(g: &Game) -> Vec<Gist> {
    g.soc.minds.beliefs(g.player).iter().map(|b| b.claim).filter(|c| g.hearing.of_claim(&overmind::claim_of(c)).is_some()).collect()
}

#[test]
fn a_talk_in_view_makes_a_bubble_over_the_speaker() {
    let (g, told, a, _) = overhear(Band::Near);
    let (_, t) = g.visible_talks().find(|(_, t)| t.speaker == a && *t.claim.gist() == told).expect("the telling is visible");
    assert!(!t.sentence.is_empty() && t.until > g.age);
    let mut frame = crate::screen::test_frame();
    crate::view::game(&mut present::canvas::Canvas::new(&mut frame), &g);
}

#[test]
fn a_talk_out_of_view_or_in_another_room_makes_none() {
    let mut g = noon();
    let (a, b) = pair(&g);
    let claim = news(&mut g, a, b);
    // Far across the map, nobody is in view.
    let far = Pos::new(g.tile_of(a).x + 40, g.tile_of(a).y);
    g.stand_on(far);
    g.pass_on(a, b, None);
    assert!(g.visible_talks().next().is_none());
    assert!(g.hearing.heard.is_empty());
    let _ = claim;
    // Two people indoors, the player outdoors.
    let mut g = noon();
    let inside: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside().is_some()).collect();
    let (a, b) = (inside[0], inside[1]);
    news(&mut g, a, b);
    g.pass_on(a, b, None);
    assert!(g.visible_talks().next().is_none());
    assert!(g.hearing.heard.is_empty());
}

#[test]
fn far_away_the_player_learns_nothing() {
    let (g, ..) = overhear(Band::Far);
    assert_eq!(g.hearing.talks.last().unwrap().caught, Band::Far);
    assert!(caught(&g).is_empty());
    assert!(g.hearing.heard.is_empty());
    let mut frame = crate::screen::test_frame();
    crate::view::game(&mut present::canvas::Canvas::new(&mut frame), &g);
}

#[test]
fn at_middle_distance_the_player_catches_part_that_the_true_frame_covers() {
    let (g, told, ..) = overhear(Band::Middle);
    let got = caught(&g);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(told.covers(&got[0]), "{told:?} does not cover {:?}", got[0]);
    assert_ne!(told, got[0], "a middle catch loses something");
    let t = g.hearing.talks.last().unwrap();
    let shown = g.shown(t, Band::Middle);
    assert!(shown.contains("...") && shown.split_whitespace().any(|w| w != "..."), "{shown}");
}

#[test]
fn close_by_the_player_catches_the_whole_frame() {
    let (g, told, ..) = overhear(Band::Near);
    assert_eq!(caught(&g), vec![told]);
    let t = g.hearing.talks.last().unwrap();
    assert_eq!(g.shown(t, Band::Near), t.sentence);
}

#[test]
fn approaching_an_active_telling_reveals_more_of_the_claim() {
    let (mut g, told, a, b) = overhear(Band::Far);
    let mark = g.hearing.talks.last().unwrap().mark;
    assert!(stand_in(&mut g, a, b, told, Band::Middle));
    g.hear_step();
    let partial = *g.hearing.heard.iter().find(|o| o.mark == mark).unwrap().claim.gist();
    assert_ne!(partial, told);
    assert!(told.covers(&partial));
    assert!(stand_in(&mut g, a, b, told, Band::Near));
    g.hear_step();
    assert!(g.hearing.heard.iter().any(|o| *o.claim.gist() == told && o.mark == mark));
}

#[test]
fn crowding_rewording_and_logging_do_not_change_heard_claims_or_names() {
    let play = |crowded: bool, logged: bool, wording: &str| {
        let mut g = noon();
        if !logged {
            g.journal.on = false;
        }
        let (a, b) = pair(&g);
        let named = outdoors(&g).into_iter().find(|&p| p != a && p != b).unwrap();
        let claim = Gist::new("Attack").agent(world::Who::Person(named)).patient(world::Who::Someone);
        assert!(stand_in(&mut g, a, b, claim, Band::Near));
        if crowded {
            let fillers = (0..5).map(|k| (k, a, b, overmind::claim_of(&Gist::new("Frighten").on(world::Moment::Day(k))), "A filler.".into())).collect();
            g.hear_town(fillers);
        }
        g.hear_town(vec![(10, a, b, overmind::claim_of(&claim), wording.to_string())]);
        assert!(g.soc.minds.holds(g.player, &claim).is_some());
        assert_eq!(g.known.get(named).unwrap().name.unwrap().how, crate::known::How::Overheard);
        assert!(!g.known.recognised(named));
        g.hearing.heard.into_iter().find(|o| o.mark == 10).unwrap()
    };
    assert_eq!(play(false, true, "Someone said something."), play(true, false, "I cannot repeat the whole account."));
}

#[test]
fn the_journal_lists_what_was_overheard_as_overheard() {
    let (mut g, ..) = overhear(Band::Near);
    g.open_section(3);
    let lines: Vec<String> = g.journal_entries(560).iter().flat_map(|e| e.lines.iter().map(|l| l.0.clone())).collect();
    assert!(lines.iter().any(|l| l.starts_with("Overheard")), "{lines:?}");
    // The catch is a chronicle event with the talk as its cause.
    let log = g.journal.lines_from(0).join("\n");
    let line = log.lines().find(|l| l.contains(" overheard:near")).expect("a catch in the chronicle");
    let e = chronicle::parse(line).expect("it parses");
    let cause = e.causes[0].expect("a cause");
    let told = log.lines().filter_map(chronicle::parse).find(|x| x.id == cause).expect("the cause is written");
    assert!(told.text.contains(" tell plain "), "{}", told.text);
}

#[test]
fn a_catch_from_a_face_the_player_knows_names_the_speaker() {
    let mut g = noon();
    let (a, b) = pair(&g);
    let claim = news(&mut g, a, b);
    assert!(stand_in(&mut g, a, b, claim, Band::Near));
    g.known.introduce(a, crate::known::How::Greeted, 0);
    g.pass_on(a, b, None);
    let name = g.sim.world().person(a).name.split(' ').next().unwrap().to_string();
    let lines: Vec<String> = g.journal_entries(560).iter().flat_map(|e| e.lines.iter().map(|l| l.0.clone())).collect();
    assert!(lines.iter().any(|l| l.starts_with("Overheard from") && l.contains(&name)), "{lines:?}");
}

#[test]
fn higher_senses_and_reading_widen_the_bands_and_the_kind_of_talk_shifts_them() {
    let mut g = noon();
    let (near, part) = g.ear();
    assert!(near >= 4 && part >= 2 * near - 1, "{near} {part}");
    let before = band_for(near + 1, g.ear(), 0);
    assert_eq!(before, Band::Middle);
    let me = g.player.index();
    g.soc.people[me].sheet = Sheet::new([5, 9, 6, 6, 5, 5, 5], [Skill::Speak, Skill::Read, Skill::Charm]);
    let (near2, part2) = g.ear();
    assert!(near2 > near && part2 > part);
    assert_eq!(band_for(near + 1, g.ear(), 0), Band::Near);
    assert_eq!(band_for(part + 1, (near, part), 0), Band::Far);
    assert!(band_for(part + 1, (near2, part2), 0) >= Band::Middle);
    // A warning carries, a confidence does not.
    assert!(band_for(near + 2, (near, part), 1) > band_for(near + 2, (near, part), 0));
    assert!(band_for(part - 1, (near, part), -1) < band_for(part - 1, (near, part), 0));
    let attack = Gist::new("Attack").agent(world::Who::Someone).patient(world::Who::Someone);
    let feel = Gist::new("Feel").agent(world::Who::Someone).patient(world::Who::Someone);
    assert!(crate::reads::loudness(&overmind::claim_of(&attack)) > 0 && crate::reads::loudness(&overmind::claim_of(&feel)) < 0);
}

#[test]
fn the_middle_words_are_the_same_every_run() {
    let s = "Someone was attacked outside the town, not long ago.";
    let a = partial(s, 7, 12);
    assert_eq!(a, partial(s, 7, 12));
    assert!(a.contains("..."));
    assert!(a.split_whitespace().filter(|w| *w != "...").count() >= 1);
    assert_ne!(partial(s, 7, 12), partial(s, 7, 13));
}

#[test]
fn the_chronicle_line_of_a_telling_carries_the_words_and_parses() {
    let (g, ..) = overhear(Band::Near);
    let log = g.journal.lines_from(0).join("\n");
    let talk = g.hearing.talks.last().unwrap();
    let line = log.lines().find(|l| chronicle::parse(l).is_some_and(|e| Some(e.id) == talk.event)).expect("the telling");
    assert!(line.contains(" said:\""), "{line}");
    let e = chronicle::parse(line).expect("it still parses");
    assert!(e.text.contains(&talk.sentence), "{}", e.text);
    assert!(!line.contains('\n') && e.causes[0].is_some());
    // Every line of the run parses.
    for l in log.lines() {
        assert!(chronicle::parse(l).is_some(), "{l}");
    }
}

#[test]
fn the_chronicle_line_of_the_players_move_carries_the_words() {
    use talk::{Act, Tone};
    let mut g = noon();
    let who = outdoors(&g)[0];
    g.begin_talk(who);
    g.make_move(Act::Ask, Tone::Plain, None);
    let log = g.journal.lines_from(0).join("\n");
    let line = log.lines().find(|l| l.contains(" ask plain") && l.contains("said:")).expect("the player's move with words");
    let e = chronicle::parse(line).expect("it parses");
    assert!(e.text.contains("said:\""), "{}", e.text);
    assert!(!e.text.contains("because:"));
}

#[test]
fn two_different_strangers_have_different_labels_everywhere() {
    let mut g = noon();
    let people = outdoors(&g);
    let world = g.sim.world();
    let (a, b) = people
        .iter()
        .flat_map(|&a| people.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| a != b && world.person(a).look != world.person(b).look)
        .expect("two who look different");
    for p in [a, b] {
        g.known.met(p, 0);
    }
    let (la, lb) = (g.known.face_label(g.sim.world(), a), g.known.face_label(g.sim.world(), b));
    assert_ne!(la, lb);
    assert!(la.contains("stranger") && lb.contains(" in "), "{la} / {lb}");
    // The journal and the people section use the same words.
    let claim = world::Gist::new("Attack").agent(world::Who::Person(a)).patient(world::Who::Person(b));
    let belief = Belief { claim, confidence: Unit::from_percent(80), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
    g.soc.minds.learn(g.player, belief);
    let sentence = phrase::plain(&know::claim::Claim::from_gist(&claim), 0, &g.mind_names()).to_lowercase();
    assert!(sentence.contains(&la) && sentence.contains(&lb), "{sentence} / {la} / {lb}");
    let heads: Vec<String> = g.people_entries(560).iter().map(|e| e.lines[0].0.to_lowercase()).collect();
    assert!(heads.contains(&la.to_lowercase()) && heads.contains(&lb.to_lowercase()), "{heads:?}");
}

#[test]
fn the_pointer_shows_what_it_is_over() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    let (fx, fy) = g.feet(who);
    g.teleport(sim::Floor::Out, fx + 2 * world::built::UNIT, fy);
    g.step();
    crate::view::settle(&mut g);
    let who = outdoors(&g).into_iter().min_by_key(|&p| (g.feet(p).0 - g.x).abs() + (g.feet(p).1 - g.y).abs()).unwrap();
    let (px, py) = crate::view::project::spot_px(&g, g.spot_of(who), 90).expect("the person is in the picture");
    let goal = crate::view::project::pick(&g, px, py).expect("something is there");
    assert_eq!(goal, Goal::Person(who));
    let label = crate::hover::label(&g, goal).expect("a label");
    assert_eq!(label, crate::side::focus::title(&g, crate::game::Target::Person(who)), "the hover names a person as the focus card does");
    (g.pointer.x, g.pointer.y) = (px, py);
    g.pointer.shown = true;
    let mut plain = crate::screen::test_frame();
    let mut lit = crate::screen::test_frame();
    crate::view::game(&mut present::canvas::Canvas::new(&mut plain), &g);
    crate::view::game(&mut present::canvas::Canvas::new(&mut lit), &g);
    crate::pointer::draw(&mut present::canvas::Canvas::new(&mut lit), &g);
    assert_ne!(plain.pixels[..], lit.pixels[..]);
    assert_eq!(crate::hover::label(&g, Goal::Board).as_deref(), Some("the board"));
    assert!(crate::hover::label(&g, Goal::Tile(Pos::new(1, 1))).is_none());
}

#[test]
fn the_same_keys_give_the_same_chronicle_twice() {
    let play = || {
        let (mut g, ..) = overhear(Band::Middle);
        for _ in 0..300 {
            g.step();
        }
        (g.journal.lines_from(0).join("\n"), g.hash(), g.hearing.heard.len())
    };
    let (a, b) = (play(), play());
    assert_eq!(a, b);
    assert!(a.0.contains(" overheard:middle"));
}

#[test]
fn a_bubble_lasts_a_few_seconds_and_goes() {
    let (mut g, ..) = overhear(Band::Near);
    let mark = g.hearing.talks.last().unwrap().mark;
    for _ in 0..crate::bubbles::SHOW + 2 {
        g.step();
    }
    assert!(g.hearing.talks.iter().all(|t| t.mark != mark));
}

/// Lists the talks the player sees from the square in the first minutes, for
/// choosing where to stand for a picture. `cargo test -p app-game scout -- --ignored --nocapture`.
#[test]
#[ignore = "a report for choosing pictures"]
fn scout() {
    let o = crate::Options {
        seed: 1, scale: 2,  frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
        keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
    };
    let mut g = crate::session(&o, true);
    println!("player {:?}", g.player_tile());
    for f in 0..6000 {
        let before = g.hearing.talks.len();
        g.step();
        if g.hearing.talks.len() > before {
            let t = g.hearing.talks.last().unwrap();
            println!("frame {f}: {:?} tiles {:?} {:?} band {:?} said {}", t.speaker, g.tile_of(t.speaker), g.tile_of(t.other), g.band(t), t.sentence);
        }
    }
}
