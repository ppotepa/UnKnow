//! `chat --batch DIR`: every script of a folder in one process (decision 497).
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
//! Each thread keeps the towns it has prepared (`dialogs::play`), so the scripts of a folder that share a scene pay
//! for its town once. A script starts from the switches a new thread starts with, and a thread whose script panicked or
//! loaded a grammar (`/lang`) is ended and another takes its place, so nothing a script leaves behind reaches the next.
//! A town cannot cross threads (`Box<dyn Tongue>` of its chat and `Box<dyn Will>` of its life are not `Send`), so a
//! thread per script would build every town anew.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use lingua::bridge::Switches;

use super::run_script_in;
use crate::dialogs::play;

/// The stack of a thread that runs scripts: the reader recurses, and a thread has less than the main one by default.
const STACK: usize = 16 << 20;

/// How a batch is run.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The threads the scripts run on.
    pub jobs: usize,
    /// Every town is built anew, as the single run builds it.
    pub fresh: bool,
}

/// What the threads of a batch share.
struct Work<'a> {
    dir: &'a Path,
    names: Vec<String>,
    next: AtomicUsize,
    /// The exit code and milliseconds of each script, in the order of the names.
    rows: Mutex<Vec<Option<(i32, u128)>>>,
    fresh: bool,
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
    // The composer is one switch of the whole process, and the town turns it on the first time it asks (`town::answer`),
    // after which no thread may turn it off again. It is on before the threads start, so that none reads it half set.
    let composer = std::env::var("UKNOWN_COMPOSER").map_or(true, |v| v != "old");
    lingua::tongues::english().apply(&Switches { composer: Some(composer), ..Default::default() });
    let rows = Mutex::new(vec![None; names.len()]);
    let work = Work { dir, names, next: AtomicUsize::new(0), rows, fresh: options.fresh };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..options.jobs.max(1)).map(|_| scope.spawn(|| keep_running(&work))).collect();
        threads.into_iter().try_for_each(|t| t.join().unwrap_or_else(|_| Err(std::io::Error::other("a thread of the batch stopped"))))
    })?;
    let done = work.rows.into_inner().map_err(|_| std::io::Error::other("the table of the batch is lost"))?;
    let mut table = String::new();
    for (name, row) in work.names.iter().zip(done) {
        if let Some((code, ms)) = row {
            table.push_str(&format!("{name}\t{code}\t{ms}\n"));
        }
    }
    std::fs::write(dir.join("batch.tsv"), table)
}

/// One job: threads one after another until no script is left.
fn keep_running(work: &Work) -> std::io::Result<()> {
    loop {
        let finished = std::thread::scope(|scope| {
            let thread = std::thread::Builder::new().stack_size(STACK).spawn_scoped(scope, || take_scripts(work))?;
            thread.join().unwrap_or_else(|_| Err(std::io::Error::other("a thread of the batch stopped")))
        })?;
        if finished {
            return Ok(());
        }
    }
}

/// Runs scripts on this thread; true when none is left, false after one that left the thread unlike a new one (a panic,
/// a loaded grammar), whose thread is not used again.
fn take_scripts(work: &Work) -> std::io::Result<bool> {
    play::set_fresh(work.fresh);
    let english = lingua::tongues::english();
    // The thread's own switches as a new thread has them; the composer is the process's and is left as it is.
    let start = Switches { composer: None, ..english.switches() };
    loop {
        let at = work.next.fetch_add(1, Ordering::Relaxed);
        let Some(name) = work.names.get(at) else { return Ok(true) };
        english.apply(&start);
        let (code, ms) = one(work.dir, name)?;
        if let Some(row) = work.rows.lock().ok().as_mut().and_then(|rows| rows.get_mut(at)) {
            *row = Some((code, ms));
        }
        // What a panic left behind, or a grammar loaded by `/lang`, is not cleaned: the thread is not used again.
        if code == PANICKED || play::language_loaded() {
            return Ok(work.next.load(Ordering::Relaxed) >= work.names.len());
        }
    }
}

/// The exit code of a run that panicked.
const PANICKED: i32 = 101;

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
            PANICKED
        }
    };
    Ok((code, ms))
}

#[cfg(test)]
mod tests;
