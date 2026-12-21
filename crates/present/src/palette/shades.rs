//! Shade maps: for every index of a frame, the nearest colour of the frame to a darker or a warmer
//! target, by level. Built once for a frame's palette, in whole numbers only, and kept by its key.

use super::{base, emissive, DIRT, FIELD, GRASS, GRASS_ALT, LIT_DIRT, LIT_FIELD, LIT_GRASS, LIT_PATH, PATH};
use platform::Rgb;

/// The darker levels: 0 is the palette itself, 7 the darkest (about an eighth of the brightness).
pub const DARK_LEVELS: u8 = 8;
/// The warmer levels: 0 is the palette itself, 7 the warmest light of a lamp.
pub const WARM_LEVELS: u8 = 8;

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

/// The channel with the most of a colour; the red wins a tie, then the green.
fn dominant(c: Rgb) -> usize {
    let v = [c.r, c.g, c.b];
    let mut best = 0;
    for k in 1..3 {
        if v[k] > v[best] {
            best = k;
        }
    }
    best
}

/// The weighted squared distance between two colours.
fn distance(a: Rgb, b: Rgb) -> i32 {
    let d = [a.r as i32 - b.r as i32, a.g as i32 - b.g as i32, a.b as i32 - b.b as i32];
    (0..3).map(|k| WEIGHT[k] * d[k] * d[k]).sum()
}

/// The colours that a map may pick: indexes 5 to 119 and their shadow copies, 133 to 247, with their colours.
/// The lamp-lit grounds (27 to 31, WINDOW_LIT and LIT_*) and the fire (116 to 118) are left out: they are
/// yellow, and a warm map would turn the road yellow with them.
fn pool(colors: &[Rgb; 256]) -> Vec<(u8, Rgb)> {
    (5..=119usize).chain(133..=247).filter(|&i| !matches!(base(i as u8), 27..=31 | 116..=118)).map(|i| (i as u8, colors[i])).collect()
}

/// The index of the candidate nearest to `target` among the candidates with a luma in `min_luma..=max_luma`.
/// A candidate whose dominant channel is not the target's is 25% further away; a tie goes to the lower
/// index. None when no candidate is in that range.
fn nearest(target: Rgb, pool: &[(u8, Rgb)], min_luma: i32, max_luma: i32, warm: bool) -> Option<u8> {
    let dom = dominant(target);
    let mut best: Option<(i32, u8)> = None;
    for &(i, c) in pool {
        // A warm colour never turns to blue: the blue-dominant candidates are left out unless the target is blue.
        if !(min_luma..=max_luma).contains(&luma(c)) || (warm && dominant(c) == 2 && dom != 2) {
            continue;
        }
        let d = score(target, c, dom);
        if best.map_or(true, |b| (d, i) < b) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

/// How far a candidate is from a target: the distance, 25% more when its dominant channel is not the target's.
fn score(target: Rgb, c: Rgb, dom: usize) -> i32 {
    let d = distance(target, c);
    if dominant(c) != dom { d + d / 4 } else { d }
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

/// The warm index of colour `i` at `level`: the nearest candidate of the pool within its luma range, or its
/// own lit ground when that is nearer. The lit ground may be up to 1.5 times its luma and is kept to the same
/// floor (nine tenths) as the rest; its shadow copy maps to the lit ground's copy.
fn warm_index(colors: &[Rgb; 256], pool: &[(u8, Rgb)], i: u8, level: i32) -> u8 {
    let own = colors[i as usize];
    let target = warmer(own, level);
    let dom = dominant(target);
    let floor = luma(own) * 9 / 10;
    let picked = nearest(target, pool, floor, warm_cap(own, level), true);
    let lit = lit_ground(i).map(|l| l | (i & 128));
    match lit {
        Some(l) if (floor..=luma(own) * 3 / 2).contains(&luma(colors[l as usize]))
            && picked.map_or(true, |p| score(target, colors[l as usize], dom) < score(target, colors[p as usize], dom)) => l,
        _ => picked.unwrap_or(i),
    }
}

/// The most luma a colour warmed by `level` (1 to 7) may have: its own times `1 + level / 14` (1.5 at
/// the warmest), never above 200 unless it was brighter already.
fn warm_cap(c: Rgb, level: i32) -> i32 {
    let own = luma(c);
    (own * (14 + level) / 14).min(200.max(own))
}

/// A colour warmed by `level`: tinted by red 4 per cent a level, green 2.5 and blue down 1, then moved to
/// the luma `warm_cap` gives. Integers only; the hue turns towards yellow and red, not towards blue.
fn warmer(c: Rgb, level: i32) -> Rgb {
    let tint = |v: u8, num: i32, den: i32| (v as i32 * num / den).min(255);
    let (r, g, b) = (tint(c.r, 100 + 4 * level, 100), tint(c.g, 1000 + 25 * level, 1000), tint(c.b, 100 - level, 100));
    let now = luma(Rgb { r: r as u8, g: g as u8, b: b as u8 });
    if now <= 0 {
        return Rgb { r: r as u8, g: g as u8, b: b as u8 };
    }
    let want = warm_cap(c, level);
    let s = |v: i32| (v * want / now).clamp(0, 255) as u8;
    Rgb { r: s(r), g: s(g), b: s(b) }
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
    /// The maps of a frame's 256 colours (the palette after `apply`).
    pub fn of(colors: &[Rgb; 256]) -> Shades {
        let pool = pool(colors);
        let mut dark = [[0u8; 256]; 8];
        let mut warm = [[0u8; 256]; 8];
        for i in 0..256usize {
            let ii = i as u8;
            for level in 0..8usize {
                // The emissive colours keep their light down to level 4.
                let keep_dark = level == 0 || fixed(ii) || (level < 5 && emissive(base(ii)));
                let mut v = if keep_dark { ii } else { nearest(darker(colors[i], 8 - level as i32), &pool, 0, i32::MAX, false).unwrap_or(ii) };
                // A darker level never takes a brighter colour than the level before it.
                if level > 0 && luma(colors[v as usize]) > luma(colors[dark[level - 1][i] as usize]) {
                    v = dark[level - 1][i];
                }
                dark[level][i] = v;
                let keep_warm = level == 0 || fixed(ii);
                warm[level][i] = if keep_warm {
                    ii
                } else {
                    // A warm colour keeps at least nine tenths of its luma: the lamp light never darkens the ground.
                    warm_index(colors, &pool, ii, level as i32)
                };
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
