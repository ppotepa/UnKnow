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
    assert_eq!(g.verb, "Kill");
    assert_eq!(g.agent, Who::Person(PersonId(3)));
    assert_eq!(g.patient, Who::Beast(0));
    assert_eq!(g.place, Site::At(PlaceId(5)));
    assert_eq!(g.time, Moment::Day(6));
    assert_eq!(g.thing, Stuff::None);
    assert_eq!(g.mode, Stance::Fact);
    assert!(g.valid());
    let not = edit::as_not(&m);
    assert_eq!(Gist::of(&not).unwrap().mode, Stance::Not);
    let asked = edit::ask_role(&m, Role::Agent);
    let g = Gist::of(&asked).unwrap();
    assert_eq!(g.mode, Stance::Asks(Facet::Agent));
    assert_eq!(g.agent, Who::Unknown);
}

#[test]
fn a_message_the_town_cannot_hold_is_listed() {
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:none e:Greet").unwrap_or_else(|_| edit::event("Be"));
    assert!(Gist::of(&m).is_err());
}

#[test]
fn the_facets_a_concept_takes_and_needs() {
    assert!(takes("Kill", Facet::Place) && !takes("Kill", Facet::Thing));
    assert!(needs("Kill", Facet::Patient) && !needs("Kill", Facet::Agent));
    assert!(needs("Give", Facet::Thing) && takes("Steal", Facet::Thing));
    assert!(!takes("Trespass", Facet::Patient));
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
    let b = blur_role(&m, Facet::Agent, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().agent, Who::Kind(2));
    let b = blur_role(&b, Facet::Agent, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().agent, Who::Someone);
    let b = blur_role(&b, Facet::Agent, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().agent, Who::Unknown);
    let victim = blur_role(&blur_role(&blur_role(&m, Facet::Patient, &kind, 10), Facet::Patient, &kind, 10), Facet::Patient, &kind, 10);
    assert_eq!(Gist::of(&victim).unwrap().patient, Who::Someone, "a needed facet stops at someone");
    let b = blur_role(&m, Facet::Time, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().time, Moment::About(6));
    let b = blur_role(&m, Facet::Place, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().place, Site::Near(PlaceId(5)));
}

#[test]
fn the_parts_build_a_message_that_reads_back() {
    let g = Gist::new("Steal").agent(Who::Person(PersonId(1))).patient(Who::Kind(3)).thing(Stuff::Coins(5)).at(Site::Near(PlaceId(2))).on(Moment::About(9));
    assert_eq!(Gist::of(&g.message()), Ok(g));
    let q = Gist::new("Attack").patient(Who::Person(PersonId(3))).mode(Stance::Asks(Facet::Agent));
    assert_eq!(Gist::of(&q.message()), Ok(q));
    let w = Gist::new("Need").agent(Who::Person(PersonId(1))).thing(Stuff::Help).mode(Stance::Wants(Who::Person(PersonId(2))));
    assert_eq!(Gist::of(&w.message()), Ok(w));
}

#[test]
fn public_clock_hour_survives_gist_without_becoming_a_calendar_day() {
    let claim = Gist::new("Kill").agent(Who::Person(PersonId(3)))
        .patient(Who::Beast(0)).on(Moment::ClockHour(24));
    let message = claim.message();
    assert!(message.validate().is_ok());
    assert_eq!(Gist::of(&message).unwrap().time, Moment::ClockHour(24));
    assert!(!Moment::ClockHour(24).covers(Moment::Day(24)));
    assert!(!Moment::ClockHour(24).covers(Moment::Lately));
    assert!(!Moment::Day(24).covers(Moment::ClockHour(24)));
    let bad = claim.on(Moment::ClockHour(25)).message();
    assert!(matches!(bad.validate(), Err(Invalid::ClockHour(_))));
}

/// The baker, trade code 16, goes the whole way: code → description → gist → code, and a person of that
/// trade blurs to the kind and then to someone. A code 16 spelt as a counted person is no baker.
#[test]
fn the_baker_code_goes_through_the_description_and_the_gist() {
    let baker = 16u8;
    assert_eq!(super::codes::TRADES.names.get(16).copied(), Some("Baker"));
    let m = kill(edit::kind(baker), edit::beast(0), edit::place(5), edit::day(6));
    assert_eq!(Gist::of(&m).unwrap().agent, Who::Kind(baker));
    let g = Gist::new("Kill").agent(Who::Kind(baker)).patient(Who::Beast(0));
    assert_eq!(Gist::of(&g.message()), Ok(g));
    let kind = |_: PersonId| baker;
    let person = kill(edit::person(7), edit::beast(0), edit::place(5), edit::day(6));
    let b = blur_role(&person, Facet::Agent, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().agent, Who::Kind(baker));
    let b = blur_role(&b, Facet::Agent, &kind, 10);
    assert_eq!(Gist::of(&b).unwrap().agent, Who::Someone);
    let counted_sixteen = Val::Node(Node::En(super::codes::counted("Person", 16)));
    assert_ne!(Gist::of(&kill(counted_sixteen, edit::beast(0), edit::place(5), edit::day(6))).map(|g| g.agent), Ok(Who::Kind(baker)));
}

/// L45: the legend's own description of the baker tells its trade code, which is the position of `baker` in the
/// game's trade list (16 in the core), as the other trades' rows do.
#[test]
fn the_legend_describes_the_baker_with_its_real_trade_code() {
    let baker = legend::get(legend::concept("Baker").unwrap()).unwrap();
    assert!(baker.joins.contains("TRADES baker"), "{}", baker.joins);
    assert!(!baker.joins.contains("no trade code"), "{}", baker.joins);
    assert_eq!(worldgraph::TRADES.iter().position(|t| *t == "baker"), Some(16));
    assert_eq!(super::codes::TRADES.names.get(16).copied(), Some("Baker"));
}
