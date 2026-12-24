//! Pictures of the ground, plants, houses, lamps and beasts for looking at (lane C2). Writes PNG
//! files into the folder given as the first argument.

use art::ground::{self, Around, Mat};
use art::Cell;
use present::palette as p;
use std::time::Instant;

const MAP: [&str; 10] = [
    "..ww...........t..",
    "..ww.....r....ffff",
    "...ww....r....ffff",
    "...ww..rrrr...ffff",
    "rrrbbrrrrrr...ffff",
    "...ww..rrrr.......",
    "...ww..rrrrrrrrrrr",
    "..ww.....r...ss...",
    ".www.....r..ssss..",
    ".wwww....D...ss...",
];

fn mat(x: i32, y: i32) -> Mat {
    let row = MAP[y.clamp(0, 9) as usize].as_bytes();
    match row[x.clamp(0, row.len() as i32 - 1) as usize] {
        b'w' => Mat::Water,
        b'r' => Mat::Road,
        b'f' => Mat::Field,
        b's' => Mat::Soil,
        b'b' => Mat::Bridge,
        b't' => Mat::Tuft,
        b'D' => Mat::Door,
        _ => Mat::Grass,
    }
}

fn save(dir: &str, name: &str, c: &Cell) {
    let pal = &p::PALETTES[0];
    let mut rgb = Vec::new();
    for &i in &c.px {
        let k = if i == art::CLEAR { p::GRASS_ALT } else { i };
        let col = pal.colors[(k & 127) as usize];
        rgb.extend_from_slice(&[col.r, col.g, col.b]);
    }
    std::fs::write(format!("{dir}/{name}.png"), art::png::encode_rgb(c.w as u32, c.h as u32, &rgb)).unwrap();
}

fn land(season: u8, size: i32) -> Cell {
    let (w, h) = (MAP[0].len() as i32, MAP.len() as i32);
    let mut out = Cell::new(w * size, h * size);
    for y in 0..h {
        for x in 0..w {
            let mut a = Around::default();
            for j in 0..3 {
                for i in 0..3 {
                    a.mat[(j * 3 + i) as usize] = mat(x + i - 1, y + j - 1);
                }
            }
            out.blit(&ground::patch(&a, 2024, (x, y), size, season), x * size, y * size);
        }
    }
    out
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let t = Instant::now();
    let c = land(1, 64);
    println!("ground: {:?} for {} tiles", t.elapsed(), MAP.len() * MAP[0].len());
    save(&dir, "ground-summer", &c);
    for (season, name) in [(0, "spring"), (2, "autumn"), (3, "winter")] {
        save(&dir, &format!("ground-{name}"), &land(season, 64));
    }
    houses(&dir);
}

fn houses(dir: &str) {
    use art::buildings::{building, DoorKind, FacadeArt, RoofKind, WallKind};
    let base = FacadeArt { wall: WallKind::Timber, roof: RoofKind::Shingle, chimney: Some(1), smoke: true, sign: None, door_col: 2, door: DoorKind::Plain, wear: 0, snow: false, lit: false, seed: 11 };
    let icon = [0x18, 0x3C, 0x7E, 0xFF, 0xFF, 0x7E, 0x3C, 0x18];
    let list = [
        base,
        FacadeArt { wall: WallKind::Stone, roof: RoofKind::Slate, door: DoorKind::Arch, sign: Some(icon), seed: 12, ..base },
        FacadeArt { wall: WallKind::Boards, roof: RoofKind::Thatch, door: DoorKind::Double, wear: 2, seed: 13, ..base },
        FacadeArt { wall: WallKind::Clay, roof: RoofKind::Thatch, door: DoorKind::Shop, wear: 3, lit: true, seed: 14, ..base },
        FacadeArt { wall: WallKind::Stone, roof: RoofKind::Shingle, snow: true, seed: 15, ..base },
    ];
    let mut out = Cell::filled(2 * 6 * 64 + 48, 3 * 4 * 64 + 48, p::GRASS_ALT);
    let mut took = Instant::now().elapsed();
    for (i, f) in list.iter().enumerate() {
        let t = Instant::now();
        let c = building(f, 6, 3, 64);
        took = took.max(t.elapsed());
        out.blit(&c, 16 + (i as i32 % 2) * (6 * 64 + 16), 16 + (i as i32 / 2) * (4 * 64 + 16));
    }
    println!("house: {took:?} at most");
    save(dir, "houses", &out);
}
