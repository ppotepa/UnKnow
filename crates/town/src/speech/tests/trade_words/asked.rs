//! What any resident would know, asked in the town: a price of the thing asked and of no other.

use super::*;

/// The reply of a resident of `trade` to one line.
fn said_by(trade: &str, line: &str) -> String {
    let mut f = Fix::seeded_as(7, |p| p.trade = trade.into());
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(crate::features::Organic::all());
    let (_, s) = f.ask_host(line);
    s.iter().map(|x| x.utter.text.clone()).collect::<Vec<_>>().join(" | ")
}

fn check(cases: &[(&str, &str, &str, &str)]) {
    let mut failed = Vec::new();
    for &(trade, line, holds, lacks) in cases {
        let said = said_by(trade, line);
        if said.is_empty() || !said.contains(holds) || (!lacks.is_empty() && said.contains(lacks)) {
            failed.push(format!("{trade}: {line} -> {said:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn a_price_is_told_of_the_thing_asked_or_of_none() {
    check(&[
        ("potter", "How much is a chair?", "chair", "Bread"),
        ("potter", "How much is the jug?", "jug", "Bread"),
        ("potter", "How much is the big jug?", "", "Bread"),
        ("cooper", "How much does a small one cost?", "", "Bread"),
        ("potter", "How much is the bread?", "bread costs", ""),
    ]);
}
