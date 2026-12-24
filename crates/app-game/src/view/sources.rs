//! The lights of a frame as the light map and the shadows take them (decision 350): point lights with a head
//! above the ground (lamps, fires, candles, windows), and the levels of the light map's code byte. Outdoors they
//! come from the lamps and the sky (`outdoor_scene`), indoors from the room's fires and windows (`room_scene`,
//! view/room_light.rs).

use super::lightmap::flicker;
use super::lights::Lights;
use crate::game::Game;
use present::light;
use present::lighting::{lamp_light, sky_light, Fire, Light, SkyLight};

/// The times of the points of the last frame drawn, for the benchmark.
#[cfg(test)]
pub(crate) use super::compose::marks as frame_marks;

/// A point light of the frame: `x`, `y` the world pixel of the ground under its head, `h` the head's height in
/// pixels, `reach` its reach on the ground in pixels, `light` its light (already times the fade and the flicker),
/// `id` a stable key for the static-shadow caches, `shadows` whether things cast shadows from it, and `cone`
/// whether it is a window in a back wall: then it lights only the ground south of it, widening as it goes
/// (half-width `t/2 + d/2` at a distance `d`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Point {
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub reach: i32,
    pub light: Light,
    pub id: u64,
    pub shadows: bool,
    pub cone: bool,
}

/// What lights a frame: the five levels of the light map's code byte (the ground in four shares of the sun,
/// then an object), the point lights, outdoors the lit windows (which light the ground only, by
/// `light::sees_tile`), and whether the sun and the moon cast shadows (outdoors only).
pub(crate) struct Scene {
    pub level: [Light; 5],
    pub points: Vec<Point>,
    pub windows: Vec<light::Source>,
    pub sun: bool,
    /// The world pixels the points may light, left, top, right and bottom (a room's walls); none outdoors.
    pub bounds: Option<(i32, i32, i32, i32)>,
}

/// Where a room's light comes from, in room pixels (a room's world pixels): the ground under its head, the
/// head's height, and its kind. Made by `interior::glows` from the room's art.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Glow {
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub kind: GlowKind,
}

/// A fire of the room, or a window of its back wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlowKind {
    Fire(Fire),
    Window,
}

/// The five levels of the light map's code byte under the sky `sl`: the ground in four shares of the sun and the moon
/// (3 being all of it lost to shadow), then an object, which takes the sky in full.
pub(crate) fn levels(sl: &SkyLight) -> [Light; 5] {
    let ground = [0u32, 1, 2, 3].map(|level| {
        let share = 256 * (3 - level) / 3;
        sl.ambient.add(sl.sun.scale(share)).add(sl.moon.scale(share))
    });
    [ground[0], ground[1], ground[2], ground[3], sl.ambient.add(sl.sun).add(sl.moon)]
}

/// A stable key of a point light by its ground pixel, for the static-shadow caches.
fn point_id(x: i32, y: i32) -> u64 {
    let k = (u64::from(x as u32) << 32) | u64::from(y as u32);
    let k = (k ^ (k >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    k ^ (k >> 29)
}

/// What lights an outdoor frame: the sky's levels, each lit lamp of `local` as a point 1.5 tiles up at the middle of
/// its tile (its light already times the fade and the flicker), the lit windows, and the sun and the moon.
pub(crate) fn outdoor_scene(g: &Game, local: &Lights) -> Scene {
    let t = g.tile.max(1);
    let now = g.sim.now();
    let (sky, season) = super::compose::sky_of(g);
    let level = levels(&sky_light(now.hour() * 60 + now.minute(), now.moon(), sky, season));
    let (anim, fade) = (g.anim as u32, local.fade());
    let points = local
        .lamps()
        .iter()
        .map(|l| {
            let (x, y) = (l.x * t + t / 2, l.y * t + t / 2);
            Point { x, y, h: 3 * t / 2, reach: l.reach * t, light: lamp_light(l.kind, flicker(anim, l.x, l.y)).scale(fade), id: point_id(x, y), shadows: true, cone: false }
        })
        .collect();
    Scene { level, points, windows: local.windows().to_vec(), sun: true, bounds: None }
}
