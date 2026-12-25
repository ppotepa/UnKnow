//! `lingua-bench` writes the corpus reports to `docs/bench/`; `lingua-bench --check` compares
//! them with the files there and exits 1 printing each differing line, or when the texts of the
//! reader's gate that read back fall below the ratchet. `--gate-full`, `--gate-strict` and
//! `--probe "line|line"` are the gate's manual tools (they skip the corpus reports).
//! `--slowest [N]` prints the N slowest items (default 20) of three lists, by wall time, in microseconds; it
//! writes and checks no report.
//!
//! `--shadow OUT_DIR [--switch NAME]...` lists what each newer route of the English engine would change (`shadow.rs`).
//!
//! `--speak-check [DIR]` says the example of each construction from its own row and writes `speak-check.tsv` (`speak.rs`).
//!
//! `--read-lines FILE` prints the whole analysis of every line of a file under three listeners (`readlines.rs`): the
//! yardstick of a change that must change no reading.
//!
//! The time goes to stderr only, so the reports stay stable.

use lingua_bench::{cases_report, check, failing_cases, gate_full, gate_report, gate_strict, probe, reports, slowest, DEFAULT_SLOWEST, write_reports, GATE_READS_BACK_AT_LEAST};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let mut check_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check_only = true,
            "--gate-full" => {
                print!("{}", gate_full());
                return ExitCode::SUCCESS;
            }
            "--gate-strict" => {
                let (ok, summary) = gate_strict();
                print!("{summary}");
                return if ok { ExitCode::SUCCESS } else { ExitCode::from(1) };
            }
            "--probe" => {
                let Some(lines) = args.next() else { return usage() };
                print!("{}", probe(&lines));
                return ExitCode::SUCCESS;
            }
            "--slowest" => {
                let n = args.next().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_SLOWEST);
                let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
                return match slowest(&docs, n) {
                    Ok(text) => {
                        print!("{text}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("lingua-bench: cannot read the corpus: {e}");
                        ExitCode::from(2)
                    }
                };
            }
            "--read-lines" => {
                let Some(file) = args.next() else { return usage() };
                return match std::fs::read_to_string(&file) {
                    Ok(text) => {
                        print!("{}", lingua_bench::read_lines(&text));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("lingua-bench: cannot read {file}: {e}");
                        ExitCode::from(2)
                    }
                };
            }
            "--dump" => {
                let (Some(kind), Some(file)) = (args.next(), args.next()) else { return usage() };
                return match lingua_bench::dump::write_dump(&kind, Path::new(&file)) {
                    Ok(line) => {
                        println!("{line}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("lingua-bench: {e}");
                        ExitCode::from(2)
                    }
                };
            }
            "--speak-check" => {
                let out = args.next().unwrap_or_else(|| ".".to_string());
                return match lingua_bench::speak::run(Path::new(&out)) {
                    Ok(text) => {
                        print!("{text}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("lingua-bench: {e}");
                        ExitCode::from(2)
                    }
                };
            }
            "--shadow" => {
                let Some(out) = args.next() else { return usage() };
                let mut names = Vec::new();
                while let Some(flag) = args.next() {
                    match (flag.as_str(), args.next()) {
                        ("--switch", Some(name)) => names.push(name),
                        _ => return usage(),
                    }
                }
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
                return match lingua_bench::shadow::run(&root, Path::new(&out), &names) {
                    Ok(text) => {
                        print!("{text}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("lingua-bench: {e}");
                        ExitCode::from(2)
                    }
                };
            }
            _ => return usage(),
        }
    }
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let dir = docs.join("bench");
    let start = Instant::now();
    let mut built = match reports(&docs) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("lingua-bench: cannot read the corpus: {e}");
            return ExitCode::from(2);
        }
    };
    let (gate, reads_back) = gate_report();
    built.push(gate);
    let (cases, failing) = match cases_report(&docs.join("../languages/en/cases")) {
        Ok((report, failed)) => {
            let shown = failing_cases(&report);
            built.push(report);
            (failed, shown)
        }
        Err(e) => {
            eprintln!("lingua-bench: cannot read languages/en/cases: {e}");
            return ExitCode::from(2);
        }
    };
    let below = reads_back < GATE_READS_BACK_AT_LEAST;
    let ratchet = format!("the reader's gate: {reads_back} texts read back, fewer than the ratchet {GATE_READS_BACK_AT_LEAST}");
    let code = if check_only {
        match check(&dir, &built) {
            Ok(diffs) if diffs.is_empty() && !below && cases == 0 => ExitCode::SUCCESS,
            Ok(diffs) => {
                for d in &diffs {
                    println!("{d}");
                }
                if !diffs.is_empty() {
                    println!("{} line(s) differ; run lingua-bench to re-write the reports", diffs.len());
                }
                if below {
                    println!("{ratchet}");
                }
                if cases > 0 {
                    println!("{cases} sentence case(s) FAIL (id | FAIL | expect | got):");
                    for l in &failing {
                        println!("{l}");
                    }
                }
                ExitCode::from(1)
            }
            Err(e) => {
                eprintln!("lingua-bench: cannot read the reports: {e}");
                ExitCode::from(2)
            }
        }
    } else {
        if below {
            eprintln!("lingua-bench: warning: {ratchet}");
        }
        if cases > 0 {
            eprintln!("lingua-bench: warning: {cases} sentence case(s) FAIL, see cases.txt");
        }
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

fn usage() -> ExitCode {
    eprintln!("usage: lingua-bench [--check | --gate-full | --gate-strict | --probe \"line|line\" | --slowest [N] | --read-lines FILE | --dump KIND FILE | --shadow OUT_DIR [--switch NAME]... | --speak-check [DIR]]");
    ExitCode::from(2)
}
