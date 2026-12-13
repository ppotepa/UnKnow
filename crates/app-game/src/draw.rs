//! Draws the mock scene. Reads the scene, never changes it.

use crate::scene::{tile_at, Facing, Scene, Tile};
use platform::{SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;
/// Height of the status strip at the bottom of the screen.
const STRIP: i32 = 28;

pub fn scene(c: &mut Canvas, s: &Scene, palette_name: &str) {
    let t = s.tile;
    let view_h = H - STRIP;
    // The camera keeps the walker in the middle of the view.
    let (cam_x, cam_y) = (s.x - W / 2, s.y - view_h / 2 - t / 4);
    let (first_x, first_y) = (cam_x.div_euclid(t), cam_y.div_euclid(t));
    for ty in first_y..=first_y + view_h / t + 1 {
        for tx in first_x..=first_x + W / t + 1 {
            tile(c, s, tile_at(s.seed, tx, ty), tx * t - cam_x, ty * t - cam_y, tx, ty);
        }
    }
    walker(c, s, s.x - cam_x, s.y - cam_y);
    strip(c, s, palette_name);
}

fn tile(c: &mut Canvas, s: &Scene, kind: Tile, x: i32, y: i32, tx: i32, ty: i32) {
    let t = s.tile;
    let u = t / 16;
    c.fill(x, y, t, t, pal::GRASS);
    match kind {
        Tile::Grass => {}
        Tile::Tuft => {
            // Where the tufts sit depends on the tile, so the ground does not look stamped.
            let shift = (tx * 5 + ty * 3).rem_euclid(5) * u;
            c.fill(x + 2 * u + shift, y + 4 * u, u, 2 * u, pal::GRASS_ALT);
            c.fill(x + 4 * u + shift, y + 5 * u, u, u, pal::GRASS_ALT);
            c.fill(x + 9 * u - shift, y + 11 * u, u, 2 * u, pal::GRASS_ALT);
        }
        Tile::Water => {
            c.fill(x, y, t, t, pal::WATER);
            // Two short ripples that drift slowly.
            let drift = ((s.age / 24) as i32 + tx * 3 + ty).rem_euclid(8) * u;
            c.fill(x + drift, y + 4 * u, 4 * u, u, pal::WATER_ALT);
            c.fill(x + (drift + 6 * u) % (12 * u), y + 11 * u, 4 * u, u, pal::WATER_ALT);
        }
        Tile::Tree => {
            c.fill(x + 7 * u, y + 10 * u, 2 * u, 5 * u, pal::TRUNK);
            c.fill(x + 3 * u, y + 2 * u, 10 * u, 8 * u, pal::LEAF);
            c.fill(x + 2 * u, y + 4 * u, 12 * u, 4 * u, pal::LEAF);
            c.fill(x + 5 * u, y + u, 6 * u, u, pal::LEAF);
            c.fill(x + 4 * u, y + 3 * u, 4 * u, 2 * u, pal::LEAF_ALT);
        }
        Tile::Rock => {
            c.fill(x + 3 * u, y + 7 * u, 10 * u, 6 * u, pal::ROCK);
            c.fill(x + 5 * u, y + 5 * u, 6 * u, 2 * u, pal::ROCK);
            c.fill(x + 3 * u, y + 12 * u, 10 * u, u, pal::SHADE);
        }
    }
}

/// A person as rows of rectangles: hair, face, body with arms, legs.
/// `(x, y)` is the middle of the feet on screen.
fn walker(c: &mut Canvas, s: &Scene, x: i32, y: i32) {
    let u = s.tile / 16;
    let left = x - 5 * u;
    let top = y - 22 * u;
    // The legs swap every eight steps while walking.
    let stride = if s.walked > 0 && (s.walked / 8) % 2 == 1 { u } else { 0 };

    c.fill(left + u, y - u, 8 * u, 2 * u, pal::SHADE);
    // Legs.
    c.fill(left + 2 * u, top + 17 * u, 2 * u, 5 * u - stride, pal::CLOTH_DARK);
    c.fill(left + 6 * u, top + 17 * u, 2 * u, 4 * u + stride, pal::CLOTH_DARK);
    // Body and arms.
    c.fill(left + u, top + 8 * u, 8 * u, 9 * u, pal::CLOTH);
    c.fill(left, top + 9 * u, u, 6 * u, pal::SKIN);
    c.fill(left + 9 * u, top + 9 * u, u, 6 * u, pal::SKIN);
    // Head: face, then hair over it.
    c.fill(left + 2 * u, top + 2 * u, 6 * u, 6 * u, pal::SKIN);
    c.fill(left + u, top, 8 * u, 3 * u, pal::HAIR);
    match s.facing {
        Facing::Down => {
            c.fill(left + 3 * u, top + 4 * u, u, u, pal::INK);
            c.fill(left + 6 * u, top + 4 * u, u, u, pal::INK);
        }
        Facing::Left => c.fill(left + 2 * u, top + 4 * u, u, u, pal::INK),
        Facing::Right => c.fill(left + 7 * u, top + 4 * u, u, u, pal::INK),
        // Seen from behind, hair covers the face.
        Facing::Up => c.fill(left + u, top, 8 * u, 7 * u, pal::HAIR),
    }
}

fn strip(c: &mut Canvas, s: &Scene, palette_name: &str) {
    let y = H - STRIP;
    c.fill(0, y, W, STRIP, pal::PAPER);
    c.fill(0, y, W, 1, pal::INK);
    let place = format!(
        "seed {}  tile {}  at {},{}",
        s.seed,
        s.tile,
        s.x.div_euclid(s.tile),
        s.y.div_euclid(s.tile)
    );
    c.text(8, y + 10, &place, pal::INK, 1);
    let keys = format!("arrows walk  F1 palette: {palette_name}");
    let width = c.text_width(&keys, 1);
    c.text(W - 8 - width, y + 10, &keys, pal::INK, 1);
}
