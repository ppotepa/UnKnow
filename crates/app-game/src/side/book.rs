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
use pane::model::{Book, Gear as GearLine, Map, Person};
use pane::widgets::{BookExtras, BookHit, BookLayout, Choice};
use std::cell::RefCell;
use world::items::Item;
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Theme, Ui};
use super::frame::{count, followed, Built};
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

/// The book of the player's character with the open page built: what a frame shows.
pub(crate) fn model(g: &Game) -> Book {
    model_of(g, tab(g))
}

/// The book of the player's character, from their own state only, with the page of `tab` built
/// and the other pages left empty: a page grows with play, and only one is ever shown. The
/// things page holds one row for each thing carried, in the order the old book lists them, so a
/// row is an index into `Game::inventory`; the coins are in the status.
pub(crate) fn model_of(g: &Game, tab: usize) -> Book {
    count(Built::Book);
    let mut book = Book { tab, ..Book::default() };
    match tab {
        0 => book.self_lines = g.self_lines(),
        THINGS => {
            let held = g.soc.goods[g.player.index()];
            let on = |item| held.wielded == Some(item) || held.worn == Some(item);
            book.things = g.inventory().into_iter().map(|(item, n)| format!("{n} x {}{}", item.name(), if on(item) { "  (on)" } else { "" })).collect();
        }
        2 => {
            book.people = g
                .people_entries(UNWRAPPED)
                .iter()
                .map(|e| {
                    let mut lines = e.lines.iter().map(|(l, _)| l.clone());
                    let name = lines.next().unwrap_or_default();
                    Person { name, known: lines.collect::<Vec<_>>().join(" ") }
                })
                .collect();
        }
        3 => book.requests = g.request_entries(UNWRAPPED).iter().map(joined).collect(),
        4 => book.journal = g.journal_entries(UNWRAPPED).iter().map(joined).collect(),
        GEAR => book.gear = g.gear_rows().into_iter().map(|r| GearLine { name: r.name, text: r.text }).collect(),
        _ => book.map = map(g),
    }
    book
}

/// The map page: the places the player has learned of, with their names, and where the
/// player stands. Nothing of a place not learned of is in it. It is the minimap's map
/// (`minimap::with_model`), drawn large with a list under it.
fn map(g: &Game) -> Map {
    crate::minimap::with_model(g, Map::clone)
}

/// The place of the piece of work the player follows, when they know it.
pub(crate) fn followed_place(g: &Game) -> Option<kernel::PlaceId> {
    g.author_place(&followed(g)?)
}

/// What a route is found from: the world, its map as it is (`minimap::mark_of`), the start and the goal.
type RouteKey = (u64, u64, i32, i32, i32, i32);
/// A route found: the tiles from the first step to the goal.
type Route = Vec<(i32, i32)>;

thread_local! {
    /// The last few routes found: the map is drawn every frame.
    static ROUTES: RefCell<Vec<(RouteKey, Route)>> = const { RefCell::new(Vec::new()) };
}

/// The way from `from` to `goal` over the street tiles (breadth first, four directions, the goal itself
/// allowed): the tiles from the first step to the goal, or none when the streets do not reach it.
#[cfg(test)]
pub(crate) fn route_to(g: &Game, from: world::Pos, goal: world::Pos) -> Route {
    route_on(g, crate::minimap::mark_of(&g.sim.world().map), from, goal)
}

/// `route_to` with the number of the map as it is already taken.
pub(crate) fn route_on(g: &Game, mark: u64, from: world::Pos, goal: world::Pos) -> Route {
    let world = g.sim.world();
    let key = (world.params.seed, mark, from.x, from.y, goal.x, goal.y);
    if let Some(hit) = ROUTES.with(|r| r.borrow().iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return hit;
    }
    let n = world.params.size as i32;
    let inside = |p: world::Pos| (0..n).contains(&p.x) && (0..n).contains(&p.y);
    let open = |q: world::Pos| inside(q) && (q == goal || world.map.get(q) == world::Tile::Path);
    let found = inside(from).then(|| sim::Sim::search(from, n, [(1, 0), (-1, 0), (0, 1), (0, -1)], open, |p| p == goal));
    let way: Route = found.flatten().unwrap_or_default().into_iter().map(|p| (p.x, p.y)).collect();
    ROUTES.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() >= 8 {
            r.remove(0);
        }
        r.push((key, way.clone()));
    });
    way
}

/// The map's mark for the piece of work the player follows: a ring on the author's place when the
/// player knows it, else a line saying it is not known yet.
pub(crate) fn followed_mark(g: &Game) -> (Vec<pane::model::MapMark>, String) {
    let Some(op) = followed(g) else { return (Vec::new(), String::new()) };
    let Some(place) = g.author_place(&op) else { return (Vec::new(), format!("Followed paper: {}", crate::board_screen::NOT_KNOWN.to_lowercase())) };
    let p = g.sim.world().place(place);
    let label = if g.known.named(op.issuer) { g.mind_names().short(op.issuer) } else { "Posted here".to_string() };
    (vec![pane::model::MapMark { x: p.corner.x, y: p.corner.y, w: p.width, h: p.height, label }], String::new())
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

/// What the layout of a drawn book depends on, as far as the player can change it between two frames.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shown {
    game: usize,
    seed: u64,
    r: Rect,
    tab: usize,
    cursor: Option<usize>,
    size: usize,
    face: bool,
}

impl Shown {
    fn of(g: &Game, r: Rect) -> Shown {
        Shown {
            game: std::ptr::from_ref(g) as usize,
            seed: g.sim.world().params.seed,
            r,
            tab: tab(g),
            cursor: cursor(g),
            size: super::item_rows::you_size(),
            face: super::item_rows::face(),
        }
    }
}

thread_local! {
    /// The layout of the book as the last frame drew it. View state, in no hash.
    static DRAWN: RefCell<Option<(Shown, BookLayout)>> = const { RefCell::new(None) };
}

/// Keeps the layout the frame's drawing of the book in `r` left in `extras`, for the clicks that follow.
pub(crate) fn keep(g: &Game, r: Rect, extras: &BookExtras) {
    let layout = extras.layout.take();
    DRAWN.with(|d| *d.borrow_mut() = Some((Shown::of(g, r), layout)));
}

/// The layout of the book in `r`: what the frame drew; a book not drawn as it now stands (no frame yet, or a key
/// turned the page since) is drawn once off screen.
fn layout(g: &Game, frame: Rect, r: Rect) -> BookLayout {
    let shown = Shown::of(g, r);
    if let Some(l) = DRAWN.with(|d| d.borrow().as_ref().filter(|k| k.0 == shown).map(|k| k.1.clone())) {
        return l;
    }
    count(Built::Scratch);
    let mut scratch = platform::Frame::new(frame.w.max(1) as usize, frame.h.max(1) as usize);
    let theme = Theme::generate(g.sim.world().params.seed, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
    let m = model(g);
    let mut surface = FrameSurface::new(&mut scratch);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(r);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, false);
    let ex = super::item_rows::extras(g);
    pane::widgets::book_with_rows(&mut ui, r, &m, cursor(g).is_some(), &[], cursor(g), &ex);
    ex.layout.take()
}

/// What a click at (x, y) does to the book drawn in `r`: the tabs and rows are read from
/// where the drawing put them, so the click hits exactly what was drawn. A click on the You
/// page's buttons acts here.
pub(crate) fn hit(g: &Game, frame: Rect, r: Rect, x: i32, y: i32) -> BookHit {
    let met = layout(g, frame, r).hit(x, y);
    super::item_rows::settle(met.step, met.face);
    met.hit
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
    let drawn = layout(g, g.screen.frame, r);
    (r.y..r.y + r.h).find(|&y| drawn.hit(x, y).hit.row == Some(row)).map(|y| (x, y))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod regard_tests;

#[cfg(test)]
mod page_tests;
