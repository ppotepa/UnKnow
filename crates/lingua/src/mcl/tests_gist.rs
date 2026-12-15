//! The reading of a claim's message and the rules run on it (docs/lingua.md 13.9, step 4L1h3).

use super::edit::{self, Val};
use super::gist::{Gist, Moment, Site, Stance, Stuff, Who};
use super::rungs::{blur_role, contradicts, needs, takes, Facet};
use super::*;
use kernel::{PersonId, PlaceId};

fn kill(by: Val, victim: Val, at: Val, on: Val) -> Message {
    let m = edit::event("Kill");
    let m = edit::with_role(&m, Role::Agent, &by);
    let m = edit::with_role(&m, Role::Patient, &victim);
    let m = edit::with_role(&m, Role::Place, &at);
    edit::with_role(&m, Role::Time, &on)
}

#[test]
fn a_message_reads_as_its_parts() {
    let m = kill(edit::person(3), edit::beast(0), edit::place(5), edit::day(6));
    let g = Gist::of(&m).unwrap();
    assert_eq!(g.concept, "Kill");
    assert_eq!(g.doer, Who::Person(PersonId(3)));
    assert_eq!(g.done, Who::Beast(0));
    assert_eq!(g.place, Site::At(PlaceId(5)));
    assert_eq!(g.time, Moment::Day(6));
    assert_eq!(g.thing, Stuff::None);
    assert_eq!(g.stance, Stance::Fact);
    assert!(g.valid());
    let not = edit::as_not(&m);
    assert_eq!(Gist::of(&not).unwrap().stance, Stance::Not);
    let asked = edit::ask_role(&m, Role::Agent);
    let g = Gist::of(&asked).unwrap();
    assert_eq!(g.stance, Stance::Asks(Facet::Doer));
    assert_eq!(g.doer, Who::Unknown);
}

#[test]
fn a_message_the_town_cannot_hold_is_listed() {
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:none e:Greet").unwrap_or_else(|_| edit::event("Be"));
    assert!(Gist::of(&m).is_err());
}

#[test]
fn the_facets_a_concept_takes_and_needs() {
    assert!(takes("Kill", Facet::Place) && !takes("Kill", Facet::Thing));
    assert!(needs("Kill", Facet::Done) && !needs("Kill", Facet::Doer));
    assert!(needs("Give", Facet::Thing) && takes("Steal", Facet::Thing));
    assert!(!takes("Trespass", Facet::Done));
}

#[test]
fn a_denial_and_a_fact_contradict_and_two_killers_of_one_victim_do() {
    let fact = kill(edit::person(3), edit::person(9), edit::place(5), edit::day(6));
    let denial = edit::as_not(&kill(edit::bare("Person"), edit::person(9), Val::Absent, Val::Absent));
    assert!(contradicts(&fact, &denial));
    assert!(contradicts(&denial, &fact));
    let other = kill(edit::person(4), edit::person(9), edit::place(5), edit::day(6));
    assert!(contradicts(&fact, &other));
    let elsewhere = kill(edit::person(4), edit::person(8), edit::place(5), edit::day(6));
    assert!(!contradicts(&fact, &elsewhere));
    assert!(!contradicts(&fact, &edit::as_asks_if(&fact)));
}

#[test]
fn a_blur_lowers_one_rung_and_keeps_what_the_concept_needs() {
    let kind = |p: PersonId| (p.0 % 5) as u8;
    let m = kill(edit::person(7), edit::person(9), edit::place(5), edit::day(6));
    let b = blur_role(&m, Facet::Doer, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().doer, Who::Kind(2));
    let b = blur_role(&b, Facet::Doer, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().doer, Who::Someone);
    let b = blur_role(&b, Facet::Doer, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().doer, Who::Unknown);
    let victim = blur_role(&blur_role(&blur_role(&m, Facet::Done, &kind, 10), Facet::Done, &kind, 10), Facet::Done, &kind, 10);
    assert_eq!(Gist::of(&victim).unwrap().done, Who::Someone, "a needed facet stops at someone");
    let b = blur_role(&m, Facet::Time, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().time, Moment::About(6));
    let b = blur_role(&m, Facet::Place, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().place, Site::Near(PlaceId(5)));
}
