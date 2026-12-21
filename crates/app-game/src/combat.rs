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
    /// True while the world is drawn small to be scaled up: the bubbles wait and are drawn on the
    /// frame after it (`bubbles::draw_talks`), so that their size does not follow the zoom. OFF: nothing
    /// sets it yet (`view::frame` is not wired), so the guard in `draw_talks` is inert.
    pub(crate) defer_bubbles: bool,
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
            Blow::Fled => ("hit".to_string(), false),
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


/// Draws the marks of the blows over the beasts, in the frame: `cam` is the camera.
pub(crate) fn draw(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    if g.room.is_some() {
        return;
    }
    let t = g.tile;
    let u = (t / 16).max(1);
    for m in &g.pointer.combat.marks {
        let Some(b) = g.beasts.get(m.beast) else { continue };
        if g.anim < m.at || g.anim >= m.at + MARK_FRAMES {
            continue;
        }
        let since = g.anim - m.at;
        let (cx, cy) = (b.at.x * t - cam.0 + t / 2, b.at.y * t - cam.1 + t / 2);
        if since < SPARK_FRAMES {
            // The flash: four sparks going outward from the beast.
            let r = (2 + since as i32) * u;
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                c.fill(cx + dx * r, cy + dy * r, u * 2, u * 2, pal::ACCENT);
            }
        }
        // The word rises one pixel every third frame, and is the accent colour for a kill.
        let w = c.text_width(&m.word, 1);
        let y = cy - 8 * u - (since / 3) as i32;
        let x = cx - w / 2;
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
