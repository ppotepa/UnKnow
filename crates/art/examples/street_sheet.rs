//! A sheet of the street things on grass, one picture pixel for one pixel: `street_sheet <out.png> [night]`.

use art::cell::{Cell, CLEAR};
use art::ground::{self, Ground};
use art::street;
use art::things::{draw, prop, Prop, Thing};
use present::palette;

const W: i32 = 640;
const H: i32 = 448;
const T: i32 = 64;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "street.png".into());
    let night = args.next().is_some();
    let mut sheet = Cell::new(W, H);
    for y in 0..H / T + 1 {
        for x in 0..W / T {
            sheet.blit(&ground::draw(Ground::Grass, (x * 31 + y * 7) as u64, T), x * T, y * T);
        }
    }
    let mut at = |c: &Cell, x: i32, y: i32| sheet.blit(c, x, y);
    // A fence yard: corners, straights, a T, a cross, ends and both gates.
    let map = ["FFFGFF.F", "F..F...G", "FFF+FF.F"];
    let is = |x: i32, y: i32| y >= 0 && y < 3 && x >= 0 && x < 8 && map[y as usize].as_bytes()[x as usize] != b'.';
    for y in 0..3 {
        for x in 0..8 {
            if !is(x, y) {
                continue;
            }
            let sides = [is(x, y - 1), is(x + 1, y), is(x, y + 1), is(x - 1, y)];
            let seed = (x * 13 + y * 5 + 2) as u64;
            let ns = (sides[0] || sides[2]) && !sides[1] && !sides[3];
            let c = if map[y as usize].as_bytes()[x as usize] == b'G' { street::gate(seed, T, false, ns) } else { street::fence(seed, T, sides) };
            at(&c, x * T, y * T);
        }
    }
    at(&street::gate(3, T, true, false), 8 * T, 0);
    at(&street::gate(3, T, true, true), 9 * T, 0);
    at(&street::gate(4, T, false, false), 8 * T, T);
    at(&street::gate(4, T, false, true), 9 * T, T);
    at(&street::well(1, T), 8 * T, 2 * T);
    at(&street::well(2, T), 9 * T, 2 * T);
    for k in 0..4 {
        at(&street::stall(k as u64 + 1, T), k * T + k * 8, 3 * T);
        at(&street::rock(k as u64 + 1, T), (5 + k) * T, 3 * T);
    }
    at(&draw(Thing::Crate, 1, T), 9 * T, 3 * T);
    for k in 0..4 {
        at(&prop(Prop::WoodPile(k as u8), 5, T), k * T, 4 * T);
    }
    for (k, p) in [Prop::Anvil, Prop::Barrel, Prop::Bench, Prop::HerbPots, Prop::Haystack, Prop::Bucket].into_iter().enumerate() {
        at(&prop(p, 7 + k as u64, T), (4 + k as i32) * T, 4 * T);
    }
    at(&prop(Prop::Laundry, 3, T), 0, 5 * T);
    at(&prop(Prop::Laundry, 4, T), 2 * T, 5 * T);
    at(&prop(Prop::Stump, 9, T), 4 * T, 5 * T);
    at(&prop(Prop::Stump, 2, T), 5 * T, 5 * T);
    at(&prop(Prop::HerbPots, 2, T), 6 * T, 5 * T);
    for y in 5..7 {
        at(&Cell::filled(T, T, palette::WATER), 8 * T, y * T);
        at(&street::bridge(y as u64, T), 8 * T, y * T);
    }
    let pal = if night { &palette::PALETTES[3] } else { &palette::PALETTES[0] };
    let mut rgb = Vec::new();
    for &v in &sheet.px {
        let c = pal.colors[if v == CLEAR { 0 } else { v as usize & 127 }];
        rgb.extend_from_slice(&[c.r, c.g, c.b]);
    }
    std::fs::write(out, art::png::encode_rgb(W as u32, H as u32, &rgb)).expect("write the sheet");
}
