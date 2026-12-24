//! What the growing things of the map weigh, and how the lighter make of a tree looks beside the full one:
//! `cargo run --release -p setting --example weights -- OUT_DIR`.
//!
//! For each thing that stands by the hundred: triangles per solid at both makes and the points of the picture it covers
//! from above at the game's scale. For the lighter make also the share of those points whose colour differs by more
//! than 24 of 255 in any channel, and the share that is covered by one make only. `trees.png` is a sheet of twelve
//! trees, the full one left of the light one.
#[path = "../../scenery/examples/shot/png.rs"]
mod png;

use scenery::scene::solid_of;
use setting::frame::Frame;
use solid::{Camera, Moment, Show, Styles, Styling, Take, Val, View, ViewKind, Weather, World};
use std::sync::Arc;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
/// Points of the picture to a metre across: a tile of 1.2 m is 64 points (the street's camera).
const ACROSS: f64 = 64.0 / 1.2;
const SIZE: (usize, usize) = (448, 576);
/// The trees of the street: the sort and the height by the two lists of `street/stand.rs`.
const TREES: [(&str, f64); 12] = [("oak", 5.0), ("oak", 6.0), ("oak", 6.5), ("oak", 7.0), ("oak", 5.5), ("pine", 5.5), ("birch", 6.0), ("pine", 6.5), ("apple", 5.0), ("birch", 5.0), ("oak", 6.0), ("pine", 5.5)];

struct Shot {
    rgba: Vec<u8>,
    on: Vec<bool>,
    triangles: usize,
}

fn shot(styling: &mut Styling, d: &Val) -> Result<Shot, String> {
    let k = solid_of(d).ok_or_else(|| format!("no solid: {}", d.write()))?;
    let mut world = World::new();
    world.take(&k, &Take { thing: 0, ..Take::default() });
    let (w, h) = SIZE;
    let mut view = View::new(w, h);
    view.styled(&Styles::of(styling, ViewKind::Above), false);
    view.wind = 0.5;
    let moment = Moment { hour: 12.0, weather: Weather::named("clear").ok_or("no clear weather")?, haze: 1.0 };
    view.set_world(Arc::new(world), &moment, &Show::default());
    // the foot of the thing stands four fifths down the picture
    let z = -0.3 * h as f64 / (ACROSS * std::f64::consts::FRAC_1_SQRT_2);
    view.look(&Camera { at: [0.0, 0.0, z], pitch: 45.0, span: h as f64 / ACROSS, ..Camera::default() });
    view.draw(None);
    view.draw_live(None, 1.0);
    let frame = Frame::of(&view);
    let on = (0..w * h).map(|i| frame.at((i % w) as f64 + 0.5, (i / w) as f64 + 0.5).is_some()).collect();
    Ok(Shot { rgba: view.compose(), on, triangles: k.nt() })
}

/// The two makes of a thing, how far apart they are point by point, and from a step back.
type Pair = (Shot, Shot, (usize, f64, f64), (f64, f64));

/// The points covered by either, the share of them that differs in colour and the share covered by one only.
fn apart(a: &Shot, b: &Shot) -> (usize, f64, f64) {
    let (mut all, mut colour, mut outline) = (0, 0, 0);
    for i in 0..a.on.len() {
        if !(a.on[i] || b.on[i]) {
            continue;
        }
        all += 1;
        outline += usize::from(a.on[i] != b.on[i]);
        colour += usize::from((0..3).any(|c| a.rgba[i * 4 + c].abs_diff(b.rgba[i * 4 + c]) > 24));
    }
    (all, colour as f64 / all.max(1) as f64, outline as f64 / all.max(1) as f64)
}

/// The same two shares for blocks of 8 by 8 points (an eighth of a tile), as the crown looks from a step back: the mean
/// colour of a block, and whether most of it is covered.
fn afar(a: &Shot, b: &Shot) -> (f64, f64) {
    const B: usize = 8;
    let (w, h) = SIZE;
    let (mut all, mut colour, mut outline) = (0, 0, 0);
    for y in (0..h).step_by(B) {
        for x in (0..w).step_by(B) {
            let block = |s: &Shot| {
                let (mut sum, mut on) = ([0_usize; 3], 0);
                for i in (0..B * B).map(|i| (y + i / B) * w + x + i % B) {
                    on += usize::from(s.on[i]);
                    for (c, sum) in sum.iter_mut().enumerate() {
                        *sum += usize::from(s.rgba[i * 4 + c]);
                    }
                }
                (sum.map(|v| v / (B * B)), on)
            };
            let (p, q) = (block(a), block(b));
            if p.1 == 0 && q.1 == 0 {
                continue;
            }
            all += 1;
            outline += usize::from((p.1 >= B * B / 2) != (q.1 >= B * B / 2));
            colour += usize::from((0..3).any(|c| p.0[c].abs_diff(q.0[c]) > 24));
        }
    }
    (colour as f64 / all.max(1) as f64, outline as f64 / all.max(1) as f64)
}

/// The description of a thing as the street asks for it.
fn thing(kind: &str, seed: u64, set: &[(&str, Val)]) -> Val {
    let mut d = Val::map();
    d.set("kind", kind).set("seed", seed as f64);
    for (key, v) in set {
        d.set(key, v.clone());
    }
    d
}
fn tree(i: usize, season: &str) -> Val {
    let (sort, tall) = TREES[i];
    let set: [(&str, Val); 6] = [("sort", sort.into()), ("tall", tall.into()), ("season", season.into()), ("leaves", 45.0.into()), ("spread", 40.0.into()), ("lean", 10.0.into())];
    thing("tree", 1 + i as u64 % 4, &set)
}

fn run(folder: &str, detail: f64) -> Result<(), String> {
    let mut styling = Styling::read(&Val::parse(STYLE)?)?;
    std::fs::create_dir_all(folder).map_err(|e| format!("{folder}: {e}"))?;
    let mut light = |d: &Val| -> Result<Pair, String> {
        let full = shot(&mut styling, d)?;
        let mut less = d.clone();
        less.set("detail", detail);
        let less = shot(&mut styling, &less)?;
        let n = apart(&full, &less);
        let far = afar(&full, &less);
        Ok((full, less, n, far))
    };
    let (w, h) = SIZE;
    // four pairs across, three down
    let mut sheet = vec![255_u8; w * 8 * h * 3 * 4];
    println!("detail {detail}: thing: triangles full -> light, points covered, colour apart, outline apart");
    for season in ["summer", "autumn", "winter", "spring"] {
        let mut sum = (0, 0, 0.0, 0.0, 0.0_f64, 0.0_f64);
        let (mut back, mut area) = ((0.0, 0.0), (0, 0));
        for (i, &(sort, tall)) in TREES.iter().enumerate() {
            let (full, less, (points, colour, outline), far) = light(&tree(i, season))?;
            back = (back.0 + far.0, back.1 + far.1);
            area = (area.0 + full.on.iter().filter(|&&o| o).count(), area.1 + less.on.iter().filter(|&&o| o).count());
            sum = (sum.0 + full.triangles, sum.1 + less.triangles, sum.2 + colour, sum.3 + outline, sum.4.max(colour), sum.5.max(outline));
            if season == "summer" {
                println!("  {} {} m seed {}: {} -> {}, {points}, {:.1} %, {:.1} %", sort, tall, 1 + i % 4, full.triangles, less.triangles, colour * 100.0, outline * 100.0);
                let (cx, cy) = (i % 4 * 2, i / 4);
                for (c, s) in [&full, &less].iter().enumerate() {
                    for y in 0..h {
                        let o = ((cy * h + y) * w * 8 + (cx + c) * w) * 4;
                        sheet[o..o + w * 4].copy_from_slice(&s.rgba[y * w * 4..(y + 1) * w * 4]);
                    }
                }
            }
        }
        let n = TREES.len() as f64;
        println!("  {season} from a step back: colour apart {:.1} %, outline apart {:.1} %; covered points {:.0} % of the full", back.0 / n * 100.0, back.1 / n * 100.0, area.1 as f64 / area.0 as f64 * 100.0);
        println!("trees, {season}: {} -> {} triangles (mean), colour apart {:.1} % (worst {:.1} %), outline apart {:.1} % (worst {:.1} %)", sum.0 / 12, sum.1 / 12, sum.2 / n * 100.0, sum.4 * 100.0, sum.3 / n * 100.0, sum.5 * 100.0);
    }
    let path = format!("{folder}/trees.png");
    std::fs::write(&path, png::png(&sheet, w * 8, h * 3)).map_err(|e| format!("{path}: {e}"))?;
    let others: [(&str, Val); 4] = [
        ("rock", thing("rock", 1, &[("size", 0.65.into()), ("company", 1.0.into()), ("season", "summer".into())])),
        ("tuft", thing("flowers", 1, &[("long", 0.6.into()), ("deep", 0.4.into()), ("tall", 0.15.into()), ("full", 10.0.into()), ("edged", 0.0.into())])),
        ("bush", thing("bush", 1, &[])),
        ("fence, 6 m", thing("fence", 1, &[("long", 6.0.into()), ("tall", 0.9.into()), ("sort", "rails".into())])),
    ];
    for (name, d) in others {
        let (full, less, (points, colour, outline), _) = light(&d)?;
        println!("{name}: {} -> {}, {points}, {:.1} %, {:.1} %", full.triangles, less.triangles, colour * 100.0, outline * 100.0);
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.as_slice() {
        [folder] => run(folder, 0.3),
        [folder, detail] => detail.parse().map_err(|_| format!("no number: {detail}")).and_then(|d| run(folder, d)),
        _ => Err("usage: weights OUT_DIR [DETAIL]".to_string()),
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
