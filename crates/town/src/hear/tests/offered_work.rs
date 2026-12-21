//! The work the town offers, told in a talk and asked about after: the one list reaches what residents say.

use super::*;
use crate::opportunity::{Channels, Opportunity, OpportunityId, OpportunityStatus, Origin};
use kernel::CityId;

/// A piece of work on the board that no one has taken: someone needs a hand at a place, for coins.
fn posted(issuer: PersonId, place: PlaceId, reward: u32) -> Opportunity {
    Opportunity { id: OpportunityId(3 << 28), city: CityId::default(), origin: Origin::Shift, issuer, place: Some(place), wants: Vec::new(), reward, deadline: None, status: OpportunityStatus::Open, channels: Channels(Channels::BOARD), day: 0, text: String::new() }
}

fn said(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, player: PersonId, host: PersonId, line: &str) -> String {
    words(&say_to(sim, soc, board, life, player, host, line)).join(" ")
}

#[test]
fn a_seeker_is_told_the_offer_with_its_place_and_pay_and_can_ask_after_it() {
    let (mut sim, mut soc, mut board, mut life, host, player) = counter(1);
    life.set_organic(crate::features::Organic::all());
    let issuer = PersonId((host.0 + 3) % 16);
    let place = sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Farm).expect("a farm").id;
    life.show_offers(vec![posted(issuer, place, 4)]);
    let who = sim.world().people[issuer.index()].name.clone();
    let at = sim.world().place(place).name.clone();
    let told = said(&mut sim, &mut soc, &mut board, &mut life, player, host, "I need work.");
    assert!(told.contains(&who) && told.contains(&at) && told.contains('4'), "the offer, its place and its pay: {told}");
    let where_is = said(&mut sim, &mut soc, &mut board, &mut life, player, host, "Where is it?");
    let where_job = said(&mut sim, &mut soc, &mut board, &mut life, player, host, "Where is the job?");
    assert!(where_is.contains(&at), "it is the job: {where_is}");
    assert!(where_job.contains(&at), "{where_job}");
}

#[test]
fn with_no_offers_the_older_lines_stand() {
    let (mut sim, mut soc, mut board, mut life, host, player) = counter(1);
    life.set_organic(crate::features::Organic::all());
    let before = said(&mut sim, &mut soc, &mut board, &mut life, player, host, "I need work.");
    life.show_offers(Vec::new());
    let after = said(&mut sim, &mut soc, &mut board, &mut life, player, host, "I need work.");
    // the same answer to the same line is said again as a repeat (the bare "I see." no longer sets the two apart)
    assert_eq!(after.strip_prefix("I told you already: ").unwrap_or(&after), before);
}
