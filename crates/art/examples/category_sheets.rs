//! Writes one sheet per category as a PNG, `<folder>/<category>.png`. Each kind of the category is
//! a row: six seeds at the native size 32, the same six seeds at 16 (the two levels of detail), and
//! for the kinds with frames, their frames in a row at seed 1. Usage: category_sheets <folder>
//! (default `.`). The sheets are drawn in the day palette, lighting in the night one, and scaled
//! twice.

use art::scene::put;
use art::{draw, Category, Leaf, CATEGORIES};
use platform::Frame;
use present::palette::{self, Palette};
use present::Canvas;

/// Seeds drawn in each row.
const SEEDS: u64 = 6;
/// Native size of the large and the small level of detail.
const BIG: i32 = 32;
const SMALL: i32 = 16;
/// Width of the label column, and the slot of one drawing in the large and the small row.
const LABEL: i32 = 150;
const SLOT: i32 = 72;
/// Height of the top line and of the gap under each kind.
const TOP: i32 = 14;
const GAP: i32 = 10;
/// Output pixels per frame pixel.
const SCALE: usize = 2;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    std::fs::create_dir_all(&dir).expect("create the folder");
    for cat in CATEGORIES {
        let (w, h, rgb) = sheet(cat);
        let path = format!("{dir}/{}.png", cat.name());
        std::fs::write(&path, art::png::encode_rgb(w as u32, h as u32, &rgb)).expect("write the sheet");
        println!("wrote {path}");
    }
}

/// The palette, the background and the ink of a category's sheet.
fn look(cat: Category) -> (&'static Palette, u8, u8) {
    match cat {
        Category::Lighting => (&palette::PALETTES[3], palette::GRASS, palette::PAPER),
        Category::Interface => (&palette::PALETTES[0], palette::SHADE, palette::INK),
        _ => (&palette::PALETTES[0], palette::GRASS, palette::INK),
    }
}

/// The height of one kind's rows: the large row, the small row, and the frames when it has them.
fn kind_height(leaf: Leaf) -> i32 {
    SLOT + SLOT * 2 / 3 + if leaf.frames() > 1 { SLOT } else { 0 } + GAP
}

/// The sheet as RGB pixels: its width, height and the bytes, before scaling.
fn sheet(cat: Category) -> (usize, usize, Vec<u8>) {
    let leaves = cat.leaves();
    let (pal, background, ink) = look(cat);
    let width = LABEL + SEEDS as i32 * SLOT + 8;
    let height = TOP + leaves.iter().map(|&l| kind_height(l)).sum::<i32>() + 4;
    let mut frame = Frame::new(width as usize, height as usize);
    palette::apply(pal, &mut frame);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(background);
        c.text(4, 3, &format!("{} ({})", cat.name(), pal.name), ink, 1);
        let mut y = TOP;
        for leaf in leaves {
            c.text(4, y + 20, &short(leaf), ink, 1);
            for s in 1..=SEEDS as i32 {
                let x = LABEL + (s - 1) * SLOT;
                put(&mut c, &draw(leaf, s as u64, BIG), x, y);
                put(&mut c, &draw(leaf, s as u64, SMALL), x, y + SLOT + 4);
            }
            if leaf.frames() > 1 {
                for step in 0..leaf.frames() {
                    let stepped = with_step(leaf, step);
                    put(&mut c, &draw(stepped, 1, BIG), LABEL + step as i32 * SLOT, y + SLOT + SLOT * 2 / 3 + 4);
                }
            }
            y += kind_height(leaf);
        }
    }
    let (w, h) = (frame.w * SCALE, frame.h * SCALE);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let c = frame.palette[frame.pixels[(y / SCALE) * frame.w + x / SCALE] as usize];
            rgb.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    (w, h, rgb)
}

/// The leaf at another frame of its loop.
fn with_step(leaf: Leaf, step: u8) -> Leaf {
    match leaf {
        Leaf::Figure(f, _) => Leaf::Figure(f, step),
        Leaf::Beast(k, _) => Leaf::Beast(k, step),
        Leaf::Effect(k, _) => Leaf::Effect(k, step),
        Leaf::Light(k, _) => Leaf::Light(k, step),
        Leaf::Particle(k, _) => Leaf::Particle(k, step),
        other => other,
    }
}

/// A label for a kind: its name, cut to what the label column shows.
fn short(leaf: Leaf) -> String {
    let full = format!("{leaf:?}");
    full.chars().take(18).collect()
}
