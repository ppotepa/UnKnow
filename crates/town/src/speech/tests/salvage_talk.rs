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

/// The host's words to `line`, made from the town it stands in.
fn said(line: impl Fn(&Fix) -> String) -> (Fix, Vec<Spoken>) {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    let host = f.host;
    let line = line(&f);
    f.say(&line, Volume::Say, Some(host));
    let got = f.wait(12).into_iter().filter(|s| s.utter.speaker == host).collect();
    (f, got)
}

fn words(got: &[Spoken]) -> String {
    got.iter().map(|s| s.utter.text.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_addressees_name_is_not_what_a_line_asks_about() {
    let (f, got) = said(|f| {
        let name = &f.sim.world().people[f.host.index()].name;
        format!("{}, how the zzzq of it goes?", name.split_whitespace().next().unwrap_or(name))
    });
    let name = f.sim.world().people[f.host.index()].name.clone();
    let text = words(&got);
    assert!(!text.contains(&format!("I am {name}")) && !text.contains(&format!("I'm {name}")), "{text}");
}

#[test]
fn the_way_to_the_shrine_is_answered_about_the_shrine() {
    let shrine = |f: &Fix| f.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Shrine).expect("a shrine").name.clone();
    let (f, got) = said(|f| format!("How do I get to the {}?", shrine(f)));
    let text = words(&got);
    assert!(text.contains(&shrine(&f)), "{text}");
}

#[test]
fn a_goodbye_beside_thanks_is_answered_as_a_goodbye() {
    let (_, got) = said(|_| "Thanks. I'll see you around.".to_string());
    assert!(got.iter().any(|s| s.plan.utt.act == Act::Farewell), "{:?}", words(&got));
}

#[test]
fn bread_near_the_square_is_not_answered_with_the_square() {
    let (_, got) = said(|_| "I smelt the zzzq bread all around the square.".to_string());
    let text = words(&got);
    assert!(!text.contains("square is") && !text.contains("Square is"), "{text}");
}

/// Whether the host answered a fact from what was caught, and whether it owned the miss.
fn met(got: &[Spoken]) -> (bool, bool) {
    let fact = got.iter().any(|s| s.basis == Basis::Inferred("partial"));
    let missed = got.iter().any(|s| crate::trace::reply_kind(&s.plan, s.basis) == crate::trace::ReplyKind::NotFollowed);
    (fact, missed)
}

#[test]
fn a_named_place_with_no_question_of_it_is_a_miss_and_not_its_distance() {
    for at in 0..3 {
        for line in ["Zzzq vvvk back from the {} wrrrm?", "Zzzq you ever vvvk from the {} wrrrm?", "Who zzzq vvvk near the {} wrrrm?"] {
            let (_, got) = said(|f| line.replace("{}", &f.sim.world().places[at].name));
            assert!(!met(&got).0, "{line} {at}: {}", words(&got));
        }
    }
}

#[test]
fn a_named_person_with_no_question_of_them_is_a_miss_and_not_their_trade() {
    for at in 0..3 {
        let (_, got) = said(|f| {
            let other = f.sim.world().people.iter().filter(|p| p.id != f.host).nth(at).expect("three others");
            format!("Zzzq vvvk {} wrrrm.", other.name)
        });
        assert!(!met(&got).0, "{at}: {}", words(&got));
    }
}

#[test]
fn a_where_fragment_is_told_where_the_place_is() {
    let shrine = |f: &Fix| f.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Shrine).expect("a shrine").name.clone();
    let (f, got) = said(|f| format!("Where zzzq vvvk the {} wrrrm?", shrine(f)));
    assert!(met(&got).0 && words(&got).contains(&shrine(&f)), "{}", words(&got));
}
