//! The peel probe. Reads lines from standard input and writes one TSV row per line: the line, its core after the words of talk
//! are peeled, and the marks peeled (`kind:text`, joined by `|`). The two columns of the paraphrase classes stay as `-`: there
//! are no classes any more.
//!
//! The two modules are the game's own files, included by path, so that there is one copy of each.

#![allow(dead_code)]

#[path = "../../../crates/lingua/src/english/intents.rs"]
mod intents;
#[path = "../../../crates/lingua/src/english/peel.rs"]
mod peel;

/// The classes of words as the file writes them: this program is built without the files of the world (classes.rs).
mod classes {
    pub fn filled() -> bool {
        false
    }
    pub fn more(_class: &str) -> Vec<Vec<String>> {
        Vec::new()
    }
}

use std::io::{self, BufRead, Write};

/// One mark as the row shows it: its kind in lower case, a colon and the words as typed.
fn mark_text(m: &peel::Mark) -> String {
    let kind = format!("{:?}", m.kind).to_lowercase();
    format!("{kind}:{}", m.text)
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let peeled = peel::peel(&line, &["Alta"]);
        let core = peeled.as_ref().map(|p| p.core.clone());
        let marks = match &peeled {
            Some(p) if !p.marks.is_empty() => p.marks.iter().map(mark_text).collect::<Vec<_>>().join("|"),
            _ => "-".to_string(),
        };
        let core = core.unwrap_or_else(|| "-".to_string());
        writeln!(out, "{line}\t-\t{core}\t-\t{marks}")?;
    }
    out.flush()
}
