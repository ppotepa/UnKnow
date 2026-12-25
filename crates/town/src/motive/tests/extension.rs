//! The motive extension runtime (C-RULE v3, A42, S47, A43, B02F): a test list goes through the same `run_rules` as the
//! generated index. The strict parity of the eight built-in sources stays in `registry.rs`, with no rule at all.
//!
//! Mutation by a rule is impossible by type, not by a check: `RuleView` holds shared references and copies of
//! plain data, with no `Life`, no `Sim`, no `Ctx` and no `&mut`, and `Emitter::emit` is the only way to add.
//! A rule that tried to write the world would not compile, which a runtime test cannot show; the plain-snapshot
//! test below shows the converse: a rule runs with no town at all.

use std::cell::{Cell, RefCell};

use super::*;
use crate::motive::candidates::{append, generated, run_rules, run_rules_capped, try_append, Belief, Emitter, Neighbour, Prior, Rule, RuleView, Snapshot, RULE_CONTRACT};

type Ranked = (Vec<Fx>, Vec<u64>, Vec<usize>, usize);

thread_local! {
    /// How many times each test rule was called.
    static CALLS: Cell<[u32; 3]> = const { Cell::new([0; 3]) };
    /// The order in which the rules were called (their slots).
    static SEQ: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    /// What `prefix` held (its length) when the first enabled rule was called.
    static SEEN: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    /// What the probe rule saw of the resident: observations, evidence, neighbours, prefix.
    static PROBED: RefCell<Vec<Probed>> = const { RefCell::new(Vec::new()) };
    /// The ids the burst rule was given, `None` for a refusal.
    static IDS: RefCell<Vec<Option<u16>>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Probed {
    observations: Vec<Belief>,
    evidence: Vec<Belief>,
    near: Vec<Neighbour>,
    prefix: Vec<Prior>,
}

fn called(slot: usize) {
    CALLS.with(|c| {
        let mut n = c.get();
        n[slot] += 1;
        c.set(n);
    });
    SEQ.with(|s| s.borrow_mut().push(slot));
}

/// A legal candidate that presses hard, so that it can win.
fn marker(urgency: u8) -> Candidate {
    Candidate { id: 0, kind: CandKind::Remark, target: SpeechTarget::Open, motive: Motive::Greeting, evidence: None, expected_cost: 0, urgency, relevance: 100, plan: None, intent: Intent::Sincere, alt_of: None }
}

fn disabled_rule(v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(0);
    e.emit(marker(99));
    let _ = v.who;
}

fn first_rule(v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(1);
    SEEN.with(|s| s.borrow_mut().push(v.prefix.len()));
    // The view is read-only and complete for what a rule may know: who, where, the neighbours and the prefix.
    assert!(v.prefix.iter().enumerate().all(|(i, p)| usize::from(p.id) == i));
    let id = e.emit(marker(90)).expect("the list has room");
    assert_eq!(usize::from(id), v.prefix.len(), "the first emitted id is the length of what came before");
}

fn second_rule(_v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(2);
    e.emit(marker(90));
}

/// Reads what the resident believes and presses by the first thing it observes, so that its output follows it.
fn probe_rule(v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(1);
    PROBED.with(|p| p.borrow_mut().push(Probed { observations: v.observations.to_vec(), evidence: v.evidence.to_vec(), near: v.near.to_vec(), prefix: v.prefix.to_vec() }));
    let seen = v.observations.first().and_then(|b| b.value).unwrap_or(0);
    e.emit(marker(u8::try_from(seen.clamp(0, 99)).unwrap_or(0)));
}

/// Tries to add five candidates and records what the emitter said to each.
fn burst_rule(_v: &RuleView<'_>, e: &mut Emitter<'_>) {
    for _ in 0..5 {
        let id = e.emit(marker(50));
        IDS.with(|i| i.borrow_mut().push(id));
    }
}

const OFF: Rule = Rule { id: "off", enabled: false, source: disabled_rule };
const ON: Rule = Rule { id: "on", enabled: true, source: first_rule };
const ON2: Rule = Rule { id: "on2", enabled: true, source: second_rule };
const PROBE: Rule = Rule { id: "probe", enabled: true, source: probe_rule };
const BURST: Rule = Rule { id: "burst", enabled: true, source: burst_rule };

/// Two rules that emit the very same candidate: equal in priority, told apart only by their place in the list.
fn tied<const SLOT: usize>(_v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(SLOT);
    e.emit(marker(90));
}

const T1: Rule = Rule { id: "t1", enabled: true, source: tied::<1> };
const T2: Rule = Rule { id: "t2", enabled: true, source: tied::<2> };

fn run(rules: &[Rule], minutes: u32, variants: bool) -> (Vec<Candidate>, Ranked) {
    run_with(rules, minutes, variants, |_| {})
}

/// [`run`] on a frozen input that `tweak` first changes (the cook's own mind, or somebody else's).
fn run_with(rules: &[Rule], minutes: u32, variants: bool, tweak: impl FnOnce(&mut Fix)) -> (Vec<Candidate>, Ranked) {
    let mut f = frozen(minutes);
    tweak(&mut f);
    let who = f.cook;
    let stands = f.life.chat_stands(&f.sim);
    let me = stands[who.index()];
    let grid = Grid::build(&stands);
    let cands = {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.candidates_with(rules, who, &me, &stands, &grid, variants, true, &mut cx)
    };
    let rank = ranked(&f, who, &cands);
    (cands, rank)
}

fn reset() {
    CALLS.with(|c| c.set([0; 3]));
    SEQ.with(|s| s.borrow_mut().clear());
    SEEN.with(|s| s.borrow_mut().clear());
    PROBED.with(|p| p.borrow_mut().clear());
    IDS.with(|i| i.borrow_mut().clear());
}

/// A plain projection with no town behind it.
fn plain_snapshot(prefix: &[Candidate]) -> Snapshot {
    Snapshot::new(PersonId(1), None, &[(1, PersonId(2)), (3, PersonId(5))], true, false, prefix, Vec::new(), Vec::new())
}

fn check_an_empty_rule_list(at: &[u32], variants: &[bool]) {
    for &minutes in at {
        for &variants in variants {
            let (cands, rank) = run(&[], minutes, variants);
            let direct = run_path(minutes, variants, false);
            assert_eq!(cands, direct.0, "candidates after {minutes} minutes, variants {variants}");
            assert_eq!(rank, direct.1, "ranking after {minutes} minutes, variants {variants}");
        }
    }
}

#[test]
fn an_empty_rule_list_is_the_strict_direct_path_short() {
    check_an_empty_rule_list(&[45], &[true]);
}

#[test]
fn a_disabled_rule_is_not_called_and_an_enabled_one_exactly_once() {
    reset();
    let base = run(&[], 45, false).0;
    let (cands, _) = run(&[OFF, ON], 45, false);
    assert_eq!(CALLS.with(Cell::get), [0, 1, 0]);
    assert_eq!(SEEN.with(|s| s.borrow().clone()), [base.len()], "the rule saw exactly what the eight sources emitted");
    assert_eq!(cands.len(), base.len() + 1);
    // Only a disabled rule: nothing is called, nothing changes.
    reset();
    assert_eq!(run(&[OFF], 45, false).0, base);
    assert_eq!(CALLS.with(Cell::get), [0, 0, 0]);
}

fn check_the_new_entries(all: &[bool], minutes: u32) {
    for &variants in all {
        let base = run(&[], minutes, variants).0;
        let (cands, _) = run(&[OFF, ON, ON2], minutes, variants);
        assert_eq!(cands[..base.len()], base[..], "the prefix is unchanged");
        assert_eq!(cands.len(), base.len() + 2);
        for (i, c) in cands.iter().enumerate() {
            assert_eq!(usize::from(c.id), i, "an id is the place in the list");
        }
        assert!(cands[base.len()..].iter().all(|c| c.kind == CandKind::Remark));
    }
}

#[test]
fn the_new_entries_keep_the_prefix_and_take_ids_by_position_short() {
    check_the_new_entries(&[true], 45);
}

fn check_ranking_ties(at: &[u32]) {
    for &minutes in at {
        let (base, base_rank) = run(&[], minutes, true);
        let (cands, rank) = run(&[ON, ON2], minutes, true);
        let n = base.len();
        let (scores, ties, order, win) = &rank;
        assert_eq!(scores[..n], base_rank.0[..], "the scores of the prefix");
        assert_eq!(ties[..n], base_rank.1[..], "the tie draws of the prefix are keyed by its ids");
        let state = ScoreState { silent_for: RATE, working: true, ..ScoreState::default() };
        for (i, c) in cands.iter().enumerate().skip(n) {
            assert_eq!(scores[i], score(c, &state), "the score of an added candidate");
        }
        // The order is by score (best first), then tie draw, then id: a permutation, sorted by that key.
        let mut seen = order.clone();
        seen.sort_unstable();
        assert_eq!(seen, (0..cands.len()).collect::<Vec<_>>());
        for w in order.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!((std::cmp::Reverse(scores[a]), ties[a], cands[a].id) <= (std::cmp::Reverse(scores[b]), ties[b], cands[b].id), "{a} before {b}");
        }
        // The winner is the first in that order that is silence or scores above zero.
        let first = order.iter().copied().find(|&i| cands[i].kind.silent() || scores[i] > Fx::ZERO).unwrap();
        assert_eq!(*win, first);
        // Two runs of one input are one result.
        assert_eq!(run(&[ON, ON2], minutes, true), (cands, rank));
    }
}

#[test]
fn ranking_ties_and_winner_follow_the_rules_of_the_rank_module_and_repeat_short() {
    check_ranking_ties(&[45]);
}

#[test]
fn two_tied_rules_run_in_the_registered_order_and_swapping_them_changes_only_the_call_order() {
    let base = run(&[], 45, true).0;
    let mut results = Vec::new();
    for (list, calls) in [([T1, T2], vec![1, 2]), ([T2, T1], vec![2, 1])] {
        reset();
        let (cands, rank) = run(&list, 45, true);
        assert_eq!(SEQ.with(|s| s.borrow().clone()), calls, "the rules are called in the order of the list");
        assert_eq!(cands.len(), base.len() + 2);
        let (a, b) = (&cands[base.len()], &cands[base.len() + 1]);
        assert_eq!((usize::from(a.id), usize::from(b.id)), (base.len(), base.len() + 1), "ids follow the order of the list");
        assert_eq!(Candidate { id: 0, ..a.clone() }, Candidate { id: 0, ..b.clone() }, "the two candidates are equal but for the id");
        // Two runs of one list are one result.
        reset();
        assert_eq!(run(&list, 45, true), (cands.clone(), rank.clone()));
        results.push((cands, rank));
    }
    assert_eq!(results[0], results[1], "equal candidates at equal places rank the same whichever rule added them");
}

#[test]
fn a_fact_the_resident_has_not_observed_changes_neither_the_proposals_nor_their_order() {
    let probe = |hidden: Option<i32>| {
        reset();
        let out = run_with(&[PROBE], 45, true, |f| {
            let (cook, other, work, now) = (f.cook, f.other, f.sim.world().person(f.cook).work, f.sim.now());
            // What the cook itself observes at its workplace: fixed in both runs.
            f.soc.minds.observe_state(cook, place_key(Stuff::Flour, work), 3, now, now, Stability::Mutable);
            if let Some(n) = hidden {
                // What somebody else believes of the cook's flour: a fact the cook has not observed.
                let key = person_key(Stuff::Flour, cook);
                f.soc.minds.observe_state(other, key, n, now, now, Stability::Mutable);
                assert_eq!(f.soc.minds.state(other, key, now).and_then(|v| v.value), Some(n), "the hidden fact is really there");
            }
        });
        (out, PROBED.with(|p| p.borrow().clone()))
    };
    let (plain, plain_seen) = probe(None);
    let (varied, varied_seen) = probe(Some(77));
    assert_eq!(plain_seen.len(), 1, "the probe ran once");
    assert!(!plain_seen[0].observations.is_empty(), "the probe was given the cook's observation");
    assert_eq!(plain_seen, varied_seen, "the projection is the same");
    assert_eq!(plain, varied, "the candidates, the scores, the tie draws, the order and the winner are the same");
}

#[test]
fn a_rule_follows_what_the_projection_holds() {
    let seen = |value: i32| {
        let prefix = [Candidate { kind: CandKind::Wait, ..marker(0) }];
        let key = StateKey { kind: 1, subject: 2 };
        let snap = Snapshot::new(PersonId(1), None, &[(1, PersonId(2)), (3, PersonId(5))], true, false, &prefix, vec![Belief { key, value: Some(value), held_at: GameTime(0) }], Vec::new());
        let mut out = prefix.to_vec();
        reset();
        let refused = run_rules(&[PROBE], &snap.view(), &mut out);
        (out, refused, PROBED.with(|p| p.borrow().clone()))
    };
    let (out, refused, probed) = seen(8);
    assert_eq!((out.len(), refused), (2, 0));
    assert_eq!((out[1].id, out[1].urgency), (1, 8), "the candidate followed the observation, with no town behind the view");
    assert_eq!(probed.len(), 1);
    assert_eq!(probed[0].near, [Neighbour { who: PersonId(2), gap: 1 }, Neighbour { who: PersonId(5), gap: 3 }]);
    assert_eq!(probed[0].prefix.len(), 1);
    assert_eq!(probed[0].prefix[0].kind, CandKind::Wait);
    let (other, _, _) = seen(3);
    assert_eq!(other[1].urgency, 3, "another observation, another candidate");
}

#[test]
fn the_view_summarises_the_built_in_prefix_and_the_neighbours_of_the_turn() {
    let base = run(&[], 300, true).0;
    reset();
    let (cands, _) = run(&[PROBE], 300, true);
    let seen = PROBED.with(|p| p.borrow().clone());
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].prefix, base.iter().map(Prior::of).collect::<Vec<_>>(), "the prefix is the summary of the eight sources, not of the rules");
    assert_eq!(cands[..base.len()], base[..]);
    assert!(!seen[0].near.is_empty(), "somebody stands within hearing of the cook");
    assert!(seen[0].near.windows(2).all(|w| w[0].gap <= w[1].gap), "nearest first");
}

#[test]
fn a_full_list_refuses_a_rules_candidates_and_an_id_never_wraps() {
    // The cap given: room for two more.
    let mut out = vec![marker(1)];
    let snap = plain_snapshot(&out);
    reset();
    let refused = run_rules_capped(&[BURST], &snap.view(), &mut out, 3);
    assert_eq!(IDS.with(|i| i.borrow().clone()), [Some(1), Some(2), None, None, None]);
    assert_eq!((refused, out.len()), (3, 3));
    assert!(out.iter().enumerate().all(|(i, c)| usize::from(c.id) == i), "an id is the place in the list");
    // The id type is the limit: the last id is 65535, and the list after it takes nothing.
    let mut full = vec![marker(0); 1 << 16];
    assert_eq!(try_append(&mut full, marker(1), usize::MAX), None);
    append(&mut full, marker(1));
    assert_eq!(full.len(), 1 << 16, "no candidate is added past the last id");
    full.pop();
    assert_eq!(try_append(&mut full, marker(1), usize::MAX), Some(u16::MAX));
    assert_eq!(full.len(), 1 << 16);
    assert_eq!(full[1 << 15].id, 0, "no earlier candidate was touched");
}

#[test]
fn generated_rule_ids_match_their_modules() {
    let (rules, contract, module_ids) = generated();
    assert_eq!(contract, RULE_CONTRACT, "the index was rendered for another contract: run `python -I scripts/rules.py register`");
    assert_eq!(rules.len(), module_ids.len());
    for (i, (rule, id)) in rules.iter().zip(module_ids).enumerate() {
        assert_eq!(rule.id, *id, "rule {i}: the manifest id is not the id of its module");
    }
}

#[test]
fn a_disabled_rule_among_tied_ones_changes_no_id_no_prefix_and_no_winner() {
    let base = run(&[], 45, true).0;
    let n = base.len();
    reset();
    let plain = run(&[T1, T2], 45, true);
    assert_eq!(plain.0.len(), n + 2, "both tied rules emitted");
    let (scores, _, _, win) = &plain.1;
    assert_eq!(scores[n], scores[n + 1], "the two are equal in score");
    assert!(scores[*win] >= scores[n], "the winner is never worse than the tied pair");
    for list in [[OFF, T1, T2], [T1, OFF, T2], [T1, T2, OFF]] {
        reset();
        let got = run(&list, 45, true);
        assert_eq!(SEQ.with(|s| s.borrow().clone()), vec![1, 2], "the disabled rule is never called and the others keep their order");
        assert_eq!(got.0[..n], base[..], "the prefix is unchanged");
        assert_eq!(got, plain, "the disabled rule's place in the list moves no id, score, order or winner");
    }
}

#[test]
fn proposing_with_registered_rules_leaves_the_town_as_it_was_and_the_same_list_comes_back() {
    let mut f = frozen(45);
    let who = f.cook;
    let stands = f.life.chat_stands(&f.sim);
    let me = stands[who.index()];
    let grid = Grid::build(&stands);
    let before = f.life.hash();
    let mut lens = Vec::new();
    for _ in 0..2 {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        lens.push(f.life.candidates_with(&[ON, ON2, T1], who, &me, &stands, &grid, true, true, &mut cx).len());
    }
    assert_eq!(f.life.hash(), before, "listing the candidates writes nothing the hash sees");
    assert_eq!(lens[0], lens[1], "the same look gives the same number of proposals");
    assert!(lens[0] >= 4, "silence, the rules' three, and whatever the built-in sources found");
}

mod slow {
    use super::*;

    #[test]
    fn an_empty_rule_list_is_the_strict_direct_path() {
        check_an_empty_rule_list(&[0, 45, 300], &[false, true]);
    }

    #[test]
    fn the_new_entries_keep_the_prefix_and_take_ids_by_position() {
        check_the_new_entries(&[false, true], 300);
    }

    #[test]
    fn ranking_ties_and_winner_follow_the_rules_of_the_rank_module_and_repeat() {
        check_ranking_ties(&[0, 45, 300]);
    }
}
