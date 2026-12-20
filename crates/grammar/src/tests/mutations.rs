//! One valid declaration, then one changed row at a time: the compiler names the row that was changed (F027).

use super::*;

/// The valid declaration, one row per line (lines 1 to 9); the template's rows are lines 3 to 6.
const VALID: [&str; 9] = [
    "classes PRON DO V",
    "features base",
    "template t<AUX, VF>",
    "  seq PRON:S AUX:x V(VF):L",
    "  means clause tell",
    "  binds AUX S",
    "construction c1 = t<DO, base>",
    "  example I do go.",
    "  stale L",
];

/// The declaration with the 1-based row `line` replaced by `row`.
fn mutated(line: usize, row: &str) -> String {
    let mut rows = VALID.to_vec();
    rows[line - 1] = row;
    text(&rows)
}

#[test]
fn the_unchanged_declaration_compiles_and_carries_both_fields() {
    let g = compile(&text(&VALID));
    let c = &g.constructions()[0];
    assert_eq!(c.fields, vec![("binds".to_string(), "DO S".to_string()), ("stale".to_string(), "L".to_string())]);
}

#[test]
fn a_key_with_no_value_is_named_by_its_own_row() {
    let error = Grammar::compile(&mutated(9, "  stale")).unwrap_err();
    assert_eq!(error, "line 9: stale has no value");
    let error = Grammar::compile(&mutated(6, "  binds")).unwrap_err();
    assert_eq!(error, "line 6: binds has no value", "a row of the template is named by its own line, not the line that instances it");
}

#[test]
fn a_penalty_that_is_not_a_number_is_named_by_its_own_row() {
    let error = Grammar::compile(&mutated(9, "  penalty many")).unwrap_err();
    assert_eq!(error, "line 9: penalty many is not a number");
    let error = Grammar::compile(&mutated(8, "  penalty -1")).unwrap_err();
    assert_eq!(error, "line 8: penalty -1 is not a number");
}

#[test]
fn a_changed_argument_of_the_template_is_named_by_the_row_of_the_sequence_it_lands_in() {
    let error = Grammar::compile(&mutated(7, "construction c1 = t<NOPE, base>")).unwrap_err();
    assert_eq!(error, "line 4: unknown symbol NOPE", "the sequence row of the template, where the argument is used");
    let error = Grammar::compile(&mutated(7, "construction c1 = t<DO, slow>")).unwrap_err();
    assert_eq!(error, "line 4: unknown feature slow");
    let error = Grammar::compile(&mutated(7, "construction c1 = t<DO>")).unwrap_err();
    assert_eq!(error, "line 7: template t takes 2 arguments, not 1", "a wrong count is the row of the construction");
}

#[test]
fn a_changed_symbol_in_the_template_sequence_is_named_by_that_row_for_every_construction() {
    let error = Grammar::compile(&mutated(4, "  seq PRON:S AUX:x W(VF):L")).unwrap_err();
    assert_eq!(error, "line 4: unknown symbol W");
    // A second construction of the same template: the error is the same row, found once.
    let mut rows = VALID.to_vec();
    rows[3] = "  seq PRON:S AUX:x W(VF):L";
    rows.push("construction c2 = t<DO, base>");
    assert_eq!(Grammar::compile(&text(&rows)).unwrap_err(), "line 4: unknown symbol W");
}
