//! Drawings made by code for this stage: the beasts of the wild, the notice
//! board on the square, and the board's own screen. Each beast and the board
//! are rows of rectangles at the tile's unit, in the manner of the people.

use crate::game::Game;
use overmind::Beast;
use platform::{SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;

/// The title of a beast's menu.
pub fn title(b: Beast) -> &'static str {
    match b {
        Beast::Boar => "The boar",
        Beast::Squirrel => "A squirrel",
    }
}

/// A beast standing on the tile whose north-west corner is at `(x, y)`.
pub fn beast(c: &mut Canvas, b: Beast, x: i32, y: i32, t: i32, age: u64) {
    let u = (t / 16).max(1);
    match b {
        Beast::Boar => boar(c, x, y + t - u, u, age),
        Beast::Squirrel => squirrel(c, x + 4 * u, y + t - u, u, age),
    }
}

/// A boar facing left, its feet on `base`, with a warning sign over it.
fn boar(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64) {
    let breathe = (age / 30 % 2) as i32;
    let top = base - 8 * u;
    // Legs, body, the ridge of bristles, the head and snout, a tusk and an eye.
    for lx in [3, 5, 10, 12] {
        c.fill(x + lx * u, base - 2 * u, u, 2 * u, pal::INK);
    }
    c.fill(x + 3 * u, top + 2 * u - breathe, 11 * u, 4 * u + breathe, pal::ROCK_DARK);
    c.fill(x + 4 * u, top + u - breathe, 9 * u, u, pal::INK);
    c.fill(x, top + 3 * u, 4 * u, 3 * u, pal::ROCK_DARK);
    c.fill(x - u, top + 4 * u, 2 * u, 2 * u, pal::ROCK);
    c.fill(x, top + 6 * u - u / 2, u, u, pal::PAPER);
    c.fill(x + u, top + 3 * u, u, u, pal::ACCENT);
    c.fill(x + 14 * u, top + 2 * u, u, 2 * u, pal::INK);
    // The sign over its head: an exclamation mark, as over a worried face.
    let side = 8 * u + 4;
    let (left, sign_top) = (x + 4 * u, top - side - 2 * u);
    c.fill(left, sign_top, side, side, pal::PAPER);
    c.outline(left, sign_top, side, side, pal::ACCENT);
    c.pattern(left + 2, sign_top + 2, &[0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00], 8, u as u32, pal::ACCENT);
}

/// A small squirrel with its tail up, its feet on `base`.
fn squirrel(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64) {
    let hop = if (age / 20).is_multiple_of(3) { u } else { 0 };
    let b = base - hop;
    c.fill(x + 3 * u, b - 7 * u, 3 * u, 5 * u, pal::TRUNK);
    c.fill(x + 4 * u, b - 8 * u, 2 * u, u, pal::TRUNK);
    c.fill(x, b - 4 * u, 4 * u, 3 * u, pal::TRUNK);
    c.fill(x - u, b - 6 * u, 2 * u, 2 * u, pal::TRUNK);
    c.fill(x - u, b - 5 * u, u, u, pal::INK);
    c.fill(x + u, b - u, u, u, pal::INK);
    c.fill(x + 3 * u, b - u, u, u, pal::INK);
}

/// The notice board on its two posts, standing on the tile at `(x, y)`.
pub fn board_post(c: &mut Canvas, x: i32, y: i32, t: i32) {
    let u = (t / 16).max(1);
    let base = y + t - u;
    c.fill(x + 3 * u, base - 14 * u, u * 2, 14 * u, pal::TRUNK);
    c.fill(x + 11 * u, base - 14 * u, u * 2, 14 * u, pal::TRUNK);
    c.fill(x + u, base - 20 * u, 14 * u, 2 * u, pal::ROOF);
    c.fill(x + 2 * u, base - 18 * u, 12 * u, 9 * u, pal::PAPER);
    c.outline(x + 2 * u, base - 18 * u, 12 * u, 9 * u, pal::INK);
    for row in 0..3 {
        let width = [8, 6, 7][row as usize];
        c.fill(x + 4 * u, base - 16 * u + row * 2 * u, width * u, u.max(1), pal::INK);
    }
}

/// The board read close: every entry, the cursor, and which have been read.
pub fn board_screen(c: &mut Canvas, g: &Game) {
    let cursor = g.reading.unwrap_or(0);
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);
    let now = g.sim.now();
    let title = format!("Notice board of {}", g.sim.world().name);
    c.text(24, 20, &title, pal::INK, 2);
    c.text(24, 42, &format!("Written this morning, day {}.", now.day() + 1), pal::SHADE, 1);
    // Every entry wraps by words; the list starts late enough for the cursor entry to show.
    let cells: Vec<Vec<String>> = g.board.notes.iter().map(|n| ui::wrap(&n.text, W - 96)).collect();
    let height = |i: usize| cells[i].len() as i32 * 12 + 10;
    let room = H - 60 - 54;
    let mut first = 0;
    while first < cursor.min(cells.len().saturating_sub(1)) && (first..=cursor).map(height).sum::<i32>() > room {
        first += 1;
    }
    let mut y = 60;
    for (i, note) in g.board.notes.iter().enumerate().skip(first) {
        if y + height(i) > 60 + room {
            break;
        }
        let h = height(i) - 4;
        if i == cursor {
            c.fill(20, y - 3, W - 40, h, pal::ACCENT);
        }
        let ink = if i == cursor { pal::PAPER } else { pal::INK };
        c.text(28, y, if note.read { "*" } else { "-" }, ink, 1);
        for (k, line) in cells[i].iter().enumerate() {
            c.text(44, y + k as i32 * 12, line, ink, 1);
        }
        y += h + 4;
    }
    let read = g.board.notes.get(cursor).filter(|n| n.read && n.claim.is_some());
    if read.is_some() {
        c.text(24, H - 46, "You have read this; you can speak of it now.", pal::SHADE, 1);
    }
    c.text(24, H - 30, "Up/Down choose   Z read   X close", pal::SHADE, 1);
}
