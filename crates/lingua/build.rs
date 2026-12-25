//! The build script of `lingua`. It writes into `OUT_DIR`:
//!
//! - `mcl_legend.rs`, the table of MCL concepts, from `docs/mcl-legend.tsv`;
//! - `mcl_dict_rows.rs`, the relations of the dictionary of concepts, from `docs/mcl-dict-1.tsv` to `-3.tsv`;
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
/// The parts of the dictionary of concepts, in the order they are read (each under 600 lines).
const DICTS: [&str; 3] = ["../../docs/mcl-dict-1.tsv", "../../docs/mcl-dict-2.tsv", "../../docs/mcl-dict-3.tsv"];
/// The English package folder, relative to this package.
const PACKAGE: &str = "../../languages/en";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={LEGEND}");
    for part in DICTS {
        println!("cargo:rerun-if-changed={part}");
    }
    // The folder itself, so that a file added to it is seen.
    println!("cargo:rerun-if-changed={PACKAGE}");
    let package_dir = Path::new(PACKAGE);
    for path in inputs(package_dir) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let target = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));

    let names = legend(&target);
    dict(&target, &names);
    package(package_dir, &target);
}

/// `docs/mcl-legend.tsv` as the table `CONCEPTS` of `mcl_legend.rs`.
fn legend(target: &Path) -> Vec<String> {
    let text = fs::read_to_string(LEGEND).expect("read the MCL legend");
    let mut names = BTreeSet::new();
    let mut order = Vec::new();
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
        order.push(name.to_string());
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
    order
}

/// The relations a row of `docs/mcl-dict-1.tsv` to `-3.tsv` may name: the variants of `Rel` in `src/mcl/dict.rs`.
const RELATIONS: [&str; 9] = ["KindOf", "UnitOf", "MadeFrom", "SoldBy", "MadeAt", "FoundAt", "UsedFor", "Eases", "Opposite"];

/// `docs/mcl-dict-1.tsv` to `-3.tsv` (`Name<TAB>Rel<TAB>Target` a line, `#` for a comment) as the table `TABLE` of `mcl_dict_rows.rs`, one row
/// per concept in the order of its first line. A name that is no concept of the legend, an unknown relation or a repeated
/// line stops the build with the file and line. A concept is written by its number in the legend (`legend`, in the order of the
/// file): looking each name up while the table is compiled took longer than the compiler allows once the legend passed 700 rows.
fn dict(target: &Path, legend: &[String]) {
    let names: std::collections::BTreeMap<&str, usize> = legend.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let texts: Vec<String> = DICTS.iter().map(|part| fs::read_to_string(part).expect("read the dictionary of concepts")).collect();
    let mut order: Vec<&str> = Vec::new();
    let mut links: Vec<(&str, &str, &str, usize)> = Vec::new();
    for (part, row_at) in DICTS.iter().zip(&texts).flat_map(|(part, text)| text.lines().enumerate().map(move |(i, row)| (*part, (i + 1, row)))) {
        let (line, row) = row_at;
        let dict_file = part;
        if row.trim().is_empty() || row.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, rel, to] = fields.as_slice() else {
            panic!("{dict_file}:{line}: expected concept, relation and target");
        };
        assert!(names.contains_key(*name), "{dict_file}:{line}: {name} is no concept of the legend");
        assert!(names.contains_key(*to), "{dict_file}:{line}: {to} is no concept of the legend");
        assert!(RELATIONS.contains(rel), "{dict_file}:{line}: unknown relation {rel}");
        assert!(!links.iter().any(|l| (l.0, l.1, l.2) == (*name, *rel, *to)), "{dict_file}:{line}: {name} {rel} {to} is written twice");
        if !order.contains(name) {
            order.push(name);
        }
        links.push((name, rel, to, line));
    }
    let mut table = String::from("const TABLE: [&[(Rel, Concept)]; CONCEPTS.len()] = build_table(&[\n");
    for name in order {
        let pairs: Vec<String> = links.iter().filter(|l| l.0 == name).map(|l| format!("{}: {}", l.1, names[l.2])).collect();
        writeln!(table, "    row!({} => [{}]), // {name}", names[name], pairs.join(", ")).unwrap();
    }
    table.push_str("]);\n");
    fs::write(target.join("mcl_dict_rows.rs"), table).expect("write the dictionary rows");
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
