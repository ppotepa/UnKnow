use super::*;
use lingua::speech_plan::LanguageContext;
use lingua::english::{Engine, LanguageEngine};

fn content(line: &str) -> Content {
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.readings.first().and_then(|r| r.utt.content.clone()).unwrap_or_else(|| panic!("no reading of {line:?}"))
}

#[test]
fn a_need_of_rest_is_found_alone_or_joined() {
    assert!(needs_rest(&content("I'm tired and I need to rest.")));
    assert!(!needs_rest(&content("I only have ten coins on me.")));
}

#[test]
fn a_wish_to_buy_has_the_shape_the_purchase_path_takes() {
    let c = content("I'd like to buy two loaves, please.");
    assert!(c.pred == Concept::Want && is_thing(&c.thing, Concept::Buy) && is_thing(&c.patient, Concept::Bread) && c.qty == Some(2));
    let h = content("The man who sold me this bread said you could help me.");
    assert!(h.pred == Concept::HelpV && h.agent == Arg::Addressee && h.patient == Arg::Speaker);
}
