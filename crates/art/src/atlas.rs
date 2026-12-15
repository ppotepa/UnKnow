//! Atlases: a set of assets packed into one picture by shelves, taken in key order. The same set of
//! keys gives the same picture and the same index whatever the order it is given in, because the keys
//! are sorted and de-duplicated before anything is placed. Also the picture and the text index that the
//! studio exports.

use crate::asset::Key;
use crate::cache::Cache;
use crate::{Cell, Category, CLEAR};
use present::palette::{self, Palette};
use std::fmt::Write as _;

/// Pixels left between two assets, across and down.
pub const GAP: i32 = 1;

/// A rectangle of pixels in an atlas: its top left corner and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// The packed picture and the rectangle of each asset, in key order.
pub struct Atlas {
    pub cell: Cell,
    pub index: Vec<(Key, Rect)>,
}

impl Atlas {
    /// The rectangle of a key in the atlas, when the key was packed.
    pub fn rect(&self, key: &Key) -> Option<Rect> {
        self.index.iter().find(|(k, _)| k == key).map(|(_, r)| *r)
    }
}

/// Packs the keys (sorted and without repeats) into shelves: each asset goes right of the last one on
/// its shelf, or starts a new shelf below when it would pass the atlas width. The width is the widest
/// asset or about the side of the total area, whichever is larger. Integer arithmetic only.
pub fn pack(cache: &mut Cache, keys: &[Key]) -> Result<Atlas, String> {
    let mut keys = keys.to_vec();
    keys.sort();
    keys.dedup();
    let mut cells = Vec::with_capacity(keys.len());
    for key in &keys {
        cells.push(cache.get(key)?.clone());
    }
    let widest = cells.iter().map(|c| c.w).max().unwrap_or(1);
    let area: i64 = cells.iter().map(|c| i64::from((c.w + GAP) * (c.h + GAP))).sum();
    let width = widest.max(isqrt(area) as i32 + 1);
    let (mut x, mut y, mut shelf) = (0, 0, 0);
    let mut rects = Vec::with_capacity(cells.len());
    for c in &cells {
        if x > 0 && x + c.w > width {
            y += shelf + GAP;
            x = 0;
            shelf = 0;
        }
        rects.push(Rect { x, y, w: c.w, h: c.h });
        x += c.w + GAP;
        shelf = shelf.max(c.h);
    }
    let mut cell = Cell::new(width, y + shelf);
    for (c, r) in cells.iter().zip(&rects) {
        cell.blit(c, r.x, r.y);
    }
    let index = keys.into_iter().zip(rects).collect();
    Ok(Atlas { cell, index })
}

/// The integer square root, rounded down.
fn isqrt(n: i64) -> i64 {
    let mut r = 0;
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r
}

/// The palette, background and ink of a category's usual picture, as the category sheets draw it.
pub fn look(cat: Category) -> (usize, u8, u8) {
    match cat {
        Category::Lighting => (3, palette::GRASS, palette::PAPER),
        Category::Interface => (0, palette::SHADE, palette::INK),
        _ => (0, palette::GRASS, palette::INK),
    }
}

/// A cell as RGB pixels, rows from the top, in a palette: its see-through pixels are the background
/// colour, and every pixel is scaled to `scale` by `scale` output pixels.
pub fn picture(cell: &Cell, pal: &Palette, background: u8, scale: usize) -> (u32, u32, Vec<u8>) {
    let (w, h) = (cell.w as usize * scale, cell.h as usize * scale);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let idx = cell.px[(y / scale) * cell.w as usize + x / scale];
            let c = pal.colors[usize::from(if idx == CLEAR { background } else { idx })];
            rgb.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    (w as u32, h as u32, rgb)
}

/// The text index: a header line with the count and the size, then one line per asset:
/// its key, an arrow, and its rectangle as `x= y= w= h=`.
pub fn index_text(atlas: &Atlas, title: &str) -> String {
    let mut s = format!("{title}: {} assets, {} x {} pixels\n", atlas.index.len(), atlas.cell.w, atlas.cell.h);
    for (key, r) in &atlas.index {
        let _ = writeln!(s, "{key} -> x={} y={} w={} h={}", r.x, r.y, r.w, r.h);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::keys_of;
    use crate::png;
    use present::palette::PALETTES;

    const SEEDS: [u64; 2] = [1, 2];
    const LODS: [i32; 2] = [16, 32];

    /// The exported bytes of an atlas: its picture as PNG and its text index.
    fn exported(atlas: &Atlas, cat: Category) -> (Vec<u8>, String) {
        let (usual, background, _) = look(cat);
        let (w, h, rgb) = picture(&atlas.cell, &PALETTES[usual], background, 1);
        (png::encode_rgb(w, h, &rgb), index_text(atlas, cat.name()))
    }

    #[test]
    fn the_atlas_is_deterministic() {
        let mut keys = keys_of(Category::Characters, &SEEDS, &LODS);
        keys.extend(keys_of(Category::Items, &SEEDS, &LODS));
        let mut cache = Cache::new();
        let forward = pack(&mut cache, &keys).unwrap();
        let mut reversed = keys.clone();
        reversed.reverse();
        let mut rotated = keys.clone();
        rotated.rotate_left(7);
        let mut doubled = keys.clone();
        doubled.extend(keys.iter().cloned());
        let (a, b, c) = (pack(&mut cache, &reversed).unwrap(), pack(&mut cache, &rotated).unwrap(), pack(&mut cache, &doubled).unwrap());
        assert_eq!(forward.cell, a.cell, "the picture depends on the order of the keys");
        assert_eq!(forward.index, a.index, "the index depends on the order of the keys");
        assert_eq!(forward.cell, b.cell);
        assert_eq!(forward.cell, c.cell, "a repeated key changed the picture");
        let (png_a, text_a) = exported(&forward, Category::Characters);
        let (png_b, text_b) = exported(&a, Category::Characters);
        assert_eq!(png_a, png_b, "the exported bytes depend on the order of the keys");
        assert_eq!(text_a, text_b);
        assert_eq!(text_a, exported(&b, Category::Characters).1);
    }

    #[test]
    fn no_rectangles_overlap() {
        for cat in crate::CATEGORIES {
            let keys = keys_of(cat, &SEEDS, &LODS);
            let atlas = pack(&mut Cache::new(), &keys).unwrap();
            assert_eq!(atlas.index.len(), keys.len(), "{} lost a key", cat.name());
            let rects: Vec<Rect> = atlas.index.iter().map(|(_, r)| *r).collect();
            for (i, a) in rects.iter().enumerate() {
                assert!(a.x >= 0 && a.y >= 0 && a.x + a.w <= atlas.cell.w && a.y + a.h <= atlas.cell.h, "{} {a:?} is outside", cat.name());
                for b in &rects[i + 1..] {
                    let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                    assert!(apart, "{} {a:?} overlaps {b:?}", cat.name());
                }
            }
        }
    }

    #[test]
    fn each_asset_is_copied_whole_at_its_rectangle() {
        let keys = keys_of(Category::Creatures, &SEEDS, &LODS);
        let mut cache = Cache::new();
        let atlas = pack(&mut cache, &keys).unwrap();
        for key in &keys {
            let r = atlas.rect(key).expect("every key has a rectangle");
            let cell = cache.get(key).unwrap();
            assert_eq!((r.w, r.h), (cell.w, cell.h), "{key} has the wrong size");
            for y in 0..cell.h {
                for x in 0..cell.w {
                    assert_eq!(atlas.cell.get(r.x + x, r.y + y), cell.get(x, y), "{key} differs at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn an_empty_set_packs_to_a_pixel() {
        let atlas = pack(&mut Cache::new(), &[]).unwrap();
        assert!(atlas.index.is_empty());
        assert_eq!((atlas.cell.w, atlas.cell.h), (1, 1));
    }
}
