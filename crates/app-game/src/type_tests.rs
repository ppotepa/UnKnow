//! The type scale (packet 4G4): the text the game sets in pane's font takes a type role
//! (`pane::Role`), so the sizes, weights and spacing are defined once, in `Role::spec`. The scan
//! below keeps a literal scale out of those calls. The canvas's own 8-pixel text is the one kind
//! left: `Canvas::text` draws each glyph in its cell at the origin, which no role's pixels equal.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every `.rs` file under `dir`, in a fixed order.
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).expect("src is readable").map(|e| e.expect("an entry").path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The argument texts of the call whose `(` is at `open`, or none when the call is not closed.
/// Strings and character literals are skipped, so a `)` or `,` inside them does not count.
fn args_at(src: &str, open: usize) -> Option<Vec<String>> {
    let b = src.as_bytes();
    let (mut i, mut depth, mut start, mut out) = (open + 1, 1usize, open + 1, Vec::new());
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'\'' if i + 2 < b.len() && b[i + 1] == b'\\' => {
                if let Some(k) = src[i + 2..].find('\'') {
                    i += 2 + k;
                }
            }
            b'\'' if i + 2 < b.len() && b[i + 2] == b'\'' => i += 2,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    out.push(src[start..i].trim().to_string());
                    return Some(out);
                }
            }
            b',' if depth == 1 => {
                out.push(src[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The text calls that may set a font size: `(method, argument count, index of the scale)`. The
/// first three are `pane::Font`'s (`draw`, `measure`, `advance`, `wrap`); `text` and `text_width`
/// are the canvas's.
const CALLS: [(&str, usize, usize, bool); 6] = [
    ("draw", 7, 5, true),
    ("measure", 2, 1, true),
    ("advance", 2, 1, true),
    ("wrap", 3, 2, true),
    ("text", 5, 4, false),
    ("text_width", 2, 1, false),
];

/// The canvas text calls with a literal scale that stay, per file of `src`: the canvas's own 8-pixel
/// font (`Canvas::text`), not `pane::Font`. Any other literal scale fails the scan.
const CANVAS_TEXT: &[(&str, usize)] = &[("bubbles/pop.rs", 2), ("combat.rs", 3), ("devview.rs", 4), ("hover.rs", 4), ("looks_on.rs", 2), ("pointer.rs", 3), ("view.rs", 25), ("winter_view.rs", 7)];

/// Every call `.name(...)` in `src` with a literal scale: (method, file line, the scale argument).
fn literal_scale_calls(src: &str) -> Vec<(&'static str, usize, bool)> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    for i in 0..b.len() {
        if b[i] != b'.' {
            continue;
        }
        let end = (i + 1..b.len()).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'_')).unwrap_or(b.len());
        let name = &src[i + 1..end];
        if end >= b.len() || b[end] != b'(' {
            continue;
        }
        let Some(&(method, count, at, font)) = CALLS.iter().find(|c| c.0 == name) else {
            continue;
        };
        let Some(args) = args_at(src, end) else { continue };
        if args.len() != count {
            continue;
        }
        let scale = &args[at];
        if !scale.is_empty() && scale.bytes().all(|c| c.is_ascii_digit()) {
            out.push((method, src[..i].matches('\n').count() + 1, font));
        }
    }
    out
}

/// No text call of app-game sets a font size with a literal number, except the canvas's own text.
#[test]
fn no_literal_font_scale() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    let mut font_calls = Vec::new();
    let mut canvas: BTreeMap<String, usize> = BTreeMap::new();
    let mut scanned = 0;
    for f in &files {
        if f.file_name().is_some_and(|n| n == "type_tests.rs") {
            continue;
        }
        scanned += 1;
        let text = std::fs::read_to_string(f).expect("a file reads");
        let name = f.strip_prefix(&src).unwrap_or(f).to_string_lossy().replace('\\', "/");
        for (method, line, font) in literal_scale_calls(&text) {
            if font {
                font_calls.push(format!("{name}:{line}: .{method}"));
            } else {
                *canvas.entry(name.clone()).or_insert(0) += 1;
            }
        }
    }
    assert!(scanned > 60, "the scan reached {scanned} files");
    assert!(font_calls.is_empty(), "a pane font call sets a literal scale; use a Role:\n{}", font_calls.join("\n"));
    let expected: BTreeMap<String, usize> = CANVAS_TEXT.iter().map(|&(f, n)| (f.to_string(), n)).collect();
    assert_eq!(canvas, expected, "the canvas text calls with a literal scale changed");
}
