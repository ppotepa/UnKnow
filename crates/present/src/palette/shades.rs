//! Shade maps: for every index of a frame, the colour of the frame that stands for it at a darker or a
//! warmer level. A level keeps the hue of its colour: a chromatic colour takes colours within 20 degrees of its
//! hue (a warm one may move up to 15 degrees more towards red-orange), and an achromatic one takes achromatic
//! colours only. Built once for a frame's palette, in whole numbers only, and kept by its key.

use super::{base, emissive, DIRT, FIELD, GRASS, GRASS_ALT, LIT_DIRT, LIT_FIELD, LIT_GRASS, LIT_PATH, PATH};
use platform::Rgb;

/// The darker levels: 0 is the palette itself, 7 the darkest (about an eighth of the brightness).
pub const DARK_LEVELS: u8 = 8;
/// The warmer levels: 0 is the palette itself, 7 the warmest light of a lamp.
pub const WARM_LEVELS: u8 = 8;
/// The warm level from which a ground may take its own lamp-lit colour: near the post of a lamp only.
const LAMP_LEVEL: i32 = 4;
/// A colour is chromatic from this saturation (its largest channel minus its smallest), and achromatic below.
const CHROMATIC: i32 = 24;
/// The saturation an achromatic colour's candidates may have, below this.
const ACHROMATIC_MAX: i32 = 32;
/// The most hue, in degrees, a candidate may differ from a chromatic source by.
const HUE_TOL: i32 = 20;
/// The further degrees a warm candidate may move towards red-orange, which is `RED_ORANGE` degrees.
const WARM_SHIFT: i32 = 15;
const RED_ORANGE: i32 = 30;

/// The weights of the colour distance, red, green and blue.
const WEIGHT: [i32; 3] = [3, 4, 2];

/// The maps of one frame's palette: the darker and the warmer index of every index at every level.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shades {
    dark: [[u8; 256]; 8],
    warm: [[u8; 256]; 8],
    key: u64,
}

/// Whether an index keeps itself at every level: the spares (120 to 127) and their shadow copies. The
/// interface (0 to 4) darkens and warms like any colour; it is only not a candidate.
fn fixed(i: u8) -> bool {
    base(i) >= 120
}

/// The weighted squared distance between two colours.
fn distance(a: Rgb, b: Rgb) -> i32 {
    let d = [a.r as i32 - b.r as i32, a.g as i32 - b.g as i32, a.b as i32 - b.b as i32];
    (0..3).map(|k| WEIGHT[k] * d[k] * d[k]).sum()
}

/// The colours that a map may pick: indexes 5 to 119 and their shadow copies, 133 to 247, with their colours.
/// The lamp-lit grounds (27 to 31, WINDOW_LIT and LIT_*) and the fire (116 to 118) are left out: they are
/// yellow, and a map would paint the ground yellow with them.
fn pool(colors: &[Rgb; 256]) -> Vec<(u8, Rgb)> {
    (5..=119usize).chain(133..=247).filter(|&i| !matches!(base(i as u8), 27..=31 | 116..=118)).map(|i| (i as u8, colors[i])).collect()
}

/// The saturation of a colour: its largest channel minus its smallest.
fn sat(c: Rgb) -> i32 {
    let (r, g, b) = (c.r as i32, c.g as i32, c.b as i32);
    r.max(g).max(b) - r.min(g).min(b)
}

/// The hue of a colour in whole degrees, 0 to 359 (0 for a grey).
fn hue(c: Rgb) -> i32 {
    let (r, g, b) = (c.r as i32, c.g as i32, c.b as i32);
    let d = sat(c);
    if d == 0 {
        return 0;
    }
    let h = if r.max(g).max(b) == r {
        60 * (g - b) / d
    } else if r.max(g).max(b) == g {
        120 + 60 * (b - r) / d
    } else {
        240 + 60 * (r - g) / d
    };
    h.rem_euclid(360)
}

/// The distance between two hues, in degrees, 0 to 180.
fn hue_gap(a: i32, b: i32) -> i32 {
    let d = (a - b).rem_euclid(360);
    d.min(360 - d)
}

/// Whether candidate `c` may stand for the source `own` at a level whose target has saturation `target_sat`.
/// An achromatic source takes achromatic candidates only. A chromatic one takes candidates within `HUE_TOL`
/// degrees of its hue, and for warm light up to `WARM_SHIFT` degrees more when that moves the hue towards
/// red-orange; and never a candidate of more than 1.5 times the target's saturation.
fn allowed(own: Rgb, c: Rgb, target_sat: i32, warm: bool) -> bool {
    if sat(own) < CHROMATIC {
        return sat(c) < ACHROMATIC_MAX;
    }
    let (h, h0) = (hue(c), hue(own));
    let g = hue_gap(h, h0);
    let red_orange = warm && g <= HUE_TOL + WARM_SHIFT && hue_gap(h, RED_ORANGE) < hue_gap(h0, RED_ORANGE);
    (g <= HUE_TOL || red_orange) && sat(c) * 2 <= 3 * target_sat
}

/// The lamp-lit ground of a ground index (LIT_GRASS for GRASS and GRASS_ALT, and so on), or none. Only
/// that ground may warm to its own lit colour; no other colour does.
fn lit_ground(i: u8) -> Option<u8> {
    match base(i) {
        GRASS | GRASS_ALT => Some(LIT_GRASS),
        DIRT => Some(LIT_DIRT),
        PATH => Some(LIT_PATH),
        FIELD => Some(LIT_FIELD),
        _ => None,
    }
}

/// The luma of a colour, as the palette measures it.
fn luma(c: Rgb) -> i32 {
    (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
}

/// A colour scaled to `left` eighths of its brightness.
fn darker(c: Rgb, left: i32) -> Rgb {
    let s = |v: u8| (v as i32 * left / 8) as u8;
    Rgb { r: s(c.r), g: s(c.g), b: s(c.b) }
}

/// The dark index of colour `i` at `level`, after `prev`, its index at the level before. Among the candidates
/// allowed for the colour and no brighter than `prev`, the one whose luma is nearest the darkened target's
/// (then nearest in colour, then the lower index). Without one, the shadow copy of `i` when it is allowed and
/// darker than `prev`; otherwise `prev`: a flat run is kept rather than a wrong hue.
fn dark_step(colors: &[Rgb; 256], pool: &[(u8, Rgb)], i: u8, prev: u8, level: i32) -> u8 {
    let own = colors[i as usize];
    let target = darker(own, 8 - level);
    let (tl, prev_l) = (luma(target), luma(colors[prev as usize]));
    let mut best: Option<(i32, i32, u8)> = None;
    for &(j, c) in pool {
        if luma(c) > prev_l || !allowed(own, c, sat(target), false) {
            continue;
        }
        let key = ((luma(c) - tl).abs(), distance(target, c), j);
        if best.map_or(true, |b| key < b) {
            best = Some(key);
        }
    }
    if let Some((_, _, j)) = best {
        return j;
    }
    let copy = i | 128;
    let shadow = colors[copy as usize];
    if i < 128 && luma(shadow) < prev_l && allowed(own, shadow, sat(target), false) {
        copy
    } else {
        prev
    }
}

/// The most luma a colour warmed by `level` may have: its own times `1 + level / 14` (1.5 at the warmest),
/// never above 200 unless it was brighter already.
fn warm_cap(c: Rgb, level: i32) -> i32 {
    let own = luma(c);
    (own * (14 + level) / 14).min(200.max(own))
}

/// The luma a colour warmed by `level` aims at: its own luma at level 0, climbing in whole steps to its
/// warm cap at level 7, so that the levels run through the candidates of the palette.
fn aim_luma(c: Rgb, level: i32) -> i32 {
    let own = luma(c);
    let top = warm_cap(c, 7);
    if top > own { own + (top - own) * level / 7 } else { own }
}

/// A colour warmed by `level` and moved to the luma `aim`: tinted by red 4 per cent a level, green 2.5 and
/// blue down 1, then scaled to that luma. Integers only.
fn warmer(c: Rgb, level: i32, aim: i32) -> Rgb {
    let tint = |v: u8, num: i32, den: i32| (v as i32 * num / den).min(255);
    let (r, g, b) = (tint(c.r, 100 + 4 * level, 100), tint(c.g, 1000 + 25 * level, 1000), tint(c.b, 100 - level, 100));
    let now = luma(Rgb { r: r as u8, g: g as u8, b: b as u8 });
    if now <= 0 {
        return Rgb { r: r as u8, g: g as u8, b: b as u8 };
    }
    let s = |v: i32| (v * aim / now).clamp(0, 255) as u8;
    Rgb { r: s(r), g: s(g), b: s(b) }
}

/// The warm index of colour `i` at `level`, after `prev`, its index at the level before. The candidates are
/// those of the pool and, from `LAMP_LEVEL`, the lit ground of a ground (up to 1.5 times its luma). A candidate
/// must be allowed for the colour (warm rules), no darker than `prev` and no brighter than the warm cap. Of
/// them the one whose luma is nearest the aim wins (then nearest in colour, then the lower index); the same
/// colour as `prev` only when no other fits; `prev` when none fits.
fn warm_step(colors: &[Rgb; 256], pool: &[(u8, Rgb)], i: u8, prev: u8, level: i32) -> u8 {
    let own = colors[i as usize];
    let lo = luma(own);
    let aim = aim_luma(own, level);
    let target = warmer(own, level, aim);
    let (cap, prev_l) = (warm_cap(own, level), luma(colors[prev as usize]));
    let lit = lit_ground(i).map(|l| l | (i & 128)).filter(|_| level >= LAMP_LEVEL);
    let fits = |j: u8, c: Rgb| -> bool {
        let l = luma(c);
        let max = if Some(j) == lit { lo * 3 / 2 } else { cap };
        l >= prev_l && l <= max && allowed(own, c, sat(target), true)
    };
    let pick = |skip: Option<u8>| -> Option<u8> {
        let mut best: Option<(i32, i32, u8)> = None;
        for (j, c) in pool.iter().copied().chain(lit.map(|l| (l, colors[l as usize]))) {
            if skip == Some(j) || !fits(j, c) {
                continue;
            }
            let key = ((luma(c) - aim).abs(), distance(target, c), j);
            if best.map_or(true, |b| key < b) {
                best = Some(key);
            }
        }
        best.map(|(_, _, j)| j)
    };
    pick(Some(prev)).or_else(|| pick(None)).unwrap_or(prev)
}

/// The FNV-1a hash of the 768 bytes of a frame's colours.
fn fnv(colors: &[Rgb; 256]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for c in colors {
        for b in [c.r, c.g, c.b] {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

impl Shades {
    /// The maps of a frame's 256 colours (the palette after `apply`). Each level is no darker (warm) or no
    /// brighter (dark) than the level before it, and keeps the hue of its colour.
    pub fn of(colors: &[Rgb; 256]) -> Shades {
        let pool = pool(colors);
        let mut dark = [[0u8; 256]; 8];
        let mut warm = [[0u8; 256]; 8];
        for i in 0..256usize {
            let ii = i as u8;
            let (mut prev_d, mut prev_w) = (ii, ii);
            for level in 0..8usize {
                // The emissive colours keep their light down to level 4.
                let keep_dark = level == 0 || fixed(ii) || (level < 5 && emissive(base(ii)));
                prev_d = if keep_dark { ii } else { dark_step(colors, &pool, ii, prev_d, level as i32) };
                dark[level][i] = prev_d;
                prev_w = if level == 0 || fixed(ii) { ii } else { warm_step(colors, &pool, ii, prev_w, level as i32) };
                warm[level][i] = prev_w;
            }
        }
        Shades { dark, warm, key: fnv(colors) }
    }

    /// The index to draw index `i` with at a darker `level` (0 to 7).
    pub fn dark(&self, i: u8, level: u8) -> u8 {
        self.dark[level.min(DARK_LEVELS - 1) as usize][i as usize]
    }

    /// The index to draw index `i` with at a warmer `level` (0 to 7).
    pub fn warm(&self, i: u8, level: u8) -> u8 {
        self.warm[level.min(WARM_LEVELS - 1) as usize][i as usize]
    }

    /// The hash of the palette the maps were made from, for caches.
    pub fn key(&self) -> u64 {
        self.key
    }
}

#[cfg(test)]
mod hue_tests {
    use super::super::{full_colours, light};
    use super::*;

    /// The largest channel minus the smallest, as a test measures it.
    fn sat_of(c: Rgb) -> i32 {
        sat(c)
    }

    /// The hue of a colour in whole degrees (0 for a grey), as the shade maps measure it.
    fn hue_of(c: Rgb) -> i32 {
        hue(c)
    }

    /// The distance between two hues in degrees.
    fn gap_of(a: i32, b: i32) -> i32 {
        hue_gap(a, b)
    }

    /// Every dark level of every colour (5 to 119 and their shadow copies) keeps its hue: within 20 degrees of
    /// the source, or, from an achromatic source, achromatic. On the night and the day palettes.
    #[test]
    fn dark_levels_never_change_hue() {
        for minute in [22 * 60, 12 * 60] {
            let full = full_colours(&light(minute));
            let shades = Shades::of(&full);
            for i in (5..120u8).chain(133..248) {
                let c = full[i as usize];
                for level in 1..DARK_LEVELS {
                    let d = full[shades.dark(i, level) as usize];
                    let ok = if sat_of(c) < 24 { sat_of(d) < 32 } else { gap_of(hue_of(d), hue_of(c)) <= 20 };
                    assert!(ok, "minute {minute}: index {i} at dark {level} is {d:?}, off the hue of {c:?}");
                }
            }
        }
    }

    /// Every warm level of every colour (5 to 119 and their shadow copies) keeps its hue, except that a chromatic
    /// colour may move up to 15 degrees more towards red-orange (30 degrees). On the night and the day palettes.
    #[test]
    fn warm_levels_never_change_hue_but_towards_red_orange() {
        for minute in [22 * 60, 12 * 60] {
            let full = full_colours(&light(minute));
            let shades = Shades::of(&full);
            for i in (5..120u8).chain(133..248) {
                let c = full[i as usize];
                for level in 1..WARM_LEVELS {
                    let w = full[shades.warm(i, level) as usize];
                    let ok = if sat_of(c) < 24 {
                        sat_of(w) < 32
                    } else {
                        let g = gap_of(hue_of(w), hue_of(c));
                        g <= 20 || (g <= 35 && gap_of(hue_of(w), 30) < gap_of(hue_of(c), 30))
                    };
                    assert!(ok, "minute {minute}: index {i} at warm {level} is {w:?}, off the hue of {c:?}");
                }
            }
        }
    }
}
