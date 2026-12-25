//! A sheet to judge the portraits by: `cargo run --release -p faces --example head_sheet -- OUT.png`.
//!
//! The ten people of `people_sheet`: each as a bust of 42 by 60 and of 84 by 120 and as a face of 24 by 24, all
//! enlarged four times, one row for five of them.
mod png;

use art::people::{Age, BodyWear, Build, Cut, FacialHair, Garment, Gear, Outfit, Person};
use faces::{head_shot, Shot};
use present::palette::PALETTES;
use std::time::Instant;

const YEARS: [u8; 5] = [8, 20, 35, 50, 70];
const ZOOM: usize = 4;
/// The pictures of one person: what they show and their size.
const PICTURES: [(Shot, usize, usize); 3] = [(Shot::Bust, 42, 60), (Shot::Bust, 84, 120), (Shot::Face, 24, 24)];
const GAP: usize = 4;
/// The room of one person, before it is enlarged.
const CELL: [usize; 2] = [42 + 84 + 24 + 4 * GAP, 120 + 2 * GAP];
const ACROSS: usize = 5;

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: head_sheet OUT.png");
        std::process::exit(2);
    };
    let people: Vec<Person> = (0..10u64)
        .map(|n| {
            let (woman, years) = (n % 2 == 1, YEARS[n as usize / 2]);
            let age = match years {
                0..=15 => Age::Child,
                16..=59 => Age::Adult,
                _ => Age::Old,
            };
            let cut = if woman { [Cut::Braid, Cut::Long, Cut::Bun, Cut::CentrePart, Cut::LowBun] } else { [Cut::Bowl, Cut::Crop, Cut::SidePart, Cut::Tousled, Cut::Receding] }[n as usize / 2];
            Person {
                woman,
                years,
                age,
                cut,
                build: [Build::Average, Build::Slight, Build::Average, Build::Stocky, Build::Average][n as usize / 2],
                skin: (n % 4) as u8,
                hair: (n % 6) as u8,
                grey: [0, 0, 0, 1, 3][n as usize / 2],
                wrinkles: [0, 0, 0, 1, 2][n as usize / 2],
                eyes: (n % 4) as u8,
                garment: if woman { Garment::Gown } else { Garment::Tunic },
                gear: Gear::None,
                body: BodyWear::Nothing,
                outfit: Outfit::Plain,
                facial: if !woman && years == 50 { FacialHair::Trimmed } else { FacialHair::None },
                ..Person::from_seed(n + 3)
            }
        })
        .collect();
    let [wide, high] = [ACROSS * CELL[0] * ZOOM, people.len().div_ceil(ACROSS) * CELL[1] * ZOOM];
    let mut sheet = vec![255u8; wide * high * 4];
    for (n, (who, seed)) in people.iter().zip(1..).enumerate() {
        let mut left = n % ACROSS * CELL[0] + GAP;
        let top = n / ACROSS * CELL[1] + GAP;
        for (shot, w, h) in PICTURES {
            let from = Instant::now();
            let px = head_shot(who, seed, shot, w as i32, h as i32);
            println!("person {n}, {w} x {h}: {:.1} ms", from.elapsed().as_secs_f64() * 1000.0);
            for y in 0..h * ZOOM {
                for x in 0..w * ZOOM {
                    let c = PALETTES[0].colors[usize::from(px[y / ZOOM * w + x / ZOOM])];
                    let at = ((top * ZOOM + y) * wide + left * ZOOM + x) * 4;
                    sheet[at..at + 3].copy_from_slice(&[c.r, c.g, c.b]);
                }
            }
            left += w + GAP;
        }
    }
    // what a head costs when the view and the person's pose are there already
    let again = Instant::now();
    for _ in 0..10 {
        head_shot(&people[9], 10, Shot::Bust, 42, 60);
    }
    println!("again, 42 x 60: {:.1} ms", again.elapsed().as_secs_f64() * 100.0);
    std::fs::write(&out, png::png(&sheet, wide, high)).expect("the picture is written");
    println!("{out}");
}
