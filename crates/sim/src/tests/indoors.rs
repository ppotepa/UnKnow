//! Tests of people inside buildings, and the time a long run takes.

use super::*;

#[test]
#[ignore]
fn days60() {
    let mut sim = Sim::new(genesis::generate(&Params::default()));
    let start = std::time::Instant::now();
    sim.advance(60 * 86400);
    println!("60 days of the default town: {:?}", start.elapsed());
    let mut sim = Sim::new(genesis::generate(&Params { people: 100, ..Params::default() }));
    let start = std::time::Instant::now();
    sim.advance(60 * 86400);
    println!("60 days of a town of 100: {:?}", start.elapsed());
}
