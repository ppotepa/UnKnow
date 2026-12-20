//! The value of a `recipe` line, read once into a typed [`Spec`]: the check of `source.rs` and the
//! generator of `tables.rs` both go through [`parse`], so the file that is accepted is the file
//! that is emitted. The line is `in*n,in*n>out*n[;tool=KIND][;minutes=M][;wear=W][;oven]`
//! (`world/FORMAT.md`, "Professions and recipes").
//!
//! The rules, each with the reason the game's code has for it:
//! - at least one item goes in: the ledger gives what a recipe makes the owner and the spot of its
//!   first input, and nothing is made from nothing;
//! - at least one item comes out; a list has at most 255 items (`MAX_ITEMS`): a saved game writes the
//!   length of a list as one byte;
//! - a kind is taken once and made once (`wood*2`, not `wood*1,wood*1`; never summed silently); a kind that is
//!   the tool is not taken;
//! - every count is a whole number from 1 up to 65535, written in digits only; `minutes` up to
//!   65535, `wear` up to 255; an option is written at most once.
//!
//! This file is compiled twice, as a module of the crate and as a module of the build script, so it
//! refers only to `crate::source`. It is pure: no floating point, no hash map, no file, no clock.

use crate::source::not_known;

/// The most items on one side of a recipe: a save keeps the length of the list in one byte.
pub const MAX_ITEMS: usize = 255;
/// The most recipes: a save names a recipe by one byte, so its codes are 0 to 255.
pub const MAX_RECIPES: usize = 256;

/// A recipe line as it is written, with its kinds borrowed from the line.
#[derive(Debug, PartialEq, Eq)]
pub struct Spec<'a> {
    pub inputs: Vec<(&'a str, u16)>,
    pub tool: Option<&'a str>,
    pub outputs: Vec<(&'a str, u16)>,
    pub minutes: u16,
    pub wear: u8,
    pub oven: bool,
}

/// What is wrong with the value of a recipe line, or the recipe it says. Each kind is one of `kinds`.
pub fn parse<'a>(value: &'a str, kinds: &[&str]) -> Result<Spec<'a>, String> {
    let mut parts = value.split(';');
    let head = parts.next().unwrap_or("");
    let Some((ins, outs)) = head.split_once('>') else {
        return Err("a recipe is written `recipe bake = flour*1,wood*1>loaf*3;minutes=45;oven`: the items in, `>`, the items out, then options".into());
    };
    if outs.contains('>') {
        return Err("a recipe has one `>`: the items in before it, the items out after it".into());
    }
    let inputs = items(ins, "takes", "before", kinds)?;
    let outputs = items(outs, "makes", "after", kinds)?;
    once(&inputs, "taken", "before")?;
    once(&outputs, "made", "after")?;
    let mut spec = Spec { inputs, tool: None, outputs, minutes: 0, wear: 0, oven: false };
    let mut seen: Vec<&str> = vec![];
    for opt in parts {
        let (key, val) = match opt.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (opt, None),
        };
        if seen.contains(&key) {
            return Err(format!("`{key}` is written twice in one recipe"));
        }
        seen.push(key);
        match (key, val) {
            ("tool", Some(k)) if kinds.contains(&k) => spec.tool = Some(k),
            ("tool", Some(k)) => return Err(not_known("item kind", k, kinds)),
            ("minutes", Some(m)) => spec.minutes = whole(m).ok_or("`minutes` is a whole number from 0 to 65535")?,
            ("wear", Some(w)) => spec.wear = whole(w).ok_or("`wear` is a whole number from 0 to 255")?,
            ("oven", None) => spec.oven = true,
            _ => return Err(format!("`{opt}` is no option of a recipe; they are `tool=KIND`, `minutes=M`, `wear=W` and `oven`")),
        }
    }
    if let Some(tool) = spec.tool {
        if spec.inputs.iter().any(|(k, _)| *k == tool) {
            return Err(format!("`{tool}` is both the tool and an item that goes in; a tool is not used up, so name another kind for one of them"));
        }
    }
    Ok(spec)
}

/// A kind stands once on one side: `did` is "taken" or "made", `side` says which side of `>` the list is on.
fn once(list: &[(&str, u16)], did: &str, side: &str) -> Result<(), String> {
    for (i, (kind, _)) in list.iter().enumerate() {
        if list[..i].iter().any(|(k, _)| k == kind) {
            return Err(format!("`{kind}` is {did} twice {side} `>`; write it once, as `{kind}*2`"));
        }
    }
    Ok(())
}

/// A whole number written in digits only (`+3` and ` 3` are not), if it fits the type.
fn whole<T: std::str::FromStr>(s: &str) -> Option<T> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// One side of a recipe, `kind*n,kind*n`: at least one item, none empty, at most `MAX_ITEMS`.
/// `verb` and `side` only word the message.
fn items<'a>(text: &'a str, verb: &str, side: &str, kinds: &[&str]) -> Result<Vec<(&'a str, u16)>, String> {
    if text.is_empty() {
        return Err(format!("a recipe {verb} something: write the items it {verb} {side} `>`, as `wood*2`"));
    }
    let mut out = vec![];
    for item in text.split(',') {
        if item.is_empty() {
            return Err(format!("the items {side} `>` have an empty place: a comma at the start, at the end or twice in a row"));
        }
        out.push(one(item, kinds)?);
    }
    if out.len() > MAX_ITEMS {
        return Err(format!("a recipe has at most {MAX_ITEMS} items on one side: a save keeps the length of the list in one byte"));
    }
    Ok(out)
}

/// One item, `wood*2`: a kind of `kinds` and a whole number from 1 to 65535.
fn one<'a>(item: &'a str, kinds: &[&str]) -> Result<(&'a str, u16), String> {
    let Some((kind, n)) = item.split_once('*') else {
        return Err(format!("`{item}` is no item of a recipe; write `kind*number`, as `wood*2`"));
    };
    let Some(n) = whole::<u16>(n).filter(|n| *n > 0) else {
        return Err(format!("the number of `{item}` is a whole number from 1 to 65535"));
    };
    if kinds.contains(&kind) {
        Ok((kind, n))
    } else {
        Err(not_known("item kind", kind, kinds))
    }
}
