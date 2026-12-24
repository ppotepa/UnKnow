//! A picture of a room drawn from `art::furniture`, for looking at: `cargo run -p art --example rooms_sheet -- OUT`.
use art::furniture::{self, floor, walls, Flame, Spec};
use art::{Cell, CLEAR};
use world::rooms::Furn;
use world::things::Kind;

fn put(to: &mut Cell, from: &Cell, x: i32, y: i32) {
    for j in 0..from.h {
        for i in 0..from.w {
            let v = from.get(i, j);
            if v != CLEAR {
                to.set(x + i, y + j, v);
            }
        }
    }
}

fn room(w: i32, h: i32, stone: bool, seed: u64, things: &[(Furn, i32, i32)], wares: Option<&[(Kind, u16)]>) -> Cell {
    let t = 64;
    let door = w / 2;
    let counters = things.iter().filter(|p| p.0 == Furn::Counter).map(|p| (p.1, p.2)).collect();
    let plan = floor::Plan { w, h, door, seed, stone, counters };
    let mut out = Cell::filled(w * t, h * t, 1);
    for ty in 1..h {
        for tx in 0..w {
            put(&mut out, &floor::tile(&plan, tx, ty, t), tx * t, ty * t);
        }
    }
    put(&mut out, &walls::back(&plan, t), 0, 0);
    let mut sorted = things.to_vec();
    sorted.sort_by_key(|p| p.2);
    for &(f, x, y) in &sorted {
        let has = |dx: i32| things.contains(&(f, x + dx, y));
        let spec = Spec { kind: f, seed: seed ^ (x * 64 + y) as u64, left: has(-1), right: has(1), column: x, wares, flame: Some(Flame::Burning((x % 4) as u8)), lit: true };
        let (c, (fx, fy)) = furniture::draw(&spec, t);
        put(&mut out, &c, x * t + t / 2 - fx, (y + 1) * t - fy);
    }
    out
}

fn save(path: &str, c: &Cell) {
    let colours = &present::palette::PALETTES[0].colors;
    let rgb: Vec<u8> = c.px.iter().flat_map(|&v| { let k = colours[(v & 127) as usize]; [k.r, k.g, k.b] }).collect();
    std::fs::write(path, art::png::encode_rgb(c.w as u32, c.h as u32, &rgb)).unwrap();
}

fn main() {
    let dir = std::env::args().nth(1).expect("out folder");
    use Furn::*;
    let tavern = [(Counter, 1, 2), (Counter, 2, 2), (Counter, 3, 2), (Barrel, 5, 1), (Shelf, 1, 1), (Shelf, 3, 1), (Hearth, 7, 1), (Table, 3, 4), (Table, 4, 4), (Bench, 3, 5), (Bench, 4, 5), (Table, 7, 4)];
    save(&format!("{dir}/tavern.png"), &room(9, 7, false, 7, &tavern, None));
    let other = [(Altar, 2, 1), (Anvil, 6, 3), (Bed, 4, 1), (Bed, 6, 1), (Bench, 1, 3), (Bench, 2, 3), (Hearth, 8, 1), (Barrel, 1, 1)];
    save(&format!("{dir}/shrine.png"), &room(10, 5, true, 3, &other, None));
    let kinds = [Kind::Loaf, Kind::Bowl, Kind::Cup, Kind::Notebook, Kind::Plank, Kind::Wood, Kind::Saw, Kind::Hammer, Kind::Axe, Kind::Spade, Kind::Lamp, Kind::Basket, Kind::Seed, Kind::Grain, Kind::Flour];
    let mut all = Cell::filled(5 * 64, 3 * 3 * 64, 5);
    for (i, ch) in kinds.chunks(3).enumerate() {
        let items: Vec<(Kind, u16)> = ch.iter().map(|&k| (k, 1)).collect();
        for (row, f) in [Table, Shelf, Counter].into_iter().enumerate() {
            let spec = Spec { kind: f, seed: i as u64, left: false, right: false, column: 0, wares: Some(&items), flame: None, lit: false };
            let (c, (_, fy)) = furniture::draw(&spec, 64);
            put(&mut all, &c, i as i32 * 64, (row as i32 * 3 + 2) * 64 - fy);
        }
    }
    save(&format!("{dir}/wares.png"), &all);
}
