//! `ui_lines.rs`: the templates of the lines the game writes itself and the names of its items, as constants.

use crate::schema::Ui;

/// The text of `ui_lines.rs`: `UI_LINES`, one `(variant, slots, template)` row for each line, and `ITEM_NAMES`, one
/// `(concept, name)` row for each item, both in the order of the file.
pub(super) fn text(ui: &Ui) -> String {
    let mut lines = String::new();
    for line in &ui.lines {
        let slots: Vec<String> = line.slots.iter().map(|slot| format!("{slot:?}")).collect();
        lines.push_str(&format!("    ({:?}, &[{}], {:?}),\n", line.variant, slots.join(", "), line.template));
    }
    let mut items = String::new();
    for (concept, name) in &ui.items {
        items.push_str(&format!("    ({concept:?}, {name:?}),\n"));
    }
    format!(
        "pub const UI_LINES: &[(&str, &[&str], &str)] = &[\n{lines}];\n\npub const ITEM_NAMES: &[(&str, &str)] = &[\n{items}];\n"
    )
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;
