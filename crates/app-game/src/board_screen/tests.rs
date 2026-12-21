use super::*;
use crate::screen::Screen;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// A game at the board, the board open on its first tab, with every paper shown.
fn at_board() -> Game {
    let mut g = crate::session_old(&crate::parse_options(&args(&["--at", "board", "--board", "12"])), false);
    crate::feed(&mut g, "Z,Z");
    assert!(g.reading.is_some(), "the board is open");
    g
}

/// Opens a tab and puts the cursor on the first paper whose note satisfies `want`.
fn cursor_on(g: &mut Game, tab: usize, want: impl Fn(&town::Note) -> bool) -> usize {
    g.open_tab(tab);
    let k = g.papers().iter().position(|p| want(&g.board.notes[p.note])).expect("such a paper on the board");
    g.reading = Some(k);
    g.board_cursor().unwrap()
}

#[test]
fn tabs_filter_by_category() {
    let mut g = at_board();
    assert_eq!(Section::ALL.map(|s| tab_title(s, false)), ["News and rumours", "Jobs", "Requests", "Market"]);
    let mut seen = 0;
    for (tab, s) in Section::ALL.into_iter().enumerate() {
        g.open_tab(tab);
        assert_eq!(crate::notices::section(&g), s);
        let papers = g.papers();
        let held = g.board.notes.iter().filter(|n| n.section == s).count();
        assert_eq!(papers.len(), held.min(12), "{s:?}: every paper of the section, and only those");
        assert!(papers.iter().all(|p| g.board.notes[p.note].section == s), "{s:?}");
        seen += papers.len();
    }
    assert_eq!(seen, g.board.notes.len(), "the four tabs hold all the papers");
    // Left and Right walk the tabs by key.
    g.open_tab(0);
    crate::feed(&mut g, "Right,Right");
    assert_eq!(g.board_tab, 2);
    crate::feed(&mut g, "Left,Left,Left");
    assert_eq!(g.board_tab, 3);
}

#[test]
fn a_new_notice_is_marked_until_read() {
    let mut g = at_board();
    let marked: Vec<u32> = g.papers().iter().filter(|p| p.marked).map(|p| p.id).collect();
    assert!(marked.len() >= 2, "papers posted lately are marked: {marked:?}");
    let k = g.papers().iter().position(|p| p.marked).unwrap();
    g.reading = Some(k);
    let id = g.papers()[k].id;
    crate::feed(&mut g, "Z");
    let after = g.papers();
    assert!(!after[k].marked && after[k].read, "reading takes the mark away");
    assert_eq!(after.iter().filter(|p| p.marked).count(), marked.len() - 1, "the others keep theirs");
    // Put the board away and come back: what was read stays unmarked, and so does what was looked at.
    crate::feed(&mut g, "X,X");
    assert_eq!(g.reading, None);
    assert_eq!(g.board_view.seen, Some(g.sim.now().day() as u32));
    crate::feed(&mut g, "Z,Z");
    assert!(g.papers().iter().all(|p| p.id != id || !p.marked));
    // A paper posted after the player last looked is marked again.
    let today = g.sim.now().day() as u32;
    let newest = g.board.notes.iter().position(|n| n.section == Section::News).unwrap();
    g.board.notes[newest].day = today + 1;
    g.board.notes[newest].read = false;
    assert!(g.papers().iter().any(|p| p.note == newest && p.marked));
}

#[test]
fn note_writes_the_journal() {
    let mut g = at_board();
    let i = cursor_on(&mut g, 0, |_| true);
    let text = g.board.notes[i].text.clone();
    let (before, page) = (g.diary.len(), g.journal_entries(560).len());
    crate::feed(&mut g, "J");
    let entries = g.journal_entries(560);
    assert_eq!(entries.len(), page + 1);
    let top: String = entries[0].lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" ");
    assert!(top.starts_with("From the board") && top.contains(text.split_whitespace().next().unwrap()), "{top}");
    assert!(g.papers().iter().find(|p| p.note == i).unwrap().noted);
    assert!(!g.board.notes[i].read, "noting does not read");
    // Once only.
    crate::feed(&mut g, "J");
    assert_eq!(g.diary.len(), before + 1);
}

#[test]
fn accept_takes_the_job() {
    let mut g = at_board();
    let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
    let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
    // Not before reading.
    crate::feed(&mut g, "T");
    assert!(g.life.request(id).unwrap().terms_of(g.player).is_none(), "an unread paper is not taken up");
    crate::feed(&mut g, "Z,T");
    let t = g.life.request(id).unwrap().terms_of(g.player).expect("terms were made");
    assert_eq!(t.answer, Answer::Agree, "the posted reward is offered, and the author takes it");
    assert!(g.request_lines().iter().any(|e| e.iter().any(|(l, _)| l.contains("You agreed"))), "the book's requests page says so");
    // A second time says it is done already and changes nothing.
    crate::feed(&mut g, "T");
    assert_eq!(g.life.request(id).unwrap().terms.len(), 1);
}

#[test]
fn read_note_accept_are_distinct() {
    let mut g = at_board();
    let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
    let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
    let state = |g: &Game| (g.board.notes[i].read, g.diary.len(), g.life.request(id).unwrap().terms.len());
    assert_eq!(state(&g), (false, state(&g).1, 0));
    let base = state(&g).1;
    // E reads: the paper is read and open; nothing is written or taken up.
    crate::feed(&mut g, "E");
    assert_eq!(state(&g), (true, base, 0));
    assert!(g.open_paper().is_some());
    // J notes: the journal gains a line; nothing is taken up.
    crate::feed(&mut g, "J");
    assert_eq!(state(&g), (true, base + 1, 0));
    // T accepts: terms are made; the journal does not change.
    crate::feed(&mut g, "T");
    assert_eq!(state(&g), (true, base + 1, 1));
    // Accept is for jobs and requests only: on the news it does nothing.
    let n = cursor_on(&mut g, 0, |_| true);
    let terms = |g: &Game| g.life.requests().iter().map(|r| r.terms.len()).sum::<usize>();
    let before = terms(&g);
    crate::feed(&mut g, "Z,T");
    assert!(g.board.notes[n].read);
    assert_eq!(terms(&g), before);
    assert!(g.toast.as_ref().is_some_and(|(t, _)| t.contains("nothing to take up")), "{:?}", g.toast);
}

#[test]
fn the_screen_stays_in_the_world_at_both_sizes_and_a_paper_goes_back_by_key() {
    for (w, h) in [(960, 540), (640, 480)] {
        let mut g = at_board();
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        crate::feed(&mut g, "Z");
        let l = layout(&g, &Font::proportional());
        let v = g.screen.world;
        let within = |r: Rect| r.x >= v.x && r.y >= v.y && r.x + r.w <= v.x + v.w && r.y + r.h <= v.y + v.h;
        assert!(within(l.win), "{w}x{h}: {:?} in {v:?}", l.win);
        assert!(l.shown.iter().all(|(_, r)| within(*r)));
        assert!(l.shown.iter().any(|(k, _)| *k == l.cursor), "the cursor's paper shows");
    }
    let mut g = at_board();
    crate::feed(&mut g, "Z");
    assert!(g.open_paper().is_some());
    crate::feed(&mut g, "Backspace");
    assert!(g.open_paper().is_none() && g.reading.is_some(), "Backspace puts the paper back on the cork");
    crate::feed(&mut g, "Z,E");
    assert!(g.open_paper().is_none(), "E on an open paper puts it back");
    crate::feed(&mut g, "Z,X");
    assert_eq!(g.reading, None, "Esc puts the board away, an open paper with it");
    assert!(g.open_paper().is_none());
}

#[test]
fn the_author_is_shown_as_the_player_knows_them() {
    let font = Font::proportional();
    let g0 = at_board();
    let mut g = g0;
    let who = g.board.notes.iter().filter_map(|n| n.author).find(|&a| !g.known.named(a)).expect("an unnamed author");
    let first = g.sim.world().person(who).name.split(' ').next().unwrap().to_string();
    assert!(!author_label(&g, &font, who, 40).contains(&first));
    g.known.introduce(who, crate::known::How::Seen, 0);
    assert_eq!(author_label(&g, &font, who, 40), first);
}

#[test]
fn every_tab_and_an_open_paper_draw_inside_the_world() {
    for (w, h) in [(960, 540), (640, 480)] {
        let mut g = at_board();
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        let v = g.screen.world;
        for tab in 0..4 {
            for open in [false, true] {
                g.open_tab(tab);
                if open {
                    crate::feed(&mut g, "Z");
                }
                let mut frame = platform::Frame::new(w as usize, h as usize);
                present::palette::apply(&present::palette::PALETTES[0], &mut frame);
                frame.pixels.fill(250);
                crate::windows::draw(&mut frame, &g);
                let outside = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| !v.contains(x, y));
                assert!(outside.into_iter().all(|(x, y)| frame.pixels[(y * w + x) as usize] == 250), "{w}x{h} tab {tab}");
                assert!(frame.pixels.iter().any(|&p| p != 250));
            }
        }
    }
}

/// The words of the toast now showing.
fn toast_of(g: &Game) -> String {
    g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default()
}

/// The first paper of `tab` that stands for a piece of work.
fn work_paper(g: &mut Game, tab: usize) -> Option<usize> {
    g.open_tab(tab);
    let k = g.papers().iter().position(|p| p.opp.is_some())?;
    g.reading = Some(k);
    Some(k)
}

#[test]
fn the_jobs_tab_lists_one_card_per_opportunity() {
    let mut g = at_board();
    let ops = g.opportunities();
    let ids: Vec<_> = ops.iter().map(|o| o.id).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "one entry for one piece of work, by id");
    for tab in [1, 2] {
        g.open_tab(tab);
        let cards: Vec<_> = g.papers().iter().filter_map(|p| p.opp).collect();
        assert!(cards.iter().all(|id| ids.contains(id)), "every card is an opportunity");
        let mut once = cards.clone();
        once.dedup();
        assert_eq!(once.len(), cards.len(), "no piece of work on two cards");
    }
}

#[test]
fn an_unmet_author_shows_the_posted_portrait_not_the_personal_one() {
    use crate::known::How;
    let mut g = at_board();
    let who = kernel::PersonId(1);
    g.known = Default::default();
    assert!(!posted_only(&g, who), "nothing known: the plain frame with a question mark");
    g.known.hear_name(who, How::Board, 0);
    assert!(posted_only(&g, who), "read of on the board: drawn as posted");
    g.known.met(who, 0);
    assert!(!posted_only(&g, who) && met(&g, who), "met in person: the personal portrait");
}

#[test]
fn accept_needs_the_paper_read() {
    let mut g = at_board();
    let tab = [1, 2].into_iter().find(|&t| work_paper(&mut g, t).is_some()).expect("work on the board");
    let k = work_paper(&mut g, tab).unwrap();
    let i = g.board_cursor().unwrap();
    g.board.notes[i].read = false;
    g.board_accept();
    assert!(toast_of(&g).starts_with("Read it first"), "{}", toast_of(&g));
    assert!(g.took.is_empty());
    assert_eq!(g.reading, Some(k));
}

#[test]
fn track_sets_and_clears() {
    let mut g = at_board();
    let tab = [1, 2].into_iter().find(|&t| work_paper(&mut g, t).is_some()).expect("work on the board");
    work_paper(&mut g, tab).unwrap();
    let id = g.board_opportunity().unwrap().id;
    g.board_track();
    assert_eq!(g.tracked, Some(id));
    assert!(g.papers().iter().any(|p| p.tracked));
    assert!(tracked_line(&g).is_some_and(|l| l.starts_with("Following:")));
    g.board_track();
    assert_eq!(g.tracked, None);
    assert!(tracked_line(&g).is_none());
}

#[test]
fn find_author_without_a_known_place_says_so() {
    let mut g = at_board();
    let tab = [1, 2].into_iter().find(|&t| work_paper(&mut g, t).is_some()).expect("work on the board");
    work_paper(&mut g, tab).unwrap();
    let op = g.board_opportunity().unwrap();
    g.known = Default::default();
    if op.place.is_none() {
        g.board_find_author();
        assert!(toast_of(&g).starts_with(NOT_KNOWN) && toast_of(&g).contains("Ask the residents"), "{}", toast_of(&g));
        assert!(g.diary.iter().any(|l| l.starts_with("Ask the residents")), "the errand is in the journal");
        assert!(g.reading.is_some(), "the board stays open");
    } else {
        g.board_find_author();
        assert_eq!(g.reading, None, "a place on the paper opens the map");
        assert!(g.learned.contains(&op.place.unwrap()));
    }
}

#[test]
fn taken_by_other_cards_say_who_took_it_only_if_known() {
    use crate::known::How;
    use town::opportunity::{Channels, Origin};
    let mut g = at_board();
    let who = kernel::PersonId(1);
    let op = Opportunity {
        id: OpportunityId(1),
        city: kernel::CityId::default(),
        origin: Origin::Shift,
        issuer: who,
        place: None,
        wants: Vec::new(),
        reward: 3,
        deadline: None,
        status: OpportunityStatus::TakenByOther(who),
        channels: Channels(Channels::BOARD),
        day: 0,
        text: String::new(),
    };
    g.known = Default::default();
    assert_eq!(g.opportunity_status(&op).as_deref(), Some("taken by someone"));
    g.known.hear_name(who, How::Greeted, 0);
    let first = g.sim.world().person(who).name.split(' ').next().unwrap().to_string();
    assert_eq!(g.opportunity_status(&op), Some(format!("taken by {first}")));
}

#[test]
fn decline_gives_back_a_request_taken_and_says_why_on_one_not_taken() {
    let mut g = at_board();
    let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
    let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
    crate::feed(&mut g, "Z");
    assert!(g.board_can(i).decline.is_err(), "nothing taken, nothing to give back");
    g.board_decline();
    assert!(toast_of(&g).contains("not taken"), "{}", toast_of(&g));
    crate::feed(&mut g, "T");
    assert_eq!(g.life.request(id).unwrap().terms_of(g.player).unwrap().answer, Answer::Agree);
    assert!(g.board_can(i).decline.is_ok());
    g.board_decline();
    assert!(toast_of(&g).starts_with("You give the request back"), "{}", toast_of(&g));
    assert_eq!(g.life.request(id).unwrap().terms_of(g.player).unwrap().answer, Answer::Void, "the agreed terms lapse");
}

#[test]
fn what_the_board_says_is_drawn_clear_of_its_window() {
    let mut g = at_board();
    g.board_note();
    let until = g.toast.as_ref().expect("a toast").1;
    assert_eq!(g.board_view.toast_until, Some(until));
    let v = g.screen.world;
    let win = layout(&g, &Font::proportional()).win;
    let (x, y) = toast_beside(&g, until, v, 100, 20).expect("room beside the window");
    let r = Rect::new(x, y, 100, 20);
    assert!(r.x + r.w <= win.x || r.x >= win.x + win.w || r.y + r.h <= win.y || r.y >= win.y + win.h, "{r:?} clear of {win:?}");
    g.age += 1;
    g.say_toast("Something of the world.".to_string());
    assert!(toast_beside(&g, g.toast.as_ref().unwrap().1, v, 100, 20).is_none(), "a toast of the world stays where it is");
}

#[test]
fn accept_is_a_button_inside_the_open_paper() {
    let mut g = at_board();
    let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
    let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
    crate::feed(&mut g, "Z");
    assert!(g.open_paper().is_some());
    let inner = layout(&g, &Font::proportional()).cork.inset(8).inset(10);
    let each = (inner.w - 3 * 4) / 4;
    click(&mut g, inner.x + each / 2, inner.y + inner.h - BAR_H / 2);
    assert_eq!(g.life.request(id).unwrap().terms_of(g.player).map(|t| t.answer), Some(Answer::Agree), "the first button of the paper takes it up");
}

#[test]
fn a_route_runs_over_streets_from_the_start_to_the_goal() {
    let g = at_board();
    let world = g.sim.world();
    let n = world.params.size as i32;
    let paths: Vec<world::Pos> = (0..n * n).map(|i| world::Pos::new(i % n, i / n)).filter(|p| world.map.get(*p) == world::Tile::Path).collect();
    let (a, b) = (paths[0], *paths.last().unwrap());
    let way = crate::side::book::route_to(&g, a, b);
    if let Some(&last) = way.last() {
        assert_eq!(last, (b.x, b.y), "it ends at the goal");
        assert!(way.iter().all(|&(x, y)| world.map.get(world::Pos::new(x, y)) == world::Tile::Path));
        let mut prev = (a.x, a.y);
        for &(x, y) in &way {
            assert_eq!((x - prev.0).abs() + (y - prev.1).abs(), 1, "one step at a time");
            prev = (x, y);
        }
    }
    assert_eq!(crate::side::book::route_to(&g, a, b), way, "the cached route is the same");
}

#[test]
fn a_followed_paper_with_no_known_place_says_so_on_the_map() {
    let mut g = at_board();
    let tab = [1, 2].into_iter().find(|&t| work_paper(&mut g, t).is_some()).expect("work on the board");
    work_paper(&mut g, tab).unwrap();
    g.known = Default::default();
    g.board_track();
    let op = g.board_opportunity().unwrap();
    let (marks, note) = crate::side::book::followed_mark(&g);
    if g.author_place(&op).is_none() {
        assert!(marks.is_empty() && note.contains("not known yet; ask around"), "{note}");
        assert_eq!(g.where_words(&g.papers()[g.reading.unwrap()]).as_deref(), Some(NOT_KNOWN));
    } else {
        assert_eq!(marks.len(), 1, "the place is known: it is marked");
    }
}
