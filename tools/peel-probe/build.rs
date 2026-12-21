//! The build script of the peel probe. It writes the texts the English engine reads (`intents.txt`, `intents-2.txt`,
//! `peel.txt`) into `OUT_DIR/en/`, made by `lingua-compiler` from the package `languages/en`, as `crates/lingua/build.rs`
//! makes them. The probe reads them through `include_str!` in the two modules it includes by path.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use lingua_compiler::Diag;

/// The English package folder, relative to this package.
const PACKAGE: &str = "../../languages/en";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={PACKAGE}");
    let package_dir = Path::new(PACKAGE);
    for path in lingua_compiler::inputs(package_dir) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let folder = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory")).join("en");
    fs::create_dir_all(&folder).expect("create the folder of the English texts");

    let package = lingua_compiler::load(package_dir).unwrap_or_else(|diags| stop("load the English package", &diags));
    let texts = lingua_compiler::emit::texts(&package).unwrap_or_else(|diags| stop("write the English texts", &diags));
    for (name, text) in texts {
        fs::write(folder.join(&name), text).unwrap_or_else(|error| panic!("write {name}: {error}"));
    }
}

/// Stops the build with every problem of one step, a line each.
fn stop(step: &str, diags: &[Diag]) -> ! {
    let lines: Vec<String> = diags.iter().map(Diag::to_string).collect();
    panic!("{step}: {} problem(s)\n{}", lines.len(), lines.join("\n"));
}
