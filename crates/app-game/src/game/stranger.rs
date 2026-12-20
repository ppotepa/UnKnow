use know::fx::GistForms;
use super::*;
use world::About;
use overmind::{Moment, Rules};
use talk::{Act, Move, Outcome, Talk, Tone};

/// Counts of yields, partly, holds and hardens for one kind of move: 0 tells a
/// true deed, 1 asks whether a deed is true, 2 asks how they feel about someone.
fn tally(kind: u8, tone: Tone, seeds: u64) -> [u32; 4] {
    let mut out = [0u32; 4];
    for seed in 1..=seeds {
        let n = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32).sim.bodies().len();
        for who in 0..n as u32 {
            let who = PersonId(who);
            let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
            g.sim.advance(6 * 3600);
            // A true deed the listener does not hold, from someone else's own memory.
            let deed = (0..n as u32).flat_map(|q| g.soc.minds.beliefs(PersonId(q)).to_vec()).map(|b| b.claim)
                .find(|c| c.is_deed() && g.soc.minds.holds(who, c).is_none() && c.subject() != Some(who));
            let held = g.soc.minds.beliefs(who).iter().map(|b| b.claim).find(|c| c.is_deed());
            let third = PersonId((who.0 + 1) % n as u32);
            let topic = match kind {
                0 => deed,
                1 => held.or(deed),
                _ => Some(world::social::asks_feeling(who, third)),
            };
            let Some(topic) = topic else { continue };
            if kind == 0 { g.soc.minds.learn(g.player, Belief { claim: topic, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 }); }
            let act = if kind == 0 { Act::Tell } else { Act::Ask };
            let mut tension: Vec<Tension> = (0..n as u32).map(|i| g.sim.tension(PersonId(i))).collect();
            tension.push(g.player_tension);
            let mut talk = Talk::new();
            let mut m = Moment { now: g.sim.now(), seed, mood: g.sim.mood(), place: g.place_here(), tension: &mut tension, near: &[], deal: None };
            g.soc.exchange(&mut Rules, &mut talk, Move { actor: g.player, target: who, act: Act::Greet, tone: Tone::Plain, topic: None }, &mut m);
            let ex = g.soc.exchange(&mut Rules, &mut talk, Move { actor: g.player, target: who, act, tone, topic: Some(know::claim::Claim::from_gist(&topic)) }, &mut m).unwrap();
            out[match ex.outcome { Outcome::Yields => 0, Outcome::Partly => 1, Outcome::Holds => 2, Outcome::Hardens => 3 }] += 1;
        }
    }
    out
}

#[test]
#[ignore = "a report: cargo test -p app-game report -- --ignored --nocapture"]
fn report() {
    for (kind, name) in [(0u8, "tell a deed"), (1, "ask is it true"), (2, "ask about someone")] {
        for tone in [Tone::Plain, Tone::Warm] {
            println!("{name} {tone:?}: yields/partly/holds/hardens {:?}", tally(kind, tone, 10));
        }
    }
}

#[test]
fn a_fitting_specific_honest_move_gets_somewhere_with_most_strangers() {
    let [y, p, h, x] = tally(0, Tone::Plain, 3);
    assert!(y + p > h + x, "{:?}", [y, p, h, x]);
}
