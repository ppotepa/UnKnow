//! `acts.rs`: the rows of the acts and the set words, as constants the engine includes where its types are in scope
//! (`Construction`, `Shape`, `Kind`, `Modal` and `Act`).

use crate::schema::Acts;

/// The text of `acts.rs`: `CONSTRUCTIONS` (one row for each act, then the joined ones), `SHAPES` (one for each act), then one
/// constant for each set wording, each list, each pair list and each wording by register (plain, warm, polite, curt).
pub(super) fn text(acts: &Acts) -> String {
    let mut constructions = String::new();
    let rows = acts
        .shapes
        .iter()
        .map(|r| (&r.id, &r.act, r.level, &r.example))
        .chain(acts.joined.iter().map(|r| (&r.id, &r.act, r.level, &r.example)));
    for (id, act, level, example) in rows {
        let level = format!("{level:?}");
        constructions.push_str(&format!("    Construction {{ id: {id:?}, act: Act::{act}, level: {level:?}, example: {example:?} }},\n"));
    }
    let mut shapes = String::new();
    for r in &acts.shapes {
        let modal = r.modal.as_ref().map_or_else(|| "None".to_string(), |m| format!("Some(Modal::{m})"));
        shapes.push_str(&format!(
            "    Shape {{ act: Act::{}, lead: {:?}, bare: {:?}, kind: Kind::{}, modal: {modal}, future: {}, negate: {}, we: {} }},\n",
            r.act, r.lead, r.bare, r.kind, r.future, r.negate, r.we
        ));
    }
    let mut out = format!(
        "pub const CONSTRUCTIONS: &[Construction] = &[\n{constructions}];\n\nconst SHAPES: &[Shape] = &[\n{shapes}];\n\n"
    );
    for w in &acts.words {
        out.push_str(&format!("const {}: &str = {:?};\n", w.name, w.text));
    }
    for r in &acts.registers {
        out.push_str(&format!("const {}: [&str; 4] = [{:?}, {:?}, {:?}, {:?}];\n", r.name, r.plain, r.warm, r.polite, r.curt));
    }
    for l in &acts.lists {
        let words: Vec<String> = l.words.iter().map(|w| format!("{w:?}")).collect();
        out.push_str(&format!("const {}: [&str; {}] = [{}];\n", l.name, words.len(), words.join(", ")));
    }
    for l in &acts.pairs {
        let rows: Vec<String> = l.rows.iter().map(|(a, b)| format!("({a:?}, {b:?})")).collect();
        out.push_str(&format!("const {}: [(&str, &str); {}] = [{}];\n", l.name, rows.len(), rows.join(", ")));
    }
    out
}

#[cfg(test)]
#[path = "acts_tests.rs"]
mod tests;
