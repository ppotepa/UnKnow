//! An introduction binds and is kept in the full profile (card H2).

use super::*;

/// The visitor at the keeper's counter with every organic switch on: the `full` profile (`Organic::all`).
fn full_at_the_counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    f
}

#[test]
fn an_introduction_binds_in_the_full_profile() {
    let mut f = full_at_the_counter();
    let before = f.soc.minds.relation(f.host, f.visitor).familiarity;
    let s = only(f.ask_host("My name is Anna.").1);
    assert_ne!(s.plan.utt.act, Act::Clarify, "{}", s.utter.text);
    assert!(f.soc.minds.relation(f.host, f.visitor).familiarity > before, "the name given back grows the bond once");
}

#[test]
fn an_introduction_is_not_turned_into_a_clarify() {
    for line in ["My name is Anna.", "I am Anna.", "I'm called Anna."] {
        let mut f = full_at_the_counter();
        let s = only(f.ask_host(line).1);
        assert_ne!(s.plan.utt.act, Act::Clarify, "{line} -> {}", s.utter.text);
    }
}

#[test]
fn a_name_fact_is_kept_after_an_introduction() {
    let mut f = full_at_the_counter();
    let _ = only(f.ask_host("My name is Anna.").1);
    let held = f.life.chat.facts().of(f.host, f.visitor);
    assert!(held.iter().any(|fact| fact.said.kind == crate::player_facts::Kind::Name && fact.said.text == "Anna"), "{held:?}");
}
