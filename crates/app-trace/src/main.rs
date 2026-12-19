//! `trace`: reads a chronicle file and answers questions about it.

use std::process::ExitCode;

use app_trace::speech;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = args.get(1) else {
        eprint!("{}", app_trace::USAGE);
        return ExitCode::from(2);
    };
    if args[0] == "speech" && args.len() == 2 {
        return match std::fs::read_to_string(file) {
            Ok(text) => { let (out, code) = speech::check(&text); print!("{out}"); ExitCode::from(code) }
            Err(error) => { eprintln!("trace: cannot read {file}: {error}"); ExitCode::from(2) }
        };
    }
    if args[0] == "complete" && args.len() == 2 {
        return match std::fs::File::open(file).and_then(|file| app_trace::complete(std::io::BufReader::new(file))) {
            Ok(out) => { print!("{}", out.text); ExitCode::from(out.code) }
            Err(error) => { eprintln!("trace: cannot read {file}: {error}"); ExitCode::from(2) }
        };
    }
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("trace: cannot read {file}: {e}");
            return ExitCode::from(2);
        }
    };
    match app_trace::run(&args[0], &text, &args[2..]) {
        Ok(out) => {
            print!("{}", out.text);
            ExitCode::from(out.code)
        }
        Err(msg) => {
            eprintln!("trace: {msg}");
            eprint!("{}", app_trace::USAGE);
            ExitCode::from(2)
        }
    }
}
