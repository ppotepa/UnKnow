//! The mouse, as text: `hover`, `click`, `rclick`, `drag` and `choose`, and the pointer's rows
//! (what is under it, the open menu, the trade window) that `state` lists.

use super::protocol::{value, Point, Row};
use crate::game::{spot_on, Game};
use crate::hover;
use crate::pointer::{self, Act, Goal as Spot, LeftClick, Word};
use crate::view::project;
use crate::windows;
use town::item_words::ItemWords;
use world::built::{units_of_tile, FixtureKind, UNIT};
use world::Pos;

/// The pixel of a point of the screen, in the frame. A tile's pixel is that of its middle on the player's floor.
fn pixel(g: &mut Game, p: Point) -> Result<(i32, i32), String> {
    // The picture of this moment, which every place on the frame is asked of.
    crate::view::settle(g);
    let (at, what) = match p {
        Point::Px(x, y) => (Some((x, y)), format!("at={x},{y}")),
        Point::Tile(tx, ty) => {
            let (x, y) = units_of_tile(Pos::new(tx, ty));
            (project::spot_px(g, spot_on(g.floor, x, y), 0), format!("tile={tx},{ty}"))
        }
    };
    at.filter(|&(x, y)| g.screen.world.contains(x, y)).ok_or_else(|| format!("{what} is not on the screen"))
}

/// The tile a goal is at: where a walk to it ends.
fn tile_of(g: &Game, goal: Spot) -> Pos {
    let under = |x: i32, y: i32| Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT));
    match goal {
        Spot::Person(p) => g.tile_of(p),
        Spot::Beast(i) => g.beasts[i].at,
        Spot::Door(id) => g.sim.world().place(id).entry,
        Spot::Board => g.board.at,
        Spot::Exit => g.building().map_or(g.player_tile(), |b| b.door.tile()),
        Spot::Way(level, opening) => g.building().and_then(|b| Some(b.level(level)?.openings.get(opening)?.cells)).map_or(g.player_tile(), |r| world::built::Cell::new((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2).tile()),
        Spot::Thing(p) | Spot::Tile(p) => p,
        Spot::Cell(_, c) => c.tile(),
        Spot::Fixture(f) => g.fixture(f).map_or(g.player_tile(), |f| under((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2)),
    }
}

/// The kind word of a goal, as the probe writes it.
fn goal_kind(goal: Spot) -> &'static str {
    match goal {
        Spot::Person(_) => "person",
        Spot::Beast(_) => "beast",
        Spot::Door(_) => "door",
        Spot::Board => "board",
        Spot::Exit => "exit",
        Spot::Way(..) => "way",
        Spot::Thing(_) => "thing",
        Spot::Fixture(_) => "fixture",
        Spot::Tile(_) => "tile",
        Spot::Cell(..) => "floor",
    }
}

/// The name of a goal, as its card gives it (the label of the pointer's mark).
fn goal_name(g: &Game, goal: Spot) -> String {
    hover::label(g, goal).unwrap_or_default()
}

/// What the pointer is over, as `hover <kind> <name>`, or `hover none`.
pub(super) fn hover_line(g: &Game) -> String {
    match hover::hovered(g) {
        Some(goal) => format!("hover {} {}", goal_kind(goal), value(&goal_name(g, goal))),
        None => "hover none".to_string(),
    }
}

/// Where the pointer is on the frame and what a click there is for, bare floor too: `pointer x= y= on=floor at=x,y`, the
/// place in units; `on=nothing` on a wall, on a roof and where nobody can stand.
pub(super) fn pointer_line(g: &Game) -> String {
    let row = Row::new("pointer").kv("x", g.pointer.x).kv("y", g.pointer.y);
    match hover::pointed(g) {
        Some(goal) => {
            let at = match goal {
                Spot::Cell(_, c) => c.middle(),
                _ => units_of_tile(tile_of(g, goal)),
            };
            row.kv("on", goal_kind(goal)).kv("at", format!("{},{}", at.0, at.1)).done()
        }
        None => row.kv("on", "nothing").done(),
    }
}

/// Why a row of the menu cannot be done now: the pointer's own rule.
fn why_not(g: &Game, goal: Spot, act: Act) -> String {
    g.why_not(goal, act).unwrap_or_else(|| "That cannot be done just now.".to_string())
}

/// The open menu, as `menu <kind> <name>` and one `row <n> <label> <ok|dimmed: reason>` a row, from 1.
pub(super) fn menu_lines(g: &Game) -> Vec<String> {
    let Some(m) = &g.pointer.menu else { return Vec::new() };
    let mut out = vec![format!("menu {} {}", goal_kind(m.goal), value(&goal_name(g, m.goal)))];
    for (i, (act, can)) in m.rows.iter().enumerate() {
        let how = if *can { "ok".to_string() } else { format!("dimmed: {}", why_not(g, m.goal, *act)) };
        out.push(format!("row {} {} {how}", i + 1, value(act.label())));
    }
    out
}

/// The trade window's rows while it is open at its wares or its bid, as `trade n=N label="..."`
/// from 1: the buy and sell rows with their prices (`buy bread (2)  8c`, `sell knife  9c`), or the
/// bid rows of a bargain. Nothing when no trade window is open.
pub(super) fn trade_lines(g: &Game) -> Vec<String> {
    let trading = g.conv.as_ref().is_some_and(|c| matches!(c.stage, crate::converse::Stage::Wares | crate::converse::Stage::Bid));
    if !trading || windows::state(g) != Some(windows::Win::Trade) {
        return Vec::new();
    }
    g.menu().iter().enumerate().map(|(i, row)| Row::new("trade").kv("n", i + 1).kv("label", &row.label).done()).collect()
}

/// What a left click on a goal does on arrival, as the pointer does it with no act chosen: the
/// list of offers, else a chat, else a look at a thing (`climb` on stairs and a hatch), else nothing; `through` is a door gone through.
fn left_act(g: &Game, goal: Spot) -> &'static str {
    match g.left_click_act(goal) {
        LeftClick::Through => "through",
        LeftClick::List(_) => "list",
        LeftClick::Chat => "chat",
        LeftClick::Look if matches!(goal, Spot::Fixture(f) if g.fixture(f).is_some_and(|f| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch))) => "climb",
        LeftClick::Look => "look",
        LeftClick::Nothing => "none",
    }
}

/// `hover`: moves the pointer there and says what is under it.
pub(super) fn hover_cmd(g: &mut Game, p: Point) -> Result<String, String> {
    let (x, y) = pixel(g, p)?;
    g.word(Word::Move(x, y));
    Ok(hover_line(g))
}

/// `click`: a left click there. Answers the walk it began (`walk to x,y then <act>`) or the act
/// done at once (`act <act>`, `act none`). A click that goes to a window, a talk, an open list
/// or a menu answers `act none`; the state says what it did.
pub(super) fn click_cmd(g: &mut Game, p: Point) -> Result<String, String> {
    let (x, y) = pixel(g, p)?;
    let goal = if g.busy() || g.offer.is_some() || g.pointer.menu.is_some() { None } else { project::pick(g, x, y) };
    g.word(Word::Click(x, y));
    let Some(goal) = goal else { return Ok("act none".to_string()) };
    let act = left_act(g, goal);
    let tile = tile_of(g, goal);
    if g.pointer.route.is_some() {
        Ok(format!("walk to {},{} then {act}", tile.x, tile.y))
    } else if act == "none" {
        Ok("act none".to_string())
    } else if g.pointer.ended.is_some_and(|e| !e.ok) {
        Ok(format!("act {act} failed"))
    } else {
        Ok(format!("act {act}"))
    }
}

/// `drag`: presses on the row of an item on the open page of the book, carries the pointer to the
/// character's figure on the card (`to_figure`) or to the middle of the world, and lets go. The
/// book's page must be things or gear (keys I and G). Says where it went; the toast, the
/// holdings and the figure's look say what came of it.
pub(super) fn drag_cmd(g: &mut Game, name: &str, to_figure: bool) -> Result<String, String> {
    let item = world::items::Item::ALL.into_iter().find(|i| i.name() == name).ok_or_else(|| format!("no item is called {name}"))?;
    crate::side::drag(g, item, to_figure)?;
    Ok(format!("drag {name} to {}", if to_figure { "figure" } else { "world" }))
}

/// `rclick`: a right click there. Opens the menu of what is under the point and lists its rows;
/// an open menu is put away first. `err` when nothing there offers anything.
pub(super) fn rclick_cmd(g: &mut Game, p: Point) -> Result<Vec<String>, String> {
    if g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    let (x, y) = pixel(g, p)?;
    let goal = project::pick(g, x, y).ok_or("no menu: nothing there offers anything")?;
    if g.menu_rows(goal).is_empty() {
        return Err("no menu: nothing there offers anything".to_string());
    }
    g.pointer.menu = None;
    g.word(Word::Move(x, y));
    g.word(Word::RClick);
    let lines = menu_lines(g);
    if lines.is_empty() { Err("no menu opened".to_string()) } else { Ok(lines) }
}

/// `choose N`: a click on row N of the open menu, found through the menu's own row rule. Answers
/// the walk it began or the act done, as `click` does, and `err no menu` when none is open.
pub(super) fn choose_cmd(g: &mut Game, n: u32) -> Result<String, String> {
    let Some(menu) = g.pointer.menu.clone() else { return Err("no menu".to_string()) };
    let rows = menu.rows.len();
    if n == 0 || n as usize > rows {
        return Err(format!("no row {n}: the menu has rows 1 to {rows}"));
    }
    let i = n as usize - 1;
    let (rect, _, _) = pointer::menu_layout(g, &menu);
    let x = rect.0 + rect.2 / 2;
    let y = (rect.1..rect.1 + rect.3).find(|&y| pointer::menu_row(g, &menu, x, y) == Some(i)).ok_or("the row is not on the screen")?;
    let (act, _) = menu.rows[i];
    let tile = tile_of(g, menu.goal);
    g.word(Word::Click(x, y));
    if g.pointer.route.is_some() {
        Ok(format!("walk to {},{} then {}", tile.x, tile.y, act.label().to_lowercase()))
    } else if g.pointer.ended.is_some_and(|e| !e.ok) {
        Ok(format!("act {} failed", act.label().to_lowercase()))
    } else {
        Ok(format!("act {}", act.label().to_lowercase()))
    }
}
