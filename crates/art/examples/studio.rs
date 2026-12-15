//! The asset studio: shows any asset of the art crate by category, kind, seed and parameters, and
//! writes it as a PNG on the category's usual background, with a caption line of what was drawn.
//!
//! Usage (see the studio section of `crates/art/src/lib.rs`):
//!   cargo run -p art --example studio -- <category> <kind> [--seed N] [--seeds A..B] [--lod L|all]
//!       [--scale K] [--night] [--param name=value ...] [--out PATH]
//!   cargo run -p art --example studio            (or with --list): every category, kind and parameter.
//! A bad name or value prints the list and exits with status 2.

use art::people::{self, Accessory, Age, BodyWear, Build, Clothing, Facing, HairStyle, Held, HeadWear, Person};
use art::scene::put;
use art::{Category, Leaf, CATEGORIES};
use platform::Frame;
use present::palette::{self, Palette};
use present::Canvas;
use std::fmt::Write as _;
use std::path::Path;

/// Native sizes of the two levels of detail of the category sheets; `--lod all` draws both.
const LEVELS: [i32; 2] = [16, 32];
/// The size drawn when no `--lod` is given: the large level of the sheets.
const DEFAULT_LOD: i32 = 32;
/// Smallest and largest native size accepted by `--lod`.
const LOD_RANGE: std::ops::RangeInclusive<i32> = 8..=256;
/// Tiles in one row before the picture wraps to the next row.
const PER_ROW: usize = 8;
/// Frame pixels between tiles and at the edges.
const PAD: i32 = 4;
/// Frame pixels of the caption line above the tiles (an 8-pixel glyph and a margin).
const CAPTION_H: i32 = 12;
const GLYPH: i32 = 8;
const DEFAULT_SCALE: usize = 4;
const MAX_SCALE: usize = 16;
/// Most seeds in one `--seeds A..B` picture.
const MAX_SEEDS: u64 = 64;
const DEFAULT_OUT: &str = "studio.png";

/// A parameter of a kind and the values it accepts.
struct Param {
    name: &'static str,
    values: &'static [&'static str],
}

const DIGITS: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7"];
const SKINS: &[&str] = &["0", "1", "2", "3"];
const FRAMES: &[&str] = &["0", "1", "2", "3", "all"];

static FACING: Param = Param { name: "facing", values: &["down", "up", "left", "right"] };
static STEP: Param = Param { name: "step", values: FRAMES };

/// The description of a person, the parameters of the figure and of the portrait.
static PERSON: [Param; 13] = [
    Param { name: "build", values: &["slight", "average", "stocky"] },
    Param { name: "age", values: &["child", "adult", "old"] },
    Param { name: "skin", values: SKINS },
    Param { name: "hair_style", values: &["bald", "short", "long", "tied", "curly"] },
    Param { name: "hair", values: DIGITS },
    Param { name: "beard", values: &["yes", "no"] },
    Param { name: "clothing", values: &["tunic", "coat", "dress", "robe"] },
    Param { name: "cloth", values: DIGITS },
    Param { name: "held", values: &["nothing", "axe", "spear", "knife", "bow", "basket"] },
    Param { name: "head", values: &["bare", "hat", "helmet", "hood"] },
    Param { name: "head_color", values: DIGITS },
    Param { name: "body", values: &["nothing", "jerkin", "mail"] },
    Param { name: "accessory", values: &["nothing", "pouch", "scarf"] },
];

/// The parameters a leaf takes: a figure its facing, frame and person; a portrait its person;
/// a kind with frames its frame; every other kind none.
fn params_of(leaf: Leaf) -> Vec<&'static Param> {
    match leaf {
        Leaf::Figure(..) => [&FACING, &STEP].into_iter().chain(PERSON.iter()).collect(),
        Leaf::Portrait => PERSON.iter().collect(),
        other if other.frames() > 1 => vec![&STEP],
        _ => Vec::new(),
    }
}

/// The name of a leaf's kind: its variant, lower case, without the carried numbers.
fn kind_name(leaf: Leaf) -> String {
    let full = match leaf {
        Leaf::Ground(k) => format!("{k:?}"),
        Leaf::Plant(k) => format!("{k:?}"),
        Leaf::Building(k) => format!("{k:?}"),
        Leaf::Figure(..) => "figure".to_string(),
        Leaf::Portrait => "portrait".to_string(),
        Leaf::Beast(k, _) => format!("{k:?}"),
        Leaf::Thing(k) => format!("{k:?}"),
        Leaf::Effect(k, _) => format!("{k:?}"),
        Leaf::Light(k, _) => format!("{k:?}"),
        Leaf::Particle(k, _) => format!("{k:?}"),
        Leaf::Piece(k) => format!("{k:?}"),
    };
    full.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_lowercase()
}

/// The kinds of a category, each once, with a leaf of that kind.
fn kinds(cat: Category) -> Vec<(String, Leaf)> {
    let mut out: Vec<(String, Leaf)> = Vec::new();
    for leaf in cat.leaves() {
        let name = kind_name(leaf);
        if !out.iter().any(|(n, _)| *n == name) {
            out.push((name, leaf));
        }
    }
    out
}

/// The leaf of a kind as the category lists it, when the kind exists.
fn base_leaf(cat: Category, kind: &str) -> Option<Leaf> {
    kinds(cat).into_iter().find(|(n, _)| n == kind).map(|(_, leaf)| leaf)
}

/// The palette, background and ink of a category's usual picture, as the category sheets draw it.
fn look(cat: Category) -> (usize, u8, u8) {
    match cat {
        Category::Lighting => (3, palette::GRASS, palette::PAPER),
        Category::Interface => (0, palette::SHADE, palette::INK),
        _ => (0, palette::GRASS, palette::INK),
    }
}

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

#[derive(Debug, PartialEq)]
enum Command {
    List,
    Draw(Request),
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
    let mut scale = DEFAULT_SCALE;
    let mut night = false;
    let mut params: Vec<(String, String)> = Vec::new();
    let mut out = DEFAULT_OUT.to_string();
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
        if !matches!(flag, "--seed" | "--seeds" | "--lod" | "--scale" | "--param" | "--out") {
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
                lods = Some(if value == "all" {
                    LEVELS.to_vec()
                } else {
                    let n: i32 = value.parse().map_err(|_| format!("--lod takes a size or 'all', not '{value}'"))?;
                    if !LOD_RANGE.contains(&n) {
                        return Err(format!("--lod takes a size from {} to {}, not {n}", LOD_RANGE.start(), LOD_RANGE.end()));
                    }
                    vec![n]
                });
            }
            "--scale" => {
                scale = value.parse().ok().filter(|k| (1..=MAX_SCALE).contains(k)).ok_or_else(|| format!("--scale takes 1 to {MAX_SCALE}, not '{value}'"))?;
            }
            "--param" => {
                let (n, v) = value.split_once('=').ok_or_else(|| format!("--param takes name=value, not '{value}'"))?;
                params.push((n.to_string(), v.to_string()));
            }
            _ => out = value,
        }
        i += 1;
    }
    if seed.is_some() && seeds.is_some() {
        return Err("give either --seed or --seeds, not both".to_string());
    }
    let cat_name = pos.first().copied().unwrap_or("");
    let category = CATEGORIES
        .iter()
        .copied()
        .find(|c| c.name() == cat_name)
        .ok_or_else(|| format!("unknown category '{cat_name}'; the categories are: {}", names(CATEGORIES.iter().map(|c| c.name().to_string()))))?;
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
    let seeds = match (seed, seeds) {
        (_, Some((a, b))) => (a..=b).collect(),
        (Some(s), None) => vec![s],
        (None, None) => vec![1],
    };
    Ok(Command::Draw(Request {
        category,
        kind: kind.to_string(),
        seeds,
        lods: lods.unwrap_or_else(|| vec![DEFAULT_LOD]),
        scale,
        night,
        params,
        out,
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
    s.push_str("every kind also takes --seed N or --seeds A..B, --lod L (a size) or --lod all (16 and 32),\n");
    let _ = writeln!(s, "--scale 1..{MAX_SCALE}, --night (the night palette) and --out PATH (default {DEFAULT_OUT}).");
    s
}

/// Sets one person's value from a validated parameter value; the figure's facing and frame are not
/// the person's.
fn apply_person(p: &mut Person, name: &str, v: &str) {
    let num = || v.parse::<u8>().unwrap_or(0);
    match name {
        "build" => p.build = pick(v, &[("slight", Build::Slight), ("average", Build::Average), ("stocky", Build::Stocky)]),
        "age" => p.age = pick(v, &[("child", Age::Child), ("adult", Age::Adult), ("old", Age::Old)]),
        "skin" => p.skin = num(),
        "hair_style" => {
            p.hair_style = pick(
                v,
                &[
                    ("bald", HairStyle::Bald),
                    ("short", HairStyle::Short),
                    ("long", HairStyle::Long),
                    ("tied", HairStyle::Tied),
                    ("curly", HairStyle::Curly),
                ],
            )
        }
        "hair" => p.hair = num(),
        "beard" => p.beard = v == "yes",
        "clothing" => {
            p.clothing = pick(v, &[("tunic", Clothing::Tunic), ("coat", Clothing::Coat), ("dress", Clothing::Dress), ("robe", Clothing::Robe)])
        }
        "cloth" => p.cloth = num(),
        "held" => {
            p.held = pick(
                v,
                &[("nothing", Held::Nothing), ("axe", Held::Axe), ("spear", Held::Spear), ("knife", Held::Knife), ("bow", Held::Bow), ("basket", Held::Basket)],
            )
        }
        "head" => p.head = pick(v, &[("bare", HeadWear::Bare), ("hat", HeadWear::Hat), ("helmet", HeadWear::Helmet), ("hood", HeadWear::Hood)]),
        "head_color" => p.head_color = num(),
        "body" => p.body = pick(v, &[("nothing", BodyWear::Nothing), ("jerkin", BodyWear::Jerkin), ("mail", BodyWear::Mail)]),
        "accessory" => {
            p.accessory = pick(v, &[("nothing", Accessory::Nothing), ("pouch", Accessory::Pouch), ("scarf", Accessory::Scarf)])
        }
        _ => {}
    }
}

/// The option named by a value; the values were checked against the parameter's list first.
fn pick<T: Copy>(v: &str, options: &[(&str, T)]) -> T {
    options.iter().find(|(n, _)| *n == v).map_or(options[0].1, |(_, t)| *t)
}

/// The person of a seed with the person parameters of the request applied.
fn person(seed: u64, params: &[(String, String)]) -> Person {
    let mut p = Person::from_seed(seed);
    for (n, v) in params {
        apply_person(&mut p, n, v);
    }
    p
}

/// The leaf at a facing and a frame; kinds without facings or frames are unchanged.
fn at(leaf: Leaf, facing: Facing, step: u8) -> Leaf {
    match leaf {
        Leaf::Figure(..) => Leaf::Figure(facing, step),
        Leaf::Beast(k, _) => Leaf::Beast(k, step),
        Leaf::Effect(k, _) => Leaf::Effect(k, step),
        Leaf::Light(k, _) => Leaf::Light(k, step),
        Leaf::Particle(k, _) => Leaf::Particle(k, step),
        other => other,
    }
}

/// One picture of a leaf at a seed and a native size. A person is drawn from its parameters; every
/// other leaf is drawn exactly as `art::draw` draws it.
fn draw_tile(leaf: Leaf, who: &Person, seed: u64, lod: i32) -> art::Cell {
    match leaf {
        Leaf::Figure(facing, step) => people::figure(who, facing, step, seed, lod),
        Leaf::Portrait => people::portrait(who, seed, lod * 2),
        other => art::draw(other, seed, lod),
    }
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
    let get = |name: &str| req.params.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
    let facing = match get("facing") {
        Some("up") => Facing::Up,
        Some("left") => Facing::Left,
        Some("right") => Facing::Right,
        _ => Facing::Down,
    };
    let steps: Vec<u8> = if leaf.frames() > 1 {
        match get("step") {
            Some("all") => (0..leaf.frames()).collect(),
            Some(n) => vec![n.parse().unwrap_or(0)],
            None => vec![0],
        }
    } else {
        vec![0]
    };
    let mut tiles: Vec<art::Cell> = Vec::new();
    for &seed in &req.seeds {
        let who = person(seed, &req.params);
        for &lod in &req.lods {
            for &step in &steps {
                tiles.push(draw_tile(at(leaf, facing, step), &who, seed, lod));
            }
        }
    }
    let slot_w = tiles.iter().map(|c| c.w).max().unwrap_or(1) + PAD;
    let slot_h = tiles.iter().map(|c| c.h).max().unwrap_or(1) + PAD;
    let cols = tiles.len().min(PER_ROW) as i32;
    let rows = tiles.len().div_ceil(PER_ROW) as i32;
    let caption = caption(req);
    let (usual, background, ink) = look(req.category);
    let pal: &Palette = if req.night { &palette::PALETTES[3] } else { &palette::PALETTES[usual] };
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
    let scale = req.scale;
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args) {
        Ok(Command::List) => print!("{}", listing()),
        Ok(Command::Draw(req)) => {
            let pic = render(&req);
            let bytes = art::png::encode_rgb(pic.w as u32, pic.h as u32, &pic.rgb);
            if let Some(dir) = Path::new(&req.out).parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).expect("create the folder");
            }
            std::fs::write(&req.out, bytes).expect("write the picture");
            println!("wrote {} ({} x {}): {}", req.out, pic.w, pic.h, pic.caption);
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
