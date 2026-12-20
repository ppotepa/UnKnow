//! Publishing a save file: whole or not at all, and never over a file that is already there.
//!
//! Two guarantees, kept apart. Completeness: the bytes are written and synced to a scratch file of our own
//! (named so that no one else holds it) before the real name is touched. No replacement: the scratch file is
//! linked to the real name, which fails with `AlreadyExists` when the name is taken, atomically. Where the
//! link is not available the save is NOT written: the target is never created before its content exists, a
//! plain rename could replace a file, and a create-then-write could be read half done. The caller gets a
//! `NoSafePublish` error (kind `Unsupported`) and the scratch file is removed. Any other failure of the link
//! (access denied, a missing folder) is passed on as it is. A path we did not create is never removed.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The one operation publishing needs: make `to` a second name of the finished file `from`, failing with
/// `AlreadyExists` when `to` is taken. Narrow so that tests can force each way it may fail.
pub(super) trait Link {
    fn link(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The real thing: a hard link.
pub(super) struct HardLink;

impl Link for HardLink {
    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::hard_link(from, to)
    }
}

/// There is no way here to publish a file whole without risking the replacement of another one.
#[derive(Debug)]
pub(super) struct NoSafePublish;

impl fmt::Display for NoSafePublish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no safe way to publish the save here (the folder does not support hard links); nothing was written")
    }
}

impl std::error::Error for NoSafePublish {}

/// Whether a link error means "this place cannot link", as opposed to a refusal or a failure.
fn unsupported(e: &io::Error) -> bool {
    if e.kind() == io::ErrorKind::Unsupported {
        return true;
    }
    // Windows: ERROR_INVALID_FUNCTION (1) and ERROR_NOT_SUPPORTED (50) from a file system without links.
    cfg!(windows) && matches!(e.raw_os_error(), Some(1 | 50))
}

/// Writes `bytes` to `path`, which must not exist. `AlreadyExists` when it does (also when it appeared meanwhile).
pub(super) fn publish_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    publish_with(&HardLink, path, bytes)
}

pub(super) fn publish_with(link: &dyn Link, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (scratch, mut file) = create_scratch(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| match link.link(&scratch, path) {
        Err(e) if unsupported(&e) => Err(io::Error::new(io::ErrorKind::Unsupported, NoSafePublish)),
        other => other,
    });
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
