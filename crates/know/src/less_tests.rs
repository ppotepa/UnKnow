use super::*;
use crate::claim::build::{feels, incident};
use crate::claim::Claim;
use kernel::PlaceId;
use world::{beast, social, Feeling, Pos, Who, Facet, Moment, Site};

const fn p(n: u32) -> PersonId {
    PersonId(n)
}
const NOW: GameTime = GameTime(9 * GameTime::DAY);
const EDDA: PersonId = PersonId(2);
const MILL: PlaceId = PlaceId(4);

fn tell(m: &mut Minds, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Heard {
    m.tell_held(teller, listener, c, now).heard
}

fn attack() -> Claim {
    Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(EDDA)).at(Site::At(MILL)).on(Moment::Day(9))
}

fn saw(c: Claim) -> Held {
    Held { claim: c, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
}

#[test]
fn whoever_holds_the_whole_holds_its_blurrings() {
    let mut m = Minds::new(4);
    m.set_kinds(&[3, 9, 9, 3]);
    m.learn_held(p(0), saw(attack()));
    let vague = attack().blur(Facet::Time, &|_| 0, 9).blur(Facet::Place, &|_| 0, 9);
    assert!(m.held(p(0), &vague).is_some());
    let farmer = attack().blur(Facet::Patient, &|_| 9, 9);
    assert_eq!(farmer.gist().patient, Who::Kind(9));
    assert!(m.held(p(0), &farmer).is_some());
    // Edda is a farmer, not a keeper.
    assert!(m.held(p(0), &attack().patient(Who::Kind(3))).is_none());
}

#[test]
fn two_fragments_from_two_tellers_merge_into_one_belief() {
    let mut m = Minds::new(5);
    let a_beast_attacked_edda = Claim::event("Attack").agent(Who::SomeBeast).patient(Who::Person(EDDA));
    let a_boar_attacked_someone = Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Someone).at(Site::Near(MILL));
    m.learn_held(p(0), saw(a_beast_attacked_edda.clone()));
    m.learn_held(p(1), saw(a_boar_attacked_someone.clone()));
    assert_eq!(tell(&mut m, p(0), p(3), &a_beast_attacked_edda, NOW), Heard::New);
    assert_eq!(tell(&mut m, p(1), p(3), &a_boar_attacked_someone, NOW), Heard::New);
    let held = m.all_held(p(3));
    assert_eq!(held.len(), 1, "{held:?}");
    let whole = Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(EDDA)).at(Site::Near(MILL));
    assert_eq!(held[0].claim, whole);
    assert_eq!(held[0].evidence, Evidence::Told);
    assert_eq!(m.held(p(3), &a_beast_attacked_edda).unwrap().teller, Some(p(0)));
    assert_eq!(m.held(p(3), &a_boar_attacked_someone).unwrap().teller, Some(p(1)));
}

#[test]
fn circular_and_repeated_tellings_do_not_add_evidence() {
    let mut m = Minds::new(5);
    let claim = attack();
    m.learn_held(p(0), saw(claim.clone()));
    tell(&mut m, p(0), p(1), &claim, NOW);
    tell(&mut m, p(1), p(2), &claim, NOW);
    tell(&mut m, p(2), p(3), &claim, NOW);
    m.watch_changes(true);
    let hash = m.hash();
    for (teller, listener) in [(p(3), p(0)), (p(3), p(1)), (p(0), p(1))] {
        assert_eq!(tell(&mut m, teller, listener, &claim, NOW.plus(GameTime::DAY)), Heard::Known);
    }
    assert_eq!(m.hash(), hash);
    assert!(m.take_changes().is_empty());

    m.learn_held(p(4), saw(claim.clone()));
    let confidence = m.held(p(1), &claim).unwrap().confidence;
    tell(&mut m, p(4), p(1), &claim, NOW);
    assert!(m.held(p(1), &claim).unwrap().confidence > confidence);
    let hash = m.hash();
    tell(&mut m, p(4), p(1), &claim, NOW.plus(GameTime::DAY));
    assert_eq!(m.hash(), hash);
}

#[test]
fn explicit_occurrences_keep_identical_claims_and_credited_roles_separate() {
    let (first, second) = (AccountId(101), AccountId(102));
    let full = attack().agent(Who::Person(p(0)));
    let partial = full.agent(Who::Someone);
    let mut m = Minds::new(8);
    m.absorb_account_held(p(1), saw(full.clone()), first, SourceId(11));
    m.absorb_account_held(p(2), saw(partial.clone()), first, SourceId(12));
    m.absorb_account_held(p(2), saw(full.clone()), second, SourceId(13));
    m.tell_account_held(p(1), p(3), &full, NOW, first);
    let originally = m.held_account(p(3), &full, first).unwrap().confidence;
    m.tell_account_held(p(2), p(3), &partial, NOW, first);
    assert_eq!(m.held_account(p(3), &full, first).unwrap().confidence, originally);
    m.tell_account_held(p(2), p(3), &full, NOW, second);
    assert_eq!(m.held_account(p(3), &full, first).unwrap().confidence, originally);
    assert!(m.held_account(p(3), &full, second).is_some());
    assert_eq!(m.held_of(p(3)).len(), 2);

    m.absorb_account_held(p(4), saw(full.clone()), first, SourceId(14));
    m.tell_account_held(p(4), p(3), &full, NOW, first);
    assert!(m.held_account(p(3), &full, first).unwrap().confidence > originally);
    assert_eq!(m.held_account(p(3), &full, second).unwrap().confidence, originally);
    assert_eq!(m.account_of_claim(p(3), &full), Some(first));
}

#[test]
fn a_worn_retelling_keeps_the_selected_intact_account() {
    let (first, second) = (AccountId(101), AccountId(102));
    let left = attack().agent(Who::Person(p(0)));
    let right = left.agent(Who::Person(p(1)));
    let blurred = right.agent(Who::Someone);
    let mut m = Minds::new(6);
    m.absorb_account_held(p(2), saw(left), first, SourceId(11));
    m.absorb_account_held(p(2), saw(right.clone()), second, SourceId(12));
    assert_eq!(m.account_of_claim(p(2), &blurred), Some(first));
    assert!(m.retell_held(p(2), p(3), &right, &blurred, NOW).new_belief);
    assert!(m.held_account(p(3), &blurred, first).is_none());
    assert!(m.held_account(p(3), &blurred, second).is_some());
    assert!(m.held_account(p(3), &right, second).is_none());
}

#[test]
fn corroboration_kept_by_the_teller_does_not_accompany_a_relay() {
    let claim = attack();
    let mut m = Minds::new(6);
    m.learn_held(p(0), saw(claim.clone()));
    m.learn_held(p(4), saw(claim.clone()));
    tell(&mut m, p(0), p(1), &claim, NOW);
    tell(&mut m, p(0), p(2), &claim, NOW);
    tell(&mut m, p(4), p(1), &claim, NOW);
    assert!(m.held(p(1), &claim).unwrap().confidence > m.held(p(2), &claim).unwrap().confidence);
    let hash = m.hash();
    assert_eq!(tell(&mut m, p(1), p(2), &claim, NOW), Heard::Known);
    assert_eq!(m.hash(), hash);
    tell(&mut m, p(4), p(2), &claim, NOW);
    assert_eq!(m.held(p(1), &claim).unwrap().confidence, m.held(p(2), &claim).unwrap().confidence);
}

#[test]
fn changes_coalesce_evidence_and_support_without_affecting_hash() {
    let claim = attack();
    let account = AccountId(3);
    let mut m = Minds::new(6);
    let mut unwatched = m.clone();
    m.watch_changes(true);
    let reported = Held { evidence: Evidence::Told, confidence: Unit::from_percent(70), ..saw(claim.clone()) };
    for minds in [&mut m, &mut unwatched] {
        minds.absorb_account_held(p(3), reported.clone(), account, SourceId(1));
        minds.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(2));
    }
    assert_eq!(m.hash(), unwatched.hash());
    assert!(unwatched.take_changes().is_empty());
    assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: None, after: Some(saw(claim.clone())) }]);

    m.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(2));
    assert!(m.take_changes().is_empty());
    m.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(3));
    assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: Some(saw(claim.clone())), after: Some(saw(claim.clone())) }]);
}

#[test]
fn weak_belief_receives_credit_only_for_the_four_retained_origins() {
    let claim = attack();
    let mut m = Minds::new(10);
    let listener = p(0);
    for witness in (1..=9).map(p) {
        m.learn_held(witness, saw(claim.clone()));
        m.adjust(listener, witness, 1, 0, -100);
    }
    tell(&mut m, p(1), listener, &claim, NOW);
    for witness in (2..=4).map(p) {
        let before = m.held(listener, &claim).unwrap().confidence;
        tell(&mut m, witness, listener, &claim, NOW);
        assert!(m.held(listener, &claim).unwrap().confidence > before);
    }
    assert!(m.held(listener, &claim).unwrap().confidence < Unit::from_percent(95));
    m.watch_changes(true);
    let hash = m.hash();
    for witness in (1..=9).map(p) {
        assert_eq!(tell(&mut m, witness, listener, &claim, NOW), Heard::Known);
    }
    assert!(m.take_changes().is_empty());
    assert_eq!(m.hash(), hash);
}

#[test]
fn scoped_observation_and_unscoped_report_do_not_merge_in_either_order() {
    let account = AccountId(42);
    let full = attack().agent(Who::Person(p(0)));
    let observed = full.agent(Who::Someone);
    let named = full.at(Site::Unknown);
    let report = Held { evidence: Evidence::Told, teller: Some(p(1)), hops: 1, ..saw(named.clone()) };
    for saw_first in [true, false] {
        let mut m = Minds::new(5);
        let listener = p(3);
        if saw_first {
            m.absorb_account_held(listener, saw(observed.clone()), account, SourceId(4));
        }
        assert_eq!(m.absorb_held(listener, report.clone()), Learnt::New);
        if !saw_first {
            m.absorb_account_held(listener, saw(observed.clone()), account, SourceId(4));
        }
        assert_eq!(m.held_of(listener).len(), 2);
        assert!(m.held(listener, &full).is_none());
        assert!(m.held_account(listener, &named, account).is_none());
        assert_eq!(m.held_account(listener, &observed, account).cloned(), Some(saw(observed.clone())));
        assert_eq!(m.account_of_claim(listener, &named), None);
    }
}

#[test]
fn provenance_and_retention_inputs_change_the_state_hash() {
    let claim = attack();
    let learner = p(3);
    let account = AccountId(42);
    let mut a = Minds::new(5);
    let mut b = a.clone();
    a.absorb_account_held(learner, saw(claim.clone()), account, SourceId(11));
    b.absorb_account_held(learner, saw(claim.clone()), account, SourceId(12));
    assert_eq!(a.held_of(learner), b.held_of(learner));
    assert_ne!(a.hash(), b.hash());

    let original = a.hash();
    b = a.clone();
    b.set_kin(learner, vec![EDDA]);
    assert_ne!(original, b.hash());
    b = a.clone();
    b.set_kinds(&[1]);
    assert_ne!(original, b.hash());
    a.watch_changes(true);
    for _ in 0..100 {
        assert!(a.take_changes().is_empty());
    }
    assert_eq!(a.hash(), original);
}

#[test]
fn fading_reports_blur_then_removal_for_the_same_memory() {
    let claim = attack();
    let mut m = Minds::new(6);
    tell(&mut m, p(0), p(3), &claim, NOW);
    let original = m.held(p(3), &claim).unwrap().clone();
    m.watch_changes(true);
    m.fade(NOW.plus(5 * GameTime::DAY));
    let aged = m.held_of(p(3))[0].clone();
    assert_ne!(aged.claim, claim);
    assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(original), after: Some(aged.clone()) }]);
    m.fade(NOW.plus(13 * GameTime::DAY));
    assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(aged), after: None }]);
}

#[test]
fn refuting_one_account_reports_what_changed_in_that_account() {
    let account = AccountId(18);
    let wrong = attack().agent(Who::Person(p(0)));
    let right = wrong.agent(Who::Person(p(4)));
    let mut m = Minds::new(6);
    m.absorb_account_held(p(1), saw(right.clone()), account, SourceId(11));
    m.tell_account_held(p(2), p(3), &wrong, NOW, account);
    m.watch_changes(true);
    let outcome = m.tell_account_held(p(1), p(3), &right, NOW, account);
    assert_eq!(outcome.heard, Heard::Refuted { liar: p(2) });
    let changes = m.take_changes();
    assert!(changes.iter().any(|change| {
        change.account == Some(account) && change.before.as_ref().is_some_and(|b| b.claim == wrong) && change.after.as_ref().is_some_and(|b| b.claim == right)
    }));
}

#[test]
fn a_reported_name_stays_reported_beside_a_sighting_in_either_order() {
    let full = attack().agent(Who::Person(p(0)));
    let partial = full.agent(Who::Someone);
    let rival = full.agent(Who::Person(p(4)));
    for sight_first in [true, false] {
        let mut m = Minds::new(6);
        if sight_first {
            m.learn_held(p(3), saw(partial.clone()));
        }
        assert_eq!(tell(&mut m, p(1), p(3), &full, NOW), Heard::New);
        if !sight_first {
            m.absorb_held(p(3), saw(partial.clone()));
        }
        let name = m.held(p(3), &full).unwrap();
        assert_eq!((name.evidence, name.confidence, name.teller, name.hops), (Evidence::Told, Unit::from_percent(70), Some(p(1)), 1));
        assert_eq!(m.held(p(3), &partial).cloned(), Some(saw(partial.clone())));
        let told = m.tell_held(p(5), p(3), &rival, NOW);
        assert_eq!(told.heard, Heard::Doubted);
        assert_eq!(told.contradicted.map(|b| b.teller), Some(Some(p(1))));
        assert_eq!(m.relation(p(3), p(5)).trust, 0);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.held(p(3), &full).is_none());
        assert_eq!(m.held(p(3), &partial).cloned(), Some(saw(partial.clone())));
    }
}

#[test]
fn a_later_direct_sighting_upgrades_a_reported_name() {
    let full = attack().agent(Who::Person(p(0)));
    let mut m = Minds::new(5);
    tell(&mut m, p(1), p(3), &full, NOW);
    let deed = Deed::new(full.message().clone(), Pos::default());
    let later = NOW.plus(GameTime::DAY);
    let report = m.witness_held(&deed, &[Onlooker { who: p(3), steps: 0, senses: 5, busy: false }], false, 1, later);
    assert!(report.newly.is_empty());
    let seen = Held { acquired: later, ..saw(full.clone()) };
    assert_eq!(m.held(p(3), &full).cloned(), Some(seen.clone()));
    m.fade(NOW.plus(13 * GameTime::DAY));
    assert_eq!(m.held(p(3), &full).cloned(), Some(seen));
}

#[test]
fn correcting_an_actor_keeps_reported_location_with_its_source_and_age() {
    let wrong = attack().agent(Who::Person(p(0)));
    let right = wrong.agent(Who::Person(p(4))).at(Site::Unknown);
    let retained = wrong.agent(Who::Unknown);
    let mut m = Minds::new(6);
    tell(&mut m, p(1), p(3), &wrong, NOW);
    let original = m.held(p(3), &wrong).unwrap().clone();
    m.learn_held(p(5), saw(right.clone()));
    let later = NOW.plus(GameTime::DAY);
    assert_eq!(tell(&mut m, p(5), p(3), &right, later), Heard::Refuted { liar: p(1) });
    assert!(m.held(p(3), &wrong).is_none());
    let location = m.held(p(3), &retained).unwrap().clone();
    assert_eq!(location, Held { claim: retained.clone(), ..original });
    assert!(m.held(p(3), &right.at(Site::At(MILL))).is_some());
    let total: usize = m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum();
    for _ in 0..100 {
        tell(&mut m, p(5), p(3), &right, later);
    }
    assert_eq!(m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum::<usize>(), total);
    m.fade(NOW.plus(13 * GameTime::DAY));
    assert!(m.held(p(3), &retained).is_none(), "correction must not refresh reported location retention");
}

#[test]
fn overlapping_deeds_keep_their_own_sources() {
    let yesterday = attack().agent(Who::Person(p(0))).on(Moment::Day(8));
    let today = attack().agent(Who::Person(p(1)));
    let earlier_seen = yesterday.agent(Who::Someone);
    let later_seen = today.agent(Who::Someone);
    let mut m = Minds::new(6);
    m.learn_held(p(3), saw(earlier_seen.clone()));
    m.absorb_held(p(3), saw(later_seen.clone()));
    tell(&mut m, p(4), p(3), &yesterday, NOW);
    tell(&mut m, p(5), p(3), &today, NOW);
    assert_eq!(m.held(p(3), &yesterday).unwrap().teller, Some(p(4)));
    assert_eq!(m.held(p(3), &today).unwrap().teller, Some(p(5)));
    m.fade(NOW.plus(13 * GameTime::DAY));
    assert_eq!(m.held_of(p(3)), &[saw(earlier_seen), saw(later_seen)]);
}

#[test]
fn aging_can_split_compatible_time_descriptions() {
    let day = attack();
    let around = day.on(Moment::About(12));
    let mut m = Minds::new(6);
    m.learn_held(p(3), saw(around.clone()));
    tell(&mut m, p(4), p(3), &day, NOW);
    assert_eq!(m.held_of(p(3)).len(), 1);
    m.fade(NOW.plus(5 * GameTime::DAY));
    let faded = day.on(Moment::About(9));
    assert_eq!(m.held_of(p(3)).len(), 2);
    assert_eq!(m.held(p(3), &faded).unwrap().teller, Some(p(4)));
    assert_eq!(m.held(p(3), &around).cloned(), Some(saw(around.clone())));
}

#[test]
fn the_edge_of_sight_gives_less_and_sharp_eyes_more() {
    let deed = Deed::new(attack().message().clone(), Pos::default());
    let mut lost = 0;
    for seed in 0..40 {
        let mut m = Minds::new(8);
        let far = Onlooker { who: p(5), steps: 6, senses: 1, busy: false };
        let near = Onlooker { who: p(6), steps: 2, senses: 1, busy: false };
        let w = m.witness_held(&deed, &[far, near], false, seed, NOW);
        for (who, took) in w.seen.iter().zip(&w.took) {
            assert!(attack().covers(took));
            if *who == p(6) {
                assert_eq!(*took, attack());
            } else if *took != attack() {
                lost += 1;
            }
        }
    }
    assert!(lost >= 5, "{lost}");
    let m = Minds::new(8);
    let sharp = (0..40).filter(|&s| m.muffled_claim(&attack(), 1, 9, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
    let dull = (0..40).filter(|&s| m.muffled_claim(&attack(), 1, 0, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
    assert!(sharp < dull, "{sharp} {dull}");
}

#[test]
fn a_dull_teller_wears_news_down_more_often() {
    let m = Minds::new(4);
    let worn = |wits| (0..200).filter(|&s| m.worn_in_telling_claim(&attack(), wits, Draw { seed: s, who: p(1), salt: 3 }, 9) != attack()).count();
    let (dull, sharp) = (worn(1), worn(8));
    assert!(dull > sharp && sharp > 0, "{dull} {sharp}");
    let f = m.worn_in_telling_claim(&attack(), 0, Draw { seed: 1, who: p(1), salt: 3 }, 9);
    assert!(attack().covers(&f) && attack().specificity() - f.specificity() <= 1);
}

#[test]
fn a_memory_blurs_by_steps_before_it_is_dropped() {
    let mut m = Minds::new(3);
    let mut heard = saw(attack());
    heard.evidence = Evidence::Told;
    heard.confidence = Unit::from_percent(70);
    m.learn_held(p(1), heard);
    m.learn_held(p(2), saw(attack()));
    let mut last = attack().specificity();
    for day in [5, 7, 9, 11] {
        let at = NOW.plus(day * GameTime::DAY);
        m.fade(at);
        let b = m.held_of(p(1))[0].clone();
        assert!(b.claim.specificity() < last && attack().covers(&b.claim), "day {day}: {}", b.claim.spell_view());
        last = b.claim.specificity();
        let once = m.hash();
        m.fade(at);
        assert_eq!(m.hash(), once);
    }
    let gone = m.fade(NOW.plus(13 * GameTime::DAY));
    assert!(m.held_of(p(1)).is_empty() && gone.iter().any(|f| f.who == p(1) && f.now.is_none()));
    assert_eq!(m.held_of(p(2))[0].claim, attack());
}

#[test]
fn what_concerns_oneself_or_ones_kin_wears_far_more_slowly() {
    let mut m = Minds::new(6);
    m.set_kin(p(3), vec![EDDA]);
    let mut heard = saw(attack());
    heard.evidence = Evidence::Told;
    heard.confidence = Unit::from_percent(25);
    for who in [1, 3, 2] {
        m.learn_held(p(who), heard.clone());
    }
    m.fade(NOW.plus(5 * GameTime::DAY));
    assert!(m.held_of(p(1)).is_empty(), "hearsay held weakly is gone");
    for who in [2, 3] {
        assert_eq!(m.held_of(p(who))[0].claim, attack(), "{who} still holds it whole");
    }
    m.fade(NOW.plus(15 * GameTime::DAY));
    let worn = m.held_of(p(3))[0].claim.clone();
    assert!(worn != attack() && attack().covers(&worn));
    m.fade(NOW.plus(41 * GameTime::DAY));
    assert!(m.held_of(p(2)).is_empty() && m.held_of(p(3)).is_empty());
}

#[test]
fn the_game_rules_beside_the_frame() {
    let feel = |f| feels(p(1), f, p(2));
    assert!(contradicts_claims(&feel(Feeling::Liking), &feel(Feeling::Fear)));
    let fright = incident(social::incident::FRIGHT, MILL, 3);
    let quarrel = incident(social::incident::QUARREL, MILL, 3);
    assert!(contradicts_claims(&fright, &quarrel) && !contradicts_claims(&fright, &fright));
    let blurred = attack().agent(Who::Someone);
    assert!(!contradicts_claims(&attack(), &blurred));
    let not = attack().not();
    assert!(contradicts_claims(&attack(), &not));
}

#[test]
fn a_far_id_allocates_nothing_much() {
    // A far id costs one row, and nothing else changes: no row is made for the ids below it.
    let mut m = Minds::new(3);
    let far = p(u32::MAX);
    m.adjust(far, p(1), 5, 7, -3);
    assert_eq!(m.relation(far, p(1)), Relation { familiarity: 5, liking: 7, trust: -3 });
    assert_eq!(m.relation(p(1), far), Relation::STRANGER);
    assert_eq!(m.relation(p(0), p(1)), Relation::STRANGER);
    assert_eq!(m.relation(far, p(2)), Relation::STRANGER);
    assert_eq!(m.rows.len(), 1, "one row, for the one holder with a relation");
}

#[test]
fn a_feeling_held_as_so_and_as_not_so_still_contradicts() {
    let liking = feels(p(1), Feeling::Liking, p(2));
    assert!(contradicts_claims(&liking, &liking.not()));
    assert!(contradicts_claims(&liking.not(), &liking));
    let trust_not = feels(p(1), Feeling::Trust, p(2)).not();
    assert!(!contradicts_claims(&liking, &trust_not), "a denied trust does not deny liking");
}
