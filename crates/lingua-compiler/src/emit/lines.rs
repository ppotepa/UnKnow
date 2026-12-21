//! The line-shaped texts: the fields of a block, `classes.tsv`, `families.txt` and the section tables.

use crate::schema::{FamilyItem, Families, FunctionWords, Register, Sections};

/// One field of a block: two spaces, the key padded to seven letters, a space, the value (`  seq     A B`).
pub(super) fn field(out: &mut String, key: &str, value: &str) {
    out.push_str("  ");
    out.push_str(key);
    if value.is_empty() {
        out.push('\n');
        return;
    }
    for _ in key.len()..7 {
        out.push(' ');
    }
    out.push(' ');
    out.push_str(value);
    out.push('\n');
}

/// `classes.tsv`: `word<TAB>class<TAB>features joined by a space<TAB>gives or empty`, one row a line.
pub(super) fn classes(words: &FunctionWords) -> String {
    let mut out = String::new();
    for w in &words.rows {
        out.push_str(&w.word);
        out.push('\t');
        out.push_str(&w.class);
        out.push('\t');
        out.push_str(&w.features.join(" "));
        out.push('\t');
        if let Some(gives) = &w.gives {
            out.push_str(gives);
        }
        out.push('\n');
    }
    out
}

fn register(r: Register) -> &'static str {
    match r {
        Register::Neutral => "neutral",
        Register::Formal => "formal",
        Register::Informal => "informal",
        Register::Slang => "slang",
    }
}

/// `families.txt`: one record a line, in the order of the package.
pub(super) fn families(f: &Families) -> String {
    let mut out = String::new();
    for item in &f.items {
        match item {
            FamilyItem::Projection { name, events, requires } => {
                out.push_str(&format!("projection {name} events {} requires", events.join(" ")));
                for (k, v) in requires {
                    out.push_str(&format!(" {k}={v}"));
                }
            }
            FamilyItem::Family { name, roles } => {
                out.push_str(&format!("family {name}"));
                for r in roles {
                    out.push_str(&format!(" {}:{}", r.name, r.kind));
                    if r.loose {
                        out.push_str(":loose");
                    }
                }
            }
            FamilyItem::View { name, family, event, map } => {
                out.push_str(&format!("view {name} family {family} event {event}"));
                for (mcl, role) in map {
                    out.push_str(&format!(" {mcl}={role}"));
                }
            }
            FamilyItem::Converse(a, b) => out.push_str(&format!("converse {a} {b}")),
            FamilyItem::Sense { lemma, view, register: r } => {
                out.push_str(&format!("sense {lemma} view {view}"));
                if let Some(r) = r {
                    out.push_str(&format!(" register {}", register(*r)));
                }
            }
            FamilyItem::Attach { view, prep, kind, role } => out.push_str(&format!("attach {view} {prep} {kind} {role}")),
        }
        out.push('\n');
    }
    out
}

/// A table of sections: the preamble lines, then each section as `[name]` and its lines, verbatim.
pub(super) fn sections(s: &Sections) -> String {
    let mut out = String::new();
    for line in &s.preamble {
        out.push_str(line);
        out.push('\n');
    }
    for section in &s.sections {
        out.push('[');
        out.push_str(&section.name);
        out.push_str("]\n");
        for line in &section.lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
