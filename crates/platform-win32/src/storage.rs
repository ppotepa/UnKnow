//! The file storage of the adapter: named blobs kept as files in one folder.

use super::*;

/// Named blobs stored as files in one folder.
pub struct FileStorage {
    dir: PathBuf,
}

impl FileStorage {
    /// Creates a storage that keeps its files in `dir` (made on first save).
    pub fn new(dir: &str) -> Self {
        FileStorage { dir: PathBuf::from(dir) }
    }

    pub(super) fn path(&self, name: &str) -> Option<PathBuf> {
        let bad = name.is_empty() || name.contains("..") || name.contains(['/', '\\', ':']);
        if bad {
            None
        } else {
            Some(self.dir.join(name))
        }
    }
}

impl Storage for FileStorage {
    fn load(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.path(name)?).ok()
    }

    fn save(&mut self, name: &str, bytes: &[u8]) -> bool {
        let Some(p) = self.path(name) else { return false };
        std::fs::create_dir_all(&self.dir).is_ok() && std::fs::write(p, bytes).is_ok()
    }
}
