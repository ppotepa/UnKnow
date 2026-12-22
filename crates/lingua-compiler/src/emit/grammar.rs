//! The text of one grammar: the header of its first file, then the items of every file in order.

use super::lines::field;
use super::meaning;
use crate::schema::{Block, Item};
use crate::Grammar;

/// The grammar text. The recipe lines of a construction stand in its block only when the grammar names no recipe text;
/// a template always keeps its own, because a recipe text is by construction name.
pub(super) fn text(g: &Grammar) -> String {
    let mut out = String::new();
    if let Some(h) = g.files.first().and_then(|(_, f)| f.header.as_ref()) {
        out.push_str(&format!("classes  {}\n", h.classes.join(" ")));
        out.push_str(&format!("features {}\n", h.features.join(" ")));
        if !h.open.is_empty() {
            out.push_str(&format!("open     {}\n", h.open.join(" ")));
        }
    }
    for (_, file) in &g.files {
        for item in &file.items {
            match item {
                Item::Rule(r) => out.push_str(&format!("rule {} := {}\n", r.name, r.alts.join(" | "))),
                Item::Part(p) => {
                    let says: Vec<&str> = p.alts.iter().map(|a| a.say.as_str()).collect();
                    out.push_str(&format!("rule {} := {}\n", p.name, says.join(" | ")));
                    for alt in &p.alts {
                        out.push_str(&format!("gives {} {} = {}\n", p.name, alt.say, alt.gives));
                    }
                }
                Item::Template(b) => block(&mut out, "template", b, true),
                Item::Construction(b) => block(&mut out, "construction", b, g.recipes.is_none()),
            }
        }
    }
    out
}

/// One template or construction: its line, then its fields in the order `seq`, `agree`, `means`, the recipe, `level`,
/// `penalty`, the examples.
fn block(out: &mut String, kind: &str, b: &Block, with_recipe: bool) {
    out.push_str(kind);
    out.push(' ');
    out.push_str(&b.name);
    if !b.params.is_empty() {
        out.push_str(&format!("<{}>", b.params.join(", ")));
    }
    if let Some(t) = &b.template {
        out.push_str(&format!(" = {}<{}>", t.name, t.args.join(", ")));
    }
    out.push('\n');
    if let Some(seq) = &b.seq {
        field(out, "seq", seq);
    }
    for agreement in &b.agree {
        field(out, "agree", agreement);
    }
    if let Some(means) = &b.means {
        field(out, "means", means);
    }
    if with_recipe {
        if let Some(recipe) = &b.meaning {
            for (key, value) in meaning::fields(recipe) {
                field(out, key, &value);
            }
        }
    }
    if let Some(level) = b.level {
        field(out, "level", &format!("{level:?}"));
    }
    if let Some(penalty) = b.penalty {
        field(out, "penalty", &penalty.to_string());
    }
    if b.first {
        field(out, "first", "yes");
    }
    if let Some(label) = &b.reports {
        field(out, "reports", label);
    }
    for example in &b.examples {
        field(out, "example", example);
    }
}
