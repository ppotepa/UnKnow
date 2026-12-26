//! A resident knows the words of its own trade (docs/lingua.md, invariant I1), and says no short line twice running.

use super::*;
use crate::basis::Basis;
use crate::speech::helpers::not_twice;

mod asked;

/// Every thing an activity of a resident's trade uses or makes is asked about, to a resident of that trade: no line is met
/// with a request to say it again. A denial ("I don't have sacks.") is an answer. A word that fails here is data lacking in
/// `languages/en/lexicon/`.
fn check_the_words_of_its_own_trade(most: usize) {
    let graph = worldgraph::graph();
    let base = Fix::new();
    let mut trades: Vec<(String, PersonId)> = Vec::new();
    for p in &base.sim.world().people {
        if !trades.iter().any(|(t, _)| *t == p.trade) {
            trades.push((p.trade.clone(), p.id));
        }
    }
    let mut failed = Vec::new();
    for (trade, who) in trades.into_iter().take(most) {
        let Some(kind) = crate::graph_view::trade_entry(&trade) else { continue };
        let mut words: Vec<String> = Vec::new();
        for act in graph.activities() {
            let resolved = graph.resolve(act);
            if graph.doer_of(&resolved) != Some(kind) {
                continue;
            }
            for role in ["material", "instrument", "result"] {
                if let Some(word) = graph.fixed(act, role).and_then(|n| graph.words.noun(n)) {
                    if !words.contains(&word.lemma) {
                        words.push(word.lemma.clone());
                    }
                }
            }
        }
        for word in words {
            let mut f = grain_fix();
            f.life.set_organic(crate::features::Organic::all());
            let at = speech_stand(&f.sim, who);
            f.life.set_visitors(vec![Stand { who: f.visitor, ..at }], 50);
            let line = format!("Do you use a {word}?");
            f.say(&line, Volume::Say, Some(who));
            for s in f.wait(12) {
                if s.utter.speaker == who && s.plan.utt.act == Act::Clarify && s.basis != Basis::Inferred("nothing-held") {
                    failed.push(format!("{trade}: {line} -> {}", s.utter.text));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn a_resident_knows_the_words_of_its_own_trade_short() {
    check_the_words_of_its_own_trade(2);
}

mod slow {
    use super::*;

    #[test]
    fn a_resident_knows_the_words_of_its_own_trade() {
        check_the_words_of_its_own_trade(usize::MAX);
    }
}

#[test]
fn no_short_line_twice_running() {
    let f = at_the_counter(1);
    let tongue = crate::speech::default_tongue();
    let lines = tongue.short_named();
    let mut manner = crate::speech::conv::Manner::default();
    let me = f.host;
    let first = not_twice(&mut manner, me, tongue, true, lines[0].to_string());
    let second = not_twice(&mut manner, me, tongue, true, lines[0].to_string());
    assert_eq!((first.as_str(), second.as_str()), (lines[0], lines[1]));
    // words of another kind pass as they are and forget nothing
    assert_eq!(not_twice(&mut manner, me, tongue, true, "Yes.".to_string()), "Yes.");
    assert_eq!(not_twice(&mut manner, me, tongue, true, lines[1].to_string()), lines[2]);
    // with the switch off nothing is changed
    assert_eq!(not_twice(&mut manner, me, tongue, false, lines[2].to_string()), lines[2]);
}
