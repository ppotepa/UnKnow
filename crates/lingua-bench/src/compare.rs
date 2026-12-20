//! Writing the reports and comparing them with the committed files, line by line.

use super::*;

/// A line of a committed report that differs from the one the bench writes now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub file: &'static str,
    /// One-based.
    pub line: usize,
    pub old: String,
    pub new: String,
}

impl fmt::Display for Diff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "docs/bench/{}:{}\n  old: {}\n  new: {}", self.file, self.line, self.old, self.new)
    }
}

/// Writes the reports into `dir` (created if missing), replacing the files of the same names.
pub fn write_reports(dir: &Path, reports: &[Report]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for r in reports {
        fs::write(dir.join(r.file), &r.text)?;
    }
    Ok(())
}

/// Compares the reports with the files in `dir`, line by line and then the whole text (its final
/// newline included). A missing file counts as empty.
pub fn check(dir: &Path, reports: &[Report]) -> io::Result<Vec<Diff>> {
    let mut diffs = Vec::new();
    for r in reports {
        let old = match fs::read_to_string(dir.join(r.file)) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), r.text.lines().collect());
        let before = diffs.len();
        for i in 0..a.len().max(b.len()) {
            let (x, y) = (a.get(i), b.get(i));
            if x != y {
                diffs.push(Diff {
                    file: r.file,
                    line: i + 1,
                    old: x.copied().unwrap_or("(no line)").to_string(),
                    new: y.copied().unwrap_or("(no line)").to_string(),
                });
            }
        }
        // The whole text counts, final newline included: a file that differs only there is a difference.
        if diffs.len() == before && old != r.text {
            diffs.push(Diff {
                file: r.file,
                line: b.len() + 1,
                old: format!("(whole file: {})", ending(&old)),
                new: format!("(whole file: {})", ending(&r.text)),
            });
        }
    }
    Ok(diffs)
}

/// How a text ends, for the report of a difference that lies past its last line.
fn ending(text: &str) -> &'static str {
    if text.ends_with('\n') {
        "ends with a newline"
    } else {
        "no final newline"
    }
}
