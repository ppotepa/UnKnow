//! The light of a room (decision 323): the levels of the code byte from the room's own light (no sun indoors), a
//! point for each fire and each back-wall window (`room_scene`), and the state of the room's fires from the seed,
//! the place, the day and the minute (`fire_of`, `candles_of`). Where the fires and windows stand is the room's
//! art (`interior::glows`); how bright they are is `present::lighting`.

use super::sources::{Glow, GlowKind, Point, Scene};
use crate::game::Game;
use crate::room::{self, Room};
use present::lighting::{candles_lit, fire_light, hearth_state, room_light, Fire, RoomKind};

/// The room kind a place of the world has for the fires: a farm is a home, what is no room has no fire.
fn room_kind(kind: world::PlaceKind) -> RoomKind {
    match kind {
        world::PlaceKind::Home | world::PlaceKind::Farm => RoomKind::Home,
        world::PlaceKind::Tavern => RoomKind::Tavern,
        world::PlaceKind::Workshop => RoomKind::Workshop,
        world::PlaceKind::Shrine => RoomKind::Shrine,
        world::PlaceKind::Store | world::PlaceKind::Square | world::PlaceKind::Well => RoomKind::Store,
    }
}

/// The minute of the day now.
fn minute_of(g: &Game) -> u32 {
    let now = g.sim.now();
    now.hour() * 60 + now.minute()
}

/// The opening hours of a place in minutes of the day (a home has none: 0 to 0). A workshop's forge and the
/// tavern's and the shrine's candles follow them.
fn open_of(g: &Game, p: &world::Place) -> (u32, u32) {
    room::hours(g, p.id).map_or((0, 0), |(a, b)| (u32::from(a) * 60, u32::from(b) * 60))
}

/// The state of the fire of a place now: its kind of room, the day, the minute and its opening hours.
pub(super) fn place_fire(g: &Game, p: &world::Place) -> Option<Fire> {
    hearth_state(g.sim.world().params.seed, p.id.0, room_kind(p.kind), g.sim.now().day(), minute_of(g), open_of(g, p))
}

/// The fire of the room's hearth or forge now, if it burns or glows.
pub(crate) fn fire_of(g: &Game, r: &Room) -> Option<Fire> {
    place_fire(g, g.sim.world().place(r.place))
}

/// Whether the candles of the room are lit now (the tavern's and the shrine's follow their opening hours).
pub(crate) fn candles_of(g: &Game, r: &Room) -> bool {
    let p = g.sim.world().place(r.place);
    candles_lit(room_kind(p.kind), minute_of(g), open_of(g, p))
}

/// A hash of some numbers, for the ids of the lights.
fn mix(parts: &[u64]) -> u64 {
    parts.iter().fold(0xCBF2_9CE4_8422_2325u64, |h, &p| (h ^ p).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(23))
}

/// The flicker of a fire at a frame, 0 to 255: it changes with the animation and with where the fire stands.
fn flicker(anim: u32, x: i32, y: i32) -> u32 {
    let h = anim.wrapping_mul(0x9E37_79B9) ^ (x as u32).wrapping_mul(0xC2B2_AE35) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    (h.wrapping_mul(0x27D4_EB2F) >> 24) & 255
}

/// How far a fire's light reaches, in tiles over two: a hearth 7, a forge 6, a candle 2.5, embers 3.
fn reach_of(kind: Fire, t: i32) -> i32 {
    match kind {
        Fire::Hearth => 7 * t,
        Fire::Forge => 6 * t,
        Fire::Candle => 5 * t / 2,
        Fire::Embers => 3 * t,
    }
}

/// A number for each kind of fire, for the ids.
fn fire_number(kind: Fire) -> u64 {
    match kind {
        Fire::Hearth => 1,
        Fire::Forge => 2,
        Fire::Candle => 3,
        Fire::Embers => 4,
    }
}

/// The light of the frame of a room: every level of the code byte is the room's ambient light (the sky through
/// the walls and the door), there is no sun or moon casting shadows and no outdoor window, and each glow is a point
/// light: a fire as itself, a back-wall window as a cone south of the wall.
pub(crate) fn room_scene(g: &Game, r: &Room, glows: &[Glow]) -> Scene {
    let t = g.tile.max(1);
    let now = g.sim.now();
    let (sky, season) = super::compose::sky_of(g);
    let rl = room_light(minute_of(g), now.moon(), sky, season);
    let anim = g.anim as u32;
    let place = u64::from(r.place.0);
    let points = glows
        .iter()
        .map(|gl| {
            let at = [place, gl.x as u64, gl.y as u64];
            match gl.kind {
                GlowKind::Fire(kind) => Point {
                    x: gl.x,
                    y: gl.y,
                    h: gl.h,
                    reach: reach_of(kind, t),
                    light: fire_light(kind, flicker(anim, gl.x, gl.y)),
                    id: mix(&[at[0], at[1], at[2], fire_number(kind)]),
                    shadows: true,
                    cone: false,
                },
                GlowKind::Window => Point { x: gl.x, y: gl.y, h: gl.h, reach: 5 * t, light: rl.window, id: mix(&at), shadows: true, cone: true },
            }
        })
        .collect();
    Scene { level: [rl.ambient; 5], points, windows: Vec::new(), sun: false, bounds: Some((0, 0, r.w * t, r.h * t)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game on seed 1 at `hour` o'clock of a later day, and the room of its first home.
    fn game_at(hour: u64) -> (Game, Room) {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let now = g.sim.now().0 % kernel::GameTime::DAY;
        let want = hour * kernel::GameTime::HOUR;
        g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY) as u32);
        let home = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Home).map(|p| p.id).expect("a home");
        let r = Room::lay(g.sim.world(), home);
        (g, r)
    }

    #[test]
    fn a_room_by_night_has_only_its_fires() {
        let (g, r) = game_at(2);
        let t = g.tile.max(1);
        let fire = Glow { x: 5 * t, y: t, h: t, kind: GlowKind::Fire(Fire::Hearth) };
        let s = room_scene(&g, &r, &[fire]);
        assert!(!s.sun && s.windows.is_empty(), "no sun and no outdoor window in a room");
        assert!(s.level.iter().all(|l| *l == s.level[0]), "every level is the room's ambient light");
        let l = s.level[0];
        assert!(l.r.max(l.g).max(l.b) < 40, "almost black at 2:00 away from a fire: {l:?}");
        assert_eq!(s.points.len(), 1, "the hearth is the only light");
        let p = s.points[0];
        assert!(!p.cone && p.shadows && p.reach == 7 * t, "a hearth is a round point of seven tiles: {p:?}");
        assert!(p.light.r > p.light.g && p.light.g > p.light.b, "warm: {:?}", p.light);
    }

    #[test]
    fn a_window_point_is_a_cone_by_day() {
        let (g, r) = game_at(12);
        let t = g.tile.max(1);
        let win = Glow { x: 3 * t + t / 2, y: t, h: 3 * t / 4, kind: GlowKind::Window };
        let s = room_scene(&g, &r, &[win]);
        assert_eq!(s.points.len(), 1);
        let p = s.points[0];
        assert!(p.cone && p.shadows && p.reach == 5 * t && p.h == 3 * t / 4, "a window is a cone of five tiles: {p:?}");
        assert!(p.light.r.max(p.light.g).max(p.light.b) > 0, "a window gives light by day under any sky");
    }
}
