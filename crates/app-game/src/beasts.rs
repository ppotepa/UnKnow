//! Drawings made by code for this stage: the beasts of the wild, the notice
//! board on the square, and the board's own screen. Each beast and the board
//! are rows of rectangles at the tile's unit, in the manner of the people.

use crate::game::Game;
use overmind::Beast;
use present::canvas::Canvas;
use present::palette as pal;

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

/// A boar facing left, its feet on `base`, with a warning sign over it. It breathes, the
/// front hoof paws now and then, and the sign pulses.
fn boar(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64) {
    let breathe = (age / 30 % 2) as i32;
    let paw = if age % 90 < 12 && (age / 6).is_multiple_of(2) { u } else { 0 };
    let top = base - 8 * u;
    // Legs, body, the ridge of bristles, the head and snout, a tusk and an eye.
    for lx in [3, 5, 10, 12] {
        let lift = if lx == 3 { paw } else { 0 };
        c.fill(x + lx * u, base - 2 * u, u, 2 * u - lift, pal::INK);
    }
    c.fill(x + 3 * u, top + 2 * u - breathe, 11 * u, 4 * u + breathe, pal::ROCK_DARK);
    c.fill(x + 4 * u, top + u - breathe, 9 * u, u, pal::INK);
    let nod = if age % 150 < 20 { u } else { 0 };
    c.fill(x, top + 3 * u + nod, 4 * u, 3 * u, pal::ROCK_DARK);
    c.fill(x - u, top + 4 * u + nod, 2 * u, 2 * u, pal::ROCK);
    c.fill(x, top + 6 * u - u / 2 + nod, u, u, pal::PAPER);
    c.fill(x + u, top + 3 * u + nod, u, u, pal::ACCENT);
    c.fill(x + 14 * u, top + 2 * u + (age / 40 % 2) as i32, u, 2 * u, pal::INK);
    // The sign over its head: an exclamation mark, as over a worried face.
    let mark = [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00];
    let pulse = 8 + (age / 24 % 2) as i32;
    crate::view::sign_box(c, x + 4 * u + 4 * u + 2, top - 2 * u, u, &mark, pal::ACCENT, pal::ACCENT, pulse);
}

/// A small squirrel with its tail up, its feet on `base`. It hops now and then, its tail
/// flicks between two shapes and it blinks.
fn squirrel(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64) {
    let hop = if (age / 20).is_multiple_of(3) { u } else { 0 };
    let b = base - hop;
    let flick = (age / 14 % 2) as i32;
    c.fill(x + 3 * u, b - 7 * u, 3 * u, 5 * u, pal::TRUNK);
    c.fill(x + (4 - flick) * u, b - (8 + flick) * u, 2 * u, u, pal::TRUNK);
    c.fill(x, b - 4 * u, 4 * u, 3 * u, pal::TRUNK);
    c.fill(x - u, b - 6 * u, 2 * u, 2 * u, pal::TRUNK);
    if age % 160 > 6 {
        c.fill(x - u, b - 5 * u, u, u, pal::INK);
    }
    // The feet swap as it hops.
    let (f1, f2) = if hop > 0 { (u, 3 * u) } else { (u, 3 * u + u) };
    c.fill(x + f1, b - u, u, u, pal::INK);
    c.fill(x + f2, b - u, u, u, pal::INK);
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

/// The board read close: its sections as tabs, each with its entries.
pub fn board_screen(c: &mut Canvas, g: &Game) {
    crate::notices::screen(c, g);
}
