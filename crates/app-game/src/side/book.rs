//! The book in the side: seven docked tabs (self, things, people, requests, journal, gear, map)
//! with the words of each as the old book words them, a cursor row while the book has
//! the keys, and what Enter or a click does on a row: on the things page the item is
//! used, as Z did in the old book; on the gear page Enter uses the item too (armour is
//! worn or taken off, a weapon taken up or put down), but a click only chooses the row
//! (the mouse is a later packet). The open tab is the old book's section, so the two
//! agree; the cursor is kept in `Game::focus`, in no hash.

use town::item_words::ItemWords;
use crate::focus::Holder;
use crate::game::Game;
use pane::model::{Book, Gear as GearLine, Map, MapPlace, Person};
use pane::widgets::{BookHit, Choice};
use world::items::Item;
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Theme, Ui};
use platform::Key;

/// Wide enough that the old book's wrapping never breaks a sentence: each entry
/// comes back as whole sentences, and the side wraps them to its own width.
pub(crate) const UNWRAPPED: i32 = 1 << 20;

/// How near, in tiles, a place's door must be for the player to know of it from the street.
const SIGHT: u32 = 8;

/// The tabs of the side, in order.
const TABS: usize = 7;
/// The tab of the things page.
const THINGS: usize = 1;
/// The tab of the gear page.
const GEAR: usize = 5;
/// The tab of the map page.
const MAP: usize = 6;

/// The tab of the side for a section of the old book (Things, Self, Requests, Journal,
/// People, Gear, Map): 0 self, 1 things, 2 people, 3 requests, 4 journal, 5 gear, 6 map.
fn tab_of(section: usize) -> usize {
    match section {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 4,
        4 => 2,
        5 => 5,
        _ => 6,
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
        gear: g.gear_rows().into_iter().map(|r| GearLine { name: r.name, text: r.text }).collect(),
        map: map(g),
    }
}

/// The map page: the places the player has learned of, with their names, and where the
/// player stands. Nothing of a place not learned of is in it.
fn map(g: &Game) -> Map {
    let world = g.sim.world();
    let here = g.room_place();
    let places = g
        .learned
        .iter()
        .map(|&id| {
            let p = world.place(id);
            let kind = format!("{:?}", p.kind);
            // A home is shown as a house: its name would give away a family name not yet learnt.
            let name = if p.kind == world::PlaceKind::Home { "A house".to_string() } else { p.name.clone() };
            MapPlace { name, kind, x: p.corner.x, y: p.corner.y, w: p.width, h: p.height, here: here == Some(id) }
        })
        .collect();
    let at = match g.room_place() {
        Some(id) => world.place(id).entry,
        None => g.player_tile(),
    };
    let n = world.params.size as i32;
    let streets = if tab(g) == MAP {
        (0..n * n).map(|i| world.map.get(world::Pos::new(i % n, i / n)) == world::Tile::Path).collect()
    } else {
        Vec::new()
    };
    Map { size: (n, n), you: (at.x, at.y), places, streets }
}

/// Notes the places the player can now be said to know of: the one they stand in and any whose
/// door is within sight of them in the street. Kept in id order. In no hash.
pub(crate) fn learn_places(g: &mut Game) {
    if !g.observing {
        return;
    }
    let (here, room) = (g.player_tile(), g.room_place());
    let seen: Vec<_> = g
        .sim
        .world()
        .places
        .iter()
        .filter(|p| room == Some(p.id) || (room.is_none() && p.entry.steps_to(here) <= SIGHT))
        .map(|p| p.id)
        .filter(|id| !g.learned.contains(id))
        .collect();
    if !seen.is_empty() {
        g.learned.extend(seen);
        g.learned.sort();
    }
}

/// The wheel over the book (`steps` positive turns up): it moves the chosen row, one for each
/// step, and stops at the ends; the page follows the row. Gives the book the keys.
pub(crate) fn wheel(g: &mut Game, steps: i32) {
    g.focus.give(Holder::Book);
    let by = -steps.signum();
    if tab(g) == GEAR {
        let items = gear_items(g);
        if items.is_empty() {
            return;
        }
        let pos = items.iter().position(|&r| r == g.focus.row).unwrap_or(0) as i32;
        g.focus.row = items[(pos + by).clamp(0, items.len() as i32 - 1) as usize];
    } else {
        let n = rows(g).max(1) as i32;
        g.focus.row = (g.focus.row as i32 + by).clamp(0, n - 1) as usize;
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
        4 => m.journal.len(),
        5 => m.gear.len(),
        _ => m.map.places.len(),
    }
}

/// The rows of the gear page that hold an item: the only rows the cursor may choose. The
/// two slot lines ("In hand", "Worn on the body") are headers and are never selected.
fn gear_items(g: &Game) -> Vec<usize> {
    g.gear_rows().iter().enumerate().filter(|(_, r)| r.item.is_some()).map(|(i, _)| i).collect()
}

/// Puts the gear page's cursor on an item row: the first item when the cursor is on a header
/// or past the list. With no items the cursor stays at 0 and is not drawn (see `cursor`).
fn gear_settle(g: &mut Game) {
    let items = gear_items(g);
    if !items.contains(&g.focus.row) {
        g.focus.row = items.first().copied().unwrap_or(0);
    }
}

/// The cursor to draw: the chosen row while the book has the keys. On the gear page it is
/// drawn only when there is an item to choose.
pub(crate) fn cursor(g: &Game) -> Option<usize> {
    if g.focus.holder() != Holder::Book {
        return None;
    }
    if tab(g) == GEAR && gear_items(g).is_empty() {
        return None;
    }
    Some(g.focus.row)
}

/// Opens a tab of the side (0 self .. 4 journal) at its first row; on the gear page, the first item.
pub(crate) fn open_tab(g: &mut Game, t: usize) {
    g.open_section(Game::page_section(t.min(TABS - 1) as u8));
    g.focus.row = 0;
    if tab(g) == GEAR {
        gear_settle(g);
    }
}

/// An arrow while the book has the keys: Up and Down choose a row, Left and Right a tab.
/// On the gear page Up and Down move over the item rows only, and stop at the ends.
pub(crate) fn arrow(g: &mut Game, k: Key) {
    let t = tab(g);
    if t == GEAR {
        let items = gear_items(g);
        if items.is_empty() {
            return;
        }
        let pos = items.iter().position(|&r| r == g.focus.row).unwrap_or(0);
        match k {
            Key::Up => g.focus.row = items[pos.saturating_sub(1)],
            Key::Down => g.focus.row = items[(pos + 1).min(items.len() - 1)],
            Key::Left => open_tab(g, (t + TABS - 1) % TABS),
            Key::Right => open_tab(g, (t + 1) % TABS),
            _ => {}
        }
        return;
    }
    let n = rows(g).max(1);
    match k {
        Key::Up => g.focus.row = (g.focus.row.min(n - 1) + n - 1) % n,
        Key::Down => g.focus.row = (g.focus.row + 1) % n,
        Key::Left => open_tab(g, (t + TABS - 1) % TABS),
        Key::Right => open_tab(g, (t + 1) % TABS),
        _ => {}
    }
}

/// Enter on the chosen row: on the things page the item is used, as Z did in the old book,
/// and on the gear page the item of the row is used the same way (a slot line does nothing).
/// The cursor stays on the list. The other pages are read, not acted on.
pub(crate) fn confirm(g: &mut Game) {
    let row = g.focus.row;
    match tab(g) {
        THINGS => {
            if let Some(&(item, _)) = g.inventory().get(row) {
                if !g.may_use(item) {
                    return;
                }
                g.use_item(item);
                let left = g.inventory().len();
                g.focus.row = row.min(left.saturating_sub(1));
            }
        }
        GEAR => {
            if let Some(item) = g.gear_rows().get(row).and_then(|r| r.item) {
                if !g.may_use(item) {
                    return;
                }
                g.use_item(item);
                g.focus.row = row;
                gear_settle(g);
            }
        }
        _ => {}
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

/// Frames within which a second click on the same row is a double click.
const DOUBLE: u64 = 30;
/// Pixels the pointer must move from a press for it to be a drag and not a click.
pub(crate) const SLOP: i32 = 4;

/// What the mouse holds between a press and a release on the book. In no hash.
#[derive(Default, Debug)]
pub(crate) struct Hand {
    /// The item grabbed at the last press and the pixel it was grabbed at.
    pub(crate) grab: Option<(Item, i32, i32)>,
    /// The last press on an item row: the frame, the tab and the row.
    last: Option<(u64, usize, usize)>,
}

/// The item a row of the open tab holds, if it holds one: on the things page every row, on the
/// gear page only the item rows.
fn item_at(g: &Game, row: usize) -> Option<Item> {
    match tab(g) {
        THINGS => g.inventory().get(row).map(|&(item, _)| item),
        GEAR => g.gear_rows().get(row).and_then(|r| r.item),
        _ => None,
    }
}

/// A press on the book at (x, y): a tab opens its page; a row of an item is chosen and
/// grabbed, and a second press on it soon after uses it as Enter does. Either gives the
/// book the keys.
pub(crate) fn click(g: &mut Game, hit: BookHit, x: i32, y: i32) {
    g.focus.give(Holder::Book);
    g.hand.grab = None;
    if let Choice::Tab(t) = hit.choice {
        open_tab(g, t);
        g.hand.last = None;
    } else if let Some(row) = hit.row {
        let Some(item) = item_at(g, row) else {
            g.hand.last = None;
            if tab(g) != GEAR {
                g.focus.row = row;
            }
            return;
        };
        g.focus.row = row;
        let (now, t) = (g.age, tab(g));
        if g.hand.last.is_some_and(|(at, tb, r)| tb == t && r == row && now.saturating_sub(at) <= DOUBLE) {
            g.hand.last = None;
            confirm(g);
        } else {
            g.hand.last = Some((now, t, row));
            g.hand.grab = Some((item, x, y));
        }
    }
}

/// What a release at (x, y) does with an item grabbed on the book: far enough from the press
/// it is a drag, and it ends on the figure (used or put on), on the world (dropped where the
/// player stands) or nowhere (put back). True when the release was a drag's end.
pub(crate) fn release(g: &mut Game, x: i32, y: i32) -> bool {
    let Some((item, gx, gy)) = g.hand.grab.take() else { return false };
    if (x - gx).abs().max((y - gy).abs()) < SLOP {
        return false;
    }
    g.hand.last = None;
    if figure_at(g, x, y) {
        g.dress_item(item);
        settle(g, item);
    } else if g.screen.world.contains(x, y) {
        g.drop_item(item);
        settle(g, item);
    }
    true
}

/// Keeps the cursor on a row of the open page after an item went or changed.
fn settle(g: &mut Game, item: Item) {
    match tab(g) {
        GEAR => {
            let at = g.gear_rows().iter().position(|r| r.item == Some(item));
            g.focus.row = at.unwrap_or(g.focus.row);
            gear_settle(g);
        }
        _ => {
            let left = g.inventory().len();
            g.focus.row = g.focus.row.min(left.saturating_sub(1));
        }
    }
}

/// True when a point is on the card in the side, which shows the character while an item is
/// carried (`carrying`): the figure an item is put on.
pub(crate) fn figure_at(g: &Game, x: i32, y: i32) -> bool {
    card_rect(g).is_some_and(|r| r.contains(x, y))
}

/// True while an item is being carried: grabbed on the book and the pointer moved off the
/// press. The card then shows the character, whoever was in the ring, as the figure to drop on.
pub(crate) fn carrying(g: &Game) -> bool {
    g.hand.grab.is_some_and(|(_, gx, gy)| g.pointer.shown && (g.pointer.x - gx).abs().max((g.pointer.y - gy).abs()) >= SLOP)
}

/// The rectangle of the focus card in the side.
pub(crate) fn card_rect(g: &Game) -> Option<Rect> {
    let placed = crate::screen::solve(g.screen.table, g.screen.frame).ok()?;
    pane::layout::find(&placed, "focus").map(|p| p.rect)
}

/// The pixel of the row that holds `item` on the open page, in the middle of the book: where a
/// press would grab it (the probe's and the tests' way to a row by name).
pub(crate) fn row_pixel(g: &Game, item: Item) -> Option<(i32, i32)> {
    let placed = crate::screen::solve(g.screen.table, g.screen.frame).ok()?;
    let r = pane::layout::find(&placed, "book")?.rect;
    let x = r.x + r.w / 2;
    let row = (0..rows(g)).find(|&i| item_at(g, i) == Some(item))?;
    (r.y..r.y + r.h).find(|&y| hit(g, g.screen.frame, r, x, y).row == Some(row)).map(|y| (x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;
    use kernel::PersonId;
    use platform::{Button, Mouse};
    use talk::Tone;
    use world::items::Item;
    use world::Params;

    /// A new game with the side shown, cut by the default table.
    fn split() -> Game {
        let mut g = Game::new(&Params::default(), 32);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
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
            b.screen = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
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
        for (page, name) in [(0u8, "Self"), (1, "Things"), (2, "People"), (3, "Requests"), (4, "Journal"), (5, "Gear")] {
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
        // Two clicks on the row do the same.
        let mut clicked = split();
        tap(&mut clicked, Key::Page(1));
        tap(&mut clicked, Key::Cancel);
        let (x, y) = row_pixel(&clicked, first).expect("a row to click");
        press(&mut clicked, x, y);
        lift(&mut clicked, x, y);
        clicked.step();
        press(&mut clicked, x, y);
        lift(&mut clicked, x, y);
        assert_eq!(clicked.focus.holder(), Holder::Book);
        assert_eq!(clicked.inventory(), old.inventory());
        assert_eq!(clicked.soc.goods[clicked.player.index()], old.soc.goods[old.player.index()]);
    }

    #[test]
    fn book_enter_says_what_was_used() {
        // Fault I2: Enter on the first thing used it and said nothing. The toast names it now.
        let mut g = split();
        let (item, n) = g.inventory()[0];
        tap(&mut g, Key::Page(1));
        tap(&mut g, Key::Confirm);
        let said = g.toast.as_ref().map(|t| t.0.clone()).expect("a toast");
        assert!(said.contains(item.name()), "{said}");
        assert_eq!(g.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
    }

    /// The row of the gear page that holds `item`, as the page draws it.
    fn gear_row(g: &Game, item: Item) -> usize {
        model(g).gear.iter().position(|r| r.name.ends_with(item.name())).expect("a gear row for the item")
    }

    /// The demo town at noon, and its stall keeper (as the shop's tests have it).
    fn noon() -> (Game, PersonId) {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        let keeper = (0..16).map(PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
        (g, keeper)
    }

    #[test]
    fn the_gear_page_lists_every_item_after_a_purchase() {
        let (mut g, keeper) = noon();
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        g.begin_trade(keeper);
        let (item, _) = g.soc.goods[keeper.index()].items()[0];
        let deal = g.deal_for(keeper, item, false);
        assert!(g.make_offer(deal, Tone::Plain));
        assert!(g.inventory().iter().any(|&(i, _)| i == item), "the purchase did not arrive");
        // The trade window keeps the keys until it is closed; the player leaves it first.
        g.conv = None;
        tap(&mut g, Key::Page(5));
        let m = model(&g);
        assert_eq!(m.tab, 5);
        assert_eq!(m.gear.len(), 2 + g.inventory().len());
        for (held, n) in g.inventory() {
            let row = m.gear.iter().find(|r| r.name == held.count_words(n)).unwrap_or_else(|| panic!("no row for {}", held.name()));
            assert!(row.text.to_lowercase().starts_with(held.category()) && row.text.contains(held.use_word()), "{}", row.text);
        }
        for line in m.gear.iter().take(2) {
            assert!(line.name.is_empty() && line.text.ends_with('.'), "{line:?}");
        }
    }

    #[test]
    fn enter_on_the_gear_page_wears_and_takes_off_armour() {
        let mut g = split();
        let me = g.player.index();
        g.soc.goods[me].add(Item::Jerkin, 1);
        tap(&mut g, Key::Page(5));
        assert_eq!(g.focus.holder(), Holder::Book);
        let row = gear_row(&g, Item::Jerkin);
        g.focus.row = row;
        tap(&mut g, Key::Confirm);
        assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
        let m = model(&g);
        assert_eq!(m.gear[1].text, "Worn on the body: leather jerkin.");
        assert_eq!(m.gear[row].text, "Armour: wear on the body. Worn now.");
        assert_eq!(g.focus.row, row, "the cursor stays on the row");
        tap(&mut g, Key::Confirm);
        assert_eq!(g.soc.goods[me].worn, None);
        assert_eq!(model(&g).gear[1].text, "Worn on the body: nothing.");
        assert_eq!(g.soc.goods[me].count(Item::Jerkin), 1, "taking off does not give the item away");
    }

    /// The cursor of the gear page is on an item row: the first item on opening, Down moves
    /// to the next item, Up from the first item stays, and with no items there is no cursor.
    #[test]
    fn the_gear_cursor_moves_over_items_only() {
        let mut g = split();
        tap(&mut g, Key::Page(5));
        let rows = g.gear_rows();
        let loaf = rows.iter().position(|r| r.item == Some(Item::Bread)).expect("a loaf");
        let hides = rows.iter().position(|r| r.item == Some(Item::Hide)).expect("hides");
        assert_eq!(cursor(&g), Some(loaf), "opening selects the first item, not a slot line");
        tap(&mut g, Key::Down);
        assert_eq!(cursor(&g), Some(hides));
        tap(&mut g, Key::Up);
        assert_eq!(cursor(&g), Some(loaf));
        tap(&mut g, Key::Up);
        assert_eq!(cursor(&g), Some(loaf), "Up from the first item stays");
        let me = g.player.index();
        g.soc.goods[me] = world::items::Holdings::default();
        tap(&mut g, Key::Page(5));
        assert_eq!(cursor(&g), None, "no items, no bar");
    }

    /// A press of the left button at a pixel, as the window reports it, then one frame.
    fn press(g: &mut Game, x: i32, y: i32) {
        let left = Button { down: true, pressed: true, released: false };
        crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
        g.step();
    }

    /// The button coming up at a pixel; no frame passes, so what it did can be read in the same one.
    fn lift(g: &mut Game, x: i32, y: i32) {
        let left = Button { down: false, pressed: false, released: true };
        crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
    }

    /// The pixel of a row of an item on the page now open.
    fn at_item(g: &Game, item: Item) -> (i32, i32) {
        row_pixel(g, item).expect("the item has a row")
    }

    /// The middle of the card's face, and of the world.
    fn figure(g: &Game) -> (i32, i32) {
        let r = card_rect(g).unwrap();
        (r.x + 14, r.y + r.h / 2)
    }

    fn world_middle(g: &Game) -> (i32, i32) {
        (g.screen.world.x + g.screen.world.w / 2, g.screen.world.y + g.screen.world.h / 2)
    }

    /// The picture of the character on the card, as drawn now.
    fn preview(g: &Game) -> Option<pane::model::Portrait> {
        crate::side::focus::model(g).portrait
    }

    /// The gear page of a game whose player carries a jerkin and a knife.
    fn armed() -> Game {
        let mut g = split();
        let me = g.player.index();
        g.soc.goods[me].add(Item::Jerkin, 1);
        g.soc.goods[me].add(Item::Knife, 1);
        tap(&mut g, Key::Page(5));
        g
    }

    #[test]
    fn click_selects() {
        let mut g = armed();
        let me = g.player.index();
        let before = g.soc.goods[me];
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        lift(&mut g, x, y);
        assert_eq!(g.focus.row, gear_row(&g, Item::Jerkin));
        assert_eq!(g.focus.holder(), Holder::Book);
        assert_eq!(g.soc.goods[me], before, "one click chooses and uses nothing");
        // A click on another item moves the choice; two clicks far apart in time are two clicks.
        let (kx, ky) = at_item(&g, Item::Knife);
        for _ in 0..60 {
            g.step();
        }
        press(&mut g, kx, ky);
        lift(&mut g, kx, ky);
        assert_eq!(g.focus.row, gear_row(&g, Item::Knife));
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        lift(&mut g, x, y);
        for _ in 0..60 {
            g.step();
        }
        press(&mut g, x, y);
        lift(&mut g, x, y);
        assert_eq!(g.soc.goods[me], before, "slow clicks never use");
    }

    #[test]
    fn double_click_uses() {
        let mut g = armed();
        let me = g.player.index();
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        lift(&mut g, x, y);
        press(&mut g, x, y);
        lift(&mut g, x, y);
        assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
        assert_eq!(model(&g).gear[1].text, "Worn on the body: leather jerkin.");
        // On the things page, two clicks on food eat it, as Enter does.
        let mut h = split();
        tap(&mut h, Key::Page(1));
        let (item, n) = h.inventory()[0];
        let (x, y) = at_item(&h, item);
        press(&mut h, x, y);
        lift(&mut h, x, y);
        press(&mut h, x, y);
        lift(&mut h, x, y);
        assert_eq!(h.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
        assert!(h.toast.as_ref().is_some_and(|t| t.0.contains(item.name())), "{:?}", h.toast);
    }

    #[test]
    fn drag_to_figure_equips() {
        let mut g = armed();
        let me = g.player.index();
        let bare = preview(&g);
        assert!(bare.is_some(), "the card shows the character");
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        let (u, v) = figure(&g);
        lift(&mut g, u, v);
        assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
        // The preview is the same frame's: no step passed since the button came up.
        let dressed = preview(&g);
        assert_ne!(dressed, bare, "the jerkin shows on the figure");
        let (x, y) = at_item(&g, Item::Knife);
        press(&mut g, x, y);
        lift(&mut g, u, v);
        assert_eq!(g.soc.goods[me].wielded, Some(Item::Knife));
        assert_ne!(preview(&g), dressed, "the knife shows in the hand");
        assert!(g.focus.row == gear_row(&g, Item::Knife), "the cursor follows the item");
    }

    #[test]
    fn the_card_shows_the_character_while_an_item_is_carried_over_a_stranger() {
        let (mut g, _) = noon();
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        let me = g.player.index();
        g.soc.goods[me].add(Item::Jerkin, 1);
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        let at = g.tile_of(who);
        'near: for dy in -1..=1 {
            for dx in -1..=1 {
                let p = world::Pos::new(at.x + dx, at.y + dy);
                if (dx, dy) != (0, 0) && g.standable(p) {
                    g.place_player(&format!("{},{}", p.x, p.y));
                    g.step();
                    if crate::side::focus::target(&g).is_some() {
                        break 'near;
                    }
                }
            }
        }
        assert!(crate::side::focus::target(&g).is_some(), "someone is in the ring");
        tap(&mut g, Key::Page(5));
        assert_ne!(crate::side::focus::model(&g).title, "You");
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        let (u, v) = figure(&g);
        crate::side::mouse(&mut g, Mouse { x: u, y: v, over: true, ..Mouse::default() });
        assert_eq!(crate::side::focus::model(&g).title, "You", "carried over the card, the card is the character's");
        lift(&mut g, u, v);
        assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
    }

    #[test]
    fn wielding_says_in_hand() {
        let mut g = armed();
        let row = gear_row(&g, Item::Knife);
        g.focus.row = row;
        tap(&mut g, Key::Confirm);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You take the knife in hand."));
        tap(&mut g, Key::Confirm);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You put the knife away."));
    }

    #[test]
    fn wearing_says_put_on() {
        let mut g = armed();
        g.focus.row = gear_row(&g, Item::Jerkin);
        tap(&mut g, Key::Confirm);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You put on the leather jerkin."));
        tap(&mut g, Key::Confirm);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You take off the leather jerkin."));
        let mut h = split();
        tap(&mut h, Key::Page(1));
        tap(&mut h, Key::Confirm);
        assert!(h.toast.as_ref().is_some_and(|t| t.0.starts_with("You eat ")), "{:?}", h.toast);
    }

    /// Drops the item of the open page's first row by the mouse, and gives the world the keys.
    fn drop_first(g: &mut Game) -> Item {
        let (item, _) = g.inventory()[0];
        let (x, y) = at_item(g, item);
        press(g, x, y);
        let (u, v) = world_middle(g);
        lift(g, u, v);
        tap(g, Key::Cancel);
        item
    }

    #[test]
    fn a_dropped_pile_is_picked_up() {
        // By E, standing on it.
        let mut g = split();
        tap(&mut g, Key::Page(1));
        let item = drop_first(&mut g);
        assert_eq!(g.focus.holder(), Holder::World);
        assert_eq!(g.ground.len(), 1);
        tap(&mut g, Key::Act);
        assert!(g.ground.is_empty(), "the pile is gone");
        assert_eq!(g.toast.as_ref().map(|t| t.0.clone()), Some(format!("You pick up {}.", item.count_words(1))));
        // By a click on its tile.
        let mut h = split();
        tap(&mut h, Key::Page(1));
        drop_first(&mut h);
        let (place, at) = (h.ground[0].0, h.ground[0].1);
        assert_eq!(place, h.room_place());
        let (cx, cy) = h.camera();
        let (px, py) = (at.x * h.tile + h.tile / 2 - cx, at.y * h.tile + h.tile / 2 - cy);
        press(&mut h, px, py);
        lift(&mut h, px, py);
        assert!(h.ground.is_empty(), "a click on the pile takes it");
    }

    #[test]
    fn a_drop_then_pick_up_leaves_the_counts_unchanged() {
        let mut g = split();
        let me = g.player.index();
        let before = g.soc.goods[me];
        tap(&mut g, Key::Page(1));
        drop_first(&mut g);
        assert_ne!(g.soc.goods[me], before);
        tap(&mut g, Key::Act);
        assert_eq!(g.soc.goods[me], before);
        assert!(g.ground.is_empty());
    }

    #[test]
    fn drag_to_world_drops() {
        let mut g = split();
        tap(&mut g, Key::Page(1));
        let (item, n) = g.inventory()[0];
        let (place, tile) = (g.room_place(), g.player_tile());
        let (x, y) = at_item(&g, item);
        press(&mut g, x, y);
        let (u, v) = world_middle(&g);
        lift(&mut g, u, v);
        assert_eq!(g.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
        assert_eq!(g.ground, vec![(place, tile, item)], "it lies where the player stands");
        assert!(g.toast.as_ref().is_some_and(|t| t.0.starts_with("You drop")), "{:?}", g.toast);
        // A drop moves the hash only once something lies on the ground.
        assert_ne!(g.hash(), split().hash());
        // A worn thing dropped, the last of it, is no longer worn.
        let mut h = armed();
        let me = h.player.index();
        let (x, y) = at_item(&h, Item::Jerkin);
        press(&mut h, x, y);
        let (u, v) = figure(&h);
        lift(&mut h, u, v);
        assert_eq!(h.soc.goods[me].worn, Some(Item::Jerkin));
        let (x, y) = at_item(&h, Item::Jerkin);
        press(&mut h, x, y);
        let (u, v) = world_middle(&h);
        lift(&mut h, u, v);
        assert_eq!(h.soc.goods[me].worn, None);
        assert_eq!(h.soc.goods[me].count(Item::Jerkin), 0);
    }

    #[test]
    fn a_refused_drag_says_why() {
        let mut g = armed();
        let me = g.player.index();
        let before = g.soc.goods[me];
        // Hides are goods: the check refuses them as use, in the words the key gives.
        let (x, y) = at_item(&g, Item::Hide);
        press(&mut g, x, y);
        let (u, v) = figure(&g);
        lift(&mut g, u, v);
        let said = g.toast.as_ref().map(|t| t.0.clone()).expect("a toast");
        let mut by_key = split();
        by_key.soc.goods[me].add(Item::Jerkin, 1);
        tap(&mut by_key, Key::Page(1));
        let hides = by_key.inventory().iter().position(|(i, _)| *i == Item::Hide).unwrap();
        by_key.focus.row = hides;
        tap(&mut by_key, Key::Confirm);
        assert_eq!(Some(said.clone()), by_key.toast.as_ref().map(|t| t.0.clone()));
        assert_eq!(said, "That is for trade, not for use.");
        assert_eq!(g.soc.goods[me], before, "a refused drag changes nothing");
        // What is on already says so, and stays on.
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        lift(&mut g, u, v);
        let (x, y) = at_item(&g, Item::Jerkin);
        press(&mut g, x, y);
        lift(&mut g, u, v);
        assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("That is on already."));
        // A drag that ends on the status (neither the figure nor the world) changes nothing.
        let held = g.soc.goods[me];
        let (x, y) = at_item(&g, Item::Bread);
        press(&mut g, x, y);
        let side = g.screen.side;
        lift(&mut g, side.x + 2, side.y + 2);
        assert_eq!(g.soc.goods[me], held);
        assert!(g.ground.is_empty());
    }

    /// The things and the card of the old test are the same as before the mouse got them.
    #[test]
    fn a_click_on_the_gear_page_chooses_a_row_and_uses_nothing() {
        let mut g = split();
        let me = g.player.index();
        g.soc.goods[me].add(Item::Jerkin, 1);
        tap(&mut g, Key::Page(5));
        let before = g.hash();
        let row = gear_row(&g, Item::Jerkin);
        click(&mut g, BookHit { choice: Choice::None, row: Some(row) }, 0, 0);
        assert_eq!(g.focus.row, row);
        assert_eq!(g.soc.goods[me].worn, None);
        assert_eq!(g.hash(), before);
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
            assert_eq!(digest(Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()), left, "{script}");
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

#[cfg(test)]
mod page_tests {
    use super::*;
    use crate::screen::Screen;
    use platform::{Button, Mouse};
    use world::Params;

    const SIZES: [(i32, i32); 2] = [(960, 540), (640, 480)];

    fn at(w: i32, h: i32) -> Game {
        let mut g = Game::new(&Params::default(), 32);
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        g
    }

    fn tap(g: &mut Game, k: Key) {
        g.key(k, true);
        g.key(k, false);
    }

    fn click_at(g: &mut Game, x: i32, y: i32) {
        let left = Button { down: true, pressed: true, released: false };
        crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
        g.step();
        let left = Button { down: false, pressed: false, released: true };
        crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
    }

    fn book_rect(g: &Game) -> Rect {
        let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
        pane::layout::find(&placed, "book").unwrap().rect
    }

    /// A pixel on the tab of page `t`, found by asking the drawn book what a press there chooses.
    fn tab_pixel(g: &Game, t: usize) -> (i32, i32) {
        let r = book_rect(g);
        for y in r.y..r.y + 26 {
            for x in r.x..r.x + r.w {
                if hit(g, g.screen.frame, r, x, y).choice == Choice::Tab(t) {
                    return (x, y);
                }
            }
        }
        panic!("no tab {t} in the book");
    }

    /// A pixel on a row of the open page, found the same way.
    fn row_at(g: &Game, row: usize) -> Option<(i32, i32)> {
        let r = book_rect(g);
        let x = r.x + r.w / 2;
        (r.y..r.y + r.h).find(|&y| hit(g, g.screen.frame, r, x, y).row == Some(row)).map(|y| (x, y))
    }

    #[test]
    fn every_page_opens_by_its_key_and_by_a_click_on_its_tab() {
        let names = ["Self", "Things", "People", "Requests", "Journal", "Gear", "Map"];
        for (w, h) in SIZES {
            for (t, name) in names.iter().enumerate() {
                let mut g = at(w, h);
                tap(&mut g, Key::Page(t as u8));
                assert_eq!((g.focus.holder(), tab(&g), model(&g).tab), (Holder::Book, t, t), "key {t} at {w}");
                assert_eq!(crate::book::SECTIONS[g.book.section], *name);
                // From another page, a click on the tab.
                let mut g = at(w, h);
                open_tab(&mut g, (t + 1) % TABS);
                let (x, y) = tab_pixel(&g, t);
                click_at(&mut g, x, y);
                assert_eq!((g.focus.holder(), tab(&g)), (Holder::Book, t), "click {t} at {w}");
            }
        }
    }

    #[test]
    fn a_click_on_a_row_of_a_read_page_chooses_it() {
        for (w, h) in SIZES {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(0));
            assert!(model(&g).self_lines.len() > 3);
            let (x, y) = row_at(&g, 2).expect("row 2 is drawn");
            click_at(&mut g, x, y);
            assert_eq!(cursor(&g), Some(2), "at {w}");
        }
    }

    #[test]
    fn the_wheel_moves_down_a_list_longer_than_the_page_and_stops_at_its_ends() {
        // The gear page at the small frame: every item has a line of words, so ten of them are
        // taller than the page.
        let mut g = at(640, 480);
        let me = g.player.index();
        for item in Item::ALL {
            g.soc.goods[me].add(item, 1);
        }
        tap(&mut g, Key::Page(5));
        let items = gear_items(&g);
        assert!(items.len() >= 8);
        let last = *items.last().unwrap();
        assert!(row_at(&g, last).is_none(), "the list fits the page");
        let r = book_rect(&g);
        crate::side::mouse(&mut g, Mouse { x: r.x + r.w / 2, y: r.y + r.h / 2, over: true, ..Mouse::default() });
        assert_eq!(g.focus.row, items[0]);
        for (want, row) in items.iter().enumerate().take(4).skip(1) {
            g.wheel(-1);
            assert_eq!(g.focus.row, *row, "step {want}");
        }
        g.wheel(1);
        assert_eq!(g.focus.row, items[2]);
        for _ in 0..items.len() + 3 {
            g.wheel(-1);
        }
        assert_eq!(g.focus.row, last, "stops at the last item");
        assert!(row_at(&g, last).is_some(), "the page follows the row");
        for _ in 0..items.len() + 3 {
            g.wheel(1);
        }
        assert_eq!(g.focus.row, items[0]);
        // The same on the things page, where every row is an item.
        tap(&mut g, Key::Page(1));
        g.wheel(-1);
        g.wheel(-1);
        assert_eq!(g.focus.row, 2);
        // Off the book the wheel does not touch it.
        let (x, y) = (g.screen.world.x + 20, g.screen.world.y + 20);
        crate::side::mouse(&mut g, Mouse { x, y, over: true, ..Mouse::default() });
        g.wheel(-1);
        assert_eq!(g.focus.row, 2);
    }

    #[test]
    fn the_map_shows_the_player_and_a_named_place_and_hides_places_not_learned_of() {
        for (w, h) in SIZES {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(6));
            g.step();
            let m = model(&g).map;
            let here = g.player_tile();
            assert_eq!(m.you, (here.x, here.y));
            assert!(!m.places.is_empty(), "no place is known from the start square");
            let world = g.sim.world();
            for p in &m.places {
                assert!(p.name == "A house" || world.places.iter().any(|q| q.name == p.name && !p.name.is_empty()), "{}", p.name);
            }
            let first = &m.places[0];
            assert_eq!(model(&g).tab, 6);
            // A place far from the player is not on the map until the player has been near it.
            let far = world.places.iter().max_by_key(|p| p.entry.steps_to(here)).unwrap();
            if far.entry.steps_to(here) > SIGHT {
                assert!(!m.places.iter().any(|p| p.name == far.name), "{} is not learned of", far.name);
            }
            // The list of the page names the places, and a click on a row chooses it.
            let (x, y) = row_at(&g, 0).expect("the first place has a row");
            click_at(&mut g, x, y);
            assert_eq!(cursor(&g), Some(0));
            assert!(!first.name.is_empty());
        }
    }

    /// The side drawn as the game draws it, and the theme it was drawn with.
    fn drawn(g: &Game) -> (platform::Frame, Theme) {
        let mut f = platform::Frame::new(g.screen.frame.w as usize, g.screen.frame.h as usize);
        crate::side::draw(&mut f, g);
        let colors: [platform::Rgb; 64] = std::array::from_fn(|i| f.palette[i]);
        let th = Theme::generate(g.sim.world().params.seed, &colors);
        (f, th)
    }

    /// The rows of the book rectangle taken by the map box (below the tabs, above the names).
    fn map_zone(g: &Game) -> Rect {
        let r = book_rect(g);
        Rect::new(r.x, r.y + 24, r.w, (r.h - 24) * 62 / 100)
    }

    fn count(f: &platform::Frame, z: Rect, c: u8) -> usize {
        (z.y..z.y + z.h).flat_map(|y| (z.x..z.x + z.w).map(move |x| (x, y))).filter(|&(x, y)| f.pixels[y as usize * f.w + x as usize] == c).count()
    }

    #[test]
    fn map_fills_the_box_with_the_town() {
        for (w, h) in SIZES {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(6));
            g.step();
            let m = model(&g).map;
            let n = m.size.0;
            assert_eq!(m.streets.len() as i32, n * n);
            assert!(m.streets.iter().filter(|&&r| r).count() > 40, "the streets are in the model");
            let (f, th) = drawn(&g);
            let z = map_zone(&g);
            // The box: the extent of its ground colour in the zone.
            let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, 0, i32::MAX, 0);
            for y in z.y..z.y + z.h {
                for x in z.x..z.x + z.w {
                    if f.pixels[y as usize * f.w + x as usize] == th.paper_dark {
                        (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                    }
                }
            }
            // The box is as wide as the page allows (the zone's width less the page's margin),
            // whatever the size of the town, and square.
            let wide = x1 - x0 + 1;
            assert!(wide >= (z.w - 8).min(z.h) - 4, "the box is {wide} wide at {w}");
            assert!(y1 - y0 + 1 >= wide, "the box is {} tall at {w}", y1 - y0 + 1);
            // Streets and the box fill it: both inks are there in quantity.
            assert!(count(&f, z, th.paper_dark) > (n * n) as usize, "the town's ground fills the box");
        }
    }

    #[test]
    fn map_click_chooses_the_place() {
        for (w, h) in SIZES {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(6));
            g.step();
            let n = model(&g).map.places.len();
            assert!(n >= 2);
            let r = book_rect(&g);
            let zone = map_zone(&g);
            for want in [1, n - 1] {
                let found = (zone.y..zone.y + zone.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).find(|&(x, y)| hit(&g, g.screen.frame, r, x, y).row == Some(want));
                let (x, y) = found.unwrap_or_else(|| panic!("place {want} is not on the map at {w}"));
                click_at(&mut g, x, y);
                assert_eq!(cursor(&g), Some(want), "at {w}");
            }
        }
    }

    #[test]
    fn the_chosen_place_is_outlined() {
        for (w, h) in SIZES {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(6));
            g.step();
            g.focus.row = 1;
            let z = map_zone(&g);
            let (f1, th) = drawn(&g);
            let outlined = count(&f1, z, th.accent);
            g.focus.row = 0;
            let (f0, _) = drawn(&g);
            assert_ne!(f0.pixels, f1.pixels, "the outline does not move with the row at {w}");
            // The world has the keys: no row is chosen, so no outline (only the dot and the ring remain).
            tap(&mut g, Key::Cancel);
            let (f2, _) = drawn(&g);
            assert!(outlined >= count(&f2, z, th.accent) + 8, "no outline at {w}: {outlined} against {}", count(&f2, z, th.accent));
        }
    }
}
