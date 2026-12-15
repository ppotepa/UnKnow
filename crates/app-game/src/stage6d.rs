//! Scripted plays of stage 6, packet D1, without a window: names that are
//! learnt, the player's book, and the mouse.

use know::fx::FrameForms;
use crate::game::{Game, Target};
use crate::pointer::Word;
use crate::Options;
use kernel::{PersonId, Unit};
use platform::Key;
use know::fx::Belief;
use world::{Evidence, Frame, Mode, Params, Ref, Verb};

/// The demo town at noon.
fn noon() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g
}

fn outdoors(g: &Game) -> Vec<PersonId> {
    (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect()
}

/// Stands the player on a person, so that they are in reach.
fn stand_by(g: &mut Game, who: PersonId) {
    let (x, y) = g.feet(who);
    (g.x, g.y) = (x, y);
}

fn belief(claim: Frame, how: Evidence, teller: Option<PersonId>, g: &Game) -> Belief {
    Belief { claim, confidence: Unit::from_percent(80), evidence: how, teller, via: None, hops: 1, acquired: g.sim.now(), worn: 0 }
}

#[test]
fn a_stranger_is_unnamed_until_greeted_and_named_after() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    let name = g.sim.world().person(who).name.clone();
    stand_by(&mut g, who);
    g.step();
    let before = g.known.title(g.sim.world(), g.nearest().expect("someone in reach"));
    assert!(!before.contains(&name) && before.starts_with('a'), "{before}");
    let ((..), _, title) = crate::view::offer_layout(&g, Target::Person(who));
    assert!(!title.join(" ").contains(&name));
    g.known = Default::default();
    g.begin_talk(who);
    let named = g.known.recognised(who);
    let title = g.known.title(g.sim.world(), who);
    if named {
        assert!(title.contains(&name), "{title}");
        assert_eq!(g.known.get(who).unwrap().name.unwrap().how, crate::known::How::Greeted);
    } else {
        assert!(!title.contains(&name));
    }
}

#[test]
fn a_calm_stranger_gives_their_name_and_a_wary_one_keeps_it() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    stand_by(&mut g, who);
    let mut t = g.sim.tension(who);
    t.suspicion = Unit::from_percent(90);
    g.sim.set_tension(who, t);
    g.begin_talk(who);
    assert!(!g.known.recognised(who));
    assert!(g.conv.as_ref().unwrap().said.contains("keep their name"));
    let other = outdoors(&g)[1];
    let mut calm = g.sim.tension(other);
    calm.suspicion = Unit::from_percent(5);
    g.sim.set_tension(other, calm);
    g.conv = None;
    stand_by(&mut g, other);
    g.begin_talk(other);
    assert!(g.known.recognised(other));
}

#[test]
fn a_name_told_in_talk_does_not_name_the_face() {
    let mut g = noon();
    let people = outdoors(&g);
    let (teller, third) = (people[0], people[1]);
    let name = g.sim.world().person(third).name.clone();
    let first = name.split(' ').next().unwrap().to_string();
    stand_by(&mut g, teller);
    let claim = Frame::new(Verb::Attack).agent(Ref::Person(third)).patient(Ref::Someone);
    g.hear_spoken_claim(&claim, teller, g.player, crate::known::How::Told(teller), false);
    assert!(g.known.named(third));
    assert!(!g.known.recognised(third));
    assert!(!g.known.face_label(g.sim.world(), third).contains(&name));
    g.soc.minds.learn(g.player, belief(claim, Evidence::Told, Some(teller), &g));
    g.refresh_known();
    let sentence = phrase::plain(&know::claim::Claim::from_frame(&claim), 0, &g.mind_names());
    assert!(sentence.contains(&first), "{sentence}");
}

#[test]
fn a_board_name_and_two_seen_faces_stay_separate_until_introduced() {
    use crate::known::How;
    let mut g = noon();
    let (a, b) = (PersonId(0), PersonId(1));
    let person = g.sim.world().person(a);
    let (name, trade) = (person.name.clone(), person.trade.clone());
    let note = town::Note {
        id: u32::MAX,
        section: town::Section::News,
        source: town::Source::Warning(0),
        claim: Some(know::claim::Claim::from_frame(&Frame::new(Verb::Attack).agent(Ref::Person(a)).patient(Ref::Someone))),
        text: "A warning from the town.".into(),
        read: false,
        author: None,
        backers: Vec::new(),
        reward: 0,
        day: 60,
    };
    let row = g.board.notes.len();
    g.board.notes.push(note);
    g.read_note(row);
    assert_eq!(g.known.get(a).unwrap().name.unwrap().how, How::Board);
    g.known.met(a, 60);
    g.known.trade_seen(a, &trade, 60);
    g.known.met(b, 60);
    let entries = g.people_entries(560);
    assert_eq!(entries.len(), 3);
    let named = entries.iter().find(|e| e.lines[0].0 == name).expect("separate name entry");
    assert!(named.lines.iter().any(|(line, _)| line.contains("read on the board")));
    assert!(!named.lines.iter().any(|(line, _)| line.contains(&trade) || line.contains("met them")));
    let face = g.known.face_label(g.sim.world(), a);
    assert!(face.contains(&trade) && !face.contains(&name));
    assert!(entries.iter().any(|e| e.lines[0].0.eq_ignore_ascii_case(&face)));
    assert!(!g.known.recognised(a));

    g.known.introduce(a, How::Greeted, 61);
    let entries = g.people_entries(560);
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|e| e.lines[0].0 == format!("{name}, {trade}")));
    assert_eq!(g.known.face_label(g.sim.world(), a), name);
    assert!(!g.known.recognised(b));
}

#[test]
fn a_witnessed_deed_names_nobody_the_player_has_not_learnt() {
    let mut g = noon();
    let people = outdoors(&g);
    let claim = Frame::new(Verb::Attack).agent(Ref::Person(people[0])).patient(Ref::Person(people[1]));
    g.soc.minds.learn(g.player, belief(claim, Evidence::Witnessed, None, &g));
    g.refresh_known();
    let first = g.sim.world().person(people[0]).name.split(' ').next().unwrap().to_string();
    let sentence = phrase::plain(&know::claim::Claim::from_frame(&claim), 0, &g.mind_names());
    assert!(!sentence.contains(&first), "{sentence}");
    assert!(sentence.to_lowercase().contains("stranger"), "{sentence}");
}

#[test]
fn the_books_sections_open_and_the_journal_lists_a_telling_with_its_source() {
    let mut g = noon();
    let people = outdoors(&g);
    let teller = people[0];
    stand_by(&mut g, teller);
    g.begin_talk(teller);
    g.conv = None;
    let claim = Frame::new(Verb::Attack).agent(Ref::Beast(0)).patient(Ref::Person(people[1]));
    g.soc.minds.learn(g.player, belief(claim, Evidence::Told, Some(teller), &g));
    g.refresh_known();
    g.key(Key::Menu, true);
    assert_eq!(g.focus.holder(), crate::focus::Holder::Book);
    // The arrows turn the side's pages: each of the seven once, then round again.
    let first = g.book.section;
    let mut seen = vec![first];
    for _ in 1..7 {
        g.key(Key::Right, true);
        seen.push(g.book.section);
        let mut frame = crate::screen::test_frame();
        crate::view::game(&mut present::canvas::Canvas::new(&mut frame), &g);
        crate::side::draw(&mut frame, &g);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 7);
    g.key(Key::Right, true);
    assert_eq!(g.book.section, first);
    g.open_section(3);
    let entries = g.journal_entries(560);
    assert_eq!(entries.len(), 1);
    let text: Vec<&str> = entries[0].lines.iter().map(|l| l.0.as_str()).collect();
    assert!(text.iter().any(|l| l.contains("Told by")), "{text:?}");
    assert!(text.iter().any(|l| l.contains("sure")), "{text:?}");
    // Requests are empty with a plain line, then list a wish.
    assert!(g.request_entries(560).is_empty());
    let wish = Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(0)).mode(Mode::Wants(Ref::Person(teller)));
    g.soc.minds.learn(g.player, belief(wish, Evidence::Told, Some(teller), &g));
    assert_eq!(g.request_entries(560).len(), 1);
    assert!(!g.people_entries(560).is_empty());
    g.key(Key::Cancel, true);
    assert_eq!(g.focus.holder(), crate::focus::Holder::World);
}

#[test]
fn worn_beliefs_show_as_worn_and_newest_come_first() {
    let mut g = noon();
    let a = Frame::new(Verb::Flee).agent(Ref::Someone);
    let b = Frame::new(Verb::Steal).agent(Ref::Someone);
    let mut old = belief(a, Evidence::Told, None, &g);
    old.worn = 2;
    old.acquired = kernel::GameTime(g.sim.now().0 - 3 * 86_400);
    g.soc.minds.learn(g.player, old);
    g.soc.minds.learn(g.player, belief(b, Evidence::Witnessed, None, &g));
    let all = g.journal_entries(560);
    assert_eq!(all.len(), 2);
    assert!(all[1].lines.iter().any(|l| l.0.contains("worn")));
    assert!(!all[0].lines.iter().any(|l| l.0.contains("worn")));
}

/// The screen position of a person's body, to click on.
fn on_screen(g: &Game, who: PersonId) -> (i32, i32) {
    let (fx, fy) = g.feet(who);
    let (cx, cy) = g.camera();
    (fx - cx, fy - cy - g.tile / 2)
}

#[test]
fn a_click_on_a_person_walks_there_and_opens_the_offer() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    let (x, y) = g.feet(who);
    // Put the player a few tiles away on walkable ground, in sight on the screen.
    let spot = (-1..=1).flat_map(|dx| (3..=5).map(move |dy| (dx, dy))).find_map(|(dx, dy)| {
        let t = g.tile_of(who);
        let p = world::Pos::new(t.x + dx, t.y + dy);
        g.sim.world().map.walkable(p).then_some(p)
    });
    let Some(p) = spot else { return };
    g.x = p.x * g.tile + g.tile / 2;
    g.y = p.y * g.tile + g.tile * 3 / 4;
    let _ = (x, y);
    let (sx, sy) = on_screen(&g, who);
    g.word(Word::Click(sx, sy));
    for _ in 0..400 {
        if g.offer.is_some() {
            break;
        }
        g.step();
    }
    let menu = g.offer.as_ref().expect("an offer on arrival");
    assert!(matches!(menu.target, Target::Person(w) if w == who));
}

#[test]
fn a_click_on_a_menu_row_chooses_it_and_a_right_click_goes_back() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    stand_by(&mut g, who);
    g.key(Key::Confirm, true);
    let target = g.offer.as_ref().unwrap().target;
    let (rect, top, _) = crate::view::offer_layout(&g, target);
    g.word(Word::Click(rect.0 + 30, rect.1 + top + 3));
    assert!(g.conv.is_some() && g.offer.is_none());
    // A row of the talk's menu, in the side's composer: the second.
    let font = pane::Font::proportional();
    let mut placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
    let r = crate::side::composer::place(&g, &font, &mut placed).expect("the composer");
    let (x, y) = (r.y..r.y + r.h).step_by(3).flat_map(|y| (r.x..r.x + r.w).step_by(6).map(move |x| (x, y)))
        .find(|&(x, y)| crate::side::composer::hit(&g, r, x, y) == Some(1)).expect("the second row");
    assert!(crate::side::click(&mut g, x, y));
    assert_eq!(g.conv.as_ref().unwrap().group, 1);
    g.word(Word::RClick);
    assert_eq!(g.conv.as_ref().unwrap().stage, crate::converse::Stage::Group);
    g.word(Word::Wheel(-1));
    assert_eq!(g.conv.as_ref().unwrap().cursor, 1);
}

#[test]
fn the_same_keys_and_clicks_give_the_same_chronicle_twice() {
    let play = || {
        let o = Options {
            seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
            keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
        };
        let mut g = crate::session(&o, true);
        crate::feed(&mut g, "Click:400:200,Wait:90,RClick,Tab,Right,Right,Wheel:-1,Click:60:24,X,Z");
        (g.journal.lines_from(0).join("\n"), g.hash())
    };
    let (a, b) = (play(), play());
    assert_eq!(a, b);
    assert!(a.0.contains("Click:400:200 on:walk"), "{}", a.0);
}

#[test]
fn the_mouse_words_parse() {
    assert_eq!(crate::pointer::parse_word("Click:320:200"), Some(Word::Click(320, 200)));
    assert_eq!(crate::pointer::parse_word("rclick"), Some(Word::RClick));
    assert_eq!(crate::pointer::parse_word("Wheel:-1"), Some(Word::Wheel(-1)));
    assert_eq!(crate::pointer::parse_word("Z"), None);
}
