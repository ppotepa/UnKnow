//! Writes `sheet.bmp` (or the path given as the first argument): every tile, people and the interface.

use platform::Frame;
use present::sprite::{person, Face, Facing, Figure};
use present::tiles::{tile, ALL};
use present::{palette, ui, Canvas};

/// The sheet is laid out for a frame of this size.
const SCREEN_W: usize = 640;
const SCREEN_H: usize = 480;

fn figure(skin: u8, hair: u8, hair_style: u8, cloth: u8, build: u8) -> Figure {
    Figure { skin, hair, hair_style, cloth, build, facing: Facing::Down, face: Face::Neutral, stride: 0, dip: 0, blink: false }
}

fn bmp(frame: &Frame) -> Vec<u8> {
    let (w, h) = (SCREEN_W as u32, SCREEN_H as u32);
    let offset = 14 + 40 + 1024;
    let size = offset + w * h;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(w * h).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&256u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for c in frame.palette.iter() {
        out.extend_from_slice(&[c.b, c.g, c.r, 0]);
    }
    for row in (0..SCREEN_H).rev() {
        out.extend_from_slice(&frame.pixels[row * SCREEN_W..(row + 1) * SCREEN_W]);
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "sheet.bmp".to_string());
    let mut frame = Frame::new(SCREEN_W, SCREEN_H);
    palette::apply(&palette::PALETTES[0], &mut frame);
    let mut c = Canvas::new(&mut frame);
    c.clear(palette::VOID);
    c.fill(0, 0, SCREEN_W as i32, 372, palette::GRASS);

    // Every tile, three variants each: rows of 15 tiles, 36 pixels apart.
    for row in 0..3u32 {
        for (i, art) in ALL.iter().enumerate() {
            tile(&mut c, 8 + i as i32 * 36, 6 + row as i32 * 36, 32, *art, row, 0);
        }
    }

    // A small house: a roof of 5 by 2 tiles, then a wall row with a door.
    for ty in 0..2 {
        for tx in 0..5 {
            tile(&mut c, 8 + tx * 32, 120 + ty * 32, 32, present::tiles::TileArt::Roof, 1, 0);
        }
    }
    let walls = [
        present::tiles::TileArt::Wall,
        present::tiles::TileArt::Wall,
        present::tiles::TileArt::Door,
        present::tiles::TileArt::Wall,
        present::tiles::TileArt::Wall,
    ];
    for (tx, art) in walls.iter().enumerate() {
        tile(&mut c, 8 + tx as i32 * 32, 184, 32, *art, [0, 3, 0, 1, 0][tx], 0);
    }

    // Faces: five expressions, the walker's four facings, then looks.
    let faces = [Face::Content, Face::Neutral, Face::Worried, Face::Angry, Face::Wary];
    for (i, face) in faces.iter().enumerate() {
        let f = Figure { face: *face, ..figure(i as u8 % 4, (i as u8 * 3) % 8, 0, (i as u8 * 2) % 8, 1) };
        person(&mut c, 200 + i as i32 * 34, 250, 2, &f);
    }
    let facings = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];
    for (i, facing) in facings.iter().enumerate() {
        for (j, stride) in [0u32, 1, 2].iter().enumerate() {
            let f = Figure { facing: *facing, stride: *stride, face: Face::Content, ..figure(1, 2, 0, 5, 1) };
            person(&mut c, 200 + (i * 3 + j) as i32 * 28, 318, 2, &f);
        }
    }
    for style in 0..4u8 {
        for build in 0..3u8 {
            let f = figure(style % 4, style * 2, style, build * 2 + style, build);
            person(&mut c, 330 + (style as i32 * 3 + build as i32) * 26, 250, 2, &Figure { face: Face::Content, ..f });
        }
    }
    // Unit 1, for the smallest tile size.
    for (i, face) in faces.iter().enumerate() {
        person(&mut c, 30 + i as i32 * 18, 270, 1, &Figure { face: *face, ..figure(2, 1, 0, 4, 1) });
    }

    ui::bubble(&mut c, 330, 150, "I do not trust the miller any more, friend.");
    ui::panel(&mut c, 400, 100, 100, 40);
    ui::meter(&mut c, 410, 110, "fear", 40_000);
    ui::meter(&mut c, 410, 122, "calm", 9_000);
    ui::dialogue(&mut c, "Mara", "Come in out of the rain. The kettle is on, and the miller will not look in on us tonight.");

    std::fs::write(&path, bmp(&frame)).expect("write the sheet");
    println!("wrote {path}");
}
