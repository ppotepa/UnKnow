//! `sum_form` (R5.1 S1.5): "Will you take five?" with no goods named is a counter-offer in coins for the thing last
//! spoken of. The contrast: the same verb asked of the listener with goods named (a quantity, not a sum) is no price.

use crate::english::*;

/// A context in which bread was just spoken of (referent 7), the thing a bare sum is put against.
fn about_bread() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.referents.push(Referent { id: 7, concept: Concept::Bread, person: false, name: None });
    cx
}

/// The best reading of a line: its act and content.
fn first(line: &str) -> (Act, Content) {
    let analysis = Engine.analyze(line, &about_bread());
    let reading = analysis.readings.first().unwrap_or_else(|| panic!("no reading for {line:?}"));
    (reading.utt.act, reading.utt.content.clone().expect("the reading has content"))
}

#[test]
fn a_bare_number_asked_of_the_listener_is_a_sum_of_coins_for_the_thing_spoken_of() {
    for line in ["Will you take five?", "Would you accept five?", "Can you do five?"] {
        let (act, k) = first(line);
        assert_eq!(act, Act::Propose, "{line}");
        assert_eq!((k.pred, k.coins, k.qty), (Concept::Pay, Some(5), None), "{line}");
        assert_eq!((k.agent, k.patient), (Arg::Speaker, Arg::Addressee), "{line}");
        assert!(matches!(k.thing, Arg::Thing { concept: Concept::Bread, .. }), "{line}: {:?}", k.thing);
    }
}

#[test]
fn goods_named_after_the_number_are_a_quantity_and_no_sum() {
    for line in ["Will you take five loaves?", "Could you take five loaves?"] {
        let (act, k) = first(line);
        assert_ne!(act, Act::Propose, "{line}: a price was not named");
        assert_eq!(k.coins, None, "{line}: five loaves are no five coins");
        assert_eq!(k.qty, Some(5), "{line}");
        assert!(matches!(k.thing, Arg::Thing { concept: Concept::Bread, .. }), "{line}: {:?}", k.thing);
    }
}

#[test]
fn coins_named_after_the_number_are_still_a_sum() {
    let (act, k) = first("Would you take five coins?");
    assert_eq!((act, k.pred, k.coins), (Act::Propose, Concept::Pay, Some(5)));
}
