//! Tests of `ui_lines.rs`.

use super::text;
use crate::{parse, schema::Ui};

#[test]
fn the_table_has_a_row_for_each_line_and_item() {
    let ui: Ui = parse("ui.ron", r#"Ui(lines: [(variant: "Offer", slots: ["item"], template: "Wanted: {item}."), (variant: "Shut", template: "No.")], items: [("Knife", "knife")])"#).unwrap();
    let out = text(&ui);
    assert!(out.contains(r#"("Offer", &["item"], "Wanted: {item}."),"#), "{out}");
    assert!(out.contains(r#"("Shut", &[], "No."),"#), "{out}");
    assert!(out.contains(r#"("Knife", "knife"),"#), "{out}");
}
