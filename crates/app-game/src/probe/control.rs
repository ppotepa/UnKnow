//! Control: what takes frames. The walk keys, the jobs the frame loop drives (one a frame, before
//! the game's step), and the typing into the free line.

use super::protocol::Row;
use super::state::{baseline, record_row, report, Baseline};
use crate::focus::Holder;
use crate::game::Game;
use crate::lines::Source;
use crate::side::{composer, say};
use kernel::GameTime;
use platform::Key;

/// The walk keys, in the order of `Game::held`.
pub(super) const WALK: [Key; 4] = [Key::WalkUp, Key::WalkDown, Key::WalkLeft, Key::WalkRight];

/// Presses and releases walk keys until the held ones are `want`.
pub(super) fn hold(g: &mut Game, down: &mut [bool; 4], want: [bool; 4]) {
    for i in 0..4 {
        if down[i] != want[i] {
            g.key(WALK[i], want[i]);
            down[i] = want[i];
        }
    }
}

/// Lets the world have the keys, with no list of offers open: what a walk needs.
pub(super) fn prepare(g: &mut Game) -> Result<(), String> {
    if g.offer.is_some() {
        g.key(Key::Cancel, true);
        g.key(Key::Cancel, false);
    }
    if g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    g.say.line = false;
    g.focus.give(Holder::World);
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Jobs: what takes frames.
// ---------------------------------------------------------------------------------------

/// A command that takes some frames. The frame loop calls `drive` once a frame, before the
/// game's step; it sets the keys for the next step and says when it is done.
pub(super) trait Job {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>>;

    /// The client went away: let go of what was pressed.
    fn cancel(&mut self, g: &mut Game) {
        hold(g, &mut [true; 4], [false; 4]);
    }
}

pub(super) fn blocked(g: &Game) -> Vec<String> {
    let at = g.player_tile();
    // The protocol's words are `blocked at x= y=`: `at` is a word, not a key.
    let mut out = vec![format!("blocked at x={} y={}", at.x, at.y)];
    if let Some((text, _)) = &g.toast {
        out.push(Row::new("toast").kv("text", text).done());
    }
    out
}

/// `wait`, `step` and a pause of a key: counts frames.
pub(super) struct Frames {
    pub(super) left: u32,
    pub(super) base: Option<Baseline>,
    pub(super) head: &'static str,
    pub(super) n: u32,
}

impl Job for Frames {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let base = self.base.get_or_insert_with(|| baseline(g));
        if self.left > 0 {
            self.left -= 1;
            return None;
        }
        let mut out = vec![Row::new(self.head).kv("frames", self.n).done()];
        out.extend(report(g, base).into_iter().filter(|l| !l.starts_with("card")));
        Some(out)
    }
}

/// `wait minutes=N`: until the game's clock has moved on that many minutes.
pub(super) struct Minutes {
    pub(super) until: Option<(u64, u64)>,
    pub(super) minutes: u32,
    pub(super) frames: u32,
    pub(super) base: Option<Baseline>,
}

impl Job for Minutes {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let now = g.sim.now().0;
        let base = self.base.get_or_insert_with(|| baseline(g));
        let (from, until) = *self.until.get_or_insert((now, now + u64::from(self.minutes) * GameTime::MINUTE));
        // A talk or a window stops the world: do not wait for a clock that cannot move.
        let cap = self.minutes * 60 * 4 + 600;
        if now >= until || self.frames > cap {
            let passed = (now - from) / GameTime::MINUTE;
            let mut out = vec![Row::new("waited").kv("minutes", passed).kv("frames", self.frames).done()];
            out.extend(report(g, base).into_iter().filter(|l| !l.starts_with("card")));
            return Some(out);
        }
        self.frames += 1;
        None
    }
}

/// `wait reply secs=N`: until a line from someone else is heard, or N game seconds pass.
pub(super) struct Reply {
    pub(super) secs: u32,
    pub(super) from: Option<(u64, usize)>,
    pub(super) frames: u32,
}

impl Job for Reply {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let now = g.sim.now().0;
        let (start, seen) = *self.from.get_or_insert((now, g.lines.today().len()));
        let today = g.lines.today();
        let fresh = &today[seen.min(today.len())..];
        let replied = fresh.iter().any(|l| l.source == Source::Heard && l.speaker.is_some_and(|p| p != g.player));
        let timeout = now - start >= u64::from(self.secs) || self.frames > self.secs * 4 + 600;
        if replied || timeout {
            let mut out: Vec<String> = fresh.iter().map(|l| record_row(g, l)).collect();
            if !replied {
                out.insert(0, Row::new("timeout").kv("secs", self.secs).done());
            }
            return Some(out);
        }
        self.frames += 1;
        None
    }
}

/// `act` and `key`: a key pressed, held for some frames, and released.
pub(super) struct Tap {
    pub(super) key: Option<Key>,
    pub(super) hold: u32,
    pub(super) stage: u32,
    pub(super) base: Option<Baseline>,
    pub(super) head: Row,
}

impl Job for Tap {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if self.base.is_none() {
            self.base = Some(baseline(g));
            if let Some(k) = self.key {
                // An act is the world's: it takes the keys back from the free line and the
                // book, unless a list of offers or a talk is open and wants them.
                if k == Key::Act && !g.busy() {
                    g.say.line = false;
                    g.focus.give(Holder::World);
                }
                g.key(k, true);
            }
            return None;
        }
        self.stage += 1;
        if self.stage == self.hold {
            if let Some(k) = self.key {
                g.key(k, false);
            }
        }
        if self.stage > self.hold {
            let head = std::mem::replace(&mut self.head, Row::new("")).done();
            let mut out = vec![head];
            out.extend(self.base.as_ref().map(|b| report(g, b)).unwrap_or_default());
            return Some(out);
        }
        None
    }

    fn cancel(&mut self, g: &mut Game) {
        if let Some(k) = self.key {
            g.key(k, false);
        }
    }
}

/// Puts text into the free line, giving it the keys. With `send` it ends with Enter, and the
/// run key is held for Enter when it is a call (`Some(true)`), as Shift+Enter is.
/// A line that starts with `/` must parse as the typed line does, and its addressee must be near.
pub(super) fn check_line(g: &Game, text: &str) -> Result<(), String> {
    if !text.starts_with('/') || say::slash::deed(text).is_some() {
        return Ok(());
    }
    match say::slash::parse(text) {
        Err(say::slash::Bad::Unknown(c)) => Err(format!("unknown command {c}; use /w, /c, /s, /to, /trade, /give or /listen")),
        Err(say::slash::Bad::Empty) => Err("the command needs words (and a name for /w and /to)".to_string()),
        Ok(p) => match &p.to {
            Some(name) if say::slash::resolve(g, name).is_none() => Err("Nobody near answers to that.".to_string()),
            _ => Ok(()),
        },
    }
}

pub(super) fn type_into(g: &mut Game, text: &str, send: Option<bool>) -> Result<(), String> {
    if !g.say.on {
        return Err("there is no free line; start with --living on".to_string());
    }
    if composer::talking(g) || g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    g.say.line = true;
    g.focus.give(Holder::Composer);
    for c in text.chars() {
        g.typed(c);
    }
    if let Some(call) = send {
        g.set_running(call);
        g.typed('\r');
        g.set_running(false);
    }
    Ok(())
}
