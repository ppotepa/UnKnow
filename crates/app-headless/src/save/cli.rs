//! The command line side of saving and resuming: the time word, `--save-at` and `--resume`.

use std::io;

use kernel::GameTime;
use town::living::Without;
use world::Params;

use super::replay::resume;
use super::codec::Save;
use super::{publish, Options, Session, START};

/// `DAY:HH:MM` (also `DAY:HH:MM:SS`) as a game second; day 0 is the day the run starts, at 06:00.
pub fn parse_at(word: &str) -> Result<u64, String> {
    let bad = || format!("bad time {word:?}; use DAY:HH:MM");
    let fields: Vec<u64> = word.split(':').map(|p| p.parse::<u64>().map_err(|_| bad())).collect::<Result<_, _>>()?;
    let (d, h, m, s) = match fields.as_slice() {
        [d, h, m] => (*d, *h, *m, 0),
        [d, h, m, s] => (*d, *h, *m, *s),
        _ => return Err(bad()),
    };
    if h >= 24 || m >= 60 || s >= 60 {
        return Err(bad());
    }
    sim::START_DAY.checked_add(d).and_then(|day| day.checked_mul(GameTime::DAY)).and_then(|t| t.checked_add(h * 3600 + m * 60 + s))
        .ok_or_else(|| format!("bad time {word:?}; the day is too large"))
}

/// `--save-at`: runs to `at` (taking the inputs of `script` that fall due by then), writes the save.
pub fn cli_save(params: &Params, opts: &Options, without: &[Without], script: Option<&str>, fixture: Option<&str>, at: u64, path: &str) -> io::Result<()> {
    if std::path::Path::new(path).try_exists()? {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "use a new save file"));
    }
    let mut s = match fixture {
        Some(word) => Session::new_fixture(params, opts, word, script.is_some())?,
        None => Session::new_without(params, opts, without, script.is_some())?,
    };
    if at < s.now() {
        return Err(io::Error::other("--save-at is before the start of the run"));
    }
    if let Some(file) = script {
        let text = std::fs::read_to_string(file)?;
        let base = s.stage.as_ref().map_or(0, |g| g.day_start);
        let names = s.stage.as_ref().map(|g| g.names().to_vec()).unwrap_or_default();
        // The whole script is read and shifted first: a bad line (or a time that does not fit) stops everything
        // before the first command is taken and before a file is made. Later commands are kept, not rejected.
        for cmd in crate::chat_script::parse_script_at(&text, &names, file, base)? {
            if cmd.due() <= at {
                s.input(cmd);
            }
        }
    }
    s.advance_to(at);
    let save = s.save();
    // The file appears whole or not at all, and an existing file is never replaced (even one made since the check above).
    publish::publish_new(std::path::Path::new(path), save.encode().as_bytes())?;
    println!("saved {path}: game second {} ({} inputs) state hash {:016x}", save.at, save.inputs.len(), save.state);
    Ok(())
}

/// `--resume`: replays the save, then runs on to the end of day `days` (counted from the start).
pub fn cli_resume(path: &str, days: u32) -> io::Result<()> {
    let text = std::fs::read_to_string(path)?;
    let save = Save::decode(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {e}")))?;
    let began = std::time::Instant::now();
    let mut s = resume(&save, false).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {e}")))?;
    println!("resumed {path}: game second {} state hash {:016x} (replay took {} ms)", s.now(), s.town.hash(), began.elapsed().as_millis());
    let end = START + days as u64 * GameTime::DAY;
    if end > s.now() {
        s.advance_to(end);
    }
    if let Some(l) = s.town.life.living() {
        println!("living: reconcile {}", match l.reconcile() { Ok(()) => "ok".to_string(), Err(e) => e });
    }
    println!("state hash {:016x}", s.town.hash());
    Ok(())
}
