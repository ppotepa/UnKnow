//! Keys: a script that presses only keys shown on the screen (moved whole from `qa_tests.rs`).

use world::built::units_of_tile;
use super::*;

// ---------------------------------------------------------------------------------------
// 5. Keys: a script that presses only keys shown on the screen
// ---------------------------------------------------------------------------------------

/// One thing the script does: a key held for frames (then released, then one frame more,
/// as the script reader of `main.rs` does).
#[derive(Clone, Copy, Debug)]
struct Press(Key, u32);

fn run(g: &mut Game, p: Press) {
    g.key(p.0, true);
    for _ in 0..p.1 {
        g.step();
    }
    g.key(p.0, false);
    g.step();
}

/// The key labels drawn in the key strip now, as it is fitted to the world's width. The
/// words under a window's rows and the help under the composer's chips are made from the
/// same pairs (`hints::strip_pairs`), so this is every key the screen names.
fn shown(g: &Game) -> Vec<&'static str> {
    crate::hints::fit_strip(&pane::Font::proportional(), &crate::hints::strip_pairs(g), g.screen.world.w).into_iter().map(|p| p.0).collect()
}

/// The keys a label stands for.
fn keys_of(label: &str) -> Vec<Key> {
    match label {
        "WASD" => vec![Key::WalkUp, Key::WalkDown, Key::WalkLeft, Key::WalkRight],
        "Arrows" => vec![Key::Up, Key::Down, Key::Left, Key::Right],
        "CIPRJGM" => (0..7).map(Key::Page).collect(),
        "E" => vec![Key::Act],
        "T" => vec![Key::Talk],
        "J" => vec![Key::Page(4)],
        "Tab" => vec![Key::Menu],
        "V" => vec![Key::Fold],
        "N" => vec![Key::Minimap],
        "Del" => vec![Key::Delete],
        "Enter" => vec![Key::Confirm],
        "Esc" => vec![Key::Cancel],
        "H" => vec![Key::Hints],
        other => panic!("a label with no key: {other}"),
    }
}

/// The label a key is shown under.
fn label_of(k: Key) -> &'static str {
    match k {
        Key::WalkUp | Key::WalkDown | Key::WalkLeft | Key::WalkRight => "WASD",
        Key::Up | Key::Down | Key::Left | Key::Right => "Arrows",
        Key::Page(_) => "CIPRJGM",
        Key::Act => "E",
        Key::Talk => "T",
        Key::Menu => "Tab",
        Key::Fold => "V",
        Key::Minimap => "N",
        Key::Delete => "Del",
        Key::Confirm => "Enter",
        Key::Cancel => "Esc",
        Key::Hints => "H",
        other => panic!("not a key of the strip: {other:?}"),
    }
}

/// A scripted player who presses only what the screen shows, and keeps what it pressed so
/// that the play can be repeated up to any point.
struct Player {
    g: Game,
    size: (i32, i32),
    done: Vec<Press>,
    /// Points worth checking for keys that do nothing: a name and how many presses led there.
    marks: Vec<(&'static str, usize)>,
    /// Keys the play wanted and the screen did not show.
    missing: Vec<String>,
}

pub(super) fn new_game((w, h): (i32, i32)) -> Game {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", "1"])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g
}

impl Player {
    fn new(size: (i32, i32)) -> Player {
        Player { g: new_game(size), size, done: Vec::new(), marks: Vec::new(), missing: Vec::new() }
    }

    fn can(&self, k: Key) -> bool {
        shown(&self.g).contains(&label_of(k))
    }

    fn press_for(&mut self, k: Key, frames: u32) {
        assert!(self.can(k), "{k:?} is not shown; the strip shows {:?}", shown(&self.g));
        let p = Press(k, frames);
        run(&mut self.g, p);
        self.done.push(p);
    }

    fn press(&mut self, k: Key) {
        self.press_for(k, 1);
    }

    /// Presses `k` when the screen shows it; else notes that it was wanted and not shown.
    fn press_if(&mut self, k: Key, why: &str) -> bool {
        if self.can(k) {
            self.press(k);
            return true;
        }
        self.missing.push(format!("{}x{}: {why}: {} not shown, the strip shows {:?}", self.size.0, self.size.1, label_of(k), shown(&self.g)));
        false
    }

    fn mark(&mut self, name: &'static str) {
        self.marks.push((name, self.done.len()));
    }

    /// Walks along one axis to a position, with the walk key of that direction.
    fn walk_axis(&mut self, horizontal: bool, to: i32) {
        let at = if horizontal { self.g.x } else { self.g.y };
        let gap = to - at;
        if gap.abs() <= 1 {
            return;
        }
        let k = match (horizontal, gap > 0) {
            (true, true) => Key::WalkRight,
            (true, false) => Key::WalkLeft,
            (false, true) => Key::WalkDown,
            (false, false) => Key::WalkUp,
        };
        let speed = self.g.walk_speed().max(1);
        let frames = ((gap.abs() + speed - 1) / speed).max(1) as u32;
        self.press_for(k, frames);
    }

    /// Walks to a tile by a shortest way over the town's ground, one tile at a time, the
    /// feet kept in the middle of a row or a column so that no corner catches them. Stops
    /// early when `enough` holds. False when no way was found.
    fn walk_to(&mut self, goal: Pos, enough: &dyn Fn(&Game) -> bool) -> bool {
        for _ in 0..400 {
            if enough(&self.g) {
                return true;
            }
            let here = self.g.player_tile();
            if here == goal {
                return true;
            }
            let Some(way) = way(&self.g, here, goal) else { return false };
            let next = way[1];
            let before = (self.g.x, self.g.y);
            if next.x != here.x {
                self.walk_axis(false, units_of_tile(here).1);
                self.walk_axis(true, units_of_tile(next).0);
            } else {
                self.walk_axis(true, units_of_tile(here).0);
                self.walk_axis(false, units_of_tile(next).1);
            }
            if (self.g.x, self.g.y) == before && self.g.player_tile() == here {
                return false;
            }
        }
        enough(&self.g) || self.g.player_tile() == goal
    }
}

/// The tiles from `from` to `to` over ground the player can walk, both ends included.
fn way(g: &Game, from: Pos, to: Pos) -> Option<Vec<Pos>> {
    let map = &g.sim.world().map;
    let n = map.size();
    let inside = |p: Pos| p.x >= 0 && p.y >= 0 && p.x < n && p.y < n;
    let ground = |p: Pos| p == to || (map.walkable(p) && map.get(p) != Tile::Door);
    let index = |p: Pos| (p.y * n + p.x) as usize;
    let mut came: Vec<Option<Pos>> = vec![None; (n * n) as usize];
    let mut queue = std::collections::VecDeque::from([from]);
    came[index(from)] = Some(from);
    while let Some(p) = queue.pop_front() {
        if p == to {
            let mut out = vec![p];
            let mut at = p;
            while at != from {
                at = came[index(at)].unwrap();
                out.push(at);
            }
            out.reverse();
            return Some(out);
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = Pos::new(p.x + dx, p.y + dy);
            if inside(q) && ground(q) && came[index(q)].is_none() {
                came[index(q)] = Some(p);
                queue.push_back(q);
            }
        }
    }
    None
}

/// What a key can change that a player could notice, besides the time going on.
fn print(g: &Game) -> String {
    format!(
        "{:?}",
        (
            g.hash(),
            (g.x, g.y, g.facing),
            (g.focus.holder(), g.focus.row, g.book.section),
            g.offer.as_ref().map(|o| o.cursor),
            g.conv.as_ref().map(|c| (c.stage, c.cursor)),
            (g.reading, g.board_tab, g.hints_on, g.winter_cursor(), g.fold),
            (g.board_view.paper, g.board_view.noted.len(), g.toast.as_ref().map(|t| t.0.clone())),
            (g.side.pick.get(), g.side.scroll.get()),
            crate::windows::state(g),
            crate::minimap::shown(g),
        )
    )
}

/// Reaches every book page, the board, a trade and a talk from a new game, pressing only
/// keys the strip shows at that moment. Gives the player with its presses and marks.
fn play_by_the_screen(size: (i32, i32)) -> Player {
    let mut p = Player::new(size);
    assert_eq!(p.g.focus.holder(), Holder::World);
    p.mark("the street, the world has the keys");

    // Every page of the book, by its letter or else by Tab and the arrows.
    let mut pages: Vec<usize> = Vec::new();
    if p.can(Key::Page(0)) {
        for page in 0..7u8 {
            if p.g.focus.holder() != Holder::World {
                break;
            }
            p.press(Key::Page(page));
            assert_eq!(p.g.focus.holder(), Holder::Book);
            assert_eq!(p.g.book.section, Game::page_section(page), "page {page}");
            pages.push(p.g.book.section);
            if page == 0 {
                p.mark("the book has the keys (self)");
            }
            p.press_if(Key::Cancel, "back from the book");
        }
    } else {
        p.missing.push(format!("{}x{}: the book's letters not shown in the street", size.0, size.1));
        p.press(Key::Menu);
        assert_eq!(p.g.focus.holder(), Holder::Book);
        p.mark("the book has the keys (things)");
        pages.push(p.g.book.section);
    }
    if p.g.focus.holder() == Holder::Book {
        // The rest of the pages by the arrows, which the book's strip shows.
        for _ in 0..4 {
            p.press(Key::Right);
            pages.push(p.g.book.section);
        }
        p.press_if(Key::Cancel, "back from the book");
    }
    pages.sort_unstable();
    pages.dedup();
    assert_eq!(pages.len(), 7, "{size:?}: every page of the book");
    // The chat, by Tab, and back to the world.
    if p.g.focus.holder() == Holder::World {
        p.press_if(Key::Menu, "from the world to the book");
    }
    if p.g.focus.holder() == Holder::Book && p.press_if(Key::Menu, "from the book to the chat") {
        assert_eq!(p.g.focus.holder(), Holder::Chat);
        p.mark("the chat has the keys");
        p.press_if(Key::Menu, "from the chat to the world");
    }

    // The board: walk to it, E for the list, E for Read, E to read an entry, Esc to close.
    let board = Pos::new(p.g.board.at.x, p.g.board.at.y + 1);
    assert!(p.walk_to(board, &|g| g.target() == Some(Target::Board)), "a way to the board");
    assert_eq!(p.g.target(), Some(Target::Board));
    p.mark("at the board");
    p.press(Key::Act);
    assert!(p.g.offer.is_some(), "E opens the list of what the board offers");
    p.mark("the list of offers");
    let read = p.g.offers(Target::Board).iter().position(|o| *o == Offer::Read).unwrap();
    for _ in 0..read {
        p.press(Key::Down);
    }
    p.press(Key::Act);
    assert_eq!(crate::windows::state(&p.g), Some(crate::windows::Win::Board));
    p.mark("the board's window");
    p.press(Key::Act);
    assert!(p.g.board.notes.iter().any(|n| n.read), "an entry was read");
    p.press(Key::Cancel);
    assert_eq!(crate::windows::state(&p.g), None);

    // A trade: the store's door with its keeper, E, the arrows to Trade, E.
    let world = p.g.sim.world();
    let store = world.places.iter().find(|pl| pl.kind == PlaceKind::Store).expect("a store");
    let (id, front) = (store.id, Pos::new(store.entry.x, store.entry.y + 1));
    assert!(p.walk_to(front, &|_| false), "a way to the store");
    let t = p.g.target().expect("something to act on at the store's door");
    assert_eq!(t, Target::Store(id));
    p.press(Key::Act);
    let trade = p.g.offers(t).iter().position(|o| *o == Offer::Trade).expect("the store's keeper trades");
    for _ in 0..trade {
        p.press(Key::Down);
    }
    p.press(Key::Act);
    assert_eq!(crate::windows::state(&p.g), Some(crate::windows::Win::Trade));
    p.mark("the trade window");
    for _ in 0..6 {
        if p.g.conv.is_none() {
            break;
        }
        p.press(Key::Cancel);
    }
    assert!(p.g.conv.is_none(), "Esc leaves the trade");

    // A chat: walk towards the nearest person outdoors until one is in reach, then T opens the
    // typed line addressed to them (organic normal play has no menu talk).
    for _ in 0..20 {
        if p.g.nearest().is_some() {
            break;
        }
        let here = p.g.player_tile();
        let who = (0..p.g.player.0).map(PersonId).filter(|&w| p.g.with_player(w)).min_by_key(|&w| (p.g.tile_of(w).steps_to(here), w.0)).expect("someone outdoors");
        let to = p.g.tile_of(who);
        p.walk_to(to, &|g| g.nearest().is_some());
    }
    let near = p.g.nearest();
    assert!(near.is_some(), "someone is in reach");
    assert!(p.can(Key::Talk), "T is shown");
    p.press(Key::Talk);
    assert!(p.g.typing() && p.g.conv.is_none(), "T opens the typed chat, not a menu talk");
    assert_eq!(p.g.say.to, near, "the line is addressed to the nearest person");
    p.mark("a chat, the box has the keys");
    // The box names its own keys (Enter says, Esc cancels), so Esc is not in the strip while it is open.
    let esc = Press(Key::Cancel, 1);
    run(&mut p.g, esc);
    p.done.push(esc);
    assert!(!p.g.typing(), "Esc closes the box");
    p
}

#[test]
fn a_player_who_presses_only_shown_keys_reaches_every_page_the_board_a_trade_and_a_talk() {
    for size in [(960, 540), (640, 480), (1920, 1080)] {
        let p = play_by_the_screen(size);
        assert!(p.done.len() > 20, "{size:?}");
        for m in &p.missing {
            println!("QA keys: wanted and not shown: {m}");
        }
    }
}

/// Every key the strip shows at each mark, pressed once on a replay of the play: does it
/// change anything the player could notice, compared with letting the same frames pass?
/// Prints the keys that do nothing (run with `--nocapture` to read them); fails only when
/// every key of a shown label does nothing.
#[test]
fn no_shown_key_does_nothing() {
    // Known and written down in docs/gameplay.md: the board's list of offers holds one row, so
    // the arrows it shows move nothing. Any other shown key that does nothing fails here.
    assert_eq!(dead_labels(), Vec::<String>::new(), "shown keys that do nothing");
}

#[test]
fn strictly_no_shown_label_is_dead() {
    assert_eq!(dead_labels(), Vec::<String>::new());
}

#[test]
fn strictly_every_wanted_key_is_shown_at_every_size() {
    for size in [(640, 480), (960, 540), (1280, 720), (1920, 1080)] {
        let p = play_by_the_screen(size);
        assert!(p.missing.is_empty(), "{size:?}: {:?}", p.missing);
    }
}

/// The presses played again on a new game.
fn replayed(size: (i32, i32), done: &[Press]) -> Game {
    let mut g = new_game(size);
    for &p in done {
        run(&mut g, p);
    }
    g
}

/// The shown labels at 960 by 540 of which no key does anything, found once for all the tests that ask.
fn dead_labels() -> &'static [String] {
    static DEAD: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    DEAD.get_or_init(|| {
        let p = play_by_the_screen((960, 540));
        let (size, done, marks) = (p.size, &p.done[..], &p.marks[..]);
        // every key is tried on a game played anew, so the marks are shared out
        let part = |k: usize| marks.iter().skip(k).step_by(PARTS).flat_map(|&(name, n)| dead_at(name, &|| replayed(size, &done[..n]))).collect::<Vec<_>>();
        std::thread::scope(|s| {
            let parts: Vec<_> = (0..PARTS).map(|k| s.spawn(move || part(k))).collect();
            parts.into_iter().flat_map(|t| t.join().expect("a part of the marks")).collect()
        })
    })
}

/// So many games are played side by side.
const PARTS: usize = 4;

fn dead_at(name: &str, replay: &dyn Fn() -> Game) -> Vec<String> {
    let mut dead_labels = Vec::new();
    let at = replay();
    let labels = shown(&at);
    let mut still = replay();
    still.step();
    still.step();
    let idle = print(&still);
    for label in labels {
        let mut dead = Vec::new();
        let keys = keys_of(label);
        for &k in &keys {
            let mut g = replay();
            run(&mut g, Press(k, 1));
            if print(&g) == idle {
                dead.push(k);
            }
        }
        if !dead.is_empty() {
            println!("QA keys: at '{name}', shown '{label}': no effect from {dead:?}");
        }
        if dead.len() == keys.len() {
            dead_labels.push(format!("{name}: {label}"));
        }
    }
    dead_labels
}
