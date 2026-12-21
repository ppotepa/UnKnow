//! Role checks of the five pilot families (R5.1 cards F072-F075): the converses are mutual or stated absent, the reading
//! index and the wording index of every attachment come from one row, one stale endpoint is refused, a refused duplicate
//! names both bindings, and a table of roles written by hand (and not derived from the file) says what each preposition
//! of each family means. Written by reading the source; not compiled or run.

use super::binding::{validate, Fault, Pattern, Row, Slot, Template, FILE};
use super::*;

/// The views of the five pilot families, by family.
const PILOT_VIEWS: [(&str, &[&str]); 5] = [
    ("Exchange", &["Buy", "Sell"]),
    ("Transfer", &["Give", "Lend", "Borrow"]),
    ("Movement", &["Go", "Come", "Arrive", "Leave"]),
    ("Handling", &["Take", "Store", "Bring"]),
    ("Production", &["Make", "Build"]),
];

#[test]
fn a_converse_is_mutual_and_inside_its_family_and_a_view_with_none_is_a_stated_case() {
    let f = families();
    let (mut with, mut without) = (Vec::new(), Vec::new());
    for (family, views) in PILOT_VIEWS {
        for name in views {
            let v = f.view_named(name).unwrap_or_else(|| panic!("no view {name}"));
            assert_eq!(f.family_name(v), family, "{name}");
            match f.converse(v) {
                Some(other) => {
                    assert_eq!(f.converse(other), Some(v), "{name}: the converse is not mutual");
                    assert_eq!(f.family_name(other), family, "{name}: the converse is in another family");
                    with.push(*name);
                }
                None => without.push(*name),
            }
        }
    }
    assert_eq!(with, ["Buy", "Sell", "Lend", "Borrow"]);
    assert_eq!(without, ["Give", "Go", "Come", "Arrive", "Leave", "Take", "Store", "Bring", "Make", "Build"]);
}

#[test]
fn the_two_indexes_of_every_pilot_attachment_come_from_one_row_and_one_stale_endpoint_is_refused() {
    let f = families();
    let rows: Vec<Row> = f.binding().rows().to_vec();
    let mut checked = 0;
    for (_, views) in PILOT_VIEWS {
        for name in views {
            let v = f.view_named(name).unwrap_or_else(|| panic!("no view {name}"));
            // the reading index gives a row, and the wording index of the MCL role that row carries lists the same row
            for a in f.attachments().iter().filter(|a| a.view == v && a.projectable) {
                let bound = f.binding().parse(v, &a.prep, a.child).unwrap_or_else(|| panic!("{name} {} {}: not in the reading index", a.prep, a.child.name()));
                let mcl = bound.mcl.expect("a projectable attachment has a carrier");
                let said = f.binding().realise(v, mcl);
                assert!(said.iter().any(|r| std::ptr::eq(*r, bound.row)), "{name} {} {}: the wording index lacks the row the reading index gave", a.prep, a.child.name());
                checked += 1;
            }
            // one endpoint moved in one template only: the two templates no longer bind alike, and the view is named
            let at = rows
                .iter()
                .position(|r| r.view == v && r.template == Template::Statement && matches!(r.pattern, Pattern::Valency { .. }) && r.mcl.is_some())
                .unwrap_or_else(|| panic!("{name} has no row of its valency"));
            let mut bad = rows.clone();
            bad[at].mcl = Some(if rows[at].mcl == Some(Role::Time) { Role::Place } else { Role::Time });
            let e = validate(f, &bad).expect_err("a stale endpoint is refused");
            assert_eq!(e.file, FILE);
            assert!(e.keys.contains(*name), "{name}: {e}");
        }
    }
    assert!(checked >= 12, "only {checked} attachments were compared: the check is nearly vacuous");
}

#[test]
fn two_rows_with_one_key_and_different_roles_are_refused_naming_both_bindings() {
    let f = families();
    let rows: Vec<Row> = f.binding().rows().to_vec();
    let at = rows
        .iter()
        .position(|r| {
            r.template == Template::Statement
                && f.view_name(r.view) == "Sell"
                && r.mcl == Some(Role::Recipient)
                && r.slot == Slot::Prep("to".to_string())
                && matches!(r.pattern, Pattern::Valency { .. })
        })
        .expect("the file has the recipient of a sale");
    let mut twin = rows[at].clone();
    twin.mcl = Some(Role::Time);
    let mut bad = rows.clone();
    bad.push(twin);
    let e = validate(f, &bad).expect_err("two bindings of one key");
    assert_eq!((e.file, e.row, e.fault.clone()), (FILE, rows[at].line, Fault::DuplicateKey), "{e}");
    for role in [Role::Recipient, Role::Time] {
        assert!(e.keys.contains(role.name()), "the message names {}: {e}", role.name());
    }
    assert!(e.keys.contains("binds"), "{e}");
}

/// A table of roles written by hand from the grammar books, not derived from `families.ron`: the view, the preposition,
/// the kind of the phrase after it and the MCL role it fills (None: the view takes no such phrase).
const ORACLE: [(&str, &str, Kind, Option<Role>); 25] = [
    ("Buy", "from", Kind::Person, Some(Role::Source)),
    ("Buy", "for", Kind::Money, Some(Role::Amount)),
    ("Buy", "for", Kind::Person, Some(Role::Beneficiary)),
    ("Sell", "to", Kind::Person, Some(Role::Recipient)),
    ("Sell", "for", Kind::Money, Some(Role::Amount)),
    ("Lend", "to", Kind::Person, Some(Role::Recipient)),
    ("Borrow", "from", Kind::Person, Some(Role::Source)),
    ("Go", "to", Kind::Place, Some(Role::Goal)),
    ("Go", "from", Kind::Place, Some(Role::Source)),
    ("Come", "to", Kind::Place, Some(Role::Goal)),
    ("Arrive", "at", Kind::Place, Some(Role::Goal)),
    ("Leave", "from", Kind::Place, Some(Role::Source)),
    ("Take", "from", Kind::Person, Some(Role::Source)),
    ("Make", "from", Kind::Goods, Some(Role::Source)),
    ("Make", "with", Kind::Goods, Some(Role::Instrument)),
    ("Build", "in", Kind::Place, Some(Role::Place)),
    // incompatible: a kind or a preposition the view does not take is no role of it
    ("Buy", "from", Kind::Place, None),
    ("Buy", "to", Kind::Person, None),
    ("Sell", "from", Kind::Person, None),
    ("Go", "to", Kind::Person, None),
    ("Go", "for", Kind::Person, None),
    ("Take", "from", Kind::Place, None),
    ("Make", "to", Kind::Person, None),
    ("Make", "from", Kind::Person, None),
    ("Build", "from", Kind::Place, None),
];

#[test]
fn the_roles_written_by_hand_for_the_five_families_are_the_roles_the_rows_give() {
    let f = families();
    let mut said = 0;
    for (name, prep, kind, want) in ORACLE {
        let v = f.view_named(name).unwrap_or_else(|| panic!("no view {name}"));
        let got = f.binding().parse(v, prep, kind).and_then(|b| b.mcl);
        assert_eq!(got, want, "{name} {prep} {}", kind.name());
        // the attachment table the reader uses says the same, through the carrier of the family role
        let by_table = f.role_of(v, prep, kind).and_then(|a| f.carrier(v, a.role));
        assert_eq!(by_table, want, "{name} {prep} {} by the attachment table", kind.name());
        said += usize::from(want.is_some());
    }
    assert_eq!(said, 16, "the oracle has sixteen roles and nine refusals");
}
