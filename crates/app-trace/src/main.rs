//! `trace`: reads a chronicle file and answers questions about it.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = args.get(1) else {
        eprint!("{}", app_trace::USAGE);
        return ExitCode::from(2);
    };
    let text = match std::fs::read(file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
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
