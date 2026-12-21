//! The build script of `lingua`. It writes into `OUT_DIR`:
//!
//! - `mcl_legend.rs`, the table of MCL concepts, from `docs/mcl-legend.tsv`;
//! - `entries.rs` and `valency.rs`, the lexicon and valency tables, the other tables of `emit::rust`, and `en/<name>`, every text the English engine
//!   reads (the grammar texts, the recipe text, `classes.tsv`, `families.txt`, the section tables). All of these are made
//!   by `lingua-compiler` from the package `languages/en`, which it loads and checks first.
//!
//! Any problem found in the package stops the build, each one named with its file and line. The script is
//! deterministic: it reads only the files above and writes only into `OUT_DIR`.

use std::{
    collections::BTreeSet,
    env,
    fmt::{Display, Write},
    fs,
    path::{Path, PathBuf},
};

use lingua_compiler::{check, emit, inputs, load, Diag, Legend};

const LEGEND: &str = "../../docs/mcl-legend.tsv";
/// The English package folder, relative to this package.
const PACKAGE: &str = "../../languages/en";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={LEGEND}");
    // The folder itself, so that a file added to it is seen.
    println!("cargo:rerun-if-changed={PACKAGE}");
    let package_dir = Path::new(PACKAGE);
    for path in inputs(package_dir) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let target = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));

    legend(&target);
    package(package_dir, &target);
}

/// `docs/mcl-legend.tsv` as the table `CONCEPTS` of `mcl_legend.rs`.
fn legend(target: &Path) {
    let text = fs::read_to_string(LEGEND).expect("read the MCL legend");
    let mut names = BTreeSet::new();
    let mut entries = String::new();
    for (index, row) in text.lines().enumerate().skip(1) {
        let line = index + 1;
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, class, signature, joins] = fields.as_slice() else {
            panic!("{LEGEND}:{line}: expected concept, class, signature and joins");
        };
        assert!(
            !name.is_empty() && names.insert(*name),
            "{LEGEND}:{line}: missing or duplicate concept {name}"
        );
        assert!(
            !class.is_empty() && class.bytes().all(|c| c.is_ascii_lowercase()),
            "{LEGEND}:{line}: invalid class {class}"
        );
        let mut class = class.to_string();
        class[..1].make_ascii_uppercase();
        writeln!(entries, "Entry {{ name: {name:?}, class: Class::{class}, signature: {signature:?}, joins: {joins:?} }},").unwrap();
    }
    assert!(
        names.len() <= usize::from(u16::MAX) + 1,
        "MCL concept ID overflow"
    );
    let table = format!(
        "pub const CONCEPTS: [Entry; {}] = [\n{entries}];\n",
        names.len()
    );
    fs::write(target.join("mcl_legend.rs"), table).expect("write the MCL legend");
}

/// Stops the build with every problem of one step, a line each.
fn stop(step: &str, diags: &[Diag]) -> ! {
    let lines: Vec<String> = diags.iter().map(Diag::to_string).collect();
    panic!("{step}: {} problem(s)\n{}", lines.len(), lines.join("\n"));
}

/// The result of a step of the compiler, or the build stops.
fn or_stop<T>(step: &str, result: Result<T, Vec<Diag>>) -> T {
    result.unwrap_or_else(|diags| stop(step, &diags))
}

/// Writes a file of the output folder, or the build stops naming it.
fn write(path: &Path, text: impl AsRef<[u8]>, what: impl Display) {
    fs::write(path, text).unwrap_or_else(|error| panic!("write {what}: {error}"));
}

/// Loads and checks the package, then writes its two tables and its texts into `target`.
fn package(dir: &Path, target: &Path) {
    let package = or_stop("load the English package", load(dir));
    let legend = or_stop("read the MCL legend", Legend::read(&dir.join(&package.manifest.legend)));
    let found = check(&package, &legend);
    if !found.is_empty() {
        stop("check the English package", &found);
    }

    let tables = or_stop("write the tables of the English package", emit::tables(&package, &legend));
    write(&target.join("entries.rs"), tables.entries, "entries.rs");
    write(&target.join("valency.rs"), tables.valency, "valency.rs");
    for (name, text) in or_stop("write the other tables of the English package", emit::rust(&package, &legend)) {
        write(&target.join(&name), text, &name);
    }

    let texts = or_stop("write the texts of the English package", emit::texts(&package));
    let folder = target.join("en");
    fs::create_dir_all(&folder).expect("create the folder of the English texts");
    for (name, text) in texts {
        write(&folder.join(&name), text, &name);
    }
}
