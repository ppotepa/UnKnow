//! The source rules of the crate, in one place for every test that reads source text (U45).
//!
//! One list of the production sources (`SOURCES`), one list of banned constructs, one reader that drops the test code
//! of a file wherever it sits (not only what follows the first `#[cfg(test)]`), and one walk of `src/` that fails when a
//! production file, at any depth, is missing from the list or the list names a file that is gone. Test files (`tests.rs`,
//! `*_tests.rs`, anything under a `tests/` folder, this file) are not production and are not listed.
//!
//! The reader is a small scanner, not a Rust parser: it blanks comments and literals, finds `#[cfg(test)]`, and drops the
//! item that follows (to its `;`, or to the matching `}`). Text it cannot split (unbalanced braces) is an error that says
//! to move the tests behind the production code or into their own file. Test-only: nothing here is in the shipped crate.

/// Every production source file of the crate, by its path under `src/`. A new file must be added here; the walk checks.
pub(crate) const SOURCES: [(&str, &str); 25] = [
    ("lib.rs", include_str!("lib.rs")),
    ("layout.rs", include_str!("layout.rs")),
    ("geometry.rs", include_str!("geometry.rs")),
    ("icons.rs", include_str!("icons.rs")),
    ("surface.rs", include_str!("surface.rs")),
    ("text.rs", include_str!("text.rs")),
    ("look.rs", include_str!("look.rs")),
    ("windows.rs", include_str!("windows.rs")),
    ("ui.rs", include_str!("ui.rs")),
    ("widgets.rs", include_str!("widgets.rs")),
    ("model.rs", include_str!("model.rs")),
    ("chat.rs", include_str!("chat.rs")),
    ("hints.rs", include_str!("hints.rs")),
    ("widgets/text.rs", include_str!("widgets/text.rs")),
    ("widgets/status_focus.rs", include_str!("widgets/status_focus.rs")),
    ("widgets/book_view.rs", include_str!("widgets/book_view.rs")),
    ("widgets/chat_view.rs", include_str!("widgets/chat_view.rs")),
    ("widgets/composer_view.rs", include_str!("widgets/composer_view.rs")),
    ("widgets/overlay.rs", include_str!("widgets/overlay.rs")),
    ("widgets/item_slot.rs", include_str!("widgets/item_slot.rs")),
    ("widgets/currency.rs", include_str!("widgets/currency.rs")),
    ("widgets/offer_card.rs", include_str!("widgets/offer_card.rs")),
    ("widgets/person_card.rs", include_str!("widgets/person_card.rs")),
    ("widgets/you_view.rs", include_str!("widgets/you_view.rs")),
    ("widgets/mini_map.rs", include_str!("widgets/mini_map.rs")),
];

/// The constructs the crate never uses. Split so that this list does not match itself.
pub(crate) fn banned() -> Vec<String> {
    [["f", "32"], ["f", "64"], ["Hash", "Map"], ["Hash", "Set"], ["Inst", "ant"], ["SystemT", "ime"], ["std::th", "read"], ["std::", "fs"], ["uns", "afe "], ["uns", "afe{"]]
        .iter()
        .map(|p| p.concat())
        .collect()
}

/// `src` with comments blanked (newlines kept, so the length and the lines stay), and with the contents of string and char
/// literals blanked too when `blank_literals` is set.
fn mask(src: &[char], blank_literals: bool) -> Vec<char> {
    let n = src.len();
    let mut out = src.to_vec();
    let blank = |out: &mut Vec<char>, from: usize, to: usize| {
        for c in &mut out[from..to] {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let c = src[i];
        if c == '/' && src.get(i + 1) == Some(&'/') {
            let end = (i..n).find(|&j| src[j] == '\n').unwrap_or(n);
            blank(&mut out, i, end);
            i = end;
        } else if c == '/' && src.get(i + 1) == Some(&'*') {
            let (mut depth, mut j) = (1, i + 2);
            while j < n && depth > 0 {
                if src[j] == '/' && src.get(j + 1) == Some(&'*') {
                    depth += 1;
                    j += 2;
                } else if src[j] == '*' && src.get(j + 1) == Some(&'/') {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j.min(n));
            i = j;
        } else if c == 'r' && (i == 0 || !(src[i - 1].is_alphanumeric() || src[i - 1] == '_')) && raw_open(src, i).is_some() {
            let (hashes, body) = raw_open(src, i).unwrap_or((0, i + 1));
            let close: Vec<char> = format!("\"{}", "#".repeat(hashes)).chars().collect();
            let end = (body..n).find(|&j| src[j..].starts_with(&close)).map_or(n, |j| j + close.len());
            if blank_literals {
                blank(&mut out, body, end.saturating_sub(close.len()).max(body));
            }
            i = end;
        } else if c == '"' {
            let mut j = i + 1;
            while j < n && src[j] != '"' {
                j += if src[j] == '\\' { 2 } else { 1 };
            }
            if blank_literals {
                blank(&mut out, i + 1, j.min(n));
            }
            i = j + 1;
        } else if c == '\'' {
            // A char literal is `'x'` or `'\..'`; anything else is a lifetime.
            let end = if src.get(i + 1) == Some(&'\\') { (i + 3..n.min(i + 12)).find(|&j| src[j] == '\'') } else { (src.get(i + 2) == Some(&'\'')).then_some(i + 2) };
            match end {
                Some(e) => {
                    if blank_literals {
                        blank(&mut out, i + 1, e);
                    }
                    i = e + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    out
}

/// `(number of #, index of the first char of the body)` when a raw string literal opens at `i` (`r"`, `r#"`, ...).
fn raw_open(src: &[char], i: usize) -> Option<(usize, usize)> {
    let hashes = src[i + 1..].iter().take_while(|&&c| c == '#').count();
    (src.get(i + 1 + hashes) == Some(&'"')).then_some((hashes, i + 2 + hashes))
}

fn skip_ws(st: &[char], mut j: usize) -> usize {
    while j < st.len() && st[j].is_whitespace() {
        j += 1;
    }
    j
}

/// The end (exclusive) of the item that starts at `from`, after its attributes: through `;` at depth 0, or through the
/// matching `}` and a `;` that follows it.
fn item_end(st: &[char], from: usize) -> Result<usize, String> {
    let mut j = skip_ws(st, from);
    while st.get(j) == Some(&'#') && st.get(j + 1) == Some(&'[') {
        let mut depth = 0;
        loop {
            match st.get(j) {
                Some('[') => depth += 1,
                Some(']') => depth -= 1,
                None => return Err("an unterminated attribute after #[cfg(test)]".into()),
                _ => {}
            }
            j += 1;
            if depth == 0 {
                break;
            }
        }
        j = skip_ws(st, j);
    }
    let mut paren = 0i32;
    while j < st.len() {
        match st[j] {
            '(' | '[' => paren += 1,
            ')' | ']' => paren -= 1,
            ';' if paren <= 0 => return Ok(j + 1),
            '{' if paren <= 0 => {
                let mut depth = 0;
                while j < st.len() {
                    match st[j] {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    j += 1;
                    if depth == 0 {
                        let k = skip_ws(st, j);
                        return Ok(if st.get(k) == Some(&';') { k + 1 } else { j });
                    }
                }
                return Err("unbalanced braces in the item after #[cfg(test)]".into());
            }
            _ => {}
        }
        j += 1;
    }
    Err("no end found for the item after #[cfg(test)]".into())
}

/// The production code of a file: comments blanked and every `#[cfg(test)]` item dropped, wherever it is. An error says the
/// file cannot be split reliably as text.
pub(crate) fn production_code(src: &str) -> Result<String, String> {
    let chars: Vec<char> = src.chars().collect();
    let (structure, text) = (mask(&chars, true), mask(&chars, false));
    let marker: Vec<char> = "#[cfg(test)]".chars().collect();
    let mut keep = vec![true; chars.len()];
    let mut i = 0;
    while i < chars.len() {
        if structure[i..].starts_with(&marker) {
            let end = item_end(&structure, i + marker.len()).map_err(|e| format!("{e}: move the tests behind the production code or into their own file"))?;
            keep[i..end].iter_mut().for_each(|k| *k = false);
            i = end;
        } else {
            i += 1;
        }
    }
    // A dropped item keeps its line breaks, so the lines of what remains are the lines of the file.
    Ok(text.iter().zip(&keep).filter(|p| *p.1 || *p.0 == '\n').map(|p| *p.0).collect())
}

/// What a file's production code breaks: one message per banned construct and line. The crate-level attribute that
/// forbids `unsafe` is allowed.
pub(crate) fn violations(name: &str, src: &str) -> Vec<String> {
    let code = match production_code(src) {
        Ok(code) => code,
        Err(e) => return vec![format!("{name}: {e}")],
    };
    let banned = banned();
    let mut found = Vec::new();
    for (n, line) in code.lines().enumerate().filter(|(_, l)| !l.contains("forbid(")) {
        for b in &banned {
            if line.contains(b.as_str()) {
                found.push(format!("{name}:{} contains {b}", n + 1));
            }
        }
    }
    found
}

/// Checks every listed source; returns the failures (empty when the rules hold).
pub(crate) fn check_sources(sources: &[(&str, &str)]) -> Vec<String> {
    sources.iter().flat_map(|(name, src)| violations(name, src)).collect()
}

/// Whether a path under `src/` is test code: a `tests.rs` or `*_tests.rs` file, anything under a `tests/` folder, or this file.
fn is_test_path(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let file = parts.pop().unwrap_or("");
    let stem = file.strip_suffix(".rs").unwrap_or(file);
    parts.contains(&"tests") || stem == "tests" || stem.ends_with("_tests") || stem == "source_rules"
}

/// The disagreements between the production files found on disk (paths under `src/`, any depth) and the list.
pub(crate) fn list_problems(found: &[String], listed: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    for f in found.iter().filter(|f| !is_test_path(f)) {
        if !listed.contains(&f.as_str()) {
            problems.push(format!("{f} is not in SOURCES"));
        }
    }
    for l in listed {
        if !found.iter().any(|f| f == l) {
            problems.push(format!("SOURCES lists {l}, which is not in src/"));
        }
    }
    problems
}

/// Every `.rs` file under `src/`, recursively, as `/` separated paths.
pub(crate) fn walk_src() -> Vec<String> {
    fn walk(dir: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).expect("a folder of src").map(|e| e.expect("an entry").path()).collect();
        entries.sort();
        for path in entries {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
            if path.is_dir() {
                walk(&path, &rel, out);
            } else if name.ends_with(".rs") {
                out.push(rel);
            }
        }
    }
    let mut out = Vec::new();
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), "", &mut out);
    out
}

#[test]
fn every_production_file_at_any_depth_is_listed() {
    let listed: Vec<&str> = SOURCES.iter().map(|s| s.0).collect();
    assert_eq!(list_problems(&walk_src(), &listed), Vec::<String>::new());
}

#[test]
fn a_module_added_inside_a_nested_folder_is_found() {
    let mut found = walk_src();
    found.push("widgets/text/extra.rs".to_string());
    let listed: Vec<&str> = SOURCES.iter().map(|s| s.0).collect();
    assert_eq!(list_problems(&found, &listed), vec!["widgets/text/extra.rs is not in SOURCES".to_string()]);
    let mut shorter = listed.clone();
    shorter.push("widgets/gone.rs");
    assert_eq!(list_problems(&walk_src(), &shorter), vec!["SOURCES lists widgets/gone.rs, which is not in src/".to_string()]);
    assert!(list_problems(&["widgets/tests/t_x.rs".to_string(), "widgets/tests.rs".to_string(), "a_tests.rs".to_string()], &[]).is_empty());
}

#[test]
fn a_production_declaration_after_the_test_module_is_read() {
    let banned = banned();
    let word = &banned[2]; // the hash map
    let src = format!("fn a() {{}}\n#[cfg(test)]\nmod tests {{\n    fn t() {{ let _ = \"}}\"; let _x: {word} = 1; }}\n}}\nfn late() {{ let _y: {word} = 2; }}\n");
    let found = violations("x.rs", &src);
    assert_eq!(found, vec![format!("x.rs:6 contains {word}")], "only the production line after the test module");
    let same_line = format!("#[cfg(test)] mod t;\nfn late() {{ {word} }}\n");
    assert_eq!(violations("y.rs", &same_line).len(), 1);
    assert!(violations("z.rs", &format!("fn a() {{}}\n#[cfg(test)]\nmod tests {{ fn t() {{ {word} }} }}\n")).is_empty(), "test code is not production");
}

#[test]
fn comments_strings_and_literals_do_not_confuse_the_reader() {
    let banned = banned();
    let word = &banned[2];
    let src = format!("// {word}\n/* {word} /* {word} */ {word} */\n#[cfg(test)]\nmod tests {{ const S: &str = \"{{{{\"; const C: char = '}}'; const R: &str = r#\"}}\"#; }}\nfn ok<'a>(x: &'a str) {{}}\n");
    assert!(violations("c.rs", &src).is_empty(), "{:?}", violations("c.rs", &src));
    assert_eq!(violations("c.rs", &format!("const S: &str = \"{word}\";\n")).len(), 1, "a banned word in a string is still reported");
    let err = violations("d.rs", "#[cfg(test)]\nmod tests {\n fn t() {\n");
    assert!(err[0].contains("move the tests behind the production code"), "{err:?}");
    assert!(violations("e.rs", "#[cfg(test)]\nconst A: [u8; 3] = [1, 2, 3];\nfn late() {}\n").is_empty());
}
