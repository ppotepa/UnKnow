//! The dark between two pictures: a black frame, and at a front door the picture of that house's own leaf and frame,
//! coming open, while the next picture is made. It is painted straight into the picture of the world, and only when it
//! differs from the last one. The nine steps of a door are drawn ahead on a thread of their own, since one takes tens of
//! milliseconds; who needs a step before it is there waits for it, so a run by turns is the same on every machine.

use kernel::PlaceId;
use setting::{Door, Passage, Setting};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

const NIGHT: u32 = 0x0008_070A;
/// The warm light behind the leaf, at the top and at the foot of the picture of the door.
const GLOW: [u32; 2] = [0x001C_130D, 0x004A_2F18];
/// Milliseconds the leaf takes to come open.
const OPENS: u128 = 250;
/// The pictures of a door: shut, and eight steps to open.
const STEPS: usize = 9;
/// A window lower than this shows every second point of the picture.
const LOW: usize = 440;

/// Between two colours, `k` of 256.
fn mix(a: u32, b: u32, k: u32) -> u32 {
    let one = |s: u32| (((a >> s & 255) * (256 - k) + (b >> s & 255) * k) >> 8) << s;
    one(16) | one(8) | one(0)
}

/// What a dark in a picture was made of: where the picture lies, its length and width, whose door was passed and how
/// far its leaf stands open.
type Key = (usize, usize, usize, Option<(PlaceId, usize)>, usize);

thread_local! {
    /// The dark last painted by this thread, while its picture holds it.
    static DRAWN: Cell<Option<Key>> = const { Cell::new(None) };
}

/// Something else is painted into the picture: the next dark is drawn anew.
pub(super) fn forget() {
    DRAWN.set(None);
}

/// One step of a door: the colour of each point as `0x00RRGGBB` and its opacity.
struct Step {
    rgb: Vec<u32>,
    opacity: Vec<u8>,
}

impl Step {
    fn of(rgba: &[u8]) -> Step {
        let points = rgba.as_chunks::<4>().0;
        let rgb = points.iter().map(|p| u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
        Step { rgb, opacity: points.iter().map(|p| p[3]).collect() }
    }
}

/// What the thread of a door and who paints it both see.
#[derive(Default)]
struct Shared {
    /// The steps drawn so far, and whether the thread has ended.
    steps: Mutex<([Option<Arc<Step>>; STEPS], bool)>,
    drawn: Condvar,
    /// The step asked for last: it is drawn next.
    wanted: AtomicUsize,
    stop: AtomicBool,
}

impl Shared {
    /// The step `n`, waiting until it is drawn; none when the thread ended without it.
    fn step(&self, n: usize) -> Option<Arc<Step>> {
        self.wanted.store(n, Ordering::Relaxed);
        let steps = self.steps.lock().unwrap_or_else(PoisonError::into_inner);
        let steps = self.drawn.wait_while(steps, |(made, ended)| made[n].is_none() && !*ended).unwrap_or_else(PoisonError::into_inner);
        steps.0[n].clone()
    }
}

/// Says that the thread of a door has ended, however it ends, so that nobody waits for it for ever.
struct Ended(Arc<Shared>);

impl Drop for Ended {
    fn drop(&mut self) {
        self.0.steps.lock().unwrap_or_else(PoisonError::into_inner).1 = true;
        self.0.drawn.notify_all();
    }
}

/// Draws the steps of a door, the wanted one first, until all are there or it is told to stop.
fn draw_steps(mut door: Door, shared: Arc<Shared>) {
    let ended = Ended(shared);
    let shared = &ended.0;
    while !shared.stop.load(Ordering::Relaxed) {
        let next = {
            let steps = shared.steps.lock().unwrap_or_else(PoisonError::into_inner);
            let wanted = shared.wanted.load(Ordering::Relaxed);
            std::iter::once(wanted).chain(0..STEPS).find(|&n| steps.0[n].is_none())
        };
        let Some(n) = next else { return };
        let step = Arc::new(Step::of(door.picture(n as f64 / (STEPS - 1) as f64)));
        shared.steps.lock().unwrap_or_else(PoisonError::into_inner).0[n] = Some(step);
        shared.drawn.notify_all();
    }
}

/// The door the player comes to or has passed, for the dark between its two pictures.
#[derive(Default)]
pub(super) struct Doorway {
    /// The building and the number of its front door among the openings of the ground floor.
    door: Option<(PlaceId, usize)>,
    /// Its steps, and the thread that draws them.
    drawer: Option<(Arc<Shared>, JoinHandle<()>)>,
    /// Threads of doors left behind, told to stop and not yet joined.
    left: Vec<JoinHandle<()>>,
}

impl Doorway {
    /// Told in every frame which front door is near, so that its pictures can be made before it is passed.
    pub(super) fn near(&mut self, setting: &Setting, door: Option<(PlaceId, usize)>) {
        if door.is_none() || door == self.door {
            return;
        }
        self.door = door;
        self.leave();
        let Some(made) = door.and_then(|(place, opening)| setting.door_of(place, opening)) else { return };
        let shared = Arc::new(Shared::default());
        let theirs = shared.clone();
        // with no thread to be had the dark stays black
        let thread = std::thread::Builder::new().name("door".into()).spawn(move || draw_steps(made, theirs));
        self.drawer = thread.ok().map(|t| (shared, t));
    }

    /// Stops the thread of the door at hand, and joins those that have ended.
    fn leave(&mut self) {
        if let Some((shared, thread)) = self.drawer.take() {
            shared.stop.store(true, Ordering::Relaxed);
            self.left.push(thread);
        }
        let (ended, busy): (Vec<_>, Vec<_>) = self.left.drain(..).partition(JoinHandle::is_finished);
        self.left = busy;
        for thread in ended {
            let _ = thread.join();
        }
    }

    /// Paints the dark into a picture `w` points wide, `lasted` after it began; `through` is what was passed. A picture
    /// that holds this very dark already is left as it is.
    pub(super) fn paint(&mut self, rgb: &mut [u32], w: usize, _setting: &Setting, through: Option<Passage>, lasted: Duration) {
        let door = match through {
            Some(Passage::Door { place, .. }) => self.door.filter(|d| d.0 == place),
            _ => None,
        };
        let n = door.map_or(0, |_| (lasted.as_millis().min(OPENS) * (STEPS as u128 - 1) / OPENS) as usize);
        let key = (rgb.as_ptr() as usize, rgb.len(), w, door, n);
        // A new picture may take the room of an old one: its corner is not the night's yet.
        if DRAWN.get() == Some(key) && rgb.first() == Some(&NIGHT) {
            return;
        }
        rgb.fill(NIGHT);
        if let Some(step) = door.and(self.drawer.as_ref()).and_then(|(shared, _)| shared.step(n)) {
            lay(rgb, w, &step);
        }
        DRAWN.set(Some(key));
    }
}

impl Drop for Doorway {
    fn drop(&mut self) {
        self.leave();
        for thread in self.left.drain(..) {
            let _ = thread.join();
        }
    }
}

/// Lays a step in the middle of a picture `w` points wide, with the warm light between its posts.
fn lay(rgb: &mut [u32], w: usize, step: &Step) {
    if w == 0 {
        return;
    }
    let h = rgb.len() / w;
    let every = if h < LOW { 2 } else { 1 };
    let [sw, sh] = Door::SIZE;
    let (dw, dh) = (sw / every, sh / every);
    let (left, top) = ((w as i64 - dw as i64) / 2, (h as i64 - dh as i64) / 2);
    for y in 0..dh {
        let at = |x: usize| y * every * sw + x * every;
        let solid = |x: &usize| step.opacity[at(*x)] > 127;
        // the inside of the frame: what has something solid on both sides of it in its row
        let ends = (0..dw).find(solid).zip((0..dw).rev().find(solid));
        let glow = mix(GLOW[0], GLOW[1], (y * 256 / dh) as u32);
        for x in 0..dw {
            let (px, py) = (left + x as i64, top + y as i64);
            if px < 0 || py < 0 || px >= w as i64 || py >= h as i64 {
                continue;
            }
            let inside = ends.is_some_and(|(a, b)| x > a && x < b);
            let under = if inside { glow } else { NIGHT };
            let over = u32::from(step.opacity[at(x)]);
            rgb[py as usize * w + px as usize] = mix(under, step.rgb[at(x)], over * 256 / 255);
        }
    }
}

#[cfg(test)]
mod tests;
