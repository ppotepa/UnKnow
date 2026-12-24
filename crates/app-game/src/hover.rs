//! What the pointer is over, and the marks of the things that can be acted on.
//!
//! The thing under the pointer gets an outline that pulses and a small card ("a grey-haired
//! stranger in purple", and a line of what is known of it, worded as the focus card words it).
//! The same thing is what a click would walk to. Every thing that can be acted on goes through a
//! cycle of marks (packet 2G7): hidden, available (in reach: fades in), hovered (pulses),
//! selected (its menu or list is open), executing (a walk to it is under way), then done or
//! failed (a sign that stays a moment and fades). Only drawn; the timers are in `Pointer`, which
//! no hash reads.

use crate::game::{Game, Target};
use crate::pointer::{Ended, Goal, ENDED_FRAMES};
use crate::view::project;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use world::built::FixtureKind;
use world::{PlaceKind, Pos, Tile};

/// The widest a card under the pointer grows, in pixels.
const CARD_W: i32 = 150;
/// Frames a mark takes to fade in.
const FADE_FRAMES: u64 = 16;

/// A thing of the street or of a building that is not a person, a beast, a door or the board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Tree,
    Well,
    Stall,
    Stone,
    Fence,
    Gate,
    /// A piece of furniture, by its kind.
    Fixture(FixtureKind),
}

/// What stands on a tile of the street: a tree, a well or a stall.
pub fn piece(g: &Game, p: Pos) -> Option<Piece> {
    match g.sim.world().map.get(p) {
        Tile::Tree => Some(Piece::Tree),
        Tile::Well => Some(Piece::Well),
        Tile::Stall => Some(Piece::Stall),
        Tile::Rock => Some(Piece::Stone),
        Tile::Fence => Some(Piece::Fence),
        Tile::Gate | Tile::GateOpen => Some(Piece::Gate),
        _ => None,
    }
}

/// The thing at a goal: of the street by its tile, or a piece of furniture.
pub(crate) fn piece_at(g: &Game, goal: Goal) -> Option<Piece> {
    match goal {
        Goal::Thing(p) => piece(g, p),
        Goal::Fixture(f) => g.fixture(f).map(|f| Piece::Fixture(f.kind)),
        _ => None,
    }
}

/// How a piece is named, with its article.
fn name_of(p: Piece) -> &'static str {
    match p {
        Piece::Tree => "a tree",
        Piece::Well => "a well",
        Piece::Stall => "a stall",
        Piece::Stone => "a stone",
        Piece::Fence => "a fence",
        Piece::Gate => "a gate",
        Piece::Fixture(f) => match f {
            FixtureKind::Bed => "a bed",
            FixtureKind::Cradle => "a cradle",
            FixtureKind::Table => "a table",
            FixtureKind::Bench => "a bench",
            FixtureKind::Chair => "a chair",
            FixtureKind::Stool => "a stool",
            FixtureKind::Chest => "a chest",
            FixtureKind::Shelf => "a shelf",
            FixtureKind::Cupboard => "a cupboard",
            FixtureKind::Counter => "a counter",
            FixtureKind::Hearth => "a hearth",
            FixtureKind::Oven => "an oven",
            FixtureKind::Forge => "a forge",
            FixtureKind::Anvil => "an anvil",
            FixtureKind::Loom => "a loom",
            FixtureKind::SpinningWheel => "a spinning wheel",
            FixtureKind::Altar => "an altar",
            FixtureKind::Barrel => "a barrel",
            FixtureKind::Crate => "a crate",
            FixtureKind::Sack => "a sack",
            FixtureKind::Rack => "a rack",
            FixtureKind::Rug => "a rug",
            FixtureKind::Stairs => "stairs",
            FixtureKind::Hatch => "a hatch",
        },
    }
}

/// A sentence with its first letter capital.
pub(crate) fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}

/// The label of a thing under the pointer; none for bare ground.
pub fn label(g: &Game, goal: Goal) -> Option<String> {
    let world = g.sim.world();
    match goal {
        // The name is the focus card's title of the person, so both cards name them alike.
        Goal::Person(p) => Some(crate::side::focus::title(g, Target::Person(p))),
        Goal::Beast(i) => Some(crate::beasts::title(g.beasts.get(i)?.beast).to_string()),
        Goal::Door(id) => {
            let place = world.place(id);
            Some(if place.kind == PlaceKind::Home { "a door".to_string() } else { format!("the door of {}", place.name) })
        }
        Goal::Board => Some("the board".to_string()),
        Goal::Exit => Some("the way out".to_string()),
        Goal::Way(..) => Some("a door".to_string()),
        Goal::Thing(_) | Goal::Fixture(_) => piece_at(g, goal).map(|p| name_of(p).to_string()),
        Goal::Tile(_) | Goal::Cell(..) => None,
    }
}

/// What the character knows of a thing, a sentence or two, in the words of its card (the focus
/// card of the side says the same of what is in the ring).
pub fn about(g: &Game, goal: Goal) -> String {
    let world = g.sim.world();
    match goal {
        Goal::Person(who) if g.known.get(who).is_some_and(|a| a.linked) => "You know them by name.".to_string(),
        Goal::Person(_) => "You have not learnt their name.".to_string(),
        Goal::Beast(_) => "A wild animal. It may hurt you.".to_string(),
        Goal::Door(id) => g.shut_words(id).unwrap_or_else(|| "A way in.".to_string()),
        Goal::Board => match g.board.notes.len() {
            1 => "1 notice is pinned here.".to_string(),
            n => format!("{n} notices are pinned here."),
        },
        Goal::Exit => format!("Back out to {}.", world.name),
        Goal::Way(level, opening) => match g.beyond(level, opening).and_then(|c| Some(room_name(g.building()?.level(level)?, c))) {
            Some(room) => format!("It leads to {room}."),
            None => "It leads on.".to_string(),
        },
        Goal::Thing(_) | Goal::Fixture(_) => match piece_at(g, goal) {
            Some(Piece::Tree) => "Its bark is rough.".to_string(),
            Some(Piece::Well) => "The water is cold.".to_string(),
            Some(Piece::Stone) => "Too big to carry.".to_string(),
            Some(Piece::Fence) => "Rails and posts.".to_string(),
            Some(Piece::Gate) => "It swings on its post.".to_string(),
            Some(Piece::Stall) => match goal_stall(goal).and_then(|t| g.keeper(t)) {
                Some(k) => format!("Kept by {}.", g.known.short_label(world, k)),
                None => "Nobody is selling now.".to_string(),
            },
            Some(Piece::Fixture(f)) => match f {
                FixtureKind::Counter | FixtureKind::Shelf | FixtureKind::Table => "Its boards are worn.",
                FixtureKind::Bench | FixtureKind::Chair | FixtureKind::Stool => "Worn smooth by use.",
                FixtureKind::Bed => "Someone sleeps here at night.",
                FixtureKind::Cradle => "It rocks at a touch.",
                FixtureKind::Chest => "It has an iron lock.",
                FixtureKind::Cupboard => "Its doors are shut.",
                FixtureKind::Hearth if matches!(goal, Goal::Fixture(f) if crate::view::burns(g, f.place)) => "The fire is burning.",
                FixtureKind::Hearth => "The embers are warm.",
                FixtureKind::Oven => "It smells of bread.",
                FixtureKind::Forge => "The coals glow.",
                FixtureKind::Barrel | FixtureKind::Crate => "It is sealed shut.",
                FixtureKind::Sack => "It is tied with a cord.",
                FixtureKind::Altar => "A quiet place.",
                FixtureKind::Anvil => "Its face is dented by hammers.",
                FixtureKind::Loom => "A cloth is half made on it.",
                FixtureKind::SpinningWheel => "A thread hangs from it.",
                FixtureKind::Rack => "Tools hang from it.",
                FixtureKind::Rug => "It is worn thin by feet.",
                FixtureKind::Stairs => "The steps creak.",
                FixtureKind::Hatch => "A ladder goes down under it.",
            }
            .to_string(),
            None => String::new(),
        },
        Goal::Tile(_) | Goal::Cell(..) => String::new(),
    }
}

/// What the room a cell lies in is called, with its article.
fn room_name(level: &world::built::Level, c: world::built::Cell) -> &'static str {
    use world::built::RoomUse;
    let (x, y) = c.middle();
    match level.room_at(x, y).map(|r| level.rooms[r].purpose) {
        Some(RoomUse::Living) => "the living room",
        Some(RoomUse::Bedroom) => "a bedroom",
        Some(RoomUse::Shop) => "the shop",
        Some(RoomUse::Workshop) => "the workshop",
        Some(RoomUse::Taproom) => "the taproom",
        Some(RoomUse::Store) => "a store room",
        Some(RoomUse::Shrine) => "the shrine",
        Some(RoomUse::Hall) => "the hall",
        None => "a doorway",
    }
}

/// The line a look at a thing says: "A well. The water is cold." A table, counter or shelf says
/// what lies on it, as the examine of a room does.
pub fn look(g: &Game, goal: Goal) -> String {
    if let Goal::Fixture(f) = goal {
        if let Some(text) = crate::side::say::look_at(g, f) {
            return text;
        }
    }
    match label(g, goal) {
        Some(label) => format!("{} {}", capital(&format!("{label}.")), about(g, goal)).trim_end().to_string(),
        None => "Nothing to see.".to_string(),
    }
}

/// The stall at a goal, as a target.
fn goal_stall(goal: Goal) -> Option<Target> {
    match goal {
        Goal::Thing(p) => Some(Target::Stall(p)),
        _ => None,
    }
}

/// The goal of a target of the ring.
pub fn goal_of(t: Target) -> Goal {
    match t {
        Target::Person(p) => Goal::Person(p),
        Target::Stall(at) => Goal::Thing(at),
        Target::Store(id) | Target::Door(id) => Goal::Door(id),
        Target::Board => Goal::Board,
        Target::Beast(i) => Goal::Beast(i),
        Target::Exit => Goal::Exit,
        Target::Object(p) => Goal::Thing(p),
        Target::Fixture(f) => Goal::Fixture(f),
    }
}

/// What the player can act on now: what is in the ring, else a tree, well or stall at hand.
pub fn reach_goal(g: &Game) -> Option<Goal> {
    if g.busy() {
        return None;
    }
    if let Some(t) = g.target() {
        return Some(goal_of(t));
    }
    if g.indoors() {
        return None;
    }
    let here = g.player_tile();
    let (fx, fy) = crate::game::step_of(g.facing);
    let ahead = Pos::new(here.x + fx, here.y + fy);
    let near = [(0, -1), (0, 1), (-1, 0), (1, 0)].into_iter().map(|(dx, dy)| Pos::new(here.x + dx, here.y + dy));
    std::iter::once(ahead).chain(near).find(|&p| piece(g, p).is_some_and(|k| !matches!(k, Piece::Stone | Piece::Fence))).map(Goal::Thing)
}

/// One frame of the marks: the thing in reach is followed, and an ended mark that is old goes.
pub(crate) fn tick(g: &mut Game) {
    let now = reach_goal(g);
    match (g.pointer.reach, now) {
        (Some((old, _)), Some(new)) if old == new => {}
        (_, Some(new)) => g.pointer.reach = Some((new, g.age)),
        (_, None) => g.pointer.reach = None,
    }
    if g.pointer.ended.is_some_and(|e| e.until <= g.age) {
        g.pointer.ended = None;
    }
}

/// The states a thing's mark goes through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    /// Not in reach, not pointed at: nothing is drawn.
    Hidden,
    /// In reach: a small sign that fades in.
    Available,
    /// Under the pointer: the outline pulses.
    Hovered,
    /// Its menu or its list of offers is open.
    Selected,
    /// A walk to it is under way.
    Executing,
    /// The act went through: a sign that fades.
    Done,
    /// The act did not: a sign that fades.
    Failed,
}

/// What a click where the pointer is would be for, bare floor too, when nothing is open over the world.
pub(crate) fn pointed(g: &Game) -> Option<Goal> {
    if !g.pointer.shown || g.busy() || g.pointer.menu.is_some() {
        return None;
    }
    // The key strip lies over the foot of the world: what is under it is not pointed at.
    let v = g.screen.world;
    if g.pointer.y >= v.y + v.h - crate::hints::strip_height(g) {
        return None;
    }
    project::pick(g, g.pointer.x, g.pointer.y)
}

/// The goal the pointer is over, when it can be acted on and nothing is open over the world.
pub fn hovered(g: &Game) -> Option<Goal> {
    pointed(g).filter(|&goal| label(g, goal).is_some())
}

/// The goal whose list or menu is open now.
fn selected(g: &Game) -> Option<Goal> {
    if let Some(m) = &g.pointer.menu {
        return Some(m.goal);
    }
    if let Some(m) = &g.offer {
        return Some(goal_of(m.target));
    }
    g.conv.as_ref().map(|c| Goal::Person(c.who))
}

/// Which mark a thing shows now. The newest thing that happened to it wins: an act's end, then
/// being chosen, then the walk to it, then the pointer over it, then being in reach.
pub fn mark_of(g: &Game, goal: Goal) -> Mark {
    if let Some(e) = g.pointer.ended.filter(|e| e.goal == goal && e.until > g.age) {
        return if e.ok { Mark::Done } else { Mark::Failed };
    }
    if selected(g) == Some(goal) {
        return Mark::Selected;
    }
    if g.pointer.walking_to() == Some(goal) {
        return Mark::Executing;
    }
    if hovered(g) == Some(goal) {
        return Mark::Hovered;
    }
    if g.pointer.reach.is_some_and(|(r, _)| r == goal) && !g.busy() {
        return Mark::Available;
    }
    Mark::Hidden
}

/// True when something under the pointer, or a row of the open menu, can be chosen: the pointer
/// then is a hand.
pub fn actionable(g: &Game) -> bool {
    if let Some(m) = &g.pointer.menu {
        return crate::pointer::menu_row(g, m, g.pointer.x, g.pointer.y).is_some_and(|i| m.rows[i].1);
    }
    hovered(g).is_some()
}

/// Whether a pixel of a fading sign shows: a quarter, a half, three quarters, all.
fn lit(level: u8, x: i32, y: i32) -> bool {
    match level {
        0 => false,
        1 => x & 1 == 0 && y & 1 == 0,
        2 => (x + y) & 1 == 0,
        3 => !(x & 1 == 1 && y & 1 == 1),
        _ => true,
    }
}

/// The width of a line of the marks: one at a tile of 32 pixels of the frame, two at 64.
fn line(t: i32) -> i32 {
    (t / 32).max(1)
}

/// Draws an 8 by 8 sign, each of its dots `u` pixels, thinned to `level` (0 to 4).
fn stamp(c: &mut Canvas, x: i32, y: i32, rows: &[u8; 8], color: u8, level: u8, u: i32) {
    for (ry, bits) in rows.iter().enumerate() {
        for rx in 0..8 {
            if bits & (0x80 >> rx) == 0 {
                continue;
            }
            for (py, px) in (0..u).flat_map(|j| (0..u).map(move |i| (j, i))) {
                let (sx, sy) = (x + rx * u + px, y + ry as i32 * u + py);
                if lit(level, sx, sy) {
                    c.pixel(sx, sy, color);
                }
            }
        }
    }
}

/// A sign with a pale edge, so that it shows on any ground.
fn sign(c: &mut Canvas, x: i32, y: i32, rows: &[u8; 8], color: u8, level: u8, u: i32) {
    let e = (u / 2).max(1);
    for (dx, dy) in [(-e, 0), (e, 0), (0, -e), (0, e)] {
        stamp(c, x + dx, y + dy, rows, pal::PAPER, level, u);
    }
    stamp(c, x, y, rows, color, level, u);
}

const DIAMOND: [u8; 8] = [0x18, 0x3C, 0x7E, 0xFF, 0x7E, 0x3C, 0x18, 0x00];
const CHECK: [u8; 8] = [0x00, 0x01, 0x03, 0x86, 0xCC, 0x78, 0x30, 0x00];
const CROSS: [u8; 8] = [0x00, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x00, 0x00];

/// How strongly a sign of an ended act shows: full, then thinning in its last frames.
fn fade_out(left: u64) -> u8 {
    (left / 3 + 1).min(4) as u8
}

/// Draws the marks of the things that have one, in pixels of the frame.
pub(crate) fn marks(c: &mut Canvas, g: &Game) {
    let tile = project::tile_px(g);
    let mut goals: Vec<Goal> = Vec::new();
    let candidates = [g.pointer.ended.map(|e| e.goal), selected(g), g.pointer.walking_to(), g.pointer.reach.map(|r| r.0)];
    for goal in candidates.into_iter().flatten() {
        if !goals.contains(&goal) {
            goals.push(goal);
        }
    }
    draw_alt_marks(c, g);
    for goal in goals {
        let mark = mark_of(g, goal);
        let s = line(tile);
        match mark {
            Mark::Selected => project::outline(g, goal, 2 * s as u8, |x, y, out| c.pixel(x, y, if i32::from(out) <= s { pal::ACCENT } else { pal::INK })),
            // dashes that walk along the edge of the thing
            Mark::Executing => {
                let shift = (g.age / 3) as i32;
                project::outline(g, goal, s as u8, |x, y, _| c.pixel(x, y, if ((x + y) / s + shift).rem_euclid(8) < 4 { pal::ACCENT } else { pal::INK }));
            }
            _ => {}
        }
        // the signs stand on top of the thing
        let Some((x, y)) = project::top(g, goal) else { continue };
        // over the sign of a mood, when the person shows one
        let y = if let Goal::Person(p) = goal { y - crate::view::sign_height(g, p) } else { y };
        let u = (tile / 16).max(1);
        let (mid, up) = (x - 4 * u, y - 8 * u - 3 * s);
        match mark {
            Mark::Hidden | Mark::Hovered | Mark::Selected | Mark::Executing => {}
            Mark::Available => {
                let since = g.pointer.reach.map_or(0, |r| r.1);
                let level = (((g.age.saturating_sub(since)) * 4 / FADE_FRAMES) + 1).min(4) as u8;
                let bob = ((g.anim / 24) % 2) as i32;
                sign(c, mid, up - bob * u, &DIAMOND, pal::ACCENT, level, u);
            }
            Mark::Done | Mark::Failed => {
                let Some(Ended { ok, until, .. }) = g.pointer.ended else { continue };
                let left = until.saturating_sub(g.age);
                let rise = (ENDED_FRAMES.saturating_sub(left) / 6).min(4) as i32;
                let (rows, color) = if ok { (&CHECK, pal::ACCENT) } else { (&CROSS, pal::INK) };
                sign(c, mid, up - rise * u, rows, color, fade_out(left), u);
            }
        }
    }
}

/// A coin: the mark of someone the player knows deals.
const TRADE_MARK: [u8; 8] = [0x3C, 0x42, 0x99, 0xA5, 0xA5, 0x99, 0x42, 0x3C];
/// A hammer: the mark of someone who has work to give.
const WORK_MARK: [u8; 8] = [0x00, 0x7E, 0x7E, 0x18, 0x18, 0x18, 0x18, 0x00];

impl Game {
    /// Shows or hides the context marks over people (held with a key; the platform has no such key yet, so
    /// the flag is set by the caller). Not part of the game's state.
    #[allow(dead_code)] // the platform has no such key yet
    pub fn set_alt_marks(&mut self, on: bool) {
        self.alt_marks = on;
    }
}

/// The people in view who get a context mark while the marks are on, each with whether they trade and
/// whether they have work to give. Only what the player knows: a person whose trade the player has not
/// seen or been told of gets no mark, and nothing is marked while the flag is off.
pub(crate) fn alt_marks_of(g: &Game) -> Vec<(kernel::PersonId, bool, bool)> {
    use town::interaction::InteractionKind as K;
    if !g.alt_marks {
        return Vec::new();
    }
    (0..g.player.0)
        .map(kernel::PersonId)
        .filter(|&p| g.with_player(p))
        .filter_map(|p| {
            g.known.get(p).filter(|a| a.trade.is_some())?;
            let rows = town::interaction::available(&g.sim, &g.soc, &g.board, &g.life, g.player, p);
            let trade = rows.iter().any(|r| r.kind == K::Trade && r.enabled) && !g.life.shuns(p, g.player, g.sim.now());
            let work = rows.iter().any(|r| r.kind == K::AskForWork);
            (trade || work).then_some((p, trade, work))
        })
        .collect()
}

/// Draws the context marks over the people who have them (`alt_marks_of`).
fn draw_alt_marks(c: &mut Canvas, g: &Game) {
    let tile = project::tile_px(g);
    for (p, trade, work) in alt_marks_of(g) {
        let Some((x, top)) = project::head(g, p) else { continue };
        let u = (tile / 16).max(1);
        let n = i32::from(trade) + i32::from(work);
        let mut x = x - n * 4 * u - (n - 1) * u;
        let y = top - crate::view::sign_height(g, p) - 8 * u - 3 * line(tile);
        for (on, rows) in [(trade, &TRADE_MARK), (work, &WORK_MARK)] {
            if on {
                sign(c, x, y, rows, pal::ACCENT, 4, u);
                x += 9 * u;
            }
        }
    }
}

/// Draws the outline (pulsing) and the card of what lies under the pointer, when nothing is open, in frame pixels. On
/// bare floor it is the mark of the spot a click would walk to; none where nobody can stand.
pub fn draw(c: &mut Canvas, g: &Game) {
    let Some(goal) = pointed(g) else { return };
    if matches!(goal, Goal::Tile(_) | Goal::Cell(..)) {
        return project::ring(g, goal, |x, y| c.pixel(x, y, pal::PAPER));
    }
    let (px, py) = (g.pointer.x, g.pointer.y);
    let Some(label) = label(g, goal) else { return };
    let color = if (g.age / 20).is_multiple_of(2) { pal::PAPER } else { pal::ACCENT };
    project::outline(g, goal, line(project::tile_px(g)) as u8, |x, y, _| c.pixel(x, y, color));
    let line = about(g, goal);
    let v = g.screen.world;
    // A long label wraps to the world; the line of the card wraps to the label, or to a short width.
    let heads = ui::wrap(&capital(&label), (v.w - 24).max(64));
    let head_w = heads.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0);
    let lines = if line.is_empty() { Vec::new() } else { ui::wrap(&line, head_w.max(CARD_W)) };
    let width = lines.iter().map(|l| c.text_width(l, 1)).chain([head_w]).max().unwrap_or(0) + 12;
    let rows = (heads.len() + lines.len()) as i32;
    let height = 4 + 12 * rows;
    let (lx, ly) = label_at(v, px, py, width);
    let ly = ly.min((v.y + v.h - height - 2).max(v.y + 2));
    ui::panel(c, lx, ly, width, height);
    for (i, l) in heads.iter().enumerate() {
        c.text(lx + 6, ly + 4 + i as i32 * 12, l, pal::INK, 1);
    }
    for (i, l) in lines.iter().enumerate() {
        c.text(lx + 6, ly + 4 + (heads.len() + i) as i32 * 12, l, pal::SHADE, 1);
    }
}

/// Where the label of a thing under the pointer at (px, py) stands, kept inside the world.
pub(crate) fn label_at(v: pane::Rect, px: i32, py: i32, width: i32) -> (i32, i32) {
    let lx = (px + 14).clamp(v.x + 2, (v.x + v.w - width - 2).max(v.x + 2));
    let ly = (py + 16).clamp(v.y + 2, (v.y + v.h - 22).max(v.y + 2));
    (lx, ly)
}
