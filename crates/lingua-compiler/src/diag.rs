//! Problems found in a package, with the file and the line they are at, and the search that finds a line in a RON text.

use std::{fmt, path::Path};

/// One problem, with where it is. `line` is 1-based, 0 when not known.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diag {
    pub file: String,
    pub line: u32,
    pub message: String,
}

impl Diag {
    pub fn new(file: impl Into<String>, line: u32, message: impl Into<String>) -> Diag {
        Diag { file: file.into(), line, message: message.into() }
    }
}

/// `languages/en/lexicon/words-1.ron:12: unknown concept Brad`; with no known line, `file: message`.
impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}: {}", self.file, self.message)
        } else {
            write!(f, "{}:{}: {}", self.file, self.line, self.message)
        }
    }
}

/// The path of a file of a package as a report names it: the folder as given, then the relative path, with `/`.
pub(crate) fn file_of(root: &Path, rel: &str) -> String {
    let base = root.to_string_lossy().replace('\\', "/");
    let base = base.trim_end_matches('/');
    if base.is_empty() {
        rel.to_string()
    } else {
        format!("{base}/{rel}")
    }
}

/// The line of `"key"` in a file's text, 0 when absent. A line that is only a `//` comment is not searched.
pub fn locate(text: &str, key: &str) -> u32 {
    Cursor::new(text).next(None, key)
}

/// A search that moves forward through a text, so that the second entry with a key is found at its own line and not
/// at the line of the first.
#[derive(Clone)]
pub(crate) struct Cursor<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(text: &'a str) -> Cursor<'a> {
        Cursor { text, at: 0 }
    }

    /// The line of the next `"key"` after the cursor, and the cursor moves past it. With a `field`, only a string
    /// written as `field: "key"` counts. 0 when there is none (the cursor stays).
    pub(crate) fn next(&mut self, field: Option<&str>, key: &str) -> u32 {
        let escaped = key.replace('\\', "\\\\").replace('"', "\\\"");
        let mut needles = vec![format!("\"{key}\"")];
        if escaped != key {
            needles.push(format!("\"{escaped}\""));
        }
        let mut best: Option<(usize, usize)> = None;
        for needle in &needles {
            if let Some(start) = self.find(needle, field) {
                match best {
                    Some((earlier, _)) if earlier <= start => {}
                    _ => best = Some((start, needle.len())),
                }
            }
        }
        self.take(best)
    }

    /// The line of the next occurrence of `needle` as written (not quoted), outside comment lines.
    pub(crate) fn next_raw(&mut self, needle: &str) -> u32 {
        let found = self.find(needle, None).map(|start| (start, needle.len()));
        self.take(found)
    }

    fn take(&mut self, found: Option<(usize, usize)>) -> u32 {
        match found {
            Some((start, len)) => {
                self.at = start + len;
                1 + self.text.as_bytes()[..start].iter().filter(|b| **b == b'\n').count() as u32
            }
            None => 0,
        }
    }

    fn find(&self, needle: &str, field: Option<&str>) -> Option<usize> {
        let mut from = self.at;
        while let Some(offset) = self.text.get(from..)?.find(needle) {
            let start = from + offset;
            if self.counts(start, field) {
                return Some(start);
            }
            from = start + needle.len();
        }
        None
    }

    /// Whether a match at `start` is code: not in a comment line, and after `field:` when a field is asked for.
    fn counts(&self, start: usize, field: Option<&str>) -> bool {
        let line_start = self.text[..start].rfind('\n').map_or(0, |i| i + 1);
        if self.text[line_start..start].trim_start().starts_with("//") {
            return false;
        }
        let Some(field) = field else { return true };
        let Some(before) = self.text[..start].trim_end().strip_suffix(':') else { return false };
        match before.trim_end().strip_suffix(field) {
            Some(rest) => !rest.ends_with(|c: char| c.is_alphanumeric() || c == '_'),
            None => false,
        }
    }
}
