//! Drawings made by code for this stage: the beasts of the wild and the notice
//! board on the square. Each beast and the board are rows of rectangles at the
//! tile's unit, in the manner of the people.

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

/// A beast standing on the tile whose north-west corner is at `(x, y)`.
#[cfg(test)]
pub fn beast(c: &mut Canvas, b: Beast, x: i32, y: i32, t: i32, age: u64) {
    posed(c, b, BeastPose::Idle, x, y, t, age);
}

/// A beast doing `pose` on the tile whose north-west corner is at `(x, y)`.
pub fn posed(c: &mut Canvas, b: Beast, pose: BeastPose, x: i32, y: i32, t: i32, age: u64) {
    let u = (t / 16).max(1);
    match b {
        Beast::Boar => boar(c, x, y + t - u, u, age, pose),
        Beast::Squirrel => squirrel(c, x + 4 * u, y + t - u, u, age, pose),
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

/// A boar facing left, its feet on `base`, with a warning sign over it. It breathes, the
/// front hoof paws now and then, and the sign pulses.
fn boar(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64, pose: BeastPose) {
    match pose {
        BeastPose::Sleep | BeastPose::Dead => return boar_down(c, x, base, u, age, pose == BeastPose::Dead),
        BeastPose::Idle => {}
        _ => return boar_fight(c, x, base, u, age, pose),
    }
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

/// A boar lying: asleep, curled with its snout on its feet and breathing, or dead on its side with its legs up and
/// an X for an eye.
fn boar_down(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64, dead: bool) {
    let breathe = if dead { 0 } else { (age / 40 % 2) as i32 };
    c.fill(x + 3 * u, base - (4 + breathe) * u, 11 * u, (4 + breathe) * u, pal::ROCK_DARK);
    c.fill(x + 4 * u, base - (4 + breathe) * u, 9 * u, u, pal::INK);
    c.fill(x, base - 3 * u, 4 * u, 3 * u, pal::ROCK_DARK);
    c.fill(x - u, base - 2 * u, 2 * u, 2 * u, pal::ROCK);
    c.fill(x + 14 * u, base - 4 * u, u, 2 * u, pal::INK);
    if dead {
        for lx in [4, 6, 10, 12] {
            c.fill(x + lx * u, base - 7 * u, u, 3 * u, pal::INK);
        }
        c.fill(x + u, base - 3 * u, u, u, pal::INK);
        c.fill(x + 2 * u, base - 2 * u, u, u, pal::INK);
        c.fill(x + u, base - 2 * u, u, u, pal::PAPER);
        c.fill(x + 2 * u, base - 3 * u, u, u, pal::PAPER);
    } else {
        c.fill(x + u, base - 2 * u, 2 * u, u, pal::INK);
        c.fill(x + 3 * u, base - u, 2 * u, u, pal::INK);
        z_sign(c, x + 6 * u, base - 6 * u, u, age);
    }
}

/// A boar in a fight: it charges with its head down and forward, it is flung back by a blow, or it is dazed
/// with its head hanging and stars about it.
fn boar_fight(c: &mut Canvas, x0: i32, base: i32, u: i32, age: u64, pose: BeastPose) {
    let top = base - 8 * u;
    let (dx, head_drop, lift) = match pose {
        BeastPose::Attack => (-2 * u + (age / 4 % 2) as i32 * u, 2, 0),
        BeastPose::Hit => (2 * u, -1, u),
        _ => (0, 3, 0),
    };
    let x = x0 + if pose == BeastPose::Attack { dx / 2 } else { 0 };
    for lx in [3, 5, 10, 12] {
        c.fill(x + lx * u, base - 2 * u - lift, u, 2 * u, pal::INK);
    }
    let body_top = top + 2 * u + if pose == BeastPose::Attack { u } else { 0 } - lift;
    c.fill(x + 3 * u, body_top, 11 * u, 4 * u, pal::ROCK_DARK);
    c.fill(x + 4 * u, body_top - u, 9 * u, u, pal::INK);
    let hy = top + (3 + head_drop) * u - lift;
    let hx = x + if pose == BeastPose::Hit { 2 * u } else { 0 };
    c.fill(hx, hy, 4 * u, 3 * u, pal::ROCK_DARK);
    c.fill(hx - u, hy + u, 2 * u, 2 * u, pal::ROCK);
    c.fill(hx, hy + 3 * u - u / 2, u, u, pal::PAPER);
    // The eye: a bar when it is dazed, a spark when it is hit, an angry dot when it charges.
    match pose {
        BeastPose::Stunned => c.fill(hx + u, hy, 2 * u, u / 2 + 1, pal::INK),
        BeastPose::Hit => c.fill(hx + u, hy, u, u, pal::PAPER),
        _ => c.fill(hx + u, hy, u, u, pal::ACCENT),
    }
    c.fill(x + 14 * u, body_top, u, 2 * u, pal::INK);
    match pose {
        BeastPose::Stunned => stars(c, hx + 2 * u, top - u, u, age),
        BeastPose::Hit => {
            // A burst where the blow landed.
            for (bx, by) in [(-2, 1), (-3, 3), (-1, -1)] {
                c.fill(hx + bx * u, hy + by * u, u, u, pal::ACCENT);
            }
        }
        _ => {}
    }
}

/// A small squirrel with its tail up, its feet on `base`. It hops now and then, its tail
/// flicks between two shapes and it blinks.
fn squirrel(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64, pose: BeastPose) {
    match pose {
        BeastPose::Idle => {}
        BeastPose::Sleep | BeastPose::Dead => return squirrel_down(c, x, base, u, age, pose == BeastPose::Dead),
        // It springs forward with its teeth bared, is thrown back by a blow, or sits dazed with stars.
        BeastPose::Attack | BeastPose::Hit => {
            let (dx, up) = if pose == BeastPose::Attack { (-2 * u, 2 * u) } else { (2 * u, 3 * u) };
            let b = base - up;
            let x = x + dx;
            c.fill(x + 3 * u, b - 7 * u, 3 * u, 5 * u, pal::TRUNK);
            c.fill(x + 4 * u, b - 9 * u, 2 * u, 2 * u, pal::TRUNK);
            c.fill(x, b - 4 * u, 4 * u, 3 * u, pal::TRUNK);
            c.fill(x - u, b - 6 * u, 2 * u, 2 * u, pal::TRUNK);
            c.fill(x - u, b - 5 * u, u, u, if pose == BeastPose::Hit { pal::PAPER } else { pal::ACCENT });
            c.fill(x - 2 * u, b - 4 * u, u, u, pal::PAPER);
            c.fill(x + u, b - u, u, u, pal::INK);
            c.fill(x + 4 * u, b - u, u, u, pal::INK);
            return;
        }
        BeastPose::Stunned => {
            c.fill(x + 3 * u, base - 7 * u, 3 * u, 5 * u, pal::TRUNK);
            c.fill(x + 4 * u, base - 8 * u, 2 * u, u, pal::TRUNK);
            c.fill(x, base - 4 * u, 4 * u, 3 * u, pal::TRUNK);
            c.fill(x - u, base - 5 * u, 2 * u, 2 * u, pal::TRUNK);
            c.fill(x - u, base - 4 * u, u, u / 2 + 1, pal::INK);
            c.fill(x + u, base - u, u, u, pal::INK);
            c.fill(x + 4 * u, base - u, u, u, pal::INK);
            stars(c, x + u, base - 8 * u, u, age);
            return;
        }
    }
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

/// A squirrel lying: curled asleep under its tail, or dead on its back with its feet in the air.
fn squirrel_down(c: &mut Canvas, x: i32, base: i32, u: i32, age: u64, dead: bool) {
    if dead {
        c.fill(x, base - 3 * u, 6 * u, 3 * u, pal::TRUNK);
        c.fill(x - u, base - 3 * u, 2 * u, 2 * u, pal::TRUNK);
        c.fill(x + 6 * u, base - 2 * u, 2 * u, u, pal::TRUNK);
        c.fill(x + u, base - 6 * u, u, 3 * u, pal::INK);
        c.fill(x + 3 * u, base - 6 * u, u, 3 * u, pal::INK);
        c.fill(x - u, base - 3 * u, u, u, pal::INK);
        return;
    }
    let breathe = (age / 40 % 2) as i32;
    c.fill(x, base - (3 + breathe) * u, 6 * u, (3 + breathe) * u, pal::TRUNK);
    c.fill(x - u, base - 2 * u, 2 * u, 2 * u, pal::TRUNK);
    c.fill(x + 3 * u, base - (5 + breathe) * u, 4 * u, 2 * u, pal::TRUNK);
    c.fill(x - u, base - 2 * u, u, u / 2 + 1, pal::INK);
    z_sign(c, x + 3 * u, base - 6 * u, u, age);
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

    fn picture(b: Beast, pose: BeastPose, age: u64) -> Vec<u8> {
        let mut f = platform::Frame::new(48, 48);
        let mut c = Canvas::new(&mut f);
        c.clear(255);
        posed(&mut c, b, pose, 8, 0, 32, age);
        f.pixels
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
