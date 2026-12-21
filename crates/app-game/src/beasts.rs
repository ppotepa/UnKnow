//! Drawings of this stage: the beasts of the wild and the notice board on the square. A beast is the
//! art crate's drawing of its kind, seeded by its place in the game and facing left, in the pose the
//! game gives it; the signs over it and the board are drawn here.

use overmind::Beast;
use present::canvas::Canvas;
use present::palette as pal;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// The title of a beast's menu.
pub fn title(b: Beast) -> &'static str {
    match b {
        Beast::Boar => "The boar",
        Beast::Squirrel => "A squirrel",
    }
}

/// What a beast does with its body (6G2): it stands (the idle life of the picture), charges or springs at
/// something, takes a blow, is dazed, sleeps curled or lies dead.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BeastPose {
    Idle,
    Attack,
    Hit,
    Stunned,
    Sleep,
    Dead,
}

#[cfg(test)]
/// Every pose, in the order of a sheet.
pub const POSES: [BeastPose; 6] = [BeastPose::Idle, BeastPose::Attack, BeastPose::Hit, BeastPose::Stunned, BeastPose::Sleep, BeastPose::Dead];

#[cfg(feature = "probe")]
impl BeastPose {
    /// The word the probe shows for the pose.
    pub fn name(self) -> &'static str {
        match self {
            BeastPose::Idle => "idle",
            BeastPose::Attack => "attack",
            BeastPose::Hit => "hit",
            BeastPose::Stunned => "stunned",
            BeastPose::Sleep => "sleep",
            BeastPose::Dead => "dead",
        }
    }
}

/// What beast `i` does now, from the game's own state: the blow the player struck it last (`Game::struck`):
/// it falls when it was killed, is dazed when it fled, springs when it gored the player; at night an unhurt beast
/// sleeps. Everything else stands.
pub(crate) fn pose_of(g: &crate::game::Game, i: usize) -> BeastPose {
    use overmind::Blow;
    let night = !(5..22).contains(&g.sim.now().hour());
    // Every beast the player killed stays on the ground, not only the last one struck.
    let slain = !g.beasts[i].alive && g.pointer.combat.is_slain(i);
    let Some((_, blow, at)) = g.struck.filter(|&(k, _, at)| k == i && g.anim >= at) else {
        return if slain {
            BeastPose::Dead
        } else if night && g.beasts[i].alive {
            BeastPose::Sleep
        } else {
            BeastPose::Idle
        };
    };
    let since = g.anim - at;
    match blow {
        // The swing lands first: the beast takes the blow, then falls or reels.
        Blow::Killed | Blow::Fled if since < SWING_FRAMES => BeastPose::Hit,
        Blow::Killed if since < BLOW_FRAMES + DEAD_LINGERS => BeastPose::Dead,
        _ if slain => BeastPose::Dead,
        Blow::Fled if since < BLOW_FRAMES => BeastPose::Stunned,
        Blow::Wounded(_) if since < BLOW_FRAMES => BeastPose::Attack,
        _ if night && g.beasts[i].alive => BeastPose::Sleep,
        _ => BeastPose::Idle,
    }
}

/// Frames a blow shows: the swing, then what it did.
pub(crate) const BLOW_FRAMES: u64 = 40;

/// Frames of the player's swing, in which the beast takes the blow.
pub(crate) const SWING_FRAMES: u64 = 14;

/// Frames a felled beast stays on the ground, drawn, after the blow's own frames.
pub(crate) const DEAD_LINGERS: u64 = 90;

/// The seed of beast `i` of the game: the world's seed mixed with its place in the list, so that each
/// beast has its own look (the art crate reads the age and the coat from it).
pub fn seed_of(g: &crate::game::Game, i: usize) -> u64 {
    kernel::rng::draw(g.sim.world().params.seed, kernel::rng::stream::TERRAIN, 0x4245_4153, i as u64, 0)
}

/// A beast standing on the tile whose north-west corner is at `(x, y)`.
#[cfg(test)]
pub fn beast(c: &mut Canvas, b: Beast, x: i32, y: i32, t: i32, age: u64) {
    posed(c, b, BeastPose::Idle, 1, x, y, t, age);
}

/// How many pictures of beasts the cache keeps before it starts again.
const CACHE_LIMIT: usize = 256;

thread_local! {
    /// The drawn beasts, kept by the drawing alone: a picture is the same for the same kind, seed, pose,
    /// step and size.
    static CACHE: RefCell<Store> = RefCell::new(Store::default());
}

/// The pictures by their key, each with the age of its last use, and how many draws made them.
#[derive(Default)]
struct Store {
    cells: BTreeMap<(u8, u64, u8, u8, i32, i32), (u64, art::Cell)>,
    next: u64,
    draws: usize,
}

fn kind_index(b: Beast) -> u8 {
    match b {
        Beast::Boar => 0,
        Beast::Squirrel => 1,
    }
}

fn pose_index(p: BeastPose) -> u8 {
    match p {
        BeastPose::Idle => 0,
        BeastPose::Attack => 1,
        BeastPose::Hit => 2,
        BeastPose::Stunned => 3,
        BeastPose::Sleep => 4,
        BeastPose::Dead => 5,
    }
}

/// The art crate's pose for a game pose.
fn art_pose(p: BeastPose) -> art::beasts::Pose {
    match p {
        BeastPose::Idle => art::beasts::Pose::Stand,
        BeastPose::Attack => art::beasts::Pose::Charge,
        BeastPose::Hit => art::beasts::Pose::Hit,
        BeastPose::Stunned => art::beasts::Pose::Dazed,
        BeastPose::Sleep => art::beasts::Pose::Sleep,
        BeastPose::Dead => art::beasts::Pose::Dead,
    }
}

/// The animation step, picture width and picture height of a beast at tile size `t`.
fn pictured(pose: BeastPose, age: u64, t: i32) -> (u8, i32, i32) {
    let step = if pose == BeastPose::Attack { (age / 4 % 4) as u8 } else { 0 };
    (step, t, t * 2 / 3)
}

/// Runs `f` on the picture of a beast, drawn once and kept. The picture faces left, as the game's beasts do.
fn picture<R>(b: Beast, seed: u64, pose: BeastPose, step: u8, w: i32, h: i32, f: impl FnOnce(&art::Cell) -> R) -> R {
    let key = (kind_index(b), seed, pose_index(pose), step, w, h);
    CACHE.with(|s| {
        let mut s = s.borrow_mut();
        let s = &mut *s;
        s.next += 1;
        let age = s.next;
        if !s.cells.contains_key(&key) {
            if s.cells.len() >= CACHE_LIMIT {
                crate::view::sprites::evict_half(&mut s.cells);
            }
            let kind = match b {
                Beast::Boar => art::beasts::Beast::Boar,
                Beast::Squirrel => art::beasts::Beast::Squirrel,
            };
            let cell = art::beasts::draw_in(kind, seed, art_pose(pose), step, w, h).mirrored();
            s.draws += 1;
            s.cells.insert(key, (age, cell));
        }
        let entry = s.cells.get_mut(&key).expect("the picture was just kept");
        entry.0 = age;
        f(&entry.1)
    })
}

/// Copies the visible pixels of a picture onto the canvas, its top left corner at (x, y).
fn blit(c: &mut Canvas, x: i32, y: i32, cell: &art::Cell) {
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

/// Two bright stars going round at `(x, y)`, for a dazed head.
fn stars(c: &mut Canvas, x: i32, y: i32, u: i32, age: u64) {
    let k = (age / 6 % 4) as usize;
    for j in [k, (k + 2) % 4] {
        c.fill(x + [-4, -1, 4, 1][j] * u, y + [0, -2, 0, -2][j] * u, u, u, pal::ACCENT);
    }
}

/// The sign of sleep over a head: a z.
fn z_sign(c: &mut Canvas, x: i32, y: i32, u: i32, age: u64) {
    let mark = [0x00, 0x7c, 0x08, 0x10, 0x20, 0x7c, 0x00, 0x00];
    crate::view::sign_box(c, x, y, u, &mark, pal::INK, pal::INK, 8 + (age / 40 % 2) as i32);
}

/// A beast doing `pose` on the tile whose north-west corner is at `(x, y)`. Its picture stands on the
/// tile's bottom edge at the tile's size; the sign of its pose is drawn over it.
pub fn posed(c: &mut Canvas, b: Beast, pose: BeastPose, seed: u64, x: i32, y: i32, t: i32, age: u64) {
    let u = (t / 16).max(1);
    let (step, w, h) = pictured(pose, age, t);
    let top = y + t - h;
    picture(b, seed, pose, step, w, h, |cell| blit(c, x, top, cell));
    let (cx, back) = (x + t / 2, top + h / 4 - u);
    match (b, pose) {
        // The exclamation mark of a boar that stands, as over a worried face, pulsing.
        (Beast::Boar, BeastPose::Idle) => {
            let mark = [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00];
            let pulse = 8 + (age / 24 % 2) as i32;
            crate::view::sign_box(c, cx, back, u, &mark, pal::ACCENT, pal::ACCENT, pulse);
        }
        (_, BeastPose::Sleep) => z_sign(c, cx, back, u, age),
        (_, BeastPose::Stunned) => stars(c, x + t / 5, top + h / 5, u, age),
        (_, BeastPose::Hit) => {
            // A burst where the blow landed, at the head.
            let (hx, hy) = (x + t / 5, top + h / 3);
            for (bx, by) in [(-2, 1), (-3, 3), (-1, -1)] {
                c.fill(hx + bx * u, hy + by * u, u, u, pal::ACCENT);
            }
        }
        _ => {}
    }
}

/// Runs `f` on the picture of a beast doing `pose` at tile size `t`, and on its foot: the middle of the
/// bottom edge, where it stands. The same picture `posed` blits.
pub(crate) fn with_cell<R>(b: Beast, pose: BeastPose, seed: u64, t: i32, age: u64, f: impl FnOnce(&art::Cell, (i32, i32)) -> R) -> R {
    let (step, w, h) = pictured(pose, age, t);
    picture(b, seed, pose, step, w, h, |cell| f(cell, (w / 2, h)))
}

/// How many beast pictures the cache holds, and how many draws made them, for tests.
#[cfg(test)]
pub(crate) fn cache_state() -> (usize, usize) {
    CACHE.with(|c| (c.borrow().cells.len(), c.borrow().draws))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use overmind::Blow;

    fn game() -> Game {
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32)
    }

    /// A picture of a beast of `seed` in `pose` at `age`, on a 48 by 48 frame.
    fn picture_of(b: Beast, seed: u64, pose: BeastPose, age: u64) -> Vec<u8> {
        let mut f = platform::Frame::new(48, 48);
        let mut c = Canvas::new(&mut f);
        c.clear(255);
        posed(&mut c, b, pose, seed, 8, 0, 32, age);
        f.pixels
    }

    fn picture(b: Beast, pose: BeastPose, age: u64) -> Vec<u8> {
        picture_of(b, 1, pose, age)
    }

    /// Each pose of each beast is a picture of its own, and a pose that moves moves.
    #[test]
    fn every_pose_of_every_beast_differs() {
        for b in [Beast::Boar, Beast::Squirrel] {
            for (i, a) in POSES.into_iter().enumerate() {
                for c in POSES.into_iter().skip(i + 1) {
                    assert_ne!(picture(b, a, 0), picture(b, c, 0), "{b:?}: {a:?} and {c:?} are drawn alike");
                }
            }
            assert!((0..400).any(|age| picture(b, BeastPose::Stunned, age) != picture(b, BeastPose::Stunned, 0)), "{b:?}: the stars go round");
            assert!((0..400).any(|age| picture(b, BeastPose::Sleep, age) != picture(b, BeastPose::Sleep, 0)), "{b:?}: the sleeper breathes");
        }
    }

    /// Two boars of different seeds look different in the game: the seed gives each its own look.
    #[test]
    fn two_boars_of_different_seeds_look_different_in_the_game() {
        let first = picture_of(Beast::Boar, 1, BeastPose::Idle, 0);
        assert!((2..12).any(|seed| picture_of(Beast::Boar, seed, BeastPose::Idle, 0) != first), "ten seeds gave one boar");
    }

    /// A felled beast is still drawn while it lies on the ground, for both kinds.
    #[test]
    fn a_dead_beast_is_still_drawn() {
        for b in [Beast::Boar, Beast::Squirrel] {
            let lying = picture_of(b, 1, BeastPose::Dead, 0);
            assert!(lying.iter().any(|&v| v != 255), "{b:?}: a dead one leaves nothing to draw");
        }
    }

    /// The same beast in the same pose is drawn once and then kept.
    #[test]
    fn a_beast_picture_is_drawn_once_and_kept() {
        let (_, before) = cache_state();
        let a = picture_of(Beast::Squirrel, 7, BeastPose::Idle, 0);
        let b = picture_of(Beast::Squirrel, 7, BeastPose::Idle, 999);
        let (_, after) = cache_state();
        assert_eq!(a, b);
        assert!(after - before <= 1, "drawn {} times", after - before);
    }

    /// The pose follows the game: a kill lies and lingers, a flight is dazed, a goring springs, the blow of another
    /// beast does not touch this one; by night an unhurt beast sleeps.
    #[test]
    fn the_pose_follows_the_last_blow_and_the_night() {
        let mut g = game();
        g.anim = 100;
        while g.sim.now().hour() >= 5 && g.sim.now().hour() < 22 {
            g.step();
        }
        assert_eq!(pose_of(&g, 0), BeastPose::Sleep, "night");
        #[cfg(feature = "probe")]
        assert_eq!(BeastPose::Sleep.name(), "sleep");
        let mut g = game();
        while !(5..22).contains(&g.sim.now().hour()) {
            g.step();
        }
        g.anim = 1000;
        assert_eq!(pose_of(&g, 0), BeastPose::Idle);
        g.struck = Some((0, Blow::Wounded(5), 1000));
        assert_eq!(pose_of(&g, 0), BeastPose::Attack);
        assert_eq!(pose_of(&g, 1), BeastPose::Idle);
        g.struck = Some((0, Blow::Fled, 1000));
        assert_eq!(pose_of(&g, 0), BeastPose::Hit, "the swing lands first");
        g.anim = 1000 + SWING_FRAMES;
        assert_eq!(pose_of(&g, 0), BeastPose::Stunned);
        g.anim = 1000;
        g.struck = Some((0, Blow::Killed, 1000));
        g.beasts[0].alive = false;
        assert_eq!(pose_of(&g, 0), BeastPose::Hit);
        g.anim = 1000 + SWING_FRAMES;
        assert_eq!(pose_of(&g, 0), BeastPose::Dead);
        g.anim = 1000 + BLOW_FRAMES + 5;
        assert_eq!(pose_of(&g, 0), BeastPose::Dead, "it lies on");
        g.anim = 1000 + BLOW_FRAMES + DEAD_LINGERS;
        assert_eq!(pose_of(&g, 0), BeastPose::Idle, "and is gone");
    }

    /// A beast is a `beast` row of the probe with its pose as the action; the blow shows as a `player` action.
    #[cfg(feature = "probe")]
    #[test]
    fn the_probe_names_the_beasts_pose() {
        let mut g = game();
        while !(5..22).contains(&g.sim.now().hour()) {
            g.step();
        }
        g.place_player("lair");
        g.beasts[0].alive = true;
        g.struck = Some((0, Blow::Wounded(1), g.anim));
        let rows = crate::probe::look(&g);
        assert!(rows.iter().any(|r| r.starts_with("beast") && r.contains("kind=boar") && r.contains("action=attack")), "{rows:?}");
        g.strike(0);
        let state = crate::probe::state(&g);
        assert!(state.iter().any(|l| l.starts_with("player") && (l.contains("action=attack") || l.contains("action=idle"))));
    }
}
