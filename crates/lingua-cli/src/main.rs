//! `lingua`: compiles, checks and counts a language package (docs/lingua.md 22.22).
//!
//! Exit codes: 0 ok; 1 a problem in the package; 2 bad use or an unreadable file.

mod add;
mod args;
mod audit;
mod catalogue;
mod compile;
mod constructions;
mod constructions_add;
mod coverage;
mod en_text;
mod examples;
mod explain;
mod readers;
mod expect;
mod filters;
mod generate;
mod graph_line;
mod json;
mod levels;
mod package;
mod parse;
mod pins;
mod stats;
mod swap;
mod validate;
mod words;
mod words_add;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if matches!(argv.first().map(String::as_str), Some("--help" | "-h" | "help")) {
        println!("{}", args::USAGE);
        std::process::exit(0);
    }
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
        args::Command::Words(request) => {
            package::run_on(&dir, request.json(), |package| words::answer(package, &request))
        }
        args::Command::WordsAdd(request) => words_add::run(&dir, &request),
        args::Command::Constructions(request) => {
            package::run_on(&dir, request.json(), |package| constructions::answer(package, &request))
        }
        args::Command::ConstructionsAdd(request) => constructions_add::run(&dir, &request),
        args::Command::Expect(request) => expect::run(&request),
        args::Command::Generate(request) => generate::run(&request),
        args::Command::Explain(request) => explain::run(&request),
        args::Command::Readers(file) => readers::run(&file),
        args::Command::Graph(request) => graph_line::run(&request),
        args::Command::Catalogue(request) => {
            package::run_on(&dir, request.json(), |package| catalogue::answer(package, &request))
        }
        args::Command::Audit(request) => {
            package::run_on(&dir, request.json, |package| audit::answer(package, &request))
        }
        args::Command::Coverage(request) => coverage::run(&dir, &request),
        args::Command::Parse(request) => parse::run(&request),
        args::Command::Test(request) => examples::run(&dir, &request),
        args::Command::Levels { json } => package::run_on(&dir, json, |package| Ok(levels::levels(package, json))),
        args::Command::Features { json } => package::run_on(&dir, json, |package| Ok(levels::features(package, json))),
    }
}
