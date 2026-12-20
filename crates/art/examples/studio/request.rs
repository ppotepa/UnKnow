//! Reading the command line of the studio into requests, and the listing of what can be asked.

use art::asset::{kinds, levels_of, params_of, LEVELS, LOD_RANGE};
use art::{Category, CATEGORIES};
use std::fmt::Write as _;


/// The size drawn when no `--lod` is given: the large level of the sheets.
pub(crate) const DEFAULT_LOD: i32 = 32;
/// Tiles in one row before the picture wraps to the next row.
pub(crate) const PER_ROW: usize = 8;
/// Frame pixels between tiles and at the edges.
pub(crate) const PAD: i32 = 4;
/// Frame pixels of the caption line above the tiles (an 8-pixel glyph and a margin).
pub(crate) const CAPTION_H: i32 = 12;
pub(crate) const GLYPH: i32 = 8;
pub(crate) const DEFAULT_SCALE: usize = 4;
/// An atlas is many pictures, so it is packed at a smaller scale unless `--scale` says otherwise.
pub(crate) const ATLAS_SCALE: usize = 2;
pub(crate) const MAX_SCALE: usize = 16;
/// Most seeds in one `--seeds A..B` picture.
pub(crate) const MAX_SEEDS: u64 = 64;
pub(crate) const DEFAULT_OUT: &str = "studio.png";
/// The folder an atlas is written to when no `--out` is given.
pub(crate) const DEFAULT_ATLAS_OUT: &str = ".";

/// A parsed request for one picture.
#[derive(Debug, PartialEq)]
pub(crate) struct Request {
    pub(crate) category: Category,
    pub(crate) kind: String,
    pub(crate) seeds: Vec<u64>,
    pub(crate) lods: Vec<i32>,
    pub(crate) scale: usize,
    pub(crate) night: bool,
    pub(crate) params: Vec<(String, String)>,
    pub(crate) out: String,
}

/// A parsed request for one atlas: every kind of the category at the seeds and levels of detail,
/// packed into `<category>.png` and `<category>.txt` in the folder `out`.
#[derive(Debug, PartialEq)]
pub(crate) struct AtlasRequest {
    pub(crate) category: Category,
    pub(crate) seeds: Vec<u64>,
    pub(crate) lods: Vec<i32>,
    pub(crate) scale: usize,
    pub(crate) night: bool,
    pub(crate) out: String,
}

/// A parsed request for the animation sheet: every action of the figure, four frames of each, for each
/// of some people (`studio animation`).
#[derive(Debug, PartialEq)]
pub(crate) struct AnimationRequest {
    pub(crate) seeds: Vec<u64>,
    pub(crate) size: i32,
    pub(crate) facing: art::people::Facing,
    pub(crate) scale: usize,
    pub(crate) night: bool,
    pub(crate) out: String,
}

/// A parsed request for the sheet of a joined kind: every mask of its neighbour rule.
#[derive(Debug, PartialEq)]
pub(crate) struct JointRequest {
    /// The kind to draw, or `None` for `joints all`: every kind and the gates in one picture.
    pub(crate) kind: Option<art::joint::Kind>,
    pub(crate) seed: u64,
    pub(crate) size: i32,
    pub(crate) scale: usize,
    pub(crate) night: bool,
    pub(crate) out: String,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    List,
    Draw(Request),
    Atlas(AtlasRequest),
    Joints(JointRequest),
    Animation(AnimationRequest),
}

/// The category with this name, or an error that lists the categories.
pub(crate) fn category_named(name: &str) -> Result<Category, String> {
    CATEGORIES
        .iter()
        .copied()
        .find(|c| c.name() == name)
        .ok_or_else(|| format!("unknown category '{name}'; the categories are: {}", names(CATEGORIES.iter().map(|c| c.name().to_string()))))
}

/// Reads the command line (without the program name).
pub(crate) fn parse(args: &[String]) -> Result<Command, String> {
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
pub(crate) fn names(list: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = list.collect();
    if all.is_empty() {
        "none".to_string()
    } else {
        all.join(", ")
    }
}

/// Every category, its kinds and their parameters with the allowed values.
pub(crate) fn listing() -> String {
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
