//! The peel probe. Reads lines from standard input and writes one TSV row per line: the line, its class as typed, its core
//! after the words of talk are peeled, its class after peeling, and the marks peeled (`kind:text`, joined by `|`).
//! With `--bases` it writes the base lines of the classes instead: `class<TAB>line`.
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

/// The name of the class a line belongs to, as typed.
fn class_of(line: &str) -> Option<String> {
    intents::canonical(line).map(|m| m.name)
}

/// One mark as the row shows it: its kind in lower case, a colon and the words as typed.
fn mark_text(m: &peel::Mark) -> String {
    let kind = format!("{:?}", m.kind).to_lowercase();
    format!("{kind}:{}", m.text)
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    if std::env::args().any(|a| a == "--bases") {
        for name in intents::names() {
            let mut lines: Vec<String> = intents::canonical_of(name).map(str::to_string).into_iter().collect();
            if let Some((_, examples)) = intents::spec(name) {
                lines.extend(examples.iter().cloned());
            }
            let mut seen: Vec<String> = Vec::new();
            for line in lines {
                if line.contains('{') || class_of(&line).as_deref() != Some(name) || seen.contains(&line) {
                    continue;
                }
                writeln!(out, "{name}\t{line}")?;
                seen.push(line);
            }
        }
        return out.flush();
    }
    for line in io::stdin().lock().lines() {
        let line = line?;
        let typed = class_of(&line);
        let peeled = peel::peel(&line, &["Alta"]);
        let core = peeled.as_ref().map(|p| p.core.clone());
        let core_class = core.as_deref().and_then(class_of);
        let after = typed.clone().or(core_class).unwrap_or_else(|| "-".to_string());
        let marks = match &peeled {
            Some(p) if !p.marks.is_empty() => p.marks.iter().map(mark_text).collect::<Vec<_>>().join("|"),
            _ => "-".to_string(),
        };
        let core = core.unwrap_or_else(|| "-".to_string());
        writeln!(out, "{line}\t{}\t{core}\t{after}\t{marks}", typed.unwrap_or_else(|| "-".to_string()))?;
    }
    out.flush()
}
