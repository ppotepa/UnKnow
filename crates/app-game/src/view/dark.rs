//! The dark between two pictures: a black frame, and at a door the doorway with its leaf coming open, while the next
//! picture is made. It is painted straight into the picture of the world, and only when it differs from the last one.

use kernel::PlaceId;
use setting::{Passage, Setting};
use std::cell::Cell;
use std::time::Duration;

const NIGHT: u32 = 0x0008_070A;
const FRAME: u32 = 0x002B_2420;
const PLANK: u32 = 0x0062_4527;
const JOINT: u32 = 0x003A_2816;
const IRON: u32 = 0x0024_2224;
/// Milliseconds the leaf takes to come open.
const OPENS: u128 = 250;

/// Between two colours, `k` of 256.
fn mix(a: u32, b: u32, k: u32) -> u32 {
    let one = |s: u32| (((a >> s & 255) * (256 - k) + (b >> s & 255) * k) >> 8) << s;
    one(16) | one(8) | one(0)
}

/// What a dark in a picture was made of: where the picture lies, its length and width, whether a door was passed and how
/// far its leaf stands open.
type Key = (usize, usize, usize, bool, i32);

thread_local! {
    /// The dark last painted by this thread, while its picture holds it.
    static DRAWN: Cell<Option<Key>> = const { Cell::new(None) };
}

/// Something else is painted into the picture: the next dark is drawn anew.
pub(super) fn forget() {
    DRAWN.set(None);
}

/// The door the player comes to or has passed, for the dark between its two pictures.
#[derive(Default)]
pub(super) struct Doorway {
    /// The building and the number of its front door among the openings of the ground floor.
    door: Option<(PlaceId, usize)>,
}

impl Doorway {
    /// Told in every frame which front door is near, so that its pictures can be made before it is passed.
    pub(super) fn near(&mut self, _setting: &Setting, door: Option<(PlaceId, usize)>) {
        if door.is_some() {
            self.door = door;
        }
    }

    /// Paints the dark into a picture `w` points wide, `lasted` after it began; `through` is what was passed.
    pub(super) fn paint(&mut self, rgb: &mut [u32], w: usize, _setting: &Setting, through: Option<Passage>, lasted: Duration) {
        paint(rgb, w, through, lasted);
    }
}

/// Paints the dark into a picture `w` points wide, `lasted` after it began; `through` is what was passed. A picture that
/// holds this very dark already is left as it is.
fn paint(rgb: &mut [u32], w: usize, through: Option<Passage>, lasted: Duration) {
    let door = matches!(through, Some(Passage::Door { .. }));
    let open = if door { (lasted.as_millis().min(OPENS) * 256 / OPENS) as i32 } else { 0 };
    let key = (rgb.as_ptr() as usize, rgb.len(), w, door, open);
    // A new picture may take the room of an old one: its corner is not the night's yet.
    if DRAWN.get() == Some(key) && rgb.first() == Some(&NIGHT) {
        return;
    }
    draw(rgb, w, door, open);
    DRAWN.set(Some(key));
}

/// The dark itself; `open` is the leaf's opening, of 256.
fn draw(rgb: &mut [u32], w: usize, door: bool, open: i32) {
    rgb.fill(NIGHT);
    if w == 0 || !door {
        return;
    }
    let (w, h) = (w as i32, (rgb.len() / w) as i32);
    let tall = h * 6 / 10;
    let wide = tall * 6 / 10;
    let (left, top) = ((w - wide) / 2, (h - tall) / 2);
    let post = (wide / 14).max(2);
    // The leaf turns away on its left hinge: what is seen of it narrows, and its far edge is lower at the top.
    let leaf = wide - 2 * post;
    let seen = leaf * (256 - open * 3 / 4) / 256;
    let slope = tall * open / 256 / 12;
    for y in 0..tall + post {
        for x in 0..wide {
            let (dx, dy) = (x - post, y - post);
            let colour = if dx < 0 || dx >= leaf || dy < 0 {
                FRAME
            } else if y >= tall {
                continue;
            } else {
                let glow = mix(0x001C_130D, 0x004A_2F18, (dy * 256 / tall) as u32);
                let cut = if seen > 0 { slope * dx / seen } else { 0 };
                if dx < seen && dy >= cut && dy < tall - post - cut {
                    // the place on the leaf as if it were shut: five planks, two bands of iron, a ring
                    let (u, v) = (dx * 100 / seen, (dy - cut) * 100 / (tall - post - 2 * cut).max(1));
                    let shade = (open * 90 / 256) as u32;
                    let face = if (12..16).contains(&v) || (82..86).contains(&v) || ((84..90).contains(&u) && (48..53).contains(&v)) {
                        IRON
                    } else if u % 20 < 2 {
                        JOINT
                    } else {
                        PLANK
                    };
                    mix(face, NIGHT, shade)
                } else {
                    glow
                }
            };
            if let Some(p) = rgb.get_mut(((top + y) * w + left + x) as usize) {
                *p = colour;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_kept_is_the_dark_drawn() {
        let (w, h) = (96, 64);
        let mut kept = vec![0u32; w * h];
        for (door, ms) in [(false, 0), (false, 40), (true, 0), (true, 100), (true, 100), (true, 250), (true, 400), (false, 400)] {
            let open = if door { (ms.min(OPENS as u64) * 256 / OPENS as u64) as i32 } else { 0 };
            let through = door.then_some(Passage::Door { place: kernel::PlaceId(0), into: true });
            paint(&mut kept, w, through, Duration::from_millis(ms));
            let mut drawn = vec![0u32; w * h];
            draw(&mut drawn, w, door, open);
            assert!(kept == drawn, "door {door}, {ms} ms");
        }
    }

    #[test]
    fn the_same_dark_is_not_painted_twice() {
        let mut rgb = vec![0u32; 64];
        paint(&mut rgb, 8, None, Duration::ZERO);
        rgb[9] = 1;
        paint(&mut rgb, 8, None, Duration::from_millis(40));
        assert_eq!(rgb[9], 1, "left as it is");
        forget();
        paint(&mut rgb, 8, None, Duration::from_millis(80));
        assert_eq!(rgb[9], NIGHT, "drawn anew after something else was painted");
    }
}
