//! The asset studio: shows any asset of the art crate by category, kind, seed and parameters, and
//! writes it as a PNG on the category's usual background, with a caption line of what was drawn.
//!
//! Usage (see the studio section of `crates/art/src/lib.rs`):
//!   cargo run -p art --example studio -- <category> <kind> [--seed N] [--seeds A..B] [--lod L|all]
//!       [--scale K] [--night] [--param name=value ...] [--out PATH]
//!   cargo run -p art --example studio            (or with --list): every category, kind and parameter.
//!   cargo run -p art --example studio -- --atlas <category> --out DIR [--seeds A..B] [--lod L|all]
//!       [--scale K] [--night]: writes DIR/<category>.png, the category packed into one picture, and
//!       DIR/<category>.txt, its index (key -> rectangle). The same arguments write the same bytes.
//!   cargo run -p art --example studio -- joints <fence|road|wall|river|shore|all> [--seed N] [--lod L] [--out PATH]
//!   cargo run -p art --example studio -- animation [--seeds A..B] [--lod L] [--param facing=down|up|left|right] [--out PATH]
//!       writes the sheet of every action of the figure: a row for each, four frames of each for each person (default seeds 1..4).
//!       writes the sheet of a joined kind: one cell for each of the 16 neighbour masks, in order (and for
//!       the fence, the gate closed and open, and variants by seed).
//! A bad name or value prints the list and exits with status 2.

use art::asset::{self, base_leaf, Key};
use art::atlas::{self, look};
use art::cache::Cache;
use art::scene::put;
use art::Category;
use platform::Frame;
use present::palette::{self, Palette};
use present::Canvas;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

#[path = "studio/request.rs"]
mod request;
use request::*;

/// A finished picture: its size after scaling and its RGB bytes, rows from the top.
struct Picture {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
    caption: String,
}

/// The caption line: what was drawn, with the parameters that were asked for.
fn caption(req: &Request) -> String {
    let mut s = format!("{} {}", req.category.name(), req.kind);
    match req.seeds.len() {
        1 => {
            let _ = write!(s, " seed {}", req.seeds[0]);
        }
        n => {
            let _ = write!(s, " seeds {}..{}", req.seeds[0], req.seeds[n - 1]);
        }
    }
    let lods: Vec<String> = req.lods.iter().map(|l| l.to_string()).collect();
    let _ = write!(s, " lod {}", lods.join("/"));
    if req.night {
        s.push_str(" night");
    }
    for (n, v) in &req.params {
        let _ = write!(s, " {n}={v}");
    }
    s
}

/// Draws the request: one tile per seed, level of detail and frame, in rows of `PER_ROW`.
fn render(req: &Request) -> Picture {
    let leaf = base_leaf(req.category, &req.kind).expect("the kind was checked by parse");
    let base: BTreeMap<String, String> = req.params.iter().cloned().collect();
    let get = |name: &str| base.get(name).map(String::as_str);
    let steps: Vec<u8> = if leaf.frames() > 1 {
        match get("step") {
            Some("all") => (0..leaf.frames()).collect(),
            Some(n) => vec![n.parse().unwrap_or(0)],
            None => vec![0],
        }
    } else {
        vec![0]
    };
    // Each tile is one asset key: the request's parameters, with the frame of this tile.
    let mut tiles: Vec<art::Cell> = Vec::new();
    for &seed in &req.seeds {
        for &lod in &req.lods {
            for &step in &steps {
                let mut key = Key::new(req.category, &req.kind, seed, lod);
                key.params = base.clone();
                if leaf.frames() > 1 {
                    key.params.insert("step".to_string(), step.to_string());
                }
                tiles.push(asset::draw(&key).expect("the request was checked by parse"));
            }
        }
    }
    let (usual, background, ink) = look(req.category);
    sheet_picture(&tiles, caption(req), usual, background, ink, req.night, req.scale)
}

/// Lays tiles out in rows of `PER_ROW` under a caption line, on the usual palette (or the night
/// palette) and background, and scales the result.
fn sheet_picture(tiles: &[art::Cell], caption: String, usual: usize, background: u8, ink: u8, night: bool, scale: usize) -> Picture {
    let slot_w = tiles.iter().map(|c| c.w).max().unwrap_or(1) + PAD;
    let slot_h = tiles.iter().map(|c| c.h).max().unwrap_or(1) + PAD;
    let cols = tiles.len().min(PER_ROW) as i32;
    let rows = tiles.len().div_ceil(PER_ROW) as i32;
    let pal: &Palette = if night { &palette::PALETTES[3] } else { &palette::PALETTES[usual] };
    let w = (cols * slot_w + PAD).max(caption.chars().count() as i32 * GLYPH + 2 * PAD);
    let h = CAPTION_H + rows * slot_h + PAD;
    let mut frame = Frame::new(w as usize, h as usize);
    palette::apply(pal, &mut frame);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(background);
        c.text(PAD, 3, &caption, ink, 1);
        for (i, cell) in tiles.iter().enumerate() {
            let i = i as i32;
            put(&mut c, cell, PAD + (i % PER_ROW as i32) * slot_w, CAPTION_H + (i / PER_ROW as i32) * slot_h);
        }
    }
    let (pw, ph) = (frame.w * scale, frame.h * scale);
    let mut rgb = Vec::with_capacity(pw * ph * 3);
    for y in 0..ph {
        for x in 0..pw {
            let c = frame.palette[frame.pixels[(y / scale) * frame.w + x / scale] as usize];
            rgb.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    Picture { w: pw, h: ph, rgb, caption }
}

/// The sheet of one joined kind (`studio joints <kind>`): every mask, then the fence's gates and
/// variants, on the architecture's usual background.
fn joints_picture(req: &JointRequest) -> Picture {
    let Some(kind) = req.kind else { return joints_all_picture(req) };
    let tiles = art::joint::sheet(kind, req.seed, req.size);
    let caption = format!(
        "joints {} seed {} lod {}: masks 0..15 (north 1, east 2, south 4, west 8){}",
        kind.name(),
        req.seed,
        req.size,
        if kind == art::joint::Kind::Fence { ", then gate closed, gate open, two broken, two whole" } else { "" }
    );
    let (usual, background, ink) = look(Category::Architecture);
    sheet_picture(&tiles, caption, usual, background, ink, req.night, req.scale)
}

/// The shape name of a mask as the sheet writes it.
fn shape_name(mask: u8) -> &'static str {
    use world::joint::Joint;
    match Joint::of(mask) {
        Joint::Alone => "Alone",
        Joint::End => "End",
        Joint::Straight => "Straight",
        Joint::Corner => "Corner",
        Joint::Tee => "Tee",
        Joint::Cross => "Cross",
    }
}

/// The sheet of every joint (`studio joints all`): a row for each kind of `art::joint::ALL` with the
/// 16 masks in order, and a row of gates (closed and open on an east-west straight, a north-south
/// straight and a tee). Under each cell: the mask and its shape name (`world::joint::Joint::of`).
fn joints_all_picture(req: &JointRequest) -> Picture {
    use world::joint::{EAST, NORTH, SOUTH, WEST};
    let gate_masks = [EAST | WEST, NORTH | SOUTH, EAST | WEST | SOUTH];
    let mut rows: Vec<(String, Vec<(art::Cell, String, String)>)> = Vec::new();
    for kind in art::joint::ALL {
        let cells = world::joint::MASKS
            .map(|m| (art::joint::draw(kind, m, req.seed, req.size), format!("m{m}"), shape_name(m).to_string()))
            .collect();
        rows.push((kind.name().to_string(), cells));
    }
    let mut gates = Vec::new();
    for m in gate_masks {
        for open in [false, true] {
            gates.push((art::joint::gate(m, open, req.seed, req.size), (if open { "open" } else { "closed" }).to_string(), shape_name(m).to_string()));
        }
    }
    rows.push(("gate".to_string(), gates));
    println!("joints all: rows {}", rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", "));
    println!("  kind rows: masks 0..15 in order (north 1, east 2, south 4, west 8); gate row: east-west closed, open, north-south closed, open, tee closed, open");
    let (label_w, slot_w) = (6 * GLYPH + PAD, (8 * GLYPH).max(req.size) + PAD);
    let slot_h = req.size + 2 * GLYPH + PAD;
    let cols = rows.iter().map(|r| r.1.len()).max().unwrap_or(1) as i32;
    let caption = format!("joints all seed {} lod {}: a row for each kind, 16 masks; last row the gates", req.seed, req.size);
    let w = (label_w + cols * slot_w + PAD).max(caption.chars().count() as i32 * GLYPH + 2 * PAD);
    let h = CAPTION_H + rows.len() as i32 * slot_h + PAD;
    let (usual, background, ink) = look(Category::Architecture);
    let pal: &Palette = if req.night { &palette::PALETTES[3] } else { &palette::PALETTES[usual] };
    let mut frame = Frame::new(w as usize, h as usize);
    palette::apply(pal, &mut frame);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(background);
        c.text(PAD, 3, &caption, ink, 1);
        for (r, (name, cells)) in rows.iter().enumerate() {
            let y = CAPTION_H + r as i32 * slot_h;
            c.text(PAD, y + req.size / 2 - GLYPH / 2, name, ink, 1);
            for (i, (cell, top, bottom)) in cells.iter().enumerate() {
                let x = label_w + i as i32 * slot_w;
                put(&mut c, cell, x + (slot_w - PAD - cell.w) / 2, y);
                c.text(x, y + req.size + 1, top, ink, 1);
                c.text(x, y + req.size + 1 + GLYPH, bottom, ink, 1);
            }
        }
    }
    let (pw, ph) = (frame.w * req.scale, frame.h * req.scale);
    let mut rgb = Vec::with_capacity(pw * ph * 3);
    for y in 0..ph {
        for x in 0..pw {
            let c = frame.palette[frame.pixels[(y / req.scale) * frame.w + x / req.scale] as usize];
            rgb.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    Picture { w: pw, h: ph, rgb, caption }
}

/// The people of the animation sheet in the pose of an action at a frame: what a person holds is what the
/// action needs (an axe to chop, nothing to hammer or dig, whose tool the figure draws), a standing
/// person breathes in the last two frames and blinks in the last.
fn acting(seed: u64, action: art::people::Action, carrying: bool, frame: u8) -> art::people::Person {
    use art::people::{Action, Held};
    let mut who = art::people::Person::from_seed(seed);
    who.action = action;
    who.carrying = carrying;
    who.held = match action {
        Action::Chop => Held::Axe,
        Action::Hammer | Action::Dig => Held::Nothing,
        _ => who.held,
    };
    if action == Action::Idle {
        who.breath = frame >= 2;
        who.blink = frame == 3;
    }
    who
}

/// The animation sheet: a row for each action (and one for a walk with a load), four frames of each for each person.
fn animation_picture(req: &AnimationRequest) -> Picture {
    let rows: Vec<(String, art::people::Action, bool)> = art::people::ACTIONS.iter().map(|&a| (a.name().to_string(), a, false)).chain([("carry".to_string(), art::people::Action::Walk, true)]).collect();
    let (fw, fh) = art::people::figure_size(req.size);
    let (label_w, slot_w, slot_h) = (6 * GLYPH + PAD, fw + 2, fh + PAD);
    let tiles_w = req.seeds.len() as i32 * (4 * slot_w + PAD);
    let caption = format!("animation lod {} facing {:?}: seeds {:?}, four frames each", req.size, req.facing, req.seeds);
    let w = (label_w + tiles_w + PAD).max(caption.chars().count() as i32 * GLYPH + 2 * PAD);
    let h = CAPTION_H + rows.len() as i32 * slot_h + PAD;
    let (usual, background, ink) = look(Category::Characters);
    let pal: &Palette = if req.night { &palette::PALETTES[3] } else { &palette::PALETTES[usual] };
    let mut frame = Frame::new(w as usize, h as usize);
    palette::apply(pal, &mut frame);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(background);
        c.text(PAD, 3, &caption, ink, 1);
        for (r, (name, action, carrying)) in rows.iter().enumerate() {
            let y = CAPTION_H + r as i32 * slot_h;
            c.text(PAD, y + fh / 2, name, ink, 1);
            for (s, &seed) in req.seeds.iter().enumerate() {
                for f in 0..4u8 {
                    let who = acting(seed, *action, *carrying, f);
                    let cell = art::people::figure(&who, req.facing, f, seed, req.size);
                    put(&mut c, &cell, label_w + s as i32 * (4 * slot_w + PAD) + f as i32 * slot_w, y);
                }
            }
        }
    }
    let (pw, ph) = (frame.w * req.scale, frame.h * req.scale);
    let mut rgb = Vec::with_capacity(pw * ph * 3);
    for y in 0..ph {
        for x in 0..pw {
            let c = frame.palette[frame.pixels[(y / req.scale) * frame.w + x / req.scale] as usize];
            rgb.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    Picture { w: pw, h: ph, rgb, caption }
}

/// Writes a category's atlas: `<category>.png`, every key packed into one picture on the category's
/// usual background, and `<category>.txt`, the index of key -> rectangle. Returns what was written.
/// The PNG bytes and the index text of one atlas request: what the two files of `export` hold.
fn atlas_files(req: &AtlasRequest) -> (Vec<u8>, String) {
    let keys = asset::keys_of(req.category, &req.seeds, &req.lods);
    let packed = atlas::pack(&mut Cache::new(), &keys).expect("the keys of a category draw");
    let (usual, background, _) = look(req.category);
    let pal: &Palette = if req.night { &palette::PALETTES[3] } else { &palette::PALETTES[usual] };
    let (w, h, rgb) = atlas::picture(&packed.cell, pal, background, req.scale);
    (art::png::encode_rgb(w, h, &rgb), atlas::index_text(&packed, req.category.name()))
}

fn export(req: &AtlasRequest) -> std::io::Result<String> {
    let (png, index) = atlas_files(req);
    let name = req.category.name();
    std::fs::create_dir_all(&req.out)?;
    let png_path = Path::new(&req.out).join(format!("{name}.png"));
    let txt_path = Path::new(&req.out).join(format!("{name}.txt"));
    std::fs::write(&png_path, &png)?;
    std::fs::write(&txt_path, index)?;
    Ok(format!("wrote {} and {} ({} bytes)", png_path.display(), txt_path.display(), png.len()))
}

/// The seeds and scale of the reference sheets in `docs/art-study/sheets`: four seeds at scale 2 for each
/// category, three seeds at scale 1 for the characters (their 64 level makes the sheet large; each sheet
/// stays under 2 MB).
#[cfg(test)]
fn reference_request(cat: Category) -> (std::ops::RangeInclusive<u64>, usize) {
    if cat == Category::Characters {
        (1..=3, 1)
    } else {
        (1..=4, ATLAS_SCALE)
    }
}

#[test]
fn reference_sheets_match_the_generator() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/art-study/sheets");
    for cat in art::CATEGORIES {
        let (seeds, scale) = reference_request(cat);
        let req = AtlasRequest { category: cat, seeds: seeds.collect(), lods: art::asset::levels_of(cat).to_vec(), scale, night: false, out: String::new() };
        let (png, index) = atlas_files(&req);
        let name = cat.name();
        let stored_png = std::fs::read(folder.join(format!("{name}.png"))).unwrap_or_default();
        let stored_txt = std::fs::read_to_string(folder.join(format!("{name}.txt"))).unwrap_or_default();
        assert!(png == stored_png, "{name}: docs/art-study/sheets/{name}.png is not the generator's sheet; run studio --atlas {name} --out docs/art-study/sheets --lod all (see reference_request)");
        assert!(index == stored_txt, "{name}: the index in docs/art-study/sheets/{name}.txt is out of date");
        assert!(png.len() <= 2 * 1024 * 1024, "{name}: the sheet is {} bytes, over 2 MB", png.len());
    }
}

/// Writes a finished picture as a PNG at `out`, making its folder, and says what it wrote.
fn write_picture(out: &str, pic: &Picture) {
    let bytes = art::png::encode_rgb(pic.w as u32, pic.h as u32, &pic.rgb);
    if let Some(dir) = Path::new(out).parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).expect("create the folder");
    }
    std::fs::write(out, bytes).expect("write the picture");
    println!("wrote {} ({} x {}): {}", out, pic.w, pic.h, pic.caption);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args) {
        Ok(Command::List) => print!("{}", listing()),
        Ok(Command::Atlas(req)) => match export(&req) {
            Ok(done) => println!("{done}"),
            Err(e) => {
                eprintln!("studio: cannot write the atlas: {e}");
                std::process::exit(1);
            }
        },
        Ok(Command::Draw(req)) => {
            let pic = render(&req);
            write_picture(&req.out, &pic);
        }
        Ok(Command::Animation(req)) => {
            let pic = animation_picture(&req);
            write_picture(&req.out, &pic);
        }
        Ok(Command::Joints(req)) => {
            let pic = joints_picture(&req);
            write_picture(&req.out, &pic);
        }
        Err(msg) => {
            eprintln!("studio: {msg}\n");
            eprint!("{}", listing());
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
#[path = "studio/tests.rs"]
mod tests;
