//! A line with no reading is met from what was caught of it (`salvage.rs`, switch `salvage`). These hold once the hints of the
//! reading reach the pending answer (`engage.rs`).

use super::*;
use crate::basis::Basis;

/// What the host says back to `line`, with every switch on.
fn answers(line: &str) -> Vec<(Act, Basis)> {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    let host = f.host;
    f.say(line, Volume::Say, Some(host));
    f.wait(12).into_iter().filter(|s| s.utter.speaker == host).map(|s| (s.plan.utt.act, s.basis)).collect()
}

#[test]
fn a_remark_on_youth_is_met_with_the_age() {
    let got = answers("You look young to be a carpenter.");
    assert!(got.iter().any(|(act, basis)| *act == Act::Assert && *basis == Basis::Inferred("partial")), "{got:?}");
}

#[test]
fn a_partial_reading_never_does_a_deed() {
    let got = answers("Bread you me coins two now of the give.");
    assert!(got.iter().all(|(act, _)| !matches!(act, Act::Promise | Act::Offer)), "{got:?}");
}

#[test]
fn with_nothing_caught_the_short_line_stays() {
    let got = answers("Zzzq vvvk wrrrm.");
    assert!(got.iter().all(|(_, basis)| *basis != Basis::Inferred("partial")), "{got:?}");
}
