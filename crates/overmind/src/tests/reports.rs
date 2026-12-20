//! Tests of what a change reports before and after.

use super::*;

pub(super) fn alone_with(soc: &mut Society, who: PersonId, ops: &[Op]) -> Vec<Done> {
    let mut t = calm(3);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: None };
    soc.alone(who, ops, &mut m)
}

pub(super) fn moved(d: &Done) -> Option<(i32, i32)> {
    d.change.map(|c| (c.before, c.after))
}

#[test]
fn a_bond_a_strand_a_belief_and_a_rumour_report_before_and_after() {
    let mut soc = society(3);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, Held { confidence: Unit::from_percent(50), ..saw(&claim) });
    let done = alone_with(
        &mut soc,
        YOU,
        &[
            Op::Relate { from: YOU, to: EDDA, bond: Bond::Trust, by: 6 },
            Op::Relate { from: YOU, to: EDDA, bond: Bond::Trust, by: 90 },
            Op::Tense { who: YOU, strand: Strand::Anxiety, by: 10 },
            Op::believe(YOU, &claim, 20),
            Op::rumour(&claim, 5),
        ],
    );
    assert_eq!(moved(&done[0]), Some((0, 6)));
    assert_eq!((done[1].note, moved(&done[1])), (Note::Clamped, Some((6, 26))));
    assert_eq!(moved(&done[2]), Some((0, 10)));
    assert_eq!(moved(&done[3]), Some((50, 70)));
    assert_eq!(moved(&done[4]), Some((0, 5)));
}

#[test]
fn goods_coins_and_health_report_before_and_after() {
    let mut soc = shop();
    soc.health[YOU.index()] = 80;
    let done = alone_with(
        &mut soc,
        YOU,
        &[
            Op::Pay { from: YOU, to: EDDA, n: 8 },
            Op::Take { who: YOU, item: Item::Meat, n: 3 },
            Op::Store { from: YOU, item: Item::Meat, n: 2, at: PlaceId(0) },
            Op::Wound { who: YOU, by: 12 },
            Op::Give { from: YOU, to: EDDA, item: Item::Meat, n: 1 },
            Op::Pay { from: YOU, to: EDDA, n: 999 },
        ],
    );
    assert_eq!(moved(&done[0]), Some((50, 42)));
    assert_eq!(moved(&done[1]), Some((0, 3)));
    assert_eq!(moved(&done[2]), Some((3, 1)));
    assert_eq!(moved(&done[3]), Some((80, 68)));
    assert_eq!(moved(&done[4]), Some((1, 0)));
    assert_eq!((done[5].note, done[5].change), (Note::Dropped, None));
}

#[test]
fn a_telling_reports_what_it_changed() {
    let mut soc = society(3);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let done = alone_with(&mut soc, YOU, &[Op::tell(YOU, EDDA, &claim), Op::tell(YOU, EDDA, &claim)]);
    let first = done[0].told.clone().expect("a telling reports");
    assert_eq!((first.heard, first.new_belief), (know::Heard::New, true));
    assert_eq!(done[1].told.clone().map(|t| (t.heard, t.new_belief)), Some((know::Heard::Known, false)));
}

#[test]
fn an_exchange_reports_the_move_and_who_overheard() {
    let mut soc = society(4);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let near = [(PersonId(3), 0)];
    let mut t = calm(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    let said = mv(Act::Tell, Tone::Plain, Some(claim));
    let ex = soc.exchange(&mut Rules, &mut Talk::new(), said.clone(), &mut m).unwrap();
    assert_eq!(ex.mv, said);
    assert_eq!(ex.earshot, vec![PersonId(3)]);
    assert_eq!(ex.heard.iter().map(|(p, _)| *p).collect::<Vec<_>>(), ex.earshot);
    assert_eq!(ex.log.len(), 1 + ex.heard.len() + 1);
    assert!(ex.done.iter().any(|d| d.change.is_some() || d.told.is_some()));
}

#[test]
fn an_overhearer_at_the_edge_of_earshot_takes_away_less() {
    let claim = theft(TOM);
    let (mut heard, mut less) = (0, 0);
    for seed in 0..60 {
        let mut soc = society(6);
        for p in [4, 5] {
            soc.people[p].sheet.attributes[world::Attribute::Senses as usize] = 3;
        }
        soc.minds.learn_held(YOU, saw(&claim));
        let near = [(PersonId(4), 1), (PersonId(5), 4)];
        let mut t = calm(6);
        let mut m = Moment { now: NOW, seed, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
        let ex = soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Tell, Tone::Plain, Some(claim.clone())), &mut m).unwrap();
        assert_eq!(soc.minds.held(PersonId(4), &claim).map(|b| b.claim.clone()), Some(claim.clone()), "near and clear: the whole of it");
        if ex.earshot.contains(&PersonId(5)) {
            heard += 1;
            let took: Claim = soc.minds.held_of(PersonId(5)).iter().map(|b| b.claim.clone()).find(|c| claim.covers(c)).expect("something taken away");
            if took != claim {
                less += 1;
            }
        }
    }
    assert!(heard > 3 && less > 0 && less < heard + 1, "{heard} {less}");
}
