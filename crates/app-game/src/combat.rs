//! What the player's blows leave in the view: the pause between two strikes, every beast
//! that was struck (so earlier corpses stay on the ground) and the short marks a hit draws
//! (a spark burst and a word that rises). Frame counters only; the simulation never reads
//! it and no hash does. It lives in `Pointer` (`pointer.combat`).

use crate::game::Game;
use overmind::Blow;
use present::canvas::Canvas;
use present::palette as pal;

/// Frames the player needs between two strikes made through the offer menu (a key or the pointer menu); a direct `Game::strike` has none.
pub(crate) const COOLDOWN: u64 = 36;
/// Frames a hit's mark stays.
pub(crate) const MARK_FRAMES: u64 = 54;
/// Frames the spark burst of a hit lasts.
const SPARK_FRAMES: u64 = 10;
/// The most marks kept at once.
const MARKS_MAX: usize = 8;

/// One mark of a blow: the beast it was for, the frame it fell on, the word it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    pub beast: usize,
    pub at: u64,
    pub word: String,
    pub kill: bool,
}

/// The blows of the player as the view remembers them.
#[derive(Clone, Debug, Default)]
pub struct Combat {
    /// The frame (`Game::age`) from which the next strike by key or pointer is allowed.
    pub(crate) ready_at: u64,
    /// Every beast the player has killed, by index; a corpse stays drawn.
    pub(crate) slain: Vec<usize>,
    /// The words of recent blows.
    pub(crate) marks: Vec<Mark>,
}

impl Combat {
    /// True when a strike may be made at frame `age`.
    pub(crate) fn ready(&self, age: u64) -> bool {
        age >= self.ready_at
    }

    /// A strike was made at frame `age`: the next waits.
    pub(crate) fn swung(&mut self, age: u64) {
        self.ready_at = age + COOLDOWN;
    }

    /// True when beast `i` was killed by the player.
    pub(crate) fn is_slain(&self, i: usize) -> bool {
        self.slain.contains(&i)
    }

    /// Remembers a blow at beast `i` on animation frame `anim`.
    pub(crate) fn record(&mut self, i: usize, blow: Blow, anim: u64) {
        if matches!(blow, Blow::Killed) && !self.slain.contains(&i) {
            self.slain.push(i);
        }
        let (word, kill) = match blow {
            Blow::Killed => ("killed".to_string(), true),
            Blow::Fled => ("miss".to_string(), false),
            Blow::Wounded(by) => (format!("gores -{by}"), false),
        };
        self.marks.retain(|m| anim < m.at + MARK_FRAMES);
        if self.marks.len() >= MARKS_MAX {
            self.marks.remove(0);
        }
        self.marks.push(Mark { beast: i, at: anim, word, kill });
    }
}

/// Frames a struck beast is thrown back.
pub(crate) const KNOCK_FRAMES: u64 = 8;

/// How far beast `i` is drawn from its tile (x, y in world pixels) while a blow's knock-back lasts:
/// away from the player, a quarter of a tile at the first frame and none at the last. View only.
pub(crate) fn knock(g: &Game, i: usize) -> (i32, i32) {
    let Some(b) = g.beasts.get(i) else { return (0, 0) };
    let Some(m) = g.pointer.combat.marks.iter().rev().find(|m| m.beast == i) else { return (0, 0) };
    if g.anim < m.at || g.anim >= m.at + KNOCK_FRAMES {
        return (0, 0);
    }
    let amp = (g.tile / 4) * (KNOCK_FRAMES - (g.anim - m.at)) as i32 / KNOCK_FRAMES as i32;
    let here = g.player_tile();
    ((b.at.x - here.x).signum() * amp, (b.at.y - here.y).signum() * amp)
}


/// Draws the marks of the blows that lie in the world, in world pixels: the corners round the beast in reach
/// and the sparks of a hit. `cam` is the camera.
pub(crate) fn draw(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    if g.room.is_some() {
        return;
    }
    let t = g.tile;
    let u = (t / 16).max(1);
    // Whom a strike would fall on: four corners round the tile of the beast in reach.
    if let Some(b) = g.beast_in_reach().and_then(|i| g.beasts.get(i)) {
        let (x, y) = (b.at.x * t - cam.0, b.at.y * t - cam.1);
        for (dx, sx) in [(0, 1), (t - u, -1)] {
            for (dy, sy) in [(0, 1), (t - u, -1)] {
                for k in 0..4 {
                    c.fill(x + dx + sx * k * u, y + dy, u, u, pal::ACCENT);
                    c.fill(x + dx, y + dy + sy * k * u, u, u, pal::ACCENT);
                }
            }
        }
    }
    for m in &g.pointer.combat.marks {
        let Some(b) = g.beasts.get(m.beast) else { continue };
        if g.anim < m.at || g.anim >= m.at + MARK_FRAMES {
            continue;
        }
        let since = g.anim - m.at;
        if since < SPARK_FRAMES {
            let (cx, cy) = (b.at.x * t - cam.0 + t / 2, b.at.y * t - cam.1 + t / 2);
            // The flash: four sparks going outward from the beast.
            let r = (2 + since as i32) * u;
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                c.fill(cx + dx * r, cy + dy * r, u * 2, u * 2, pal::ACCENT);
            }
        }
    }
}

/// Draws the words of the blows over the beasts, in frame pixels, inside the world.
pub(crate) fn words(c: &mut Canvas, g: &Game) {
    if g.room.is_some() {
        return;
    }
    let (t, v) = (g.tile, g.screen.world);
    let lift = g.shown_size(8 * (t / 16).max(1));
    let mut c = c.part(v.x, v.y, v.w, v.h);
    for m in &g.pointer.combat.marks {
        let Some(b) = g.beasts.get(m.beast) else { continue };
        if g.anim < m.at || g.anim >= m.at + MARK_FRAMES {
            continue;
        }
        // The word rises one pixel every third frame, and is the accent colour for a kill.
        let (cx, cy) = g.on_frame((b.at.x * t + t / 2, b.at.y * t + t / 2));
        let y = cy - v.y - lift - ((g.anim - m.at) / 3) as i32;
        let x = cx - v.x - c.text_width(&m.word, 1) / 2;
        c.text(x + 1, y + 1, &m.word, pal::PAPER, 1);
        c.text(x, y, &m.word, if m.kill { pal::ACCENT } else { pal::INK }, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strike_makes_the_next_wait() {
        let mut k = Combat::default();
        assert!(k.ready(0));
        k.swung(100);
        assert!(!k.ready(100 + COOLDOWN - 1));
        assert!(k.ready(100 + COOLDOWN));
    }

    #[test]
    fn every_kill_is_remembered_not_only_the_last() {
        let mut k = Combat::default();
        k.record(1, Blow::Killed, 10);
        k.record(2, Blow::Killed, 60);
        k.record(3, Blow::Fled, 70);
        assert!(k.is_slain(1) && k.is_slain(2));
        assert!(!k.is_slain(3));
    }

    #[test]
    fn a_fight_reads_from_start_to_end() {
        use crate::beasts::{pose_of, BeastPose, SWING_FRAMES};
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.place_player("lair");
        assert_eq!(g.beast_in_reach(), Some(0));
        let shot = |g: &Game| {
            let at = g.beasts[0].at;
            let mut f = platform::Frame::new(96, 96);
            let mut c = Canvas::new(&mut f);
            c.clear(255);
            draw(&mut c, g, (at.x * g.tile - 32, at.y * g.tile - 32));
            f.pixels
        };
        assert!(shot(&g).contains(&pal::ACCENT), "the target is marked before the blow");
        // Each way a blow can go has its word and its pose once the swing has landed.
        for (blow, word, after) in [(Blow::Wounded(4), "gores -4", BeastPose::Attack), (Blow::Fled, "miss", BeastPose::Stunned), (Blow::Killed, "killed", BeastPose::Dead)] {
            g.anim += 1000;
            g.struck = Some((0, blow, g.anim));
            g.pointer.combat.record(0, blow, g.anim);
            assert_eq!(g.pointer.combat.marks.last().map(|m| m.word.as_str()), Some(word));
            if blow == Blow::Killed {
                g.beasts[0].alive = false;
            }
            g.anim += SWING_FRAMES;
            assert_eq!(pose_of(&g, 0), after);
        }
        assert_eq!(g.beast_in_reach(), None, "the dead one is not marked");
        g.anim += 10_000;
        assert_eq!(pose_of(&g, 0), BeastPose::Dead, "the carcass stays");
    }

    #[test]
    fn old_marks_are_dropped_and_the_list_is_capped() {
        let mut k = Combat::default();
        for n in 0..20u64 {
            k.record(0, Blow::Fled, n);
        }
        assert!(k.marks.len() <= MARKS_MAX);
        k.record(0, Blow::Killed, 1000);
        assert_eq!(k.marks.len(), 1);
        assert!(k.marks[0].kill);
    }
}
