//! Where a package is, how it is read, and how its problems are printed.

use std::path::{Path, PathBuf};

use lingua_compiler::{check, load, Diag, Legend, Package};

use crate::json;

/// The package folder `ROOT/languages/LANG`. ROOT is `--root`, or else the nearest folder at or above the current
/// one that has a `languages` folder. A folder without a `manifest.ron` is an unreadable package.
pub fn folder(root: Option<&Path>, lang: &str) -> Result<PathBuf, String> {
    let root = match root {
        Some(root) => root.to_path_buf(),
        None => discover()?,
    };
    let dir = root.join("languages").join(lang);
    let manifest = dir.join("manifest.ron");
    if !manifest.is_file() {
        return Err(format!("cannot read {}", manifest.display()));
    }
    Ok(dir)
}

fn discover() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot read the current folder: {e}"))?;
    here.ancestors()
        .find(|dir| dir.join("languages").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| "no languages folder at or above the current folder; give --root DIR".to_string())
}

/// The package read, its legend read, and checked: what `compile` and `validate` work on.
pub fn checked(dir: &Path) -> Result<(Package, Legend), Vec<Diag>> {
    let package = load(dir)?;
    let legend = Legend::read(&package.root.join(&package.manifest.legend))?;
    let problems = check(&package, &legend);
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok((package, legend))
}

/// Prints the problems: one line each, or with `as_json` one object `{"ok":..,"problems":[..]}`. Without problems a
/// plain run prints `ok`.
pub fn print_problems(problems: &[Diag], as_json: bool) {
    if as_json {
        let items: Vec<String> = problems
            .iter()
            .map(|problem| {
                json::object(&[
                    ("file", json::string(&problem.file)),
                    ("line", problem.line.to_string()),
                    ("message", json::string(&problem.message)),
                ])
            })
            .collect();
        let ok = problems.is_empty().to_string();
        println!("{}", json::object(&[("ok", ok), ("problems", json::array(&items))]));
    } else if problems.is_empty() {
        println!("ok");
    } else {
        for problem in problems {
            println!("{problem}");
        }
    }
}
