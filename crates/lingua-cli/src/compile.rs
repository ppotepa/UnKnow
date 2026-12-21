//! `lingua LANG compile --emit OUT`: checks the package, then writes `entries.rs`, `valency.rs`, the tables of
//! `emit::rust` and every text of `emit::texts` into OUT. A problem writes nothing and exits 1; a file that cannot be written exits 2.

use std::fs;
use std::path::Path;

use lingua_compiler::emit;

use crate::package;

pub fn run(dir: &Path, out: &Path) -> i32 {
    let (package, legend) = match package::checked(dir) {
        Ok(found) => found,
        Err(problems) => {
            package::print_problems(&problems, false);
            return 1;
        }
    };
    let rust = match emit::tables(&package, &legend) {
        Ok(rust) => rust,
        Err(problems) => {
            package::print_problems(&problems, false);
            return 1;
        }
    };
    let more = match emit::rust(&package, &legend) {
        Ok(more) => more,
        Err(problems) => {
            package::print_problems(&problems, false);
            return 1;
        }
    };
    let texts = match emit::texts(&package) {
        Ok(texts) => texts,
        Err(problems) => {
            package::print_problems(&problems, false);
            return 1;
        }
    };

    let mut files: Vec<(String, String)> = vec![
        ("entries.rs".to_string(), rust.entries),
        ("valency.rs".to_string(), rust.valency),
    ];
    files.extend(more);
    files.extend(texts);

    if let Err(e) = fs::create_dir_all(out) {
        eprintln!("lingua: cannot create {}: {e}", out.display());
        return 2;
    }
    for (name, text) in &files {
        let path = out.join(name);
        if let Err(e) = fs::write(&path, text) {
            eprintln!("lingua: cannot write {}: {e}", path.display());
            return 2;
        }
        println!("{}", path.display());
    }
    0
}
