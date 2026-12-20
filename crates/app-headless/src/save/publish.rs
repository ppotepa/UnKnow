//! Publishing a save file: whole or not at all, and never over a file that is already there.
//!
//! Two guarantees, kept apart. Completeness: the bytes are written and synced to a scratch file of our own
//! (named so that no one else holds it) before the real name is touched. No replacement: the scratch file is
//! linked to the real name, which fails with `AlreadyExists` when the name is taken, atomically; where hard
//! links are not available the file is created with `create_new` and written in one go, and removed again only
//! if that very creation succeeded and the write then failed. A path we did not create is never removed.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Writes `bytes` to `path`, which must not exist. `AlreadyExists` when it does (also when it appeared meanwhile).
pub(super) fn publish_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (scratch, mut file) = create_scratch(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| link_new(&scratch, path, bytes));
    // The scratch file is ours alone.
    let _ = fs::remove_file(&scratch);
    result
}

fn create_scratch(path: &Path) -> io::Result<(PathBuf, File)> {
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the save path has no file name"))?;
    let mut last = io::Error::other("no scratch file");
    for _ in 0..64 {
        let scratch = dir.join(format!(".{}.{}.{}.tmp", name.to_string_lossy(), std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        match OpenOptions::new().write(true).create_new(true).open(&scratch) {
            Ok(file) => return Ok((scratch, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

fn link_new(scratch: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    match fs::hard_link(scratch, path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(e),
        // No hard links here (or not allowed): create the target exclusively and write it whole.
        Err(_) => {
            let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
            if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
                drop(file);
                let _ = fs::remove_file(path);
                return Err(e);
            }
            Ok(())
        }
    }
}
