//! The type sheet: every role of the type scale, then every glyph the font draws, at one size and
//! at the title's size, on one picture. `cargo run -p pane --example type_sheet -- <file.png>`
//! (default `type-sheet.png`). Look at it for legibility, baselines and accents that are not clipped.

use pane::{Buffer, Font, Painter, Rect, Role};
use present::font::{self, LIFT};
use present::palette::{self as pal, PALETTES};

const W: i32 = 960;
const H: i32 = 900;
const MARGIN: i32 = 16;

/// Draws one line of text in a role and returns the y of the next line.
fn line(font: &Font, p: &mut Painter, y: i32, s: &str, role: Role) -> i32 {
    font.draw_as(p, MARGIN, y + LIFT as i32 * role.spec().scale, s, pal::INK, role);
    y + role.spec().line + 4
}

/// The glyphs of `chars` in a grid of `cols` cells, each `cw` wide, in rows of one role's line
/// height. Every glyph of a row shares one baseline. Returns the y after the grid.
fn grid(font: &Font, p: &mut Painter, mut y: i32, chars: &[char], role: Role, cols: usize, cw: i32) -> i32 {
    let sp = role.spec();
    let slot = (LIFT as i32 + 8) * sp.scale + 6;
    for (i, ch) in chars.iter().enumerate() {
        let (col, row) = ((i % cols) as i32, (i / cols) as i32);
        let x = MARGIN + col * cw;
        let top = y + row * slot;
        font.draw_as(p, x, top + LIFT as i32 * sp.scale, &ch.to_string(), pal::INK, role);
    }
    y + chars.len().div_ceil(cols) as i32 * slot + 8
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "type-sheet.png".to_string());
    let font = Font::proportional();
    let mut buf = Buffer::new(W, H);
    let mut p = Painter::new(&mut buf);
    p.fill(Rect::new(0, 0, W, H), pal::PAPER);

    // The roles: each one's numbers, then a sample in its own size.
    let mut y = line(&font, &mut p, 8, "Type scale: one definition per role (pane::Role::spec)", Role::Heading);
    for role in Role::ALL {
        let sp = role.spec();
        let label = format!("{}: scale {}, line {}, tracking {}, bold {}", sp.name, sp.scale, sp.line, sp.tracking, sp.bold);
        y = line(&font, &mut p, y, &label, Role::Body);
        y = line(&font, &mut p, y, "Aa Zażółć gęślą 123 “quoted” ‘x’ – … ß æ ø ł", role);
    }

    // Every glyph at the body size, by block.
    let ascii: Vec<char> = (' '..='~').collect();
    let extra: Vec<char> = font::extra_chars().collect();
    let (latin1, ext_a): (Vec<char>, Vec<char>) = extra.iter().partition(|&&c| (c as u32) < 0x100);
    let punct: Vec<char> = extra.iter().copied().filter(|&c| (c as u32) >= 0x2000).collect();
    y = line(&font, &mut p, y + 6, "Glyphs, body size: ASCII", Role::Heading);
    y = grid(&font, &mut p, y, &ascii, Role::Body, 40, 22);
    y = line(&font, &mut p, y, "Latin-1 letters and signs", Role::Heading);
    y = grid(&font, &mut p, y, &latin1, Role::Body, 40, 22);
    y = line(&font, &mut p, y, "Latin Extended-A letters", Role::Heading);
    y = grid(&font, &mut p, y, &ext_a, Role::Body, 40, 22);
    y = line(&font, &mut p, y, "Quotes, dashes, ellipsis", Role::Heading);
    y = grid(&font, &mut p, y, &punct, Role::Body, 40, 22);
    y = line(&font, &mut p, y, "Any other character draws the box (here: € 中 😀 •)", Role::Heading);
    let other: Vec<char> = "€中😀•".chars().chain(std::iter::once(font::BOX)).collect();
    y = grid(&font, &mut p, y, &other, Role::Body, 40, 22);

    // The same glyphs at the title's size.
    y = line(&font, &mut p, y + 6, "Glyphs, title size", Role::Heading);
    let all: Vec<char> = ascii.iter().chain(extra.iter()).copied().collect();
    let _ = grid(&font, &mut p, y, &all, Role::Title, 24, 26);

    // Written as RGB through the first palette.
    let colors = &PALETTES[0].colors;
    let rgb: Vec<u8> = buf
        .px
        .iter()
        .flat_map(|&i| {
            let c = colors[i as usize];
            [c.r, c.g, c.b]
        })
        .collect();
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&path, art::png::encode_rgb(W as u32, H as u32, &rgb)).expect("write the sheet");
    println!("wrote {path}: {} glyphs beyond ASCII, {} in the sheet", extra.len(), all.len());
}
