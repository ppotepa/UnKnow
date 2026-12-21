//! `lingua`: compiles, checks and counts a language package (docs/lingua.md 22.22).
//!
//! Exit codes: 0 ok; 1 a problem in the package; 2 bad use or an unreadable file.

mod args;
mod compile;
mod json;
mod package;
mod stats;
mod validate;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let code = match args::parse(&argv) {
        Ok(parsed) => run(parsed),
        Err(message) => {
            eprintln!("lingua: {message}");
            eprintln!("{}", args::USAGE);
            2
        }
    };
    std::process::exit(code);
}

fn run(parsed: args::Args) -> i32 {
    let dir = match package::folder(parsed.root.as_deref(), &parsed.lang) {
        Ok(dir) => dir,
        Err(message) => {
            eprintln!("lingua: {message}");
            return 2;
        }
    };
    match parsed.command {
        args::Command::Compile { emit } => compile::run(&dir, &emit),
        args::Command::Validate { json } => validate::run(&dir, json),
        args::Command::Stats { json } => stats::run(&dir, json),
    }
}
