//! Shared by the three interface prototypes of the UI study (docs/gameplay.md#screen-and-controls):
//! the live-world background, the palette, BMP output, scripted input and the
//! text copied from the "before" pictures. Not part of the game.
#![allow(dead_code)]

use platform::Rgb;

/// The world frame captured from the game with `--keys "Left:30,Up:10" --shot`, seed 1, 12:00.
const WORLD_BMP: &[u8] = include_bytes!("world.bmp");

/// The 640x480 palette indexes of the captured world.
pub fn world() -> Vec<u8> {
    let off = u32::from_le_bytes([WORLD_BMP[10], WORLD_BMP[11], WORLD_BMP[12], WORLD_BMP[13]]) as usize;
    WORLD_BMP[off..off + 640 * 480].to_vec()
}

/// The daylight palette, which the game uses at 12:00.
pub fn colors(which: usize) -> [Rgb; 64] {
    present::palette::PALETTES[which].colors
}

/// Indexes that hold a colour in every palette (28 to 31 are unused).
pub fn used(i: usize) -> bool {
    i < 28 || (32..64).contains(&i)
}

/// The palette index nearest to a colour, by squared distance in RGB, integers only.
pub fn nearest(pal: &[Rgb; 64], r: u8, g: u8, b: u8) -> u8 {
    let mut best = (u32::MAX, 0u8);
    for (i, c) in pal.iter().enumerate() {
        if !used(i) {
            continue;
        }
        let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2) as u32;
        let dist = d(c.r, r) * 3 + d(c.g, g) * 4 + d(c.b, b) * 2;
        if dist < best.0 {
            best = (dist, i as u8);
        }
    }
    best.1
}

/// Writes an 8-bit BMP, rows top down, as the game's `--shot` does.
pub fn write_bmp(path: &str, w: usize, h: usize, px: &[u8], pal: &[Rgb; 64]) {
    let offset = 14 + 40 + 256 * 4;
    let stride = (w + 3) & !3;
    let mut out = Vec::with_capacity(offset + stride * h);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((offset + stride * h) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for i in 0..256 {
        let c = if i < 64 { pal[i] } else { Rgb::default() };
        out.extend_from_slice(&[c.b, c.g, c.r, 0]);
    }
    for row in 0..h {
        out.extend_from_slice(&px[row * w..row * w + w]);
        out.extend(std::iter::repeat(0).take(stride - w));
    }
    std::fs::write(path, out).expect("write bmp");
}

/// Writes a 24-bit BMP from RGBA bytes: the picture before it is fitted to the palette.
pub fn write_rgb_bmp(path: &str, w: usize, h: usize, rgba: &[u8]) {
    let stride = (w * 3 + 3) & !3;
    let mut out = Vec::new();
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + stride * h) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for row in 0..h {
        for x in 0..w {
            let p = &rgba[(row * w + x) * 4..];
            out.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        out.extend(std::iter::repeat(0).take(stride - w * 3));
    }
    std::fs::write(path, out).expect("write bmp");
}

/// FNV-1a over the frame, to show that two runs give the same picture.
pub fn fnv(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// One scripted input step, as the game's `--keys` takes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Left,
    Right,
    Up,
    Down,
    Confirm,
    Cancel,
    /// The pointer moves to a point of the frame.
    Move(i32, i32),
    /// A left click at a point: move, press, release.
    Click(i32, i32),
    /// Left button pressed at a point and held.
    Press(i32, i32),
    /// Left button released at a point.
    Release(i32, i32),
    /// Wheel steps, positive away from the player.
    Wheel(i32),
}

/// Parses "Right,Down:3,Move:120:30,Click:10:10,Wheel:-1" into steps.
pub fn parse_keys(spec: &str) -> Vec<Step> {
    let mut out = Vec::new();
    for tok in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let parts: Vec<&str> = tok.split(':').collect();
        let n = |i: usize| parts.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        let (step, times) = match parts[0].to_ascii_lowercase().as_str() {
            "left" => (Step::Left, n(1).max(1)),
            "right" => (Step::Right, n(1).max(1)),
            "up" => (Step::Up, n(1).max(1)),
            "down" => (Step::Down, n(1).max(1)),
            "z" | "enter" => (Step::Confirm, 1),
            "x" | "esc" => (Step::Cancel, 1),
            "move" => (Step::Move(n(1), n(2)), 1),
            "click" => (Step::Click(n(1), n(2)), 1),
            "press" => (Step::Press(n(1), n(2)), 1),
            "release" => (Step::Release(n(1), n(2)), 1),
            "wheel" => (Step::Wheel(n(1)), 1),
            _ => continue,
        };
        for _ in 0..times {
            out.push(step);
        }
    }
    out
}

/// Command line of every prototype: --screen book|shop|board, --keys, --shot, --size WxH, --palette N, --seed N.
pub struct Args {
    pub screen: String,
    pub keys: String,
    pub shot: String,
    pub w: usize,
    pub h: usize,
    pub palette: usize,
    pub seed: u64,
}

pub fn args() -> Args {
    let mut a = Args { screen: "book".into(), keys: String::new(), shot: "out.bmp".into(), w: 640, h: 480, palette: 0, seed: 1 };
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i + 1 < v.len() {
        match v[i].as_str() {
            "--screen" => a.screen = v[i + 1].clone(),
            "--keys" => a.keys = v[i + 1].clone(),
            "--shot" => a.shot = v[i + 1].clone(),
            "--palette" => a.palette = v[i + 1].parse().unwrap_or(0) % present::palette::PALETTES.len(),
            "--seed" => a.seed = v[i + 1].parse().unwrap_or(1),
            "--size" => {
                if let Some((w, h)) = v[i + 1].split_once('x') {
                    a.w = w.parse().unwrap_or(640);
                    a.h = h.parse().unwrap_or(480);
                }
            }
            _ => {}
        }
        i += 2;
    }
    a
}

/// Text copied from the "before" pictures (seed 1, day 61, 12:00). Nothing here is new game content.
pub mod text {
    pub const BOOK_TABS: [&str; 5] = ["Things", "Self", "Requests", "Journal", "People"];
    pub const COINS: &str = "40 coins";
    pub const IN_HAND: &str = "In hand: nothing";
    pub const WORN: &str = "Worn: nothing";
    pub const THINGS: [&str; 2] = ["1 x loaf of bread", "2 x hide"];
    pub const THING_USE: [&str; 2] = ["use it: health +5; worth about 2 coins", "worth about 2 coins"];
    pub const METERS: [(&str, u8); 4] = [("anxiety", 10), ("irritab.", 8), ("suspicion", 10), ("health", 80)];
    pub const SKILLS: [(&str, u8); 6] = [("read", 47), ("speak", 49), ("charm", 47), ("guile", 32), ("grit", 30), ("lore", 34)];
    pub const SELF: [&str; 11] = [
        "You are well.",
        "You carry 40 coins.",
        "Your nerves are calm.",
        "Your temper is even.",
        "You feel trusting of others.",
        "Your reading is good.",
        "Your speaking is good.",
        "Your charm is good.",
        "Your guile is fair.",
        "Your grit is fair.",
        "Your lore is fair.",
    ];
    pub const REQUESTS: &str = "Nobody has asked you for anything.";
    pub const JOURNAL: &str = "You have heard and seen nothing worth noting yet.";
    pub const PEOPLE: [[&str; 3]; 2] = [
        ["A middle-aged grey-haired stranger in yellow", "You met them on day 61.", "They have not spoken with you."],
        ["A broad middle-aged stranger in red", "You met them on day 61.", "They have not spoken with you."],
    ];
    pub const BOOK_KEYS: &str = "Left/Right section   Up/Down choose   Z use   Tab or X close";

    pub const KEEPER: &str = "Malin Marler";
    pub const KEEPER_ABOUT: &str = "a stranger to them";
    pub const EXCHANGE: &str = "exchange 1 of 6";
    pub const KEEPER_LINE: &str = "Good day.";
    pub const SHOP_TITLE: &str = "You have 40 coins. Buy or sell:";
    pub const WARES: [&str; 8] = [
        "buy leather jerkin (1) 26c",
        "buy padded coat (1) 39c",
        "buy calming draught (3) 9c",
        "buy tonic (3) 11c",
        "buy loaf of bread (4) 2c",
        "buy hide (2) 6c",
        "sell loaf of bread 1c",
        "sell hide 2c",
    ];
    pub const SHOP_KEYS: &str = "Up/Down choose   Z confirm   X back";
    pub const STORE: &str = "Sarner Goods, kept by a slight balding stranger in yellow";

    pub const BOARD: &str = "Notice board of Dunmere";
    pub const BOARD_TABS: [&str; 4] = ["News (8)", "Work (0)", "Requests (1)", "Goods (9)"];
    pub const NEWS: [&str; 6] = [
        "Beware: a boar is loose in the fields by Paskham Farm, first seen today.",
        "Talk in the town has it: Fana Haskley attacked Yora Harlley at Sarner Goods long ago.",
        "Talk in the town has it: a week ago, Lemon Marler attacked Bedre Harlley at The Ember Plow.",
        "The common stores hold food for about 13 days.",
        "Sarner Goods is open from 7:00 to 19:00.",
        "Market Square is open from 7:00 to 19:00.",
    ];
    pub const BOARD_REQUEST: &str = "Alta Garr wants someone to kill the boar. Backed by Win Haskley and Kana Brantham. Reward: 28 coins. Ask Alta Garr.";
    /// Goods: who (a face shown, or a first name), and the notice.
    pub const GOODS: [(Option<u8>, &str, &str); 6] = [
        (Some(4), "", "Wanted at The Ember Plow: hides. Ask Kan Garr."),
        (None, "Vad", "Wanted at Venn Forge: hides. Ask Vad Venner."),
        (Some(7), "", "At Market Square: calming draughts, loaves of bread, cuts of meat and hides. Ask Bedre Brantham."),
        (Some(4), "", "At The Ember Plow: calming draughts, loaves of bread and cuts of meat. Ask Kan Garr."),
        (None, "Malin", "At Sarner Goods: leather jerkins, padded coats, calming draughts, tonics, loaves of bread and hides. Ask Malin Marler."),
        (None, "Vad", "At Venn Forge: knives and spears. Ask Vad Venner."),
    ];
    pub const BOARD_KEYS: &str = "Left/Right section   Up/Down choose   Z read   X close";
    pub const HEADER: &str = "Dunmere   day 61   12:00   health 80";
}

/// The figures of the before pictures, drawn with the game's own sprite code.
pub mod faces {
    use present::sprite::{Face, Facing, Figure};
    fn fig(skin: u8, hair: u8, hair_style: u8, cloth: u8, build: u8) -> Figure {
        Figure { skin, hair, hair_style, cloth, build, facing: Facing::Down, face: Face::Neutral, stride: 0, dip: 0, blink: false }
    }
    /// The player: grey hair, purple.
    pub fn player() -> Figure {
        fig(0, 6, 0, 6, 1)
    }
    /// The keeper of Sarner Goods: balding, in yellow.
    pub fn keeper() -> Figure {
        fig(3, 0, 2, 2, 0)
    }
    /// A face on the board, by cloth colour.
    pub fn board(cloth: u8) -> Figure {
        fig(1, 7, 0, cloth, 1)
    }
}
