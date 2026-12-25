//! The dark between two pictures: a black frame, and at a door the doorway with its leaf coming open, while the next
//! picture is made. It is painted straight into the picture of the world.

use setting::Passage;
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

/// Paints the dark into a picture `w` points wide, `lasted` after it began; `through` is what was passed.
pub(super) fn paint(rgb: &mut [u32], w: usize, through: Option<Passage>, lasted: Duration) {
    rgb.fill(NIGHT);
    if w == 0 || !matches!(through, Some(Passage::Door { .. })) {
        return;
    }
    let (w, h) = (w as i32, (rgb.len() / w) as i32);
    let tall = h * 6 / 10;
    let wide = tall * 6 / 10;
    let (left, top) = ((w - wide) / 2, (h - tall) / 2);
    let post = (wide / 14).max(2);
    // The leaf turns away on its left hinge: what is seen of it narrows, and its far edge is lower at the top.
    let open = (lasted.as_millis().min(OPENS) * 256 / OPENS) as i32;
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
