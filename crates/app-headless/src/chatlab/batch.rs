//! `chat --batch DIR`: every script of a folder in one process (decision 485).
//!
//! The contract, which `scripts/check-talk.py` relies on:
//! - every file `NAME.chat` directly in `DIR` is a script, and they are taken in the order of their names; a file
//!   `NAME.scene` beside one holds its scene lines (as `--scene` gives them), and no such file means none;
//! - `NAME.out` gets the transcript, byte for byte what `chat --script NAME.chat` prints;
//! - `batch.tsv` gets one row a script, in the same order: the name, the exit code the single run would give (0,
//!   1 when a line was refused, 101 when the run panicked) and the milliseconds the script took;
//! - a script that panics has the message in `NAME.err` and stops no other script;
//! - `--jobs N` runs the scripts on N threads (default 1); `--fresh` builds every town anew, where the default
//!   gives a session a copy of a town prepared once;
//! - the batch exits 0 when every script was run, whatever its own code, and fails when the folder cannot be read
//!   or written.
//!
//! This first form runs the scripts one after another and builds every town anew: `--jobs` and `--fresh` are read
//! and change nothing yet (packet V3 makes the prepared town and the threads).

use std::path::Path;
use std::time::Instant;

use super::run_script_in;

/// How a batch is run.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The threads the scripts run on.
    pub jobs: usize,
    /// Every town is built anew, as the single run builds it.
    pub fresh: bool,
}

/// Runs every script of `dir` and writes its transcript and the table of the batch there.
pub fn run(dir: &Path, options: Options) -> std::io::Result<()> {
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "chat") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    let _ = options;
    let mut rows = String::new();
    for name in &names {
        let (code, ms) = one(dir, name)?;
        rows.push_str(&format!("{name}\t{code}\t{ms}\n"));
    }
    std::fs::write(dir.join("batch.tsv"), rows)
}

/// One script run as the single run runs it: its exit code and the milliseconds it took.
fn one(dir: &Path, name: &str) -> std::io::Result<(i32, u128)> {
    let script = std::fs::read_to_string(dir.join(format!("{name}.chat")))?;
    let scene = match std::fs::read_to_string(dir.join(format!("{name}.scene"))) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let started = Instant::now();
    let ran = std::panic::catch_unwind(|| run_script_in(&scene, &script, None));
    let ms = started.elapsed().as_millis();
    let code = match ran {
        Ok((transcript, refused)) => {
            std::fs::write(dir.join(format!("{name}.out")), transcript)?;
            i32::from(refused)
        }
        Err(panic) => {
            let said = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            std::fs::write(dir.join(format!("{name}.err")), said)?;
            101
        }
    };
    Ok((code, ms))
}
