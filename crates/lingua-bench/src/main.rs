//! `lingua-bench` writes the corpus reports to `golden/bench/`; `lingua-bench --check` compares
//! them with the files there and exits 1 printing each differing line.
//!
//! The time goes to stderr only, so the reports stay stable.

use lingua_bench::{check, reports, write_reports};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let mut check_only = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--check" => check_only = true,
            _ => {
                eprintln!("usage: lingua-bench [--check]");
                return ExitCode::from(2);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("golden/bench");
    let start = Instant::now();
    let built = match reports(&root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("lingua-bench: cannot read the corpus: {e}");
            return ExitCode::from(2);
        }
    };
    let code = if check_only {
        match check(&dir, &built) {
            Ok(diffs) if diffs.is_empty() => ExitCode::SUCCESS,
            Ok(diffs) => {
                for d in &diffs {
                    println!("{d}");
                }
                println!("{} line(s) differ; run lingua-bench to re-write the reports", diffs.len());
                ExitCode::from(1)
            }
            Err(e) => {
                eprintln!("lingua-bench: cannot read the reports: {e}");
                ExitCode::from(2)
            }
        }
    } else {
        match write_reports(&dir, &built) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("lingua-bench: cannot write the reports: {e}");
                ExitCode::from(2)
            }
        }
    };
    eprintln!("lingua-bench: {:.3} s", start.elapsed().as_secs_f64());
    code
}
