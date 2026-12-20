use know::fx::GistForms;
use super::*;
use crate::lines::{Source, Thread};
use crate::screen::Screen;
use pane::{FrameSurface, Input, Painter, Pointer, Theme};
use present::canvas::Canvas;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

fn split() -> Screen {
    Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()
}

/// The same table at a smaller frame.
fn small() -> Screen {
    Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap()
}

/// The baseline's talk shots: the register's rows down to a person, then into the talk.
const TALK: &str = "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z";
const REPLY: &str = "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Z,Z,Z";

/// Plays keys one at a time, drawing each frame as the game shows it in between.
fn played(list: &[&str], keys: &str, chosen: Screen) -> Game {
    let mut g = crate::session(&crate::parse_options(&args(list)), false);
    let mut frame = platform::Frame::new(chosen.frame.w as usize, chosen.frame.h as usize);
    g.screen = chosen;
    for token in keys.split(',') {
        crate::feed(&mut g, token);
        crate::view::game(&mut Canvas::new(&mut frame), &g);
        crate::side::draw(&mut frame, &g);
    }
    g
}

#[test]
fn every_demo_script_of_the_baseline_gives_the_same_digest_at_two_frame_sizes() {
    let evening = [
        "choose:Wait,choose:Dawn,choose:Finish",
        "choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
        "choose:Rent,choose:Wait,choose:Dawn,choose:Finish",
        "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish",
        "choose:Promise,choose:Wait,choose:Dawn,choose:Finish",
        "Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish",
    ];
    for seed in ["2", "127"] {
        let rows = evening.iter().map(|s| ("evening", *s)).chain([("week", evening[0])]);
        for (mode, script) in rows {
            let o = crate::parse_options(&args(&["--seed", seed, "--demo", mode, "--scenario", script]));
            let run = |s: Screen| crate::try_play_in(&o, s).expect("scripted play");
            let (a, b) = (run(split()), run(small()));
            assert_eq!(a.hash(), b.hash(), "{seed} {mode} {script}");
            assert_eq!(a.winter_summary(), b.winter_summary(), "{seed} {mode} {script}");
        }
    }
}

#[test]
fn a_talk_by_the_keys_of_the_shots_gives_the_same_state_at_two_frame_sizes() {
    let demo = ["--seed", "1", "--demo", "evening"];
    let a = played(&demo, REPLY, split());
    let b = played(&demo, REPLY, small());
    assert!(a.conv.is_some() && b.conv.is_some(), "the keys reach a talk");
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.sim.now(), b.sim.now());
    // The talk is in the side, with the world beside it.
    assert!(shown(&a) && shown(&b));
    assert_eq!(a.focus.holder(), Holder::Composer);
    assert_eq!(b.focus.holder(), Holder::Composer);
}

#[test]
fn a_group_talk_gives_the_same_state_at_two_frame_sizes() {
    use crate::game::Offer;
    let tap = |g: &mut Game, k: Key| {
        g.key(k, true);
        g.key(k, false);
    };
    // As the group conversation's own test plays it: listen, join, address, share, leave.
    let run = |s: Screen| {
        let mut g = Game::start(&world::Params { seed: 122, size: 44, people: 16, ..world::Params::default() }, 32, crate::journal::Journal::off());
        g.life.enable_group_conversations();
        g.catch_up_town(6 * 3600 + 70 * 60);
        g.place_player("board");
        g.screen = s;
        let claim = g.hunt_claim();
        let now = g.sim.now();
        g.soc.minds.learn(g.player, know::fx::Belief {
            claim, confidence: kernel::Unit::ONE, evidence: world::Evidence::Own, teller: None, via: None,
            hops: 0, acquired: now, worn: 0,
        });
        let target = g.target().expect("the group and its board are in reach");
        tap(&mut g, Key::Confirm);
        let listen = g.offers(target).iter().position(|o| *o == Offer::Listen).expect("Listen is offered");
        for _ in 0..listen {
            tap(&mut g, Key::Down);
        }
        tap(&mut g, Key::Confirm);
        assert!(g.conv.as_ref().is_some_and(|c| c.group_id.is_some()), "the group opens");
        assert!(shown(&g), "a group talk is in the side");
        for k in [Key::Down, Key::Confirm, Key::Down, Key::Confirm, Key::Confirm] {
            tap(&mut g, k);
        }
        let row = g.menu().iter().position(|r| matches!(&r.pick, crate::converse::Pick::GroupClaim(f) if *f.gist() == claim)).expect("the claim is a row");
        for _ in 0..row {
            tap(&mut g, Key::Down);
        }
        tap(&mut g, Key::Confirm);
        tap(&mut g, Key::Confirm);
        let id = g.conv.as_ref().and_then(|c| c.group_id).expect("still in the group");
        assert!(g.lines.in_thread(Thread::Group(id)).any(|l| l.source == Source::Said), "the player's turn is a line of the group's thread");
        assert_eq!(super::super::chat::open_thread(&g), Thread::Group(id));
        tap(&mut g, Key::Cancel);
        assert!(g.conv.is_none());
        (g.hash(), g.sim.now())
    };
    assert_eq!(run(split()), run(small()));
}

#[test]
fn esc_at_the_first_stage_takes_leave_and_the_reply_lands_in_the_thread() {
    let demo = ["--seed", "1", "--demo", "evening"];
    let mut g = played(&demo, TALK, split());
    let who = g.conv.as_ref().expect("a talk").who;
    assert_eq!(g.conv.as_ref().unwrap().stage, Stage::Group);
    // The greeting's reply is the newest line of the person's thread, which the chat has open.
    let chat = super::super::chat::model(&g);
    assert_eq!(super::super::chat::open_thread(&g), Thread::Person(who));
    let line = &g.conv.as_ref().unwrap().line;
    assert_eq!(chat.opened().lines.last().map(|l| &l.text), Some(line));
    let before = g.lines.in_thread(Thread::Person(who)).count();
    let exchanges = g.conv.as_ref().unwrap().talk.exchanges();
    crate::feed(&mut g, "X");
    let c = g.conv.as_ref().expect("the leave-taking is answered first");
    assert_eq!(c.stage, Stage::Over);
    assert_eq!(c.talk.exchanges(), exchanges + 1);
    let new: Vec<_> = g.lines.in_thread(Thread::Person(who)).skip(before).collect();
    assert!(new.iter().any(|l| l.source == Source::Heard && l.text == c.line), "{new:?}");
    crate::feed(&mut g, "X");
    assert!(g.conv.is_none());
    assert_eq!(g.focus.holder(), Holder::World);
}

#[test]
fn tab_lends_the_chat_the_keys_and_the_talk_waits() {
    let demo = ["--seed", "1", "--demo", "evening"];
    let mut g = played(&demo, TALK, split());
    let cursor = g.conv.as_ref().unwrap().cursor;
    crate::feed(&mut g, "Tab");
    assert_eq!(g.focus.holder(), Holder::Chat);
    crate::feed(&mut g, "Down,Up,Right");
    assert_eq!(g.conv.as_ref().unwrap().cursor, cursor, "the chat's keys do not move the talk");
    assert!(g.side.pick.get().is_some());
    crate::feed(&mut g, "Esc");
    assert_eq!(g.focus.holder(), Holder::Composer);
    assert!(g.side.pick.get().is_none());
    crate::feed(&mut g, "Down");
    assert_eq!(g.conv.as_ref().unwrap().cursor, cursor + 1);
}

/// Draws the composer alone into a frame filled with a sentinel.
fn drawn(g: &Game, frame_size: (i32, i32), r: Rect) -> platform::Frame {
    let mut frame = platform::Frame::new(frame_size.0 as usize, frame_size.1 as usize);
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(250);
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(1, &colors);
    let font = Font::proportional();
    let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
    let mut surface = FrameSurface::new(&mut frame);
    let mut painter = Painter::new(&mut surface);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, Rect::new(0, 0, frame_size.0, frame_size.1), false);
    draw(&mut ui, r, g, true);
    frame
}

#[test]
fn the_composer_draws_only_inside_its_rectangle_and_shows_the_cursor() {
    let demo = ["--seed", "1", "--demo", "evening"];
    let font = Font::proportional();
    // The first stage, the acts of "Tell" and its long list of topics.
    for keys in [TALK, "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Down,Z", "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Down,Z,Z"] {
        let mut g = played(&demo, keys, split());
        assert!(talking(&g), "{keys}");
        let n = g.menu().len();
        for (w, h) in [(640, 480), (960, 540), (1280, 720)] {
            g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            let mut placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
            let r = place(&g, &font, &mut placed).expect("the composer shows");
            let side = g.screen.side;
            assert!(side.contains(r.x, r.y) && side.contains(r.x + r.w - 1, r.y + r.h - 1), "{w}x{h}: the composer lies in the side");
            let dock = g.screen.dock.expect("the table has a dock");
            assert!(r.y + r.h <= dock.y, "{w}x{h}: the dock stays in view");
            for cursor in [0, n / 2, n - 1] {
                g.conv.as_mut().unwrap().cursor = cursor;
                let f = drawn(&g, (w, h), r);
                for y in 0..h {
                    for x in 0..w {
                        if !r.contains(x, y) {
                            assert_eq!(f.pixels[(y * w + x) as usize], 250, "{keys} {w}x{h}: drawn at {x},{y}");
                        }
                    }
                }
                let body = body_of(&g, &font, r);
                let (m, start) = model(&g, &font, body);
                assert_eq!(start + m.chosen, cursor, "{keys} {w}x{h}: the cursor's row shows");
                let shown = widgets::composer_rows(&font, &m.options, chip_w(r.w)).len() as i32;
                assert!(body_extra(&font) + shown * CHIP_ROW <= body.h, "{keys} {w}x{h}: {shown} rows in {}", body.h);
                if r.h >= wanted(&g, &font, r.w) {
                    assert_eq!(m.options.len(), n, "{keys} {w}x{h}: every row shows when there is room");
                }
                assert!(font.measure_as(&m.hint, Role::Body) <= body.w - 12, "{keys} {w}x{h}: the help fits");
            }
        }
    }
}

#[test]
fn the_notes_and_the_question_wrap_whole_at_the_side_widths() {
    let font = Font::proportional();
    let mut g = played(&["--seed", "2", "--demo", "evening"], TALK, small());
    g.conv.as_mut().unwrap().overheard = (0..4).map(kernel::PersonId).collect();
    for w in [256, 384, 512] {
        let words = |ls: &[String]| ls.join(" ").split_whitespace().map(str::to_string).collect::<Vec<_>>();
        let note_words: Vec<String> = note(&g).split_whitespace().map(str::to_string).collect();
        assert_eq!(words(&note_lines(&g, &font, w)), note_words, "{w}: the note is whole");
        let ask: Vec<String> = question(&g).split_whitespace().map(str::to_string).collect();
        assert_eq!(words(&question_lines(&g, &font, w)), ask, "{w}: the question is whole");
        for l in note_lines(&g, &font, w).iter().chain(question_lines(&g, &font, w).iter()) {
            assert!(!l.ends_with("..") && font.measure_as(l, Role::Body) <= w - 12, "{w}: {l}");
        }
    }
}

#[test]
fn the_chat_changes_thread_and_a_line_with_a_claim_opens_its_journal_entry() {
    let tap = |g: &mut Game, k: Key| {
        g.key(k, true);
        g.key(k, false);
    };
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    let claim = g.hunt_claim();
    let now = g.sim.now();
    g.soc.minds.learn(g.player, know::fx::Belief {
        claim, confidence: kernel::Unit::ONE, evidence: world::Evidence::Own, teller: None, via: None,
        hops: 0, acquired: now, worn: 0,
    });
    let who = kernel::PersonId(1);
    g.note_line(Thread::Person(who), Source::Heard, Some(who), "They say the boar is dead.".into(), Some(claim));
    g.note_line(Thread::Board, Source::Read, None, "A note.".into(), None);
    tap(&mut g, Key::Menu);
    tap(&mut g, Key::Menu);
    assert_eq!(g.focus.holder(), Holder::Chat);
    assert_eq!(super::super::chat::open_thread(&g), Thread::Board);
    // Enter on a thread whose lines carry no claim does nothing.
    tap(&mut g, Key::Confirm);
    assert_eq!(g.focus.holder(), Holder::Chat);
    tap(&mut g, Key::Left);
    assert_eq!(super::super::chat::open_thread(&g), Thread::Person(who));
    tap(&mut g, Key::Right);
    tap(&mut g, Key::Right);
    assert_eq!(super::super::chat::open_thread(&g), Thread::Hints);
    tap(&mut g, Key::Right);
    assert_eq!(super::super::chat::open_thread(&g), Thread::Here, "round again");
    tap(&mut g, Key::Right);
    tap(&mut g, Key::Confirm);
    assert_eq!(g.focus.holder(), Holder::Book);
    assert_eq!(super::super::book::tab(&g), 4);
    assert_eq!(g.focus.row, 0, "the newest belief is the journal's first entry");
    assert_eq!(g.side.pick.get(), None, "the picked thread is forgotten with the keys");
}
