//! The motive extension runtime (C-RULE v2, A42, S47, A43): a test list goes through the same `run_rules` as the
//! generated index. The strict parity of the eight built-in sources stays in `registry.rs`, with no rule at all.

use std::cell::{Cell, RefCell};

use super::*;
use crate::motive::candidates::{generated, Emitter, Rule, RuleView, RULE_CONTRACT};

type Ranked = (Vec<Fx>, Vec<u64>, Vec<usize>, usize);

thread_local! {
    /// How many times each test rule was called.
    static CALLS: Cell<[u32; 3]> = const { Cell::new([0; 3]) };
    /// What `earlier` held (its length) when the first enabled rule was called, and whether the view read the world.
    static SEEN: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

fn called(slot: usize) {
    CALLS.with(|c| {
        let mut n = c.get();
        n[slot] += 1;
        c.set(n);
    });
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
    SEEN.with(|s| s.borrow_mut().push(v.earlier.len()));
    // The view is read-only and complete: the world, the life and the place of the resident can be read.
    assert!(v.sim.world().people.len() > v.who.index() && v.me.who == v.who && v.life.folk > 0);
    let id = e.emit(marker(90));
    assert_eq!(usize::from(id), v.earlier.len(), "the first emitted id is the length of what came before");
}

fn second_rule(_v: &RuleView<'_>, e: &mut Emitter<'_>) {
    called(2);
    e.emit(marker(90));
}

const OFF: Rule = Rule { id: "off", enabled: false, source: disabled_rule };
const ON: Rule = Rule { id: "on", enabled: true, source: first_rule };
const ON2: Rule = Rule { id: "on2", enabled: true, source: second_rule };

fn run(rules: &[Rule], minutes: u32, variants: bool) -> (Vec<Candidate>, Ranked) {
    let mut f = frozen(minutes);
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
    SEEN.with(|s| s.borrow_mut().clear());
}

#[test]
fn an_empty_rule_list_is_the_strict_direct_path() {
    for minutes in [0, 45, 300] {
        for variants in [false, true] {
            let (cands, rank) = run(&[], minutes, variants);
            let direct = run_path(minutes, variants, false);
            assert_eq!(cands, direct.0, "candidates after {minutes} minutes, variants {variants}");
            assert_eq!(rank, direct.1, "ranking after {minutes} minutes, variants {variants}");
        }
    }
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

#[test]
fn the_new_entries_keep_the_prefix_and_take_ids_by_position() {
    for variants in [false, true] {
        let base = run(&[], 300, variants).0;
        let (cands, _) = run(&[OFF, ON, ON2], 300, variants);
        assert_eq!(cands[..base.len()], base[..], "the prefix is unchanged");
        assert_eq!(cands.len(), base.len() + 2);
        for (i, c) in cands.iter().enumerate() {
            assert_eq!(usize::from(c.id), i, "an id is the place in the list");
        }
        assert!(cands[base.len()..].iter().all(|c| c.kind == CandKind::Remark));
    }
}

#[test]
fn ranking_ties_and_winner_follow_the_rules_of_the_rank_module_and_repeat() {
    for minutes in [0, 45, 300] {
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
fn generated_rule_ids_match_their_modules() {
    let (rules, contract, module_ids) = generated();
    assert_eq!(contract, RULE_CONTRACT, "the index was rendered for another contract: run `python -I scripts/rules.py sync`");
    assert_eq!(rules.len(), module_ids.len());
    for (i, (rule, id)) in rules.iter().zip(module_ids).enumerate() {
        assert_eq!(rule.id, *id, "rule {i}: the manifest id is not the id of its module");
    }
}
