//! A room in the frame (decision 323): its floor drawn flat, its back wall, furniture, fires and candles put into
//! the depth list with the people, and its light: the room's own levels, its fires and its back-wall windows.

use super::sources::Scene;
use super::{room_light, Layer, What};
use crate::game::Game;
use crate::room::{Furn, Room};
use present::canvas::Canvas;

/// Draws the room's floor, puts its standing things into `list`, and gives its light and the key of its standing
/// things for the shadow caches (the room, its size and every standing picture's pixels).
pub(super) fn room(c: &mut Canvas, g: &Game, r: &Room, cam: (i32, i32), v: pane::Rect, list: &mut Vec<Layer>) -> (Scene, u64) {
    let t = g.tile;
    let fire = room_light::fire_of(g, r);
    let candles = room_light::candles_of(g, r);
    crate::interior::floor(c, r, cam, t, crate::screen::tuple(v));
    let standing = crate::interior::layers(r, t, g.life.living().map(|l| &l.things), g.anim, fire, candles);
    let statics = statics_key(r, t, &standing) ^ u64::from(candles) ^ (fire.map_or(0, |f| f as u64 + 1) << 1);
    list.extend(standing);
    let glows = crate::interior::glows(r, t, fire, candles);
    (room_light::room_scene(g, r, &glows), statics)
}

/// A hash of the room and of its standing pictures, where they stand and what they show: the same key is the
/// same set of casters, so the shadows built for it may be kept. The hearth's pixels are left out, as its flame
/// moves each few frames and would cast every pool again; its place and size are kept.
fn statics_key(r: &Room, t: i32, standing: &[Layer]) -> u64 {
    let hearths: Vec<(i32, i32)> = r.things.iter().filter(|(f, _)| *f == Furn::Hearth).map(|(_, p)| (p.x * t + t / 2, (p.y + 1) * t)).collect();
    const K: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut h = (u64::from(r.place.0) << 32 | (r.w as u32 as u64) << 16 | r.h as u32 as u64).wrapping_mul(K) ^ t as u64;
    let mut mix = |v: u64| h = (h ^ v).wrapping_mul(K).rotate_left(29);
    for l in standing {
        mix((l.base as u32 as u64) << 32 | l.x as u32 as u64);
        if let What::Sprite(cell, _, _) = &l.what {
            mix((cell.w as u32 as u64) << 32 | cell.h as u32 as u64);
            if hearths.contains(&(l.x, l.base)) {
                continue;
            }
            for c in cell.px.chunks(8) {
                mix(c.iter().fold(0u64, |a, &p| a << 8 | u64::from(p)));
            }
        }
    }
    h ^ (h >> 31)
}
