//! Finds the files of the world, checks them, and lists them for the crate to hold.
//!
//! A mistake in a data file stops the build here and names the file and the line. Nothing is read
//! from disk when the game runs: every file is compiled in.

use std::path::{Path, PathBuf};
use std::{env, fs};

#[allow(dead_code)]
#[path = "src/forms.rs"]
mod forms;
#[allow(dead_code)]
#[path = "src/recipe.rs"]
mod recipe;
#[allow(dead_code)]
#[path = "src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "src/tables.rs"]
mod tables;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// The rules a plain `Source::read` checks with. The build script has none: the tables it writes are constants of the
/// library, so here the one check that spells a verb's "-ing" form is left to the library and its tests.
fn rules_of_forms() -> Option<forms::Morph> {
    None
}

/// The English package folder, relative to this package; its compiler writes the tables of the rules of forms that
/// `lingua` includes too, so that the lexicon of the world makes the forms the language does.
const PACKAGE: &str = "../../languages/en";

/// Writes `morph_rules.rs`, the constant tables of the regular forms, into `out_dir`.
fn english_morph(out_dir: &Path) {
    // (the tables are written here and cannot be read back in the same program: see `rules_of_forms`)
    let dir = Path::new(PACKAGE);
    println!("cargo:rerun-if-changed={PACKAGE}");
    for path in lingua_compiler::inputs(dir) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    fn show(what: &str, found: Vec<lingua_compiler::Diag>) -> ! {
        panic!("{what}: {}", found.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n"))
    }
    let package = lingua_compiler::load(dir).unwrap_or_else(|e| show("load the English package", e));
    let legend = lingua_compiler::Legend::read(&dir.join(&package.manifest.legend)).unwrap_or_else(|e| show("read the MCL legend", e));
    let tables = lingua_compiler::emit::rust(&package, &legend).unwrap_or_else(|e| show("write the tables of the English package", e));
    let (_, text) = tables.into_iter().find(|(name, _)| name == "morph_rules.rs").expect("the English package has rules of forms");
    let dest = out_dir.join("morph_rules.rs");
    fs::write(&dest, text).unwrap_or_else(|e| panic!("{}: {e}", dest.display()));
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let world = manifest.parent().and_then(Path::parent).expect("the crate is two folders below the world").join("world");
    println!("cargo:rerun-if-changed={}", world.display());
    println!("cargo:rerun-if-changed=src/recipe.rs");
    println!("cargo:rerun-if-changed=src/source.rs");
    println!("cargo:rerun-if-changed=src/source");
    println!("cargo:rerun-if-changed=src/forms.rs");
    println!("cargo:rerun-if-changed=src/tables.rs");
    println!("cargo:rerun-if-changed=build.rs");

    let mut found = vec![];
    walk(&world, &mut found);
    let mut files: Vec<(String, PathBuf, String)> = vec![];
    for path in found {
        let rel = path.strip_prefix(&world).unwrap().to_string_lossy().replace('\\', "/");
        if source::kind(&rel).is_none() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        files.push((rel, path, text));
    }
    files.sort_by(|a, b| source::order(&a.0, &b.0));

    let view: Vec<(&str, &str)> = files.iter().map(|f| (f.0.as_str(), f.2.as_str())).collect();
    let parsed = match source::Source::read(&view, None) {
        Ok(parsed) => parsed,
        Err(problems) => {
            for p in &problems {
                eprintln!("world/{p}");
            }
            eprintln!("{} mistake(s) in the files of the world; nothing was built", problems.len());
            std::process::exit(1);
        }
    };

    let mut out = String::from("/// Every file of the world this crate reads, by its path under `world/`.\npub const FILES: &[(&str, &str)] = &[\n");
    for (rel, path, _) in &files {
        out += &format!("    ({rel:?}, include_str!({:?})),\n", path.to_string_lossy());
    }
    out += "];\n";
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("world_files.rs");
    fs::write(&dest, out).unwrap_or_else(|e| panic!("{}: {e}", dest.display()));

    english_morph(&out_dir);

    // The trades, workplaces, home trades, recipes and cooks of the `game` lines.
    let dest = out_dir.join("tables.rs");
    fs::write(&dest, tables::generate(&parsed)).unwrap_or_else(|e| panic!("{}: {e}", dest.display()));
}
