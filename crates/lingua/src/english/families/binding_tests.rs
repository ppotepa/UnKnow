//! Tests of the binding rows (packet B03A; O07.07 and O07.09): both indexes come from the same rows, a mutated
//! fixture is refused with its file, line and keys, and the five pilot families each have rows in both directions.
//! Written by reading the source; not compiled or run.

use super::binding::{check, validate, Binding, Fault, Pattern, Row, Said, Slot, Template, FILE};
use super::*;

const TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/en/families.txt"));

/// The pilot families of B03A with two views each.
const PILOTS: [(&str, [&str; 2]); 5] = [
    ("Exchange", ["Buy", "Sell"]),
    ("Transfer", ["Give", "Borrow"]),
    ("Movement", ["Go", "Come"]),
    ("Handling", ["Take", "Bring"]),
    ("Production", ["Make", "Build"]),
];

/// The line (from 1) of the file that starts with `prefix`.
fn line_of(prefix: &str) -> usize {
    TEXT.lines().position(|l| l.starts_with(prefix)).unwrap_or_else(|| panic!("no line starts with {prefix}")) + 1
}

/// The file with `from` (found once) written as `to`.
fn edit(from: &str, to: &str) -> String {
    assert_eq!(TEXT.matches(from).count(), 1, "{from} is not found once");
    TEXT.replacen(from, to, 1)
}

/// What the two indexes say of a view: the reading of each of its attachments, and every slot the wording may use.
fn indexes(f: &Families, view: &str) -> (Vec<String>, Vec<String>) {
    let v = f.view_named(view).unwrap_or_else(|| panic!("no view {view}"));
    let b = f.binding();
    let parse: Vec<String> = f
        .attachments()
        .iter()
        .filter(|a| a.view == v)
        .map(|a| {
            let x = b.parse(v, &a.prep, a.child).expect("an attachment is in the index");
            format!("{} {} {} {:?}", a.prep, a.child.name(), f.role_name(x.role), x.mcl)
        })
        .collect();
    let mut roles: Vec<Role> = b.rows().iter().filter(|r| r.view == v).filter_map(|r| r.mcl).collect();
    roles.sort();
    roles.dedup();
    let mut realise = Vec::new();
    for mcl in roles {
        for r in b.realise(v, mcl) {
            let role = r.role.map(|x| f.role_name(x)).unwrap_or("-");
            realise.push(format!("{:?} {role} {} {}", mcl, r.slot.name(), r.pattern.name()));
        }
    }
    realise.sort();
    (parse, realise)
}

#[test]
fn the_shipped_file_derives_rows_and_every_check_passes() {
    let f = families();
    let rows = f.binding().rows();
    assert!(rows.len() > 300, "{} rows", rows.len());
    check(f).unwrap_or_else(|e| panic!("{e}"));
    for t in Template::ALL {
        assert!(rows.iter().any(|r| r.template == t), "{} has no row", t.symbol());
    }
    // a view with no converse is legal
    let take = f.view_named("Take").unwrap();
    assert_eq!(f.converse(take), None);
}

#[test]
fn the_parse_index_gives_what_the_attachments_say_and_the_wording_index_lists_the_same_rows() {
    let f = families();
    let b = f.binding();
    for a in f.attachments() {
        let bound = b.parse(a.view, &a.prep, a.child).unwrap_or_else(|| panic!("{} {} is not indexed", a.prep, a.child.name()));
        assert_eq!(bound.role, a.role);
        assert_eq!(bound.mcl, f.carrier(a.view, a.role));
        assert_eq!(bound.mcl.is_some(), a.projectable);
        assert_eq!(bound.row.line, a.line, "the row says where its attachment is written");
        if let Some(mcl) = bound.mcl {
            assert!(b.realise(a.view, mcl).iter().any(|r| std::ptr::eq(*r, bound.row)), "{} {} is not in the other index", a.prep, a.child.name());
        }
    }
    assert!(f.attachments().len() > 50);
}

#[test]
fn the_parse_index_agrees_with_the_attachment_table_for_every_view_preposition_and_kind() {
    let f = families();
    let b = f.binding();
    let preps = ["to", "from", "for", "at", "in", "on", "with", "about", "against", "alongside", "over", "by"];
    let mut hits = 0;
    for v in 0..f.views.len() {
        let view = ViewId(v as u16);
        for prep in preps {
            for kind in Kind::ALL {
                let old = f.role_of(view, prep, kind).map(|a| (a.role, a.projectable));
                let new = b.parse(view, prep, kind).map(|x| (x.role, x.mcl.is_some()));
                assert_eq!(old, new, "{} {prep} {}", f.view_name(view), kind.name());
                hits += usize::from(old.is_some());
            }
        }
    }
    assert!(hits > 50, "only {hits} hits");
}

#[test]
fn each_pilot_family_has_rows_for_the_syntax_and_for_the_attachments_in_both_templates() {
    let f = families();
    let b = f.binding();
    for (family, views) in PILOTS {
        for name in views {
            let v = f.view_named(name).unwrap();
            assert_eq!(f.family_name(v), family);
            for t in Template::ALL {
                let rows: Vec<&Row> = b.rows().iter().filter(|r| r.view == v && r.template == t).collect();
                assert!(rows.iter().any(|r| r.slot == Slot::Subject && r.mcl == Some(Role::Agent) && r.role.is_some()), "{name} has no subject");
                assert!(rows.iter().any(|r| matches!(r.pattern, Pattern::Valency { .. }) && matches!(r.slot, Slot::Object | Slot::Prep(_))), "{name} has no complement");
                assert!(rows.iter().any(|r| r.pattern == Pattern::Attached), "{name} has no attachment");
            }
        }
    }
}

#[test]
fn the_dative_alternation_is_the_legal_inverse_of_the_recipient() {
    let f = families();
    let b = f.binding();
    let sell = f.view_named("Sell").unwrap();
    assert_eq!(b.slots(sell, Role::Recipient), vec![&Slot::Object, &Slot::Prep("to".to_string())]);
    let row = |slot: Slot| {
        b.rows()
            .iter()
            .find(|r| r.template == Template::Statement && r.view == sell && r.mcl == Some(Role::Recipient) && r.slot == slot && matches!(r.pattern, Pattern::Valency { .. }))
            .unwrap_or_else(|| panic!("no row for {slot:?}"))
    };
    assert_eq!(row(Slot::Object).inverse, Some(Slot::Prep("to".to_string())));
    assert_eq!(row(Slot::Prep("to".to_string())).inverse, Some(Slot::Object));
    // the theme moves with it
    assert_eq!(b.slots(sell, Role::Theme), vec![&Slot::Object, &Slot::SecondObject]);
    // a role with one slot has no inverse
    let buy = f.view_named("Buy").unwrap();
    let from = b.rows().iter().find(|r| r.view == buy && r.mcl == Some(Role::Source) && matches!(r.pattern, Pattern::Valency { .. })).unwrap();
    assert_eq!(from.inverse, None);
}

#[test]
fn mutating_a_required_role_of_a_pilot_fails_validation_with_the_line_of_the_view() {
    for (view, carrier) in [("Buy", "agent=buyer"), ("Give", "agent=giver"), ("Go", "agent=mover"), ("Take", "agent=handler"), ("Make", "agent=maker")] {
        // another view of the family still carries the family role, so the file itself is read
        let f = Families::parse(&edit(&format!("event {view} {carrier} "), &format!("event {view} "))).unwrap_or_else(|e| panic!("{view}: {e}"));
        let e = check(&f).expect_err("a view without its agent is refused");
        assert_eq!(e.file, FILE, "{view} ({carrier})");
        assert_eq!(e.row, line_of(&format!("view {view} family")), "{view}: {e}");
        assert_eq!(e.fault, Fault::UnmappedRequired(Role::Agent), "{view}");
        assert!(e.keys.contains(view), "{view}: {e}");
    }
}

#[test]
fn swapping_two_carriers_of_a_pilot_breaks_both_indexes_or_fails_validation() {
    let base = Families::parse(TEXT).unwrap();
    let mut refused = 0;
    let mut changed = 0;
    for (view, from, to) in [
        ("Buy", "event Buy agent=buyer source=seller", "event Buy agent=seller source=buyer"),
        ("Give", "event Give agent=giver recipient=receiver", "event Give agent=receiver recipient=giver"),
        ("Go", "event Go agent=mover goal=destination source=origin", "event Go agent=mover goal=origin source=destination"),
        ("Take", "event Take agent=handler theme=goods source=holder", "event Take agent=holder theme=goods source=handler"),
        ("Make", "event Make agent=maker theme=thing source=material", "event Make agent=maker theme=material source=thing"),
    ] {
        let mutated = Families::parse(&edit(from, to)).unwrap_or_else(|e| panic!("{view}: {e}"));
        match check(&mutated) {
            Err(e) => {
                assert_eq!(e.file, FILE, "{view}");
                refused += 1;
            }
            Ok(_) => {
                let ((p0, r0), (p1, r1)) = (indexes(&base, view), indexes(&mutated, view));
                assert_ne!(p0, p1, "{view}: the parse index did not move");
                assert_ne!(r0, r1, "{view}: the wording index did not move");
                changed += 1;
            }
        }
    }
    assert_eq!(refused + changed, 5);
}

#[test]
fn a_converse_that_cannot_say_a_role_of_its_view_is_refused_at_the_view_that_loses_it() {
    let from = "recipient=buyer theme=goods amount=price place=site beneficiary=beneficiary";
    let to = "recipient=buyer theme=goods amount=price place=site";
    let f = Families::parse(&edit(from, to)).expect("the family role is still carried by Buy");
    let e = check(&f).expect_err("Sell cannot say the beneficiary of Buy");
    assert_eq!((e.file, e.row, e.fault.clone()), (FILE, line_of("view Buy family"), Fault::BrokenConverse), "{e}");
    assert!(e.keys.contains("converse Buy Sell"), "{e}");
}

#[test]
fn a_mutated_row_is_refused_with_its_file_its_line_and_its_keys() {
    let f = families();
    let rows: Vec<Row> = f.binding().rows().to_vec();
    validate(f, &rows).unwrap_or_else(|e| panic!("the valid fixture is refused: {e}"));
    let position = |keep: &dyn Fn(&Row) -> bool| rows.iter().position(|r| keep(r)).expect("the fixture has the row");

    // the type of a role: the price of a purchase cannot be filled by a place
    let at = position(&|r| r.template == Template::Statement && r.pattern == Pattern::Attached && r.child == Some(Kind::Money) && f.view_name(r.view) == "Buy");
    let mut bad = rows.clone();
    bad[at].child = Some(Kind::Place);
    let e = validate(f, &bad).expect_err("a place is no price");
    assert_eq!((e.file, e.row), (FILE, line_of("attach Buy for money price")));
    assert!(matches!(e.fault, Fault::IncompatibleKind { .. }) && e.keys.contains("Buy"), "{e}");

    // the inverse: the other slot of a recipient is a slot it does not have
    let at = position(&|r| {
        r.template == Template::Statement && f.view_name(r.view) == "Sell" && r.mcl == Some(Role::Recipient) && r.slot == Slot::Prep("to".to_string()) && matches!(r.pattern, Pattern::Valency { .. })
    });
    assert_eq!(rows[at].inverse, Some(Slot::Object));
    for stale in [Slot::SecondObject, Slot::Prep("zzz".to_string()), Slot::Prep("to".to_string())] {
        let mut bad = rows.clone();
        bad[at].inverse = Some(stale.clone());
        let e = validate(f, &bad).expect_err("a stale inverse is refused");
        assert_eq!((e.file, e.row, e.fault.clone()), (FILE, line_of("view Sell family"), Fault::BrokenInverse), "{stale:?}: {e}");
    }

    // the key: two rows with the same template, view, pattern and slot
    let mut bad = rows.clone();
    bad.push(rows[at].clone());
    let e = validate(f, &bad).expect_err("a repeated key is refused");
    assert_eq!((e.file, e.row, e.fault.clone()), (FILE, rows[at].line, Fault::DuplicateKey), "{e}");
    assert!(e.keys.contains("Sell") && e.keys.contains("statement"), "{e}");

    // the two templates bind alike
    let aux = position(&|r| r.template == Template::AuxQuestion && r.pattern == Pattern::Attached);
    let mut bad = rows.clone();
    bad[aux].mcl = Some(Role::Time);
    let e = validate(f, &bad).expect_err("the templates diverge");
    assert_eq!((e.file, e.fault.clone()), (FILE, Fault::TemplatesDiverge), "{e}");
}

#[test]
fn a_mutated_set_of_rows_gives_different_indexes_and_the_derived_set_is_the_one_checked() {
    let f = families();
    let rows: Vec<Row> = f.binding().rows().to_vec();
    let derived = Binding::derive(f);
    assert_eq!(derived.rows(), &rows[..], "deriving twice gives the same rows");
    let buy = f.view_named("Buy").unwrap();
    let mut bad = rows.clone();
    for r in bad.iter_mut().filter(|r| r.view == buy && r.pattern == Pattern::Attached && r.slot == Slot::Prep("from".to_string())) {
        r.mcl = Some(Role::Agent);
    }
    let moved = Binding::from_rows(bad);
    let (old, new) = (f.binding().parse(buy, "from", Kind::Person).unwrap(), moved.parse(buy, "from", Kind::Person).unwrap());
    assert_eq!((old.mcl, new.mcl), (Some(Role::Source), Some(Role::Agent)));
    assert!(moved.realise(buy, Role::Agent).iter().any(|r| r.pattern == Pattern::Attached), "the wording index moved with it");
    assert!(!f.binding().realise(buy, Role::Agent).iter().any(|r| r.pattern == Pattern::Attached));
}

#[test]
fn a_loose_role_is_declared_and_unsaid_so_the_reading_gives_a_gap() {
    let text = "family Exchange buyer:person goods:goods hall:place:loose\n\
        view Buy family Exchange event Buy agent=buyer theme=goods\n\
        attach Buy at place hall\n";
    let f = Families::parse(text).expect("a loose role needs no carrier");
    check(&f).unwrap_or_else(|e| panic!("{e}"));
    let buy = f.view_named("Buy").unwrap();
    let bound = f.binding().parse(buy, "at", Kind::Place).expect("the attachment is declared");
    assert_eq!(f.role_name(bound.role), "hall");
    assert_eq!(bound.mcl, None, "no MCL role carries it: the reading is a gap and the role is never invented");
    assert!(f.binding().realise(buy, Role::Place).is_empty());
}

#[test]
fn a_clause_that_drops_a_bound_complement_is_lost_and_one_slot_says_one_role() {
    let f = families();
    let b = f.binding();
    let buy = f.view_named("Buy").unwrap();
    let give = f.view_named("Give").unwrap();
    let said = [Said::Subject, Said::Bare];
    assert_eq!(b.lost(buy, &[Role::Amount], &said), Some(Role::Amount), "a dropped amount");
    assert_eq!(b.lost(buy, &[Role::Amount], &[Said::Subject, Said::Bare, Said::Prep("for")]), None);
    assert_eq!(b.lost(buy, &[Role::Source], &said), Some(Role::Source), "a missing source");
    assert_eq!(b.lost(buy, &[Role::Source], &[Said::Prep("from")]), None);
    assert_eq!(b.lost(buy, &[Role::Amount, Role::Beneficiary], &[Said::Prep("for")]), Some(Role::Beneficiary), "one slot, one role");
    assert_eq!(b.lost(buy, &[Role::Amount, Role::Beneficiary], &[Said::Prep("for"), Said::Prep("for")]), None);
    // a role the view has no row for is not checked
    assert!(b.realise(give, Role::Amount).is_empty());
    assert_eq!(b.lost(give, &[Role::Amount], &[]), None);
}

#[test]
fn the_templates_of_the_rows_are_constructions_of_the_english_grammar() {
    use crate::english::graph::with_grammar;
    let counts = with_grammar(|g| Template::ALL.map(|t| g.constructions().iter().filter(|c| c.template.as_deref() == Some(t.symbol())).count()))
        .expect("the English grammar compiles");
    assert!(counts.iter().all(|n| *n >= 4), "{counts:?}");
}

#[test]
fn the_told_shortage_is_a_recipe_of_the_grammar_and_no_symbol_of_the_rows() {
    use crate::english::graph::with_grammar;
    // The reading of "There is no bread at the inn." is data under a construction (docs/lingua.md 22.22): a meaning
    // line for a negative Have, the holder fixed as unknown, the thing and the place bound by path. No row names it.
    let lines = with_grammar(|g| {
        g.constructions().iter().filter(|c| c.semantics.iter().any(|l| l.starts_with("meaning Assert Have neg"))).map(|c| c.semantics.clone()).collect::<Vec<_>>()
    })
    .expect("the English grammar compiles");
    assert_eq!(lines.len(), 1, "one construction tells a shortage: {lines:?}");
    for want in ["fixed agent = unknown", "bind theme <- S.h", "bind place <- Rest.Pp.o"] {
        assert!(lines[0].iter().any(|l| l.starts_with(want)), "{want} is not a line of the recipe: {:?}", lines[0]);
    }
}
