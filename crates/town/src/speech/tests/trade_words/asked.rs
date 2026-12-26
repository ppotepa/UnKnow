//! What any resident would know, asked in the town: a price of the thing asked and of no other, the hours of the day,
//! and what a trade works with.

use super::*;
use super::super::support::{asked, at_the_counter};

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

#[test]
fn the_hours_of_the_day_are_told_from_the_clock() {
    let mut failed = Vec::new();
    for (line, holds) in [
        ("How long until dark?", "hour"),
        ("How long till nightfall?", "hour"),
        ("How long until evening?", "hour"),
        ("What time does the sun come up in the morning?", "5 o'clock"),
        ("When does the sun go down?", "21 o'clock"),
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic::all());
        let said = asked(&mut f, line);
        if !said.contains(holds) {
            failed.push(format!("{line} -> {said:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn a_trade_tells_what_it_works_with() {
    check(&[
        ("carpenter", "What kind of wood do you work with?", "timber", ""),
        ("carpenter", "Do you use a saw or an axe mostly?", "I use a saw", ""),
        ("carpenter", "What tools do you use?", "hammer", ""),
        ("host", "What do you cook your bread with?", "flour", ""),
        ("baker", "How do you bake bread?", "I use flour and an oven", ""),
        ("carpenter", "How long have you been working with wood?", "", "timber"),
        ("carpenter", "Who do you work with?", "", "timber"),
        ("carpenter", "Where do you work with wood?", "", "timber"),
    ]);
}

#[test]
fn the_everyday_lines_get_a_reply() {
    let mut failed = Vec::new();
    for line in [
        "Who should I stay away from?", "Is there anywhere cheap to sleep?", "Is there anybody you can't stand?", "Where can I get my boots mended?",
        "What's happened here lately?", "There's a boar about.", "How's life treating you?", "When does it get dark?", "How much for a room?",
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic::all());
        let said = asked(&mut f, line);
        println!("GOT {line} {said:?}");
        if said.is_empty() || said.contains("mean?") || said.contains("Which one") || said.contains("Pardon") {
            failed.push(format!("{line} -> {said:?}"));
        }
        if line == "When does it get dark?" && !said.contains("21 o'clock") || line == "How much for a room?" && said.contains("coin") {
            failed.push(format!("{line} -> {said:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn one_who_needs_a_ware_of_another_trade_hears_who_makes_it() {
    check(&[
        ("potter", "I need a candle.", "chandler makes candles.", ""),
        ("potter", "I need a barrel.", "cooper makes barrels.", ""),
        ("host", "I need a basket.", "I don't have baskets.", "What do you mean"),
    ]);
}

#[test]
fn a_counted_thing_not_had_is_denied_in_the_plural() {
    check(&[
        ("potter", "How much is the jug?", "I don't have jugs.", ""),
        ("potter", "How much is the big jug?", "I don't have jugs.", ""),
    ]);
}

#[test]
fn one_who_needs_a_thing_somebody_makes_hears_who_does() {
    for (trade, line) in [("potter", "I need a horseshoe."), ("smith", "I need a horseshoe."), ("potter", "I need a cloak."), ("potter", "I need a saddle.")] {
        println!("R {trade} | {line} -> {}", said_by(trade, line));
    }
    check(&[
        ("potter", "I need a horseshoe.", "The smith makes horseshoes.", ""),
        ("smith", "I need a horseshoe.", "I can make", ""),
        ("potter", "I need a cloak.", "tailor makes cloaks.", ""),
    ]);
}
