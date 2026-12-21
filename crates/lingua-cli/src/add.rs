//! What `words add` and `constructions add` share: a file of the package is read, one item is put after the last item of
//! a list in it, and the package is checked from disk. A file the item breaks is written back as it was, byte for byte,
//! and the problems are printed. A dry run writes nothing.

use std::fs;
use std::path::Path;

use crate::json;
use crate::package;

/// The item put into a file: the file as the package shows it, the line the item starts at, and the item's text.
pub struct Placed {
    pub file: String,
    pub line: u32,
    pub item: String,
}

/// The text of a file of the package, as it is on disk.
pub fn read(dir: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(dir.join(rel)).map_err(|error| format!("cannot read {rel}: {error}"))
}

/// A text as a RON string: in quotes, with `\` and `"` escaped.
pub fn ron_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The text with an item put after the last item of the list that `opener` opens. The list is the lines from the one that
/// holds `opener` to the first later line at the same indent that starts with `]`. `item` gets the indent the list's items
/// have and gives the item's text; the item is put in as its own lines. A last item with no comma gets one. Returns the new
/// text, the line the item starts at, and the item's text.
pub fn insert(text: &str, opener: &str, item: impl Fn(&str) -> String) -> Result<(String, u32, String), String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let open = lines
        .iter()
        .position(|line| {
            let start = line.trim_start();
            !start.starts_with("//") && start.contains(opener)
        })
        .ok_or_else(|| format!("no list {opener} in the file"))?;
    if lines[open].contains(']') {
        return Err(format!("the list {opener} is written on one line"));
    }
    let open_indent = indent_of(&lines[open]);
    let close = (open + 1..lines.len())
        .find(|&i| indent_of(&lines[i]) == open_indent && lines[i].trim_start().starts_with(']'))
        .ok_or_else(|| format!("the list {opener} is not closed"))?;
    let last = (open + 1..close).rev().find(|&i| {
        let body = lines[i].trim();
        !body.is_empty() && !body.starts_with("//")
    });
    let indent = match last {
        Some(j) => {
            if !lines[j].trim_end().ends_with(',') {
                lines[j] = format!("{},", lines[j].trim_end());
            }
            lines[j][..indent_of(&lines[j])].to_string()
        }
        None => " ".repeat(open_indent + 4),
    };
    let rendered = item(&indent);
    lines.splice(close..close, rendered.lines().map(str::to_string));
    let mut out = lines.join(eol);
    if text.ends_with('\n') {
        out.push_str(eol);
    }
    Ok((out, close as u32 + 1, rendered))
}

/// The answer of a command that writes: the text it prints and its exit code, or a bad use as `Err`.
pub fn print(answer: Result<(i32, String), String>) -> i32 {
    match answer {
        Ok((code, text)) => {
            print!("{text}");
            code
        }
        Err(message) => {
            eprintln!("lingua: {message}");
            2
        }
    }
}

/// Writes `new` as the file `rel` and checks the package from disk. A package the item breaks gets `old` back, byte for
/// byte, and its problems are the answer (exit 1). A dry run writes nothing and only reports the item.
pub fn finish(
    dir: &Path,
    rel: &str,
    old: &str,
    new: &str,
    placed: &Placed,
    dry_run: bool,
    as_json: bool,
) -> Result<(i32, String), String> {
    if dry_run {
        return Ok((0, report(placed, true, as_json)));
    }
    fs::write(dir.join(rel), new).map_err(|error| format!("cannot write {rel}: {error}"))?;
    match package::checked(dir) {
        Ok(_) => Ok((0, report(placed, false, as_json))),
        Err(problems) => {
            fs::write(dir.join(rel), old).map_err(|error| format!("cannot restore {rel}: {error}"))?;
            Ok((1, package::problems_text(&problems, as_json)))
        }
    }
}

/// What an add prints: the place and the item, plain or as one JSON object.
pub fn report(placed: &Placed, dry_run: bool, as_json: bool) -> String {
    if as_json {
        let fields = [
            ("ok", "true".to_string()),
            ("dry_run", dry_run.to_string()),
            ("file", json::string(&placed.file)),
            ("line", placed.line.to_string()),
            ("row", json::string(&placed.item)),
        ];
        format!("{}\n", json::object(&fields))
    } else {
        let head = if dry_run { "dry run" } else { "added" };
        format!("{head}\t{}:{}\n{}\n", placed.file, placed.line, placed.item)
    }
}
