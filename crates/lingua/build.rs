use std::{collections::BTreeSet, env, fmt::Write, fs, path::PathBuf};

fn main() {
    const LEGEND: &str = "../../languages/mcl-legend.tsv";
    println!("cargo:rerun-if-changed={LEGEND}");
    let text = fs::read_to_string(LEGEND).expect("read the MCL legend");
    let mut names = BTreeSet::new();
    let mut entries = String::new();
    for (index, row) in text.lines().enumerate().skip(1) {
        let line = index + 1;
        let fields: Vec<_> = row.split('\t').collect();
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
    let target = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(target.join("mcl_legend.rs"), table).expect("write the MCL legend");
}
