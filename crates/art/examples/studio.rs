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

use art::asset::{self, base_leaf, kinds, levels_of, params_of, Key, LEVELS, LOD_RANGE};
use art::atlas::{self, look};
use art::cache::Cache;
use art::scene::put;
use art::{Category, CATEGORIES};
use platform::Frame;
use present::palette::{self, Palette};
use present::Canvas;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// The size drawn when no `--lod` is given: the large level of the sheets.
const DEFAULT_LOD: i32 = 32;
/// Tiles in one row before the picture wraps to the next row.
const PER_ROW: usize = 8;
/// Frame pixels between tiles and at the edges.
const PAD: i32 = 4;
/// Frame pixels of the caption line above the tiles (an 8-pixel glyph and a margin).
const CAPTION_H: i32 = 12;
const GLYPH: i32 = 8;
const DEFAULT_SCALE: usize = 4;
/// An atlas is many pictures, so it is packed at a smaller scale unless `--scale` says otherwise.
const ATLAS_SCALE: usize = 2;
const MAX_SCALE: usize = 16;
/// Most seeds in one `--seeds A..B` picture.
const MAX_SEEDS: u64 = 64;
const DEFAULT_OUT: &str = "studio.png";
/// The folder an atlas is written to when no `--out` is given.
const DEFAULT_ATLAS_OUT: &str = ".";

/// A parsed request for one picture.
#[derive(Debug, PartialEq)]
struct Request {
    category: Category,
    kind: String,
    seeds: Vec<u64>,
    lods: Vec<i32>,
    scale: usize,
    night: bool,
    params: Vec<(String, String)>,
    out: String,
}

/// A parsed request for one atlas: every kind of the category at the seeds and levels of detail,
/// packed into `<category>.png` and `<category>.txt` in the folder `out`.
#[derive(Debug, PartialEq)]
struct AtlasRequest {
    category: Category,
    seeds: Vec<u64>,
    lods: Vec<i32>,
    scale: usize,
    night: bool,
    out: String,
}

/// A parsed request for the animation sheet: every action of the figure, four frames of each, for each
/// of some people (`studio animation`).
#[derive(Debug, PartialEq)]
struct AnimationRequest {
    seeds: Vec<u64>,
    size: i32,
    facing: art::people::Facing,
    scale: usize,
    night: bool,
    out: String,
}

/// A parsed request for the sheet of a joined kind: every mask of its neighbour rule.
#[derive(Debug, PartialEq)]
struct JointRequest {
    /// The kind to draw, or `None` for `joints all`: every kind and the gates in one picture.
    kind: Option<art::joint::Kind>,
    seed: u64,
    size: i32,
    scale: usize,
    night: bool,
    out: String,
}

#[derive(Debug, PartialEq)]
enum Command {
    List,
    Draw(Request),
    Atlas(AtlasRequest),
    Joints(JointRequest),
    Animation(AnimationRequest),
}

/// The category with this name, or an error that lists the categories.
fn category_named(name: &str) -> Result<Category, String> {
    CATEGORIES
        .iter()
        .copied()
        .find(|c| c.name() == name)
        .ok_or_else(|| format!("unknown category '{name}'; the categories are: {}", names(CATEGORIES.iter().map(|c| c.name().to_string()))))
}

/// Reads the command line (without the program name).
fn parse(args: &[String]) -> Result<Command, String> {
    if args.is_empty() || args.iter().any(|a| a == "--list") {
        return Ok(Command::List);
    }
    let mut pos: Vec<&str> = Vec::new();
    let mut seed: Option<u64> = None;
    let mut seeds: Option<(u64, u64)> = None;
    let mut lods: Option<Vec<i32>> = None;
    // `--lod all` is resolved once the category is known: the characters have one level more.
    let mut all_levels = false;
    let mut scale: Option<usize> = None;
    let mut night = false;
    let mut params: Vec<(String, String)> = Vec::new();
    let mut out: Option<String> = None;
    let mut atlas: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if !a.starts_with("--") {
            pos.push(a);
            i += 1;
            continue;
        }
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) => (f, Some(v.to_string())),
            None => (a, None),
        };
        if flag == "--night" {
            night = true;
            i += 1;
            continue;
        }
        if !matches!(flag, "--seed" | "--seeds" | "--lod" | "--scale" | "--param" | "--out" | "--atlas") {
            return Err(format!("unknown flag '{flag}'"));
        }
        let value = match inline {
            Some(v) => v,
            None => {
                i += 1;
                args.get(i).cloned().ok_or_else(|| format!("{flag} needs a value"))?
            }
        };
        match flag {
            "--seed" => seed = Some(value.parse().map_err(|_| format!("--seed takes a number, not '{value}'"))?),
            "--seeds" => {
                let bad = || format!("--seeds takes A..B with A <= B and at most {MAX_SEEDS} seeds, not '{value}'");
                let (a, b) = value.split_once("..").ok_or_else(bad)?;
                let (a, b): (u64, u64) = (a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?);
                if a > b || b - a >= MAX_SEEDS {
                    return Err(bad());
                }
                seeds = Some((a, b));
            }
            "--lod" => {
                if value == "all" {
                    all_levels = true;
                } else {
                    let n: i32 = value.parse().map_err(|_| format!("--lod takes a size or 'all', not '{value}'"))?;
                    if !LOD_RANGE.contains(&n) {
                        return Err(format!("--lod takes a size from {} to {}, not {n}", LOD_RANGE.start(), LOD_RANGE.end()));
                    }
                    lods = Some(vec![n]);
                }
            }
            "--scale" => {
                scale = Some(value.parse().ok().filter(|k| (1..=MAX_SCALE).contains(k)).ok_or_else(|| format!("--scale takes 1 to {MAX_SCALE}, not '{value}'"))?);
            }
            "--param" => {
                let (n, v) = value.split_once('=').ok_or_else(|| format!("--param takes name=value, not '{value}'"))?;
                params.push((n.to_string(), v.to_string()));
            }
            "--atlas" => atlas = Some(value),
            _ => out = Some(value),
        }
        i += 1;
    }
    if seed.is_some() && seeds.is_some() {
        return Err("give either --seed or --seeds, not both".to_string());
    }
    let asked_seeds = seed.is_some() || seeds.is_some();
    let seeds: Vec<u64> = match (seed, seeds) {
        (_, Some((a, b))) => (a..=b).collect(),
        (Some(s), None) => vec![s],
        (None, None) => vec![1],
    };
    if let Some(cat_name) = atlas {
        if let Some(extra) = pos.first() {
            return Err(format!("--atlas names the category itself; '{extra}' is not wanted"));
        }
        if !params.is_empty() {
            return Err("--atlas takes no --param: every kind is drawn at its usual pose".to_string());
        }
        let category = category_named(&cat_name)?;
        return Ok(Command::Atlas(AtlasRequest {
            category,
            seeds,
            lods: if all_levels { levels_of(category).to_vec() } else { lods.unwrap_or_else(|| vec![DEFAULT_LOD]) },
            scale: scale.unwrap_or(ATLAS_SCALE),
            night,
            out: out.unwrap_or_else(|| DEFAULT_ATLAS_OUT.to_string()),
        }));
    }
    if pos.first() == Some(&"animation") {
        if pos.len() > 1 {
            return Err(format!("unexpected argument '{}'", pos[1]));
        }
        let mut facing = art::people::Facing::Right;
        for (n, v) in &params {
            facing = match (n.as_str(), v.as_str()) {
                ("facing", "down") => art::people::Facing::Down,
                ("facing", "up") => art::people::Facing::Up,
                ("facing", "left") => art::people::Facing::Left,
                ("facing", "right") => art::people::Facing::Right,
                _ => return Err("animation takes only --param facing=down|up|left|right".to_string()),
            };
        }
        return Ok(Command::Animation(AnimationRequest {
            seeds: if asked_seeds { seeds } else { vec![1, 2, 3, 4] },
            size: lods.as_ref().and_then(|l| l.last().copied()).unwrap_or(DEFAULT_LOD),
            facing,
            scale: scale.unwrap_or(DEFAULT_SCALE),
            night,
            out: out.unwrap_or_else(|| DEFAULT_OUT.to_string()),
        }));
    }
    if pos.first() == Some(&"joints") {
        let lods = if all_levels { LEVELS.to_vec() } else { lods.unwrap_or_else(|| vec![DEFAULT_LOD]) };
        let names_of = || names(art::joint::ALL.iter().map(|k| k.name().to_string()));
        let name = pos.get(1).ok_or_else(|| format!("joints needs a kind: {}", names_of()))?;
        let kind = if *name == "all" {
            None
        } else {
            Some(
                *art::joint::ALL
                    .iter()
                    .find(|k| k.name() == *name)
                    .ok_or_else(|| format!("unknown joint kind '{name}'; the kinds are: {}, all", names_of()))?,
            )
        };
        if pos.len() > 2 {
            return Err(format!("unexpected argument '{}'", pos[2]));
        }
        if !params.is_empty() {
            return Err("joints take no --param: every mask is drawn at its usual pose".to_string());
        }
        return Ok(Command::Joints(JointRequest {
            kind,
            seed: seeds[0],
            size: *lods.last().unwrap_or(&DEFAULT_LOD),
            scale: scale.unwrap_or(if kind.is_none() { 2 } else { DEFAULT_SCALE }),
            night,
            out: out.unwrap_or_else(|| DEFAULT_OUT.to_string()),
        }));
    }
    let category = category_named(pos.first().copied().unwrap_or(""))?;
    let kind_list = kinds(category);
    let kind = match pos.get(1) {
        Some(k) => *k,
        None => return Err(format!("no kind given for {}; its kinds are: {}", category.name(), names(kind_list.iter().map(|(n, _)| n.clone())))),
    };
    if pos.len() > 2 {
        return Err(format!("unexpected argument '{}'", pos[2]));
    }
    let (_, leaf) = kind_list
        .iter()
        .find(|(n, _)| n == kind)
        .ok_or_else(|| format!("unknown kind '{kind}' in {}; its kinds are: {}", category.name(), names(kind_list.iter().map(|(n, _)| n.clone()))))?;
    let allowed = params_of(*leaf);
    for (n, v) in &params {
        let what = format!("{} {kind}", category.name());
        let p = allowed.iter().find(|p| p.name == n).ok_or_else(|| {
            format!("{what} has no parameter '{n}'; its parameters are: {}", names(allowed.iter().map(|p| p.name.to_string())))
        })?;
        if !p.values.contains(&v.as_str()) {
            return Err(format!("{what}: {n} takes {}, not '{v}'", p.values.join(" ")));
        }
        if params.iter().filter(|(m, _)| m == n).count() > 1 {
            return Err(format!("{what}: parameter '{n}' is given twice"));
        }
    }
    Ok(Command::Draw(Request {
        category,
        kind: kind.to_string(),
        seeds,
        lods: if all_levels { levels_of(category).to_vec() } else { lods.unwrap_or_else(|| vec![DEFAULT_LOD]) },
        scale: scale.unwrap_or(DEFAULT_SCALE),
        night,
        params,
        out: out.unwrap_or_else(|| DEFAULT_OUT.to_string()),
    }))
}

/// Comma-separated names, or "none" for an empty list.
fn names(list: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = list.collect();
    if all.is_empty() {
        "none".to_string()
    } else {
        all.join(", ")
    }
}

/// Every category, its kinds and their parameters with the allowed values.
fn listing() -> String {
    let mut s = String::from("categories, kinds and parameters (--param name=value, values after the name)\n");
    for cat in CATEGORIES {
        let _ = writeln!(s, "{}", cat.name());
        for (kind, leaf) in kinds(cat) {
            let _ = writeln!(s, "  {kind}");
            for p in params_of(leaf) {
                let _ = writeln!(s, "    {}: {}", p.name, p.values.join(" "));
            }
        }
    }
    s.push_str("every kind also takes --seed N or --seeds A..B, --lod L (a size) or --lod all (16 and 32; the characters also 64),\n");
    let _ = writeln!(s, "--scale 1..{MAX_SCALE}, --night (the night palette) and --out PATH (default {DEFAULT_OUT}).");
    let _ = writeln!(s, "--atlas <category> --out DIR writes DIR/<category>.png and DIR/<category>.txt, the category packed (default folder {DEFAULT_ATLAS_OUT}).");
    let _ = writeln!(s, "joints <kind|all> [--seed N] [--lod L] [--out PATH] writes the sheet of every joint of a kind ({}), or of all of them and the gates.", names(art::joint::ALL.iter().map(|k| k.name().to_string())));
    s
}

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
    for cat in CATEGORIES {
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
mod tests {
    use super::*;
    use art::asset::{draw_tile, kind_name};
    use art::people::Person;

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    fn draw_request(s: &str) -> Request {
        match parse(&words(s)) {
            Ok(Command::Draw(r)) => r,
            other => panic!("'{s}' should draw, got {other:?}"),
        }
    }

    #[test]
    fn a_joint_sheet_is_asked_by_kind_and_refused_when_unknown() {
        match parse(&words("joints fence --seed 3 --out x.png")) {
            Ok(Command::Joints(r)) => {
                assert_eq!((r.kind, r.seed, r.out.as_str()), (Some(art::joint::Kind::Fence), 3, "x.png"));
                assert_eq!(art::joint::sheet(r.kind.unwrap(), r.seed, r.size).len(), 22);
            }
            other => panic!("joints fence should draw, got {other:?}"),
        }
        assert!(matches!(parse(&words("joints river")), Ok(Command::Joints(_))));
        assert!(matches!(parse(&words("joints all")), Ok(Command::Joints(JointRequest { kind: None, .. }))));
        assert!(parse(&words("joints moat")).is_err(), "no such kind");
        assert!(parse(&words("joints")).is_err(), "a kind is needed");
    }

    #[test]
    fn the_list_names_every_category() {
        let text = listing();
        for cat in CATEGORIES {
            assert!(text.lines().any(|l| l == cat.name()), "no line for {}", cat.name());
            for (kind, _) in kinds(cat) {
                assert!(text.lines().any(|l| l == format!("  {kind}")), "no line for {kind}");
            }
        }
        assert_eq!(parse(&[]), Ok(Command::List));
        assert_eq!(parse(&words("--list")), Ok(Command::List));
    }

    #[test]
    fn the_same_arguments_write_the_same_bytes() {
        for line in [
            "lighting lamp --seeds 1..6 --night",
            "characters figure --seed 3 --lod all --param build=stocky --param step=all",
            "particles smoke --param step=all --scale 2",
            "architecture fence --seeds 2..4 --lod 16",
        ] {
            let a = render(&draw_request(line));
            let b = render(&draw_request(line));
            let (pa, pb) = (art::png::encode_rgb(a.w as u32, a.h as u32, &a.rgb), art::png::encode_rgb(b.w as u32, b.h as u32, &b.rgb));
            assert_eq!(pa, pb, "'{line}' drew different bytes");
            assert_eq!(&pa[1..4], b"PNG");
        }
    }

    #[test]
    fn an_atlas_takes_a_category_and_no_kind() {
        match parse(&words("--atlas items --out D:/x --seeds 1..2 --lod all")) {
            Ok(Command::Atlas(r)) => {
                assert_eq!(r.category, Category::Items);
                assert_eq!((r.seeds, r.lods, r.out, r.scale), (vec![1, 2], vec![16, 32], "D:/x".to_string(), ATLAS_SCALE));
            }
            other => panic!("an atlas should parse, got {other:?}"),
        }
        assert!(parse(&words("--atlas items crate")).unwrap_err().contains("not wanted"));
        assert!(parse(&words("--atlas items --param step=1")).unwrap_err().contains("no --param"));
        assert!(parse(&words("--atlas nonsense")).unwrap_err().contains("terrain"));
    }

    #[test]
    fn a_bad_name_is_refused() {
        let err = |s: &str| parse(&words(s)).expect_err(s);
        let e = err("nonsense lamp");
        assert!(e.contains("terrain") && e.contains("lighting"), "{e}");
        let e = err("lighting nonsense");
        assert!(e.contains("lamp") && e.contains("torch"), "{e}");
        let e = err("characters figure --param hat=1");
        assert!(e.contains("build") && e.contains("facing"), "{e}");
        let e = err("characters figure --param build=tiny");
        assert!(e.contains("slight"), "{e}");
        assert!(err("characters portrait --param facing=up").contains("no parameter 'facing'"));
        assert!(err("creatures boar --seed 1 --seeds 1..2").contains("either"));
        assert!(err("creatures boar --seeds 5..2").contains("A <= B"));
        assert!(err("creatures boar --scale 0").contains("--scale"));
        assert!(err("creatures boar --lod 4").contains("--lod"));
        assert!(err("items crate --param step=1").contains("no parameter 'step'"));
        assert!(err("items crate --param step=1 --param step=2").contains("no parameter 'step'"));
        assert!(err("creatures boar --bogus").contains("--bogus"));
    }

    #[test]
    fn every_category_draws_by_name() {
        for cat in CATEGORIES {
            for leaf in cat.leaves() {
                let name = kind_name(leaf);
                let pic = render(&draw_request(&format!("{} {name}", cat.name())));
                assert!(pic.w > 0 && pic.h > 0, "{} {name} drew nothing", cat.name());
                assert_eq!(pic.rgb.len(), pic.w * pic.h * 3);
            }
        }
        for leaf in art::all_leaves() {
            let who = Person::from_seed(5);
            assert_eq!(draw_tile(leaf, &who, 5, 32), art::draw(leaf, 5, 32), "{leaf:?} is drawn differently");
        }
    }
}
