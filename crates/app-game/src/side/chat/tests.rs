use know::fx::GistForms;
use super::*;
use kernel::PersonId;
use world::Params;

fn game() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

fn said(g: &mut Game, t: Thread, s: Source, who: Option<PersonId>, text: &str) {
    g.note_line(t, s, who, text.to_string(), None);
}

fn marked(c: &Chat) -> Vec<ThreadId> {
    c.threads().iter().filter(|t| t.unread > 0).map(|t| t.id).collect()
}

fn ids(c: &Chat) -> Vec<ThreadId> {
    c.threads().iter().map(|t| t.id).collect()
}

#[test]
fn threads_come_in_order_and_only_unseen_ones_carry_a_mark() {
    let mut g = game();
    let (a, b) = (PersonId(1), PersonId(2));
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
    said(&mut g, Thread::Board, Source::Read, None, "Bread is short.");
    said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
    let c = model(&g);
    assert_eq!(ids(&c), [ThreadId::Here, ThreadId::Person(1), ThreadId::Person(2), ThreadId::Board, ThreadId::Hints]);
    // Nothing has been had open yet: the newest line's thread is open and has no mark. What was
    // read is in the stream, so Here carries the mark and Board never does.
    assert_eq!(c.opened().id, ThreadId::Person(2));
    assert_eq!(marked(&c), [ThreadId::Here, ThreadId::Person(1)]);
    // Once a thread has been in view its lines no longer count; a later line does.
    for t in [Thread::Person(a), Thread::Board, Thread::Here, Thread::Person(b)] {
        g.side.see(&g, t);
    }
    let c = model(&g);
    assert!(marked(&c).is_empty(), "{:?} {:?}", marked(&c), c.threads().iter().map(|t| (t.id, t.unread, t.lines.len())).collect::<Vec<_>>());
    let me = g.player;
    said(&mut g, Thread::Person(a), Source::Said, Some(me), "And you.");
    let c = model(&g);
    assert_eq!(c.opened().id, ThreadId::Person(1));
    assert!(!marked(&c).contains(&ThreadId::Person(1)), "the open thread never has a mark");
    g.conv = None;
    said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Again.");
    g.side.see(&g, Thread::Person(b));
    let c = model(&g);
    assert_eq!(c.opened().id, ThreadId::Person(2));
    assert!(marked(&c).contains(&ThreadId::Person(1)));
    assert!(!marked(&c).contains(&ThreadId::Person(2)));
}

#[test]
fn a_person_in_talk_has_the_open_thread() {
    let mut g = game();
    let (a, b) = (PersonId(1), PersonId(2));
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
    said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
    assert_eq!(open_thread(&g), Thread::Person(b));
    g.begin_talk(a);
    assert_eq!(open_thread(&g), Thread::Person(a));
    assert_eq!(model(&g).opened().id, ThreadId::Person(1));
}

#[test]
fn an_unknown_speaker_is_never_named_and_a_far_talk_has_no_words() {
    let mut g = game();
    let who = (0..g.player.0).map(PersonId).find(|p| !g.known.named(*p)).unwrap();
    let name = g.sim.world().person(who).name.clone();
    said(&mut g, Thread::Here, Source::TooFar, Some(who), "");
    said(&mut g, Thread::Here, Source::Heard, Some(who), "The well is low.");
    said(&mut g, Thread::Person(who), Source::Heard, Some(who), "Good day.");
    let c = model(&g);
    let all: Vec<&chat::Line> = c.threads().iter().flat_map(|t| t.lines.iter()).collect();
    assert!(all.len() >= 3);
    for l in &all {
        for part in name.split_whitespace() {
            assert!(!l.speaker.split(|ch: char| !ch.is_alphabetic()).any(|w| w == part), "{l:?} names {part}");
        }
    }
    for t in c.threads() {
        for part in name.split_whitespace() {
            assert!(!t.title.split(|ch: char| !ch.is_alphabetic()).any(|w| w == part));
        }
    }
    let far = c.threads()[0].lines.iter().find(|l| l.text.contains("too far")).unwrap();
    assert!(far.text.len() < 24 && !far.text.contains("well"), "{}", far.text);
    // A far line that the record holds with words still shows none.
    let mut h = game();
    h.note_line(Thread::Here, Source::TooFar, Some(who), "secret words".to_string(), None);
    let c = model(&h);
    assert!(c.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.contains("secret")));
}

#[test]
fn identical_remarks_in_one_hour_show_once_with_a_count_and_a_different_line_splits_the_run() {
    let mut g = game();
    let a = PersonId(1);
    for _ in 0..5 {
        said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
    }
    let texts = |g: &Game| -> Vec<String> { model(g).threads()[0].lines.iter().map(|l| l.text.clone()).collect() };
    assert_eq!(texts(&g), ["Fine weather. x5"]);
    said(&mut g, Thread::Here, Source::Heard, Some(a), "Rain soon.");
    said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
    said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
    assert_eq!(texts(&g), ["Fine weather. x5", "Rain soon.", "Fine weather. x2"]);
    // The record keeps every line.
    assert_eq!(g.lines.today().len(), 8);
    // Another speaker's words are not the same remark.
    said(&mut g, Thread::Here, Source::Heard, Some(PersonId(2)), "Fine weather.");
    assert_eq!(texts(&g).len(), 4);
    // A run is only within one game hour.
    let mut h = game();
    for second in [10, 20, 3700] {
        h.lines.push(Line { day: 0, second, thread: Thread::Here, source: Source::Heard, speaker: Some(a), text: "Hm.".into(), claim: None });
    }
    assert_eq!(texts(&h), ["Hm. x2", "Hm."]);
}

#[test]
fn earlier_days_make_one_line() {
    let mut g = game();
    assert!(model(&g).threads()[0].lines.is_empty());
    for second in [1, 2] {
        g.lines.push(Line { day: 0, second, thread: Thread::Here, source: Source::Saw, speaker: None, text: "x".into(), claim: None });
    }
    g.lines.push(Line { day: 1, second: 1, thread: Thread::Here, source: Source::Saw, speaker: None, text: "y".into(), claim: None });
    let c = model(&g);
    assert_eq!(c.threads()[0].lines[0].text, "Earlier days: 2 lines; see the journal");
    assert_eq!(c.threads()[0].lines.len(), 2);
}

/// Forty beliefs of the player's, one per day: the load of the timing below.
fn forty_beliefs(g: &mut Game) {
    for i in 0..40u32 {
        let claim = world::Gist::new("Flee").agent(world::Who::Person(PersonId(i % 14 + 1))).on(world::Moment::Day(i));
        let acquired = g.sim.now();
        g.soc.minds.learn(g.player, know::fx::Belief { claim, confidence: kernel::Unit::from_percent(80), evidence: world::Evidence::Told, teller: None, via: None, hops: 1, acquired, worn: 0 });
    }
}

/// The time of the chat's model and of the book's three pages on a game with forty beliefs
/// (docs/lingua.md 13.5, step 3G1f). Run in release: `cargo test --release -p app-game --features probe -- --ignored --nocapture models_timed`.
#[test]
#[ignore]
fn models_timed_with_forty_beliefs() {
    let mut g = game();
    forty_beliefs(&mut g);
    let mut n = 0;
    let t = std::time::Instant::now();
    for _ in 0..1000 {
        n += model(&g).threads().len();
    }
    eprintln!("chat model, 1000 calls: {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for _ in 0..1000 {
        n += g.journal_entries(560).len() + g.people_entries(560).len() + g.request_entries(560).len();
    }
    eprintln!("book pages, 1000 calls: {:?}", t.elapsed());
    assert!(n > 0);
}

/// Draws the side and gives back the frame.
fn drawn(g: &Game) -> platform::Frame {
    let mut frame = crate::screen::test_frame();
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(250);
    super::super::draw(&mut frame, g);
    frame
}

fn lines_rect(g: &Game) -> pane::Rect {
    let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
    pane::layout::find(&placed, "lines").unwrap().rect
}

#[test]
fn the_wheel_scrolls_the_chat_and_stops_at_the_first_line() {
    let mut g = game();
    for i in 0..30 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    let r = lines_rect(&g);
    g.pointer.shown = true;
    (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + r.h / 2);
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 0);
    g.wheel(2);
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 2);
    g.wheel(-1);
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 1);
    for _ in 0..40 {
        g.wheel(5);
        drawn(&g);
    }
    assert_eq!(g.side.scroll.get(), 29, "the first of thirty lines");
    // Another thread starts at the newest line again.
    said(&mut g, Thread::Person(PersonId(1)), Source::Heard, Some(PersonId(1)), "a note");
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 0);
}

#[test]
fn the_stream_is_one_list_in_the_order_of_the_record() {
    let mut g = game();
    let (a, b) = (PersonId(1), PersonId(2));
    said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
    said(&mut g, Thread::Board, Source::Read, None, "Bread is short.");
    said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
    said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
    let c = model(&g);
    let stream: Vec<&str> = c.threads().iter().find(|t| t.id == ThreadId::Here).unwrap().lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(stream, ["Fine weather.", "Good day.", "Read: Bread is short.", "Well met.", "A cart goes by."]);
    // The newest line is in Here, so Here is the open thread.
    assert_eq!(c.opened().id, ThreadId::Here);
}

#[test]
fn no_hint_lines_in_the_dock_stream() {
    let mut g = game();
    said(&mut g, Thread::Hints, Source::Hint, None, "Press H for the hints.");
    said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
    let c = model(&g);
    assert!(c.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.contains("Press H")), "{:?}", c.threads());
    let stream = &c.threads()[0].lines;
    assert_eq!(stream.len(), 1);
    assert_eq!(stream[0].text, "A cart goes by.");
    // The record keeps the hint; only the dock leaves it out.
    assert!(g.lines.today().iter().any(|l| l.source == Source::Hint));
}

#[test]
fn calls_and_seen_lines_keep_their_own_sources() {
    let mut g = game();
    let me = g.player;
    said(&mut g, Thread::Here, Source::Said, Some(me), "call: Bread is ready!");
    said(&mut g, Thread::Here, Source::Said, Some(me), "Hello.");
    said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
    let c = model(&g);
    let lines = &c.threads()[0].lines;
    assert_eq!(lines.iter().map(|l| l.source).collect::<Vec<_>>(), [chat::Source::Called, chat::Source::Said, chat::Source::Seen]);
    assert_eq!(lines[1].speaker, "You");
}

#[test]
fn page_keys_move_the_stream_by_a_page_and_stop_at_the_newest() {
    let mut g = game();
    for i in 0..30 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    drawn(&g); // the first draw starts the scroll of this thread at the newest line
    page(&g, false);
    assert_eq!(g.side.scroll.get(), PAGE_LINES);
    page(&g, false);
    assert_eq!(g.side.scroll.get(), 2 * PAGE_LINES);
    page(&g, true);
    assert_eq!(g.side.scroll.get(), PAGE_LINES);
    page(&g, true);
    page(&g, true);
    assert_eq!(g.side.scroll.get(), 0, "never below the newest line");
    for _ in 0..4 {
        page(&g, false);
    }
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 29, "the widget keeps the view on the first of thirty lines");
}

fn over_the_lines(g: &mut Game) {
    let r = lines_rect(g);
    g.pointer.shown = true;
    (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + r.h / 2);
}

fn here(g: &Game) -> Vec<String> {
    model(g).threads()[0].lines.iter().map(|l| l.text.clone()).collect()
}

#[test]
fn history_keeps_every_line() {
    let mut g = game();
    for i in 0..150 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    let all = here(&g);
    assert_eq!(all.len(), 150, "no line is dropped from the history");
    assert_eq!((all[0].as_str(), all[149].as_str()), ("thing 0", "thing 149"));
    // The view can go back to the first line, past what one draw shows at most.
    over_the_lines(&mut g);
    drawn(&g);
    for _ in 0..80 {
        g.wheel(3);
        drawn(&g);
    }
    assert_eq!(g.side.scroll.get(), 149);
}

#[test]
fn wheel_scrolls_the_history() {
    let mut g = game();
    for i in 0..40 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    over_the_lines(&mut g);
    let bottom = drawn(&g);
    g.wheel(3);
    let back = drawn(&g);
    assert_eq!(g.side.scroll.get(), 3);
    assert!(bottom.pixels != back.pixels, "the lines move");
    // A pointer elsewhere leaves the history where it is.
    g.pointer.shown = false;
    g.wheel(3);
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 3);
    // PageUp and PageDown move it by a page while the chat has the keys.
    g.focus.give(crate::focus::Holder::Chat);
    g.key(platform::Key::PageUp, true);
    assert_eq!(g.side.scroll.get(), 3 + PAGE_LINES);
}

#[test]
fn a_new_line_snaps_when_at_the_bottom() {
    let mut g = game();
    for i in 0..20 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    drawn(&g);
    said(&mut g, Thread::Here, Source::Saw, None, "a newer thing");
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 0, "still at the newest line, which is the new one");
}

#[test]
fn a_new_line_does_not_snap_when_scrolled_up() {
    let mut g = game();
    for i in 0..20 {
        said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
    }
    over_the_lines(&mut g);
    drawn(&g);
    g.wheel(3);
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 3);
    said(&mut g, Thread::Here, Source::Saw, None, "a newer thing");
    said(&mut g, Thread::Here, Source::Saw, None, "and another");
    drawn(&g);
    assert_eq!(g.side.scroll.get(), 5, "the same lines stay in view, two more lie below");
}

#[test]
fn typewriter_reveals_by_frame_and_a_key_completes() {
    let mut g = game();
    let a = PersonId(1);
    let words = "Good day to you, friend.";
    let shown = |g: &Game| here(g).last().cloned().unwrap();
    // Off by default: the whole line at once.
    g.side.tick(&g.lines);
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), words);
    g.side.tick(&g.lines);
    assert_eq!(shown(&g), words);
    // On: a prefix that grows with the frames.
    let mut g = game();
    g.side.typewriter.set(true);
    g.side.tick(&g.lines);
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), words);
    g.side.tick(&g.lines);
    assert_eq!(shown(&g), "G");
    for _ in 0..10 {
        g.side.tick(&g.lines);
    }
    assert_eq!(shown(&g), "Good d", "one letter in {FRAMES_PER_LETTER} frames");
    // The same frames give the same prefix.
    let mut h = game();
    h.side.typewriter.set(true);
    h.side.tick(&h.lines);
    said(&mut h, Thread::Person(a), Source::Heard, Some(a), words);
    for _ in 0..11 {
        h.side.tick(&h.lines);
    }
    assert_eq!(shown(&h), "Good d");
    // A key completes it; so does waiting long enough.
    g.key(platform::Key::PageUp, true);
    assert_eq!(shown(&g), words);
    for _ in 0..3 {
        g.side.tick(&g.lines);
    }
    assert_eq!(shown(&g), words, "it stays whole");
    for _ in 0..200 {
        h.side.tick(&h.lines);
    }
    assert_eq!(shown(&h), words);
    // The player's own line is never typed out; a click completes too.
    let me = g.player;
    said(&mut g, Thread::Person(a), Source::Said, Some(me), "Well met.");
    g.side.tick(&g.lines);
    assert_eq!(shown(&g), "Well met.");
    said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Come in.");
    g.side.tick(&g.lines);
    assert_eq!(shown(&g), "C");
    g.click(1, 1);
    assert_eq!(shown(&g), "Come in.");
}

#[test]
fn the_speaker_has_a_portrait() {
    let mut g = game();
    let me = g.player;
    let known = (0..me.0).map(PersonId).find(|p| g.known.named(*p));
    let stranger = (0..me.0).map(PersonId).find(|p| !g.known.named(*p)).unwrap();
    said(&mut g, Thread::Here, Source::Said, Some(me), "Hello.");
    said(&mut g, Thread::Here, Source::Heard, Some(stranger), "Good day.");
    if let Some(k) = known {
        said(&mut g, Thread::Here, Source::Heard, Some(k), "Well met.");
    }
    let c = model(&g);
    let lines = &c.threads()[0].lines;
    let mine = c.portrait(lines[0].who.expect("you are known to yourself")).expect("a portrait");
    assert_eq!((mine.w, mine.px.len()), (10, 100));
    assert!(mine.px.iter().any(|&p| p != mine.clear), "the figure is in it");
    assert_eq!(lines[1].who, None, "a stranger is described, not shown");
    if known.is_some() {
        assert!(c.portrait(lines[2].who.unwrap()).is_some());
    }
}

#[test]
fn the_chat_draws_only_inside_its_rectangles() {
    let empty = game();
    let mut full = game();
    for i in 0..60 {
        let t = if i % 3 == 0 { Thread::Person(PersonId(1 + i % 5)) } else { Thread::Here };
        said(&mut full, t, Source::Heard, Some(PersonId(1 + i % 5)), "A long remark about the weather, the well and the bread that wraps over a few lines of the chat.");
    }
    let placed = crate::screen::solve(empty.screen.table, empty.screen.frame).unwrap();
    let rects: Vec<pane::Rect> = ["threads", "lines"].iter().map(|id| pane::layout::find(&placed, id).unwrap().rect).collect();
    let (a, b) = (drawn(&empty), drawn(&full));
    let w = platform::DEFAULT_W as i32;
    let inside = |x: i32, y: i32| rects.iter().any(|r| x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h);
    let mut changed = 0;
    for y in 0..platform::DEFAULT_H as i32 {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if a.pixels[i] != b.pixels[i] {
                assert!(inside(x, y), "the chat drew at {x},{y}");
                changed += 1;
            }
        }
    }
    assert!(changed > 0);
}
