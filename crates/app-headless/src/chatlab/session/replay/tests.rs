//! Tests of the replay evidence: a rebuild tells a changed effect from equal words, and rows do not count.

use super::*;

fn is_err(e: &Event) -> bool {
    matches!(e, Event::Err(_))
}

#[test]
fn replay_detects_a_changed_counterparty_effect_with_the_same_words() {
    crate::kept_tests::on_kept(|| {
    let mut session = Session::new(Scene::default()).unwrap();
    session.apply("Hello.");
    let entry = session.log.last_mut().unwrap();
    entry.evidence.as_mut().unwrap().counterparty.as_mut().unwrap().coins[0] += 1;
    let old_says = entry.says.clone();

    let (replayed, _, changed, total) =
        rebuild(session.base.clone(), session.scene.clone(), session.log.clone()).unwrap();
    assert_eq!((changed, total), (1, 1));
    assert_eq!(replayed.log[0].says, old_says);
    })
}

#[test]
fn two_evidences_are_equal_whatever_their_rows() {
    crate::kept_tests::on_kept(|| {
    assert_eq!(RowText(vec!["a".into()]), RowText(vec!["b".into()]));
    })
}

#[test]
fn replay_compares_sale_arguments_and_both_holdings_even_with_equal_words() {
    crate::kept_tests::on_kept(|| {
    use town::reply::Deed;
    use world::things::Kind;

    let mut s = Session::new(Scene::default()).unwrap();
    for line in ["/cast host", "How much for two loaves?", "I'll take both."] {
        assert!(!s.apply(line).iter().any(is_err), "{line}");
    }
    let entry = s.log.last().unwrap();
    let evidence = entry.evidence.as_ref().unwrap();
    assert_ne!(evidence.input, 0);
    assert!(evidence.chosen.is_some() && evidence.reply.is_some());
    let price = s.log.iter().find(|entry| entry.line == "How much for two loaves?")
        .and_then(|entry| entry.evidence.as_ref()).unwrap();
    assert_ne!(price.input, evidence.input);
    assert!(price.delivered.iter().any(|(_, meaning)| meaning.spell().contains("Ev Cost")));
    assert!(matches!(evidence.deeds.as_slice(), [(Deed::Sell { qty: 2, coins: 3, .. }, DeedOutcome::Applied)]));
    let visitor = evidence.visitor.as_ref().unwrap();
    assert_eq!((visitor.coins, visitor.held.get(&(Kind::Loaf, true))), (-3, Some(&2)));
    let seller = evidence.counterparty.as_ref().unwrap();
    assert_eq!((seller.coins, seller.goods.get(&(0, Kind::Loaf))), ([3, 0], Some(&-2)));
    assert_eq!(evidence.obligations, [0; 6]);

    let replay = |log| rebuild(s.base.clone(), s.scene.clone(), log).unwrap();
    assert_eq!(replay(s.log.clone()).2, 0);
    let mut different = s.log.clone();
    let evidence = different.last_mut().unwrap().evidence.as_mut().unwrap();
    let (Deed::Sell { coins, .. }, _) = &mut evidence.deeds[0] else { panic!("sale") };
    *coins += 1;
    let (restored, _, changed, _) = replay(different);
    assert_eq!(restored.log.last().unwrap().says, entry.says);
    assert_eq!(changed, 1);
    })
}
