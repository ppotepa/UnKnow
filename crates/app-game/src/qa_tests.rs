//! Packet QA of the interface brief (`docs/gameplay.md`): the checks of the QA table that
//! can be written as tests. Ratio, sameness, keys shown on the screen and waiting. The
//! results and what the tests found are written down in `docs/gameplay.md`.
//!
//! Nothing here reads a file at run time: the digest tables are taken in when the tests
//! are compiled, and the `swapped` layout table is a constant here (the same text was
//! written to a file and passed with `--layout FILE` to the program for the pictures).

use crate::focus::Holder;
use crate::game::{Game, Offer, Target};
use crate::screen::Screen;
use kernel::PersonId;
use platform::Key;
use world::{PlaceKind, Pos, Tile};

/// The default table with the side's parts in another order: the chat on top, then the
/// book, the focus card and the status last.
const SWAPPED: &str = "\
root  = row     world:60 side:40
world = layers  view bubbles prompt hint toasts keys
side  = column  chat:55 book:45 focus:96px status:2l
book  = tabs    self things people requests journal
chat  = column  threads:1l lines:1 composer:4l
";

/// The frame sizes of the QA table.
const SIZES: [(i32, i32); 4] = [(640, 480), (960, 540), (1280, 720), (1920, 1080)];

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

// ---------------------------------------------------------------------------------------
// 1. Ratio
// ---------------------------------------------------------------------------------------

#[test]
fn the_world_is_six_tenths_of_the_width_within_a_pixel_at_every_size_and_table() {
    let more = [(800, 600), (1366, 768), (2560, 1440), (3840, 2160)];
    for (w, h) in SIZES.into_iter().chain(more) {
        for table in [crate::screen::TABLE, SWAPPED] {
            let s = Screen::from_table_at(table, w, h).unwrap();
            assert!((s.world.w - w * 60 / 100).abs() <= 1, "{w}x{h}: world {}", s.world.w);
            // The dock, when the table has one, takes its share of the height under both.
            let above = h - s.dock.map_or(0, |d| d.h);
            assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, above), "{w}x{h}");
            assert_eq!((s.side.x, s.side.x + s.side.w, s.side.h), (s.world.w, w, above), "{w}x{h}: the side is the rest");
            if let Some(d) = s.dock {
                assert!((d.h - h * 15 / 100).abs() <= 1, "{w}x{h}: dock {}", d.h);
                assert_eq!((d.x, d.w, d.y + d.h), (0, w, h), "{w}x{h}: the dock is along the foot");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// 2. Sameness
// ---------------------------------------------------------------------------------------

/// The rows of `digests-live.csv` (which holds the 21 of `digests.csv` first): seed, mode,
/// script and the printed line.
fn live_rows() -> Vec<[String; 4]> {
    let csv = include_str!("../../../docs/ui-baseline/digests-live.csv");
    csv.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let c: Vec<String> = l.split("\",\"").map(|c| c.trim_matches('"').to_string()).collect();
            [c[0].clone(), c[1].clone(), c[2].clone(), c[3].clone()]
        })
        .collect()
}

#[test]
fn every_row_of_both_digest_tables_gives_its_line_at_two_sizes_and_with_the_swapped_table() {
    let base = include_str!("../../../docs/ui-baseline/digests.csv").lines().skip(1).filter(|l| !l.trim().is_empty()).count();
    let rows = live_rows();
    assert_eq!((base, rows.len()), (21, 24));
    let screens = [
        ("default 960x540", Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()),
        ("default 640x480", Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap()),
        ("swapped 1280x720", Screen::from_table_at(SWAPPED, 1280, 720).unwrap()),
    ];
    let mut csv = String::from("\"seed\",\"mode\",\"script\",\"line\"\n");
    for [seed, mode, script, mut line] in rows {
        let o = crate::parse_options(&args(&["--seed", &seed, "--demo", &mode, "--scenario", &script]));
        let mut first: Option<u64> = None;
        for (name, s) in screens {
            let g = crate::try_play_in(&o, s).expect("scripted play");
            if golden::updating() && first.is_none() {
                line = g.winter_summary(); // UPDATE_GOLDEN=1: the first size gives the recorded line
            }
            assert_eq!(g.winter_summary(), line, "{name}: {seed} {mode} {script}");
            // The session's own digest, which holds more than the printed line.
            let h = g.hash();
            assert_eq!(*first.get_or_insert(h), h, "{name}: session digest of {seed} {mode} {script}");
        }
        csv.push_str(&format!("\"{seed}\",\"{mode}\",\"{script}\",\"{line}\"\n"));
    }
    golden::check_at("docs/ui-baseline/digests-live.csv", &csv);
}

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

fn new_game((w, h): (i32, i32)) -> Game {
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

    /// Walks along one axis to a pixel, with the walk key of that direction.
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
            let t = self.g.tile;
            let before = (self.g.x, self.g.y);
            if next.x != here.x {
                self.walk_axis(false, here.y * t + t * 3 / 4);
                self.walk_axis(true, next.x * t + t / 2);
            } else {
                self.walk_axis(true, here.x * t + t / 2);
                self.walk_axis(false, next.y * t + t * 3 / 4);
            }
            if (self.g.x, self.g.y) == before && self.g.player_tile() == here {
                return false;
            }
        }
        enough(&self.g) || self.g.player_tile() == goal
    }

    /// Plays the presses again on a new game, up to `n` of them.
    fn replay(&self, n: usize) -> Game {
        let mut g = new_game(self.size);
        for &p in &self.done[..n] {
            run(&mut g, p);
        }
        g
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
    assert_eq!(dead_labels((960, 540)), Vec::<String>::new(), "shown keys that do nothing");
}

#[test]
fn strictly_no_shown_label_is_dead() {
    assert_eq!(dead_labels((960, 540)), Vec::<String>::new());
}

#[test]
fn strictly_every_wanted_key_is_shown_at_every_size() {
    for size in [(640, 480), (960, 540), (1280, 720), (1920, 1080)] {
        let p = play_by_the_screen(size);
        assert!(p.missing.is_empty(), "{size:?}: {:?}", p.missing);
    }
}

fn dead_labels(size: (i32, i32)) -> Vec<String> {
    let p = play_by_the_screen(size);
    let mut dead_labels = Vec::new();
    for &(name, n) in &p.marks {
        let at = p.replay(n);
        let labels = shown(&at);
        let mut still = p.replay(n);
        still.step();
        still.step();
        let idle = print(&still);
        for label in labels {
            let mut dead = Vec::new();
            let keys = keys_of(label);
            for &k in &keys {
                let mut g = p.replay(n);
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
    }
    dead_labels
}

// ---------------------------------------------------------------------------------------
// 6. Waiting
// ---------------------------------------------------------------------------------------

/// Frames per game second while a talk is open (`converse::TALK_FRAMES`).
const TALK_FRAMES: u32 = 6;

/// What one talk with one person came to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Waited {
    who: u32,
    kind: String,
    patience: u32,
    /// The reply after a short pause, and the mood then.
    short: Option<talk::Act>,
    short_mood: Option<town::wait::Mood>,
    /// The reply after a long pause (restless, not yet gone).
    long: Option<talk::Act>,
    /// The wait before the overlong pause, and the game seconds they stood it.
    last_wait: u32,
    stood: u64,
    /// The line in their thread and the chronicle's line of their leaving.
    line: String,
    chronicle: String,
    hash: u64,
}

fn kind_of(p: &town::wait::Person) -> String {
    format!(
        "{} soc{} warm{} irr{} anx{} susp{} fam{} like{} trust{}",
        if p.busy { "busy" } else { "free" },
        p.sociability,
        p.warmth,
        p.irritability,
        p.anxiety,
        p.suspicion,
        p.familiarity,
        p.liking,
        p.trust
    )
}

/// Says a line the person has not been asked yet: Ask, about the first topic not asked,
/// in plain words. True when a line was said (the wait counted it).
fn say_line(g: &mut Game) -> bool {
    let before = g.life.waiting().map_or(0, |w| w.lines);
    for down in 0..6 {
        let keys = format!("Z{}Z,Z", ",Down".repeat(down) + ",");
        crate::feed(g, &keys);
        if g.life.waiting().map_or(0, |w| w.lines) > before || g.conv.is_none() {
            return g.conv.is_some();
        }
        // Not said: back to the first stage for the next try.
        while g.conv.as_ref().is_some_and(|c| c.stage != crate::converse::Stage::Group) {
            crate::feed(g, "X");
        }
    }
    false
}

fn steps(g: &mut Game, frames: u32) {
    for _ in 0..frames {
        g.step();
    }
}

/// The same talk with one person: a short pause and a line, a long pause and a line, then
/// an overlong pause. None when the person cannot be talked to here.
fn talk_with(seed: &str, warp: &str, who: PersonId) -> Option<Waited> {
    // The menu talk of old speech, with the living world off as it was before organic speech.
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", seed, "--warp", warp, "--living", "off"])), true);
    g.life.set_speech_mode(town::organic::SpeechMode::Old);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    if !g.with_player(who) || g.sim.bodies()[who.index()].inside.is_some() {
        return None;
    }
    (g.x, g.y) = g.feet(who);
    g.begin_talk(who);
    let w = *g.life.waiting().filter(|w| w.who == who)?;
    let person = town::wait::Person::of(who, g.player, &g.sim, &g.soc);
    assert_eq!(w.length, town::wait::patience(&person), "the wait is the table's");
    let gone = |g: &Game| g.conv.as_ref().is_none_or(|c| c.who != who);

    // Short: a third of the wait, then a line.
    steps(&mut g, w.length * 30 / 100 * TALK_FRAMES);
    if gone(&g) {
        return None;
    }
    let short_mood = g.life.waiting().map(|w| w.mood);
    if !say_line(&mut g) {
        return None;
    }
    let short = g.conv.as_ref().and_then(|c| c.reply);
    // Long: past restlessness, short of leaving, then a line.
    let w2 = *g.life.waiting()?;
    steps(&mut g, w2.length * 80 / 100 * TALK_FRAMES);
    if gone(&g) {
        return None;
    }
    assert_eq!(g.life.waiting().map(|w| w.mood), Some(town::wait::Mood::Restless), "restless at 80 percent");
    if !say_line(&mut g) {
        return None;
    }
    let long = g.conv.as_ref().and_then(|c| c.reply);
    // Overlong: wait three times the wait; they leave when it runs out.
    let w3 = *g.life.waiting()?;
    let began = g.sim.now();
    let mut n = 0;
    while !gone(&g) && n < 3 * w3.length * TALK_FRAMES {
        g.step();
        n += 1;
    }
    let stood = g.sim.now().since(began);
    let line = g.lines.in_thread(crate::lines::Thread::Person(who)).last().map(|l| l.text.clone()).unwrap_or_default();
    g.jot_end();
    let name = g.journal.name(who);
    let chronicle = g.journal.lines_from(0).iter().find(|l| l.contains("OP TALK_LEFT") && l.contains(&name)).cloned().unwrap_or_default();
    Some(Waited {
        who: who.0,
        kind: kind_of(&person),
        patience: w.length,
        short,
        short_mood,
        long,
        last_wait: w3.length,
        stood,
        line,
        chronicle: chronicle.trim().to_string(),
        hash: g.hash(),
    })
}

#[test]
fn a_talk_kept_waiting_follows_the_table_of_wait_rs_for_several_people() {
    let mut all = Vec::new();
    for (seed, warp) in [("1", "0"), ("2", "0"), ("1", "420"), ("2", "420"), ("127", "180")] {
        let g = crate::session(&crate::parse_options(&args(&["--seed", seed, "--warp", warp])), false);
        let outdoors: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&w| g.sim.bodies()[w.index()].inside.is_none()).collect();
        for who in outdoors.into_iter().take(5) {
            let Some(a) = talk_with(seed, warp, who) else { continue };
            assert_eq!(talk_with(seed, warp, who).as_ref(), Some(&a), "two runs agree: seed {seed} warp {warp} {who:?}");
            println!("QA wait: seed {seed} warp {warp} {a:?}");
            all.push(a);
        }
    }
    assert!(all.len() >= 4, "too few people could be kept waiting: {}", all.len());
    for a in &all {
        // A short pause: they listen and answer.
        // (Whether they answer kindly is the rules' business; it is printed, not asserted.)
        assert_eq!(a.short_mood, Some(town::wait::Mood::Attending), "{a:?}");
        // A long pause: they brush the line off.
        assert_eq!(a.long, Some(talk::Act::Refuse), "{a:?}");
        // Overlong: they leave when the wait runs out, the player is told why, and the
        // chronicle has the leaving with its cause.
        if a.line.contains("has waited long enough") {
            // Measured from the end of the line, a game second after the wait began.
            assert!(a.stood + 1 >= u64::from(a.last_wait) && a.stood <= u64::from(a.last_wait), "{a:?}");
            assert!(a.chronicle.contains(&format!("waited:{}", a.last_wait)), "{a:?}");
            assert!(a.chronicle.contains("why:patience") && a.chronicle.contains("because:#"), "{a:?}");
        } else {
            assert!(a.chronicle.contains("why:"), "left with no recorded cause: {a:?}");
        }
    }
    // The order of patience is the table's: of those who left for patience, whoever waits
    // longer by `wait.rs` stood the overlong pause longer.
    let left: Vec<&Waited> = all.iter().filter(|a| a.line.contains("has waited long enough")).collect();
    assert!(left.len() >= 3, "too few left for patience: {}", left.len());
    for a in &left {
        for b in &left {
            if a.patience > b.patience {
                assert!(a.stood >= b.stood, "{a:?} {b:?}");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// 7. The mouse: every row of every right-click menu does something
// ---------------------------------------------------------------------------------------

/// A new game of a seed at a frame size, at the hour the town is about.
fn mouse_game(seed: u64, (w, h): (i32, i32)) -> Game {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", &seed.to_string()])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g.sim.advance(6 * 3600);
    g
}

/// What a player could notice that an act on a thing changes, apart from where they stand: a
/// list or a talk opened, a window, a line, the room, health, coins, beasts, strikes.
fn mouse_print(g: &Game) -> String {
    let me = g.player.index();
    format!(
        "{:?}",
        (
            g.offer.is_some(),
            g.conv.is_some(),
            g.reading,
            g.toast.as_ref().map(|t| t.0.clone()),
            g.say.line,
            g.room_place(),
            g.winter_cursor(),
            crate::windows::state(g),
            (g.soc.health[me], g.soc.goods[me].coins),
            g.beasts.iter().filter(|b| b.alive).count(),
            g.strikes,
            g.carrying.is_some(),
        )
    )
}

/// Every thing the pointer can tell apart in the world, with a pixel that is over it.
pub(crate) fn things_in_view(g: &Game) -> Vec<(crate::pointer::Goal, (i32, i32))> {
    let v = g.screen.world;
    let mut out: Vec<(crate::pointer::Goal, (i32, i32))> = Vec::new();
    for y in (v.y..v.y + v.h).step_by(4) {
        for x in (v.x..v.x + v.w).step_by(4) {
            let Some((wx, wy)) = g.to_world(x, y) else { continue };
            let goal = g.hit(wx, wy);
            if !matches!(goal, crate::pointer::Goal::Tile(_)) && !out.iter().any(|o| o.0 == goal) {
                out.push((goal, (x, y)));
            }
        }
    }
    out
}

/// Right-clicks at a pixel.
fn right_click_at(g: &mut Game, (x, y): (i32, i32)) {
    g.word(crate::pointer::Word::Move(x, y));
    g.word(crate::pointer::Word::RClick);
}

/// Lets frames pass until the walk a click began is over and its act is done (at most 600).
fn settle(g: &mut Game) {
    for _ in 0..600 {
        g.step();
        if g.pointer.route.is_none() {
            break;
        }
    }
    for _ in 0..3 {
        g.step();
    }
}

/// For one thing of one game, every row of its menu on a fresh game: chosen, it changes what the
/// player could notice. The rows that did not are named.
fn dead_rows(make: &dyn Fn() -> Game, goal: crate::pointer::Goal, at: (i32, i32), label: &str, tried: &mut u32) -> Vec<String> {
    let mut dead = Vec::new();
    let mut g = make();
    right_click_at(&mut g, at);
    let Some(menu) = g.pointer.menu.clone() else { return vec![format!("{label}: a right click on {goal:?} opens nothing")] };
    assert_eq!(menu.goal, goal, "{label}");
    for (i, (act, can)) in menu.rows.iter().enumerate() {
        let mut g = make();
        right_click_at(&mut g, at);
        let menu = g.pointer.menu.clone().expect("the menu again");
        let (rect, top, _) = crate::pointer::menu_layout(&g, &menu);
        let (x, y) = (rect.0 + 24, rect.1 + top + i as i32 * 14 + 4);
        assert_eq!(crate::pointer::menu_row(&g, &menu, x, y), Some(i), "{label}: the row {i} is where the layout says");
        let before = mouse_print(&g);
        g.word(crate::pointer::Word::Click(x, y));
        settle(&mut g);
        *tried += 1;
        if mouse_print(&g) == before {
            dead.push(format!("{label}: {goal:?} row {i} ({act:?}, can {can}) changed nothing"));
        }
    }
    dead
}

/// The mouse as `no_shown_key_does_nothing` is for the keys: on seeds 1 and 7, for every thing in
/// view, a right click opens a menu, and every row it lists, chosen, changes something the
/// player could notice (a list or a window opened, a line, a place entered, a talk typed). A row
/// that cannot be done now is dimmed and says why in a line, which counts. Things of the street
/// and of a room are both tried.
#[test]
fn no_shown_mouse_action_does_nothing() {
    let mut dead = Vec::new();
    let mut tried = 0;
    let mut kinds = std::collections::HashSet::new();
    for seed in [1u64, 7] {
        let street = mouse_game(seed, (960, 540));
        let things = things_in_view(&street);
        for &(goal, at) in &things {
            kinds.insert(std::mem::discriminant(&goal));
            dead.extend(dead_rows(&|| mouse_game(seed, (960, 540)), goal, at, &format!("seed {seed} street"), &mut tried));
        }
        // Inside the first public place that lets the player in at this hour.
        let places: Vec<kernel::PlaceId> = street.sim.world().places.iter().filter(|p| p.indoor).map(|p| p.id).collect();
        let into = |g: &mut Game| {
            for &id in &places {
                g.enter(id);
                if g.room.is_some() {
                    break;
                }
            }
            g.toast = None;
            g.step();
        };
        let mut room = mouse_game(seed, (960, 540));
        into(&mut room);
        for &(goal, at) in &things_in_view(&room) {
            dead.extend(dead_rows(&|| { let mut g = mouse_game(seed, (960, 540)); into(&mut g); g }, goal, at, &format!("seed {seed} room"), &mut tried));
        }
    }
    println!("QA mouse: {tried} rows tried, {} kinds of thing", kinds.len());
    assert!(tried >= 20 && kinds.len() >= 3, "too little was tried: {tried} rows, {} kinds", kinds.len());
    assert_eq!(dead, Vec::<String>::new(), "menu rows that do nothing");
}

// ---------------------------------------------------------------------------------------
// 6. No internal name on screen (packet 4G5, catalogue row 26)
// ---------------------------------------------------------------------------------------

/// Words that name the game's inside: the model's scores and states, and the three names the
/// catalogue found on screen. A word of the screen is matched whole, in lower case.
const INTERNAL_WORDS: [&str; 15] = [
    "standing", "office", "mood", "strain", "warmth", "tension", "levers", "specificity", "liking",
    "familiarity", "temperament", "neuroticism", "anxiety", "irritability", "irritab",
];

/// Why a text of the screen names the inside of the game, if it does: an internal word, a
/// CamelCase name of a type or variant, an id such as `person12`, a `key:12` or `a/b` score, or a
/// percentage. Ordinary words, times, days and coin counts pass.
fn internal_name(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for word in lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()) {
        if INTERNAL_WORDS.contains(&word) {
            return Some(format!("the word '{word}'"));
        }
        let digits = word.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        if digits.len() < word.len() && !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()) {
            return Some(format!("the id '{word}'"));
        }
    }
    let b = text.as_bytes();
    if b.windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase()) {
        return Some("a CamelCase name".to_string());
    }
    if b.windows(3).any(|w| w[0].is_ascii_alphabetic() && matches!(w[1], b':' | b'=' | b'/') && w[2].is_ascii_digit()) {
        return Some("a key:value or a score".to_string());
    }
    if b.windows(2).any(|w| w[0].is_ascii_digit() && w[1] == b'%') {
        return Some("a percentage".to_string());
    }
    None
}

/// The texts `Font::draw` draws for the side of a game, as the screen shows it now.
fn drawn_texts(g: &Game) -> Vec<String> {
    let mut frame = platform::Frame::new(g.screen.frame.w as usize, g.screen.frame.h as usize);
    pane::record_texts(true);
    crate::side::draw(&mut frame, g);
    let texts = pane::take_texts();
    pane::record_texts(false);
    texts
}

/// The scripted screens of the check: the street, a villager's card, every page of the book,
/// the board and a talk, each in a fresh game on seed 1 at 960x540.
fn scripted_screens() -> Vec<(String, Game)> {
    let mut out = vec![("the street".to_string(), new_game((960, 540)))];
    {
        let mut g = new_game((960, 540));
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        out.push(("a villager's card".to_string(), g));
    }
    for tab in 0..7 {
        let mut g = new_game((960, 540));
        crate::side::book::open_tab(&mut g, tab);
        out.push((format!("the book, tab {tab}"), g));
    }
    {
        let mut g = new_game((960, 540));
        g.reading = Some(0);
        out.push(("the board".to_string(), g));
    }
    {
        let mut g = new_game((960, 540));
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        g.begin_talk(who);
        out.push(("a talk".to_string(), g));
    }
    {
        // The talk's menu in the old speech: the groups of acts, from Ask to Leave.
        let mut g = new_game((960, 540));
        g.life.set_speech_mode(town::organic::SpeechMode::Old);
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        g.begin_talk(who);
        out.push(("a talk's menu".to_string(), g));
    }
    out
}

#[test]
fn no_internal_name_on_screen() {
    let mut found = Vec::new();
    for (screen, g) in scripted_screens() {
        let texts = drawn_texts(&g);
        assert!(texts.len() > 3, "{screen}: too few texts drawn: {texts:?}");
        if screen == "the book, tab 0" {
            // The Self page keeps six things apart, each under its own heading on its own line.
            for head in ["Condition:", "Trade:", "Needs:", "Feeling:", "Relations:", "Reputation:", "Position:"] {
                assert!(texts.iter().any(|t| t.starts_with(head)), "the Self page has no {head} line: {texts:?}");
            }
        }
        for t in &texts {
            if let Some(why) = internal_name(t) {
                found.push(format!("{screen}: {t:?} has {why}"));
            }
        }
    }
    assert_eq!(found, Vec::<String>::new(), "internal names on screen");
}

#[test]
fn the_internal_name_check_catches_what_it_is_for_and_passes_plain_words() {
    for bad in ["Standing", "Office", "Town mood", "The town's mood", "strain rising", "Warmth", "person12", "PersonId", "mood:12/30/4", "trust=3", "40%"] {
        assert!(internal_name(bad).is_some(), "{bad:?} should be caught");
    }
    for plain in ["40 coins", "day 61", "12:00", "Dunmere", "Condition: you are well.", "Feeling: your nerves are calm.", "Skill: your reading is good."] {
        assert!(internal_name(plain).is_none(), "{plain:?} should pass: {:?}", internal_name(plain));
    }
}
