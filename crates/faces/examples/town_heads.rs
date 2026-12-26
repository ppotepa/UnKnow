//! A sheet to judge how much the heads of a town differ: `cargo run --release -p faces --example town_heads -- OUT.png [COUNT] [FIRST] [men|women|all] [hats]`.
//!
//! COUNT people made from the seeds FIRST and on, bareheaded, each as a bust of 84 by 120 enlarged twice, twelve in a
//! row. `men` or `women` keeps only those, grown up; `hats` puts on each head one of the things the town wears on it. A cut and a beard are among those the town gives a man or a woman
//! (`head_of` and `facial_of` in `app-game/src/figures/signature.rs`).
mod png;

use art::people::{Age, Cut, FacialHair, Gear, Person};
use faces::{head_shot, Shot};
use present::palette::PALETTES;

const ZOOM: usize = 2;
const SIZE: [usize; 2] = [84, 120];
const GAP: usize = 3;
const ACROSS: usize = 12;

/// The cuts of the town's men and of its women.
const MEN: [Cut; 17] = [
    Cut::Buzz, Cut::Crop, Cut::SidePart, Cut::Tousled, Cut::CloseCurls, Cut::Curls, Cut::Bowl, Cut::ShavedSides, Cut::Long, Cut::Waves,
    Cut::Ringlets, Cut::CentrePart, Cut::Bob, Cut::Ponytail, Cut::Braid, Cut::Receding, Cut::Tonsure,
];
const WOMEN: [Cut; 16] = [
    Cut::Bob, Cut::Crown, Cut::LowBun, Cut::Bun, Cut::Braid, Cut::Tousled, Cut::Curls, Cut::CloseCurls, Cut::Long, Cut::Waves, Cut::Ringlets,
    Cut::CentrePart, Cut::HalfUp, Cut::Ponytail, Cut::HighTail, Cut::TwinBraids,
];

/// What grows on a man's face: two in five wear a beard, one in five less than one.
const BEARDED: [FacialHair; 5] = [FacialHair::Beard, FacialHair::Trimmed, FacialHair::Goatee, FacialHair::LongBeard, FacialHair::BraidedBeard];
const LESS: [FacialHair; 4] = [FacialHair::Stubble, FacialHair::Moustache, FacialHair::LongMoustache, FacialHair::Sideburns];

/// What the town's men and its women wear on the head.
const ON_MEN: [Gear; 7] = [Gear::Coif, Gear::Hood, Gear::FeltCap, Gear::Beret, Gear::Brimmed, Gear::Straw, Gear::Helmet];
const ON_WOMEN: [Gear; 5] = [Gear::Coif, Gear::Kerchief, Gear::Headscarf, Gear::Hood, Gear::Straw];

fn townsman(seed: u64, hats: bool) -> Person {
    let who = Person::from_seed(seed);
    let draw = |salt: u64, of: usize| ((seed ^ salt).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33) as usize % of;
    let pool: &[Cut] = if who.woman { &WOMEN } else { &MEN };
    let facial = match draw(0x51, 5) {
        _ if who.woman || who.age == Age::Child => FacialHair::None,
        0 | 1 => BEARDED[draw(0x52, BEARDED.len())],
        2 => LESS[draw(0x53, LESS.len())],
        _ => FacialHair::None,
    };
    // of every age from 18 to 75, and as grey as the years make them
    let years = if who.age == Age::Child { who.years } else { 18 + draw(0x54, 58) as u8 };
    let grey = match years {
        0..=39 => 0,
        40..=49 => draw(0x55, 2) as u8,
        50..=61 => 1 + draw(0x55, 2) as u8,
        _ => 2 + draw(0x55, 2) as u8,
    };
    let age = match (who.age, years) {
        (Age::Child, _) => Age::Child,
        (_, 60..) => Age::Old,
        _ => Age::Adult,
    };
    let on: &[Gear] = if who.woman { &ON_WOMEN } else { &ON_MEN };
    let gear = if hats { on[draw(0x57, on.len())] } else { Gear::None };
    Person { gear, cut: pool[draw(0, pool.len())], facial, years, grey, age, hair: draw(0x56, 6) as u8, ..who }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first() else {
        eprintln!("usage: town_heads OUT.png [COUNT] [FIRST] [men|women|all] [hats]");
        std::process::exit(2);
    };
    let count: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(48);
    let first: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(1);
    let only = args.get(3).map(String::as_str);
    let hats = args.get(4).is_some_and(|a| a == "hats");
    let people: Vec<(u64, Person)> = (first..)
        .map(|seed| (seed, townsman(seed, hats)))
        .filter(|(_, who)| match only {
            Some("men") => !who.woman && who.age != Age::Child,
            Some("women") => who.woman && who.age != Age::Child,
            _ => true,
        })
        .take(count)
        .collect();
    let cell = [SIZE[0] + GAP, SIZE[1] + GAP];
    let [wide, high] = [(ACROSS * cell[0] + GAP) * ZOOM, (people.len().div_ceil(ACROSS) * cell[1] + GAP) * ZOOM];
    let mut sheet = vec![255u8; wide * high * 4];
    for (n, (seed, who)) in people.iter().enumerate() {
        let [left, top] = [n % ACROSS * cell[0] + GAP, n / ACROSS * cell[1] + GAP];
        let px = head_shot(who, *seed, Shot::Bust, SIZE[0] as i32, SIZE[1] as i32);
        for y in 0..SIZE[1] * ZOOM {
            for x in 0..SIZE[0] * ZOOM {
                let c = PALETTES[0].colors[usize::from(px[y / ZOOM * SIZE[0] + x / ZOOM])];
                let at = ((top * ZOOM + y) * wide + left * ZOOM + x) * 4;
                sheet[at..at + 3].copy_from_slice(&[c.r, c.g, c.b]);
            }
        }
        println!("{seed:4} {} {:2} years, grey {}, {:?}, {:?}", if who.woman { "woman" } else { "man  " }, who.years, who.grey, who.cut, who.facial);
    }
    std::fs::write(out, png::png(&sheet, wide, high)).expect("the picture is written");
    println!("{out}");
}
