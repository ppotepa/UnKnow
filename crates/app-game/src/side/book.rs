//! The book in the side: five docked tabs (self, things, people, requests, journal)
//! with the words of each as the old book words them, a cursor row while the book has
//! the keys, and what Enter or a click does on a row: on the things page the item is
//! used, as Z did in the old book. The open tab is the old book's section, so the two
//! agree; the cursor is kept in `Game::focus`, in no hash.

use crate::focus::Holder;
use crate::game::Game;
use pane::model::{Book, Person};
use pane::widgets::{BookHit, Choice};
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Theme, Ui};
use platform::Key;

/// Wide enough that the old book's wrapping never breaks a sentence: each entry
/// comes back as whole sentences, and the side wraps them to its own width.
const UNWRAPPED: i32 = 1 << 20;

/// The tabs of the side, in order.
const TABS: usize = 5;
/// The tab of the things page.
const THINGS: usize = 1;

/// The tab of the side for a section of the old book (Things, Self, Requests, Journal,
/// People): 0 self, 1 things, 2 people, 3 requests, 4 journal.
fn tab_of(section: usize) -> usize {
    match section {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 4,
        _ => 2,
    }
}

/// The open tab of the side.
pub(crate) fn tab(g: &Game) -> usize {
    tab_of(g.book.section)
}

/// The lines of one entry of the old book joined into one text.
fn joined(e: &crate::book::Entry) -> String {
    e.lines.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join(" ")
}

/// The book of the player's character, from their own state only. The things page holds
/// one row for each thing carried, in the order the old book lists them, so a row is an
/// index into `Game::inventory`; the coins are in the status.
pub(crate) fn model(g: &Game) -> Book {
    let held = g.soc.goods[g.player.index()];
    let on = |item| held.wielded == Some(item) || held.worn == Some(item);
    let things = g.inventory().into_iter().map(|(item, n)| format!("{n} x {}{}", item.name(), if on(item) { "  (on)" } else { "" })).collect();
    let people = g
        .people_entries(UNWRAPPED)
        .iter()
        .map(|e| {
            let mut lines = e.lines.iter().map(|(l, _)| l.clone());
            let name = lines.next().unwrap_or_default();
            Person { name, known: lines.collect::<Vec<_>>().join(" ") }
        })
        .collect();
    Book {
        tab: tab(g),
        self_lines: g.self_lines(),
        things,
        people,
        requests: g.request_entries(UNWRAPPED).iter().map(joined).collect(),
        journal: g.journal_entries(UNWRAPPED).iter().map(joined).collect(),
    }
}

/// How many rows the open tab has.
fn rows(g: &Game) -> usize {
    let m = model(g);
    match m.tab {
        0 => m.self_lines.len(),
        1 => m.things.len(),
        2 => m.people.len(),
        3 => m.requests.len(),
        _ => m.journal.len(),
    }
}

/// The cursor to draw: the chosen row while the book has the keys.
pub(crate) fn cursor(g: &Game) -> Option<usize> {
    (g.focus.holder() == Holder::Book).then_some(g.focus.row)
}

/// Opens a tab of the side (0 self .. 4 journal) at its first row.
pub(crate) fn open_tab(g: &mut Game, t: usize) {
    g.open_section(Game::page_section(t.min(TABS - 1) as u8));
    g.focus.row = 0;
}

/// An arrow while the book has the keys: Up and Down choose a row, Left and Right a tab.
pub(crate) fn arrow(g: &mut Game, k: Key) {
    let n = rows(g).max(1);
    let t = tab(g);
    match k {
        Key::Up => g.focus.row = (g.focus.row.min(n - 1) + n - 1) % n,
        Key::Down => g.focus.row = (g.focus.row + 1) % n,
        Key::Left => open_tab(g, (t + TABS - 1) % TABS),
        Key::Right => open_tab(g, (t + 1) % TABS),
        _ => {}
    }
}

/// Enter on the chosen row: on the things page the item is used, as Z did in the old book,
/// and the cursor stays on the list. The other pages are read, not acted on.
pub(crate) fn confirm(g: &mut Game) {
    if tab(g) != THINGS {
        return;
    }
    let row = g.focus.row;
    if let Some(&(item, _)) = g.inventory().get(row) {
        g.use_item(item);
        let left = g.inventory().len();
        g.focus.row = row.min(left.saturating_sub(1));
    }
}

/// What a click at (x, y) does to the book drawn in `r`: the tabs and rows are found by
/// drawing the book once more, off screen, with the click, so the click hits exactly what
/// was drawn.
pub(crate) fn hit(g: &Game, frame: Rect, r: Rect, x: i32, y: i32) -> BookHit {
    let mut scratch = platform::Frame::new(frame.w.max(1) as usize, frame.h.max(1) as usize);
    let theme = Theme::generate(g.sim.world().params.seed, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    let input = Input { pointer: Pointer { x, y, down: false, pressed: true, released: true, wheel: 0 }, nav: Vec::new() };
    let m = model(g);
    let mut surface = FrameSurface::new(&mut scratch);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(r);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, false);
    pane::widgets::book_at(&mut ui, r, &m, cursor(g).is_some(), &[], cursor(g))
}

/// A click on the book: a tab opens its page, a row is chosen and acted on as Enter does.
/// Either gives the book the keys.
pub(crate) fn click(g: &mut Game, hit: BookHit) {
    g.focus.give(Holder::Book);
    if let Choice::Tab(t) = hit.choice {
        open_tab(g, t);
    } else if let Some(row) = hit.row {
        g.focus.row = row;
        confirm(g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;
    use world::Params;

    /// A new game with the side shown, cut by the default table.
    fn split() -> Game {
        let mut g = Game::new(&Params::default(), 32);
        g.screen = Screen::from_table(pane::layout::DEFAULT).unwrap();
        g
    }

    fn tap(g: &mut Game, k: Key) {
        g.key(k, true);
        g.key(k, false);
    }

    fn hold(g: &mut Game, k: Key, frames: u32) {
        g.key(k, true);
        for _ in 0..frames {
            g.step();
        }
        g.key(k, false);
    }

    #[test]
    fn w_a_s_d_walk_the_same_at_two_frame_sizes_and_keep_the_world_its_keys() {
        for letter in [Key::WalkRight, Key::WalkLeft, Key::WalkUp, Key::WalkDown] {
            let (mut a, mut b) = (split(), split());
            b.screen = Screen::from_table_at(pane::layout::DEFAULT, 640, 480).unwrap();
            hold(&mut a, letter, 20);
            hold(&mut b, letter, 20);
            assert_eq!((a.x, a.y), (b.x, b.y), "{letter:?}");
            assert_eq!(a.hash(), b.hash(), "{letter:?}");
            assert_eq!(a.focus.holder(), Holder::World);
        }
        let mut g = split();
        let start = (g.x, g.y);
        hold(&mut g, Key::WalkRight, 20);
        assert_ne!((g.x, g.y), start, "the player did not move");
    }

    #[test]
    fn an_arrow_under_the_split_moves_the_books_cursor_and_the_player_stays() {
        let mut g = split();
        let start = (g.x, g.y);
        hold(&mut g, Key::Down, 20);
        assert_eq!(g.focus.holder(), Holder::Book);
        assert_eq!(g.focus.row, 0, "the first arrow only gives the book the keys");
        hold(&mut g, Key::Down, 20);
        assert_eq!(g.focus.row, 1);
        hold(&mut g, Key::Up, 20);
        assert_eq!(g.focus.row, 0);
        assert_eq!((g.x, g.y), start);
        // W, A, S, D still walk while the book has the keys.
        hold(&mut g, Key::WalkRight, 20);
        assert_ne!((g.x, g.y), start);
        assert_eq!(g.focus.holder(), Holder::Book);
        // Left and Right turn the page.
        let t = tab(&g);
        tap(&mut g, Key::Right);
        assert_eq!(tab(&g), (t + 1) % TABS);
        tap(&mut g, Key::Left);
        assert_eq!(tab(&g), t);
    }

    #[test]
    fn tab_cycles_the_holders_and_esc_steps_back() {
        let mut g = split();
        for want in [Holder::Book, Holder::Chat, Holder::World, Holder::Book] {
            tap(&mut g, Key::Menu);
            assert_eq!(g.focus.holder(), want);
        }
        tap(&mut g, Key::Menu);
        assert_eq!(g.focus.holder(), Holder::Chat);
        tap(&mut g, Key::Cancel);
        assert_eq!(g.focus.holder(), Holder::Book);
        tap(&mut g, Key::Cancel);
        assert_eq!(g.focus.holder(), Holder::World);
        tap(&mut g, Key::Cancel);
        assert_eq!(g.focus.holder(), Holder::World);
    }

    #[test]
    fn the_letters_open_their_pages_in_the_side() {
        let mut g = split();
        for (page, name) in [(0u8, "Self"), (1, "Things"), (2, "People"), (3, "Requests"), (4, "Journal")] {
            tap(&mut g, Key::WalkDown);
            tap(&mut g, Key::Page(page));
            assert_eq!(g.focus.holder(), Holder::Book);
            assert_eq!(tab(&g), page as usize);
            assert_eq!(model(&g).tab, page as usize);
            assert_eq!(crate::book::SECTIONS[g.book.section], name);
            tap(&mut g, Key::Cancel);
            assert_eq!(g.focus.holder(), Holder::World);
        }
    }

    #[test]
    fn enter_on_a_thing_uses_it() {
        // The first thing used directly, as the old book's Z did.
        let mut old = split();
        let first = old.inventory()[0].0;
        old.use_item(first);
        let mut new = split();
        for k in [Key::Page(1), Key::Confirm, Key::Cancel] {
            tap(&mut new, k);
        }
        let before = split().inventory();
        assert_ne!(old.inventory(), before, "nothing was used");
        assert_eq!(new.inventory(), old.inventory());
        assert_eq!(new.hash(), old.hash());
        // A click on the row does the same.
        let mut clicked = split();
        let r = book_rect(&clicked);
        let (x, y) = (r.x + r.w / 2, (r.y..r.y + r.h).find(|&y| hit(&clicked, clicked.screen.frame, r, r.x + r.w / 2, y).row == Some(0)).expect("a row to click"));
        tap(&mut clicked, Key::Page(1));
        tap(&mut clicked, Key::Cancel);
        assert!(crate::side::click(&mut clicked, x, y));
        assert_eq!(clicked.focus.holder(), Holder::Book);
        assert_eq!(clicked.inventory(), old.inventory());
        tap(&mut clicked, Key::Cancel);
        assert_eq!(clicked.hash(), old.hash());
    }

    /// The book's rectangle on the split screen.
    fn book_rect(g: &Game) -> Rect {
        let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
        pane::layout::find(&placed, "book").unwrap().rect
    }

    #[test]
    fn a_click_on_a_tab_opens_it_and_a_click_on_the_world_is_not_the_sides() {
        let mut g = split();
        let r = book_rect(&g);
        let journal = (r.x..r.x + r.w).flat_map(|x| (r.y..r.y + 24).map(move |y| (x, y))).find(|&(x, y)| hit(&g, g.screen.frame, r, x, y).choice == Choice::Tab(4)).expect("the journal tab");
        assert!(crate::side::click(&mut g, journal.0, journal.1));
        assert_eq!((tab(&g), g.focus.holder()), (4, Holder::Book));
        let w = g.screen.world;
        assert!(!crate::side::click(&mut g, w.x + w.w / 2, w.y + w.h / 2));
    }

    #[test]
    fn the_book_draws_only_inside_its_rectangle() {
        const SENTINEL: u8 = 250;
        let mut g = split();
        tap(&mut g, Key::Page(2));
        tap(&mut g, Key::Down);
        let r = book_rect(&g);
        let theme = Theme::generate(1, &present::palette::PALETTES[0].colors);
        let font = Font::proportional();
        for t in 0..TABS {
            open_tab(&mut g, t);
            let mut frame = crate::screen::test_frame();
            frame.pixels.fill(SENTINEL);
            let input = Input::default();
            let m = model(&g);
            {
                let mut surface = FrameSurface::new(&mut frame);
                let mut painter = Painter::new(&mut surface);
                let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, true);
                pane::widgets::book_at(&mut ui, r, &m, true, &[], cursor(&g));
            }
            let w = frame.w as i32;
            for (i, p) in frame.pixels.iter().enumerate() {
                let (x, y) = (i as i32 % w, i as i32 / w);
                assert!(r.contains(x, y) || *p == SENTINEL, "tab {t} drew at {x},{y} outside {r:?}");
            }
        }
    }

    #[test]
    fn the_demo_scripts_give_the_same_digest_with_either_table() {
        let scripts = [
            "choose:Wait,choose:Dawn,choose:Finish",
            "choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
            "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish",
            "X,Tab,choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
            "Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish",
        ];
        for script in scripts {
            let args: Vec<String> = ["--seed", "2", "--demo", "evening", "--scenario", script].iter().map(|a| a.to_string()).collect();
            let o = crate::parse_options(&args);
            let digest = |s: Screen| crate::try_play_in(&o, s).expect("scripted play").winter_summary();
            let left = digest(Screen::from_table_at("root = row side:40 world:60", 640, 480).unwrap());
            assert_eq!(digest(Screen::from_table_at(pane::layout::DEFAULT, 960, 540).unwrap()), left, "{script}");
        }
    }
}

#[cfg(test)]
mod regard_tests {
    use super::*;
    use crate::lines::{Source, Thread};

    #[test]
    fn the_people_page_words_only_what_was_said_and_heard_never_the_true_regard() {
        let mut g = Game::new(&world::Params { seed: 2, size: 44, people: 16, ..world::Params::default() }, 32);
        let who = kernel::PersonId(1);
        assert_eq!(g.regard_words(who), "You have not spoken with them.");
        g.note_line(Thread::Person(who), Source::Said, None, "Hello.".into(), None);
        g.note_line(Thread::Person(who), Source::Heard, Some(who), "Good day.".into(), None);
        let text = g.regard_words(who);
        assert!(text.contains("once today") && text.contains("Good day."), "{text}");
        for word in ["like", "trust", "dislike", "undecided"] {
            assert!(!text.contains(word), "{text}");
        }
    }
}
