//! The account of a turn (reply/accounting.rs, card B05C): what each plan is to its question, which optional parts go first,
//! what is recorded of what was left out, and the breaches of what the resident holds. Typed values throughout.

use super::*;
use world::Evidence;

fn p(act: Act) -> SpeechPlan {
    plan(act, None, Certainty::Sure, Register::Plain)
}

fn one(act: Act) -> Turn {
    Turn::one(p(act), None, 0)
}

fn acts(turn: &Turn) -> Vec<Act> {
    turn.parts.iter().map(|part| part.said.plan.utt.act).collect()
}

fn ids(turn: &Turn) -> Vec<PartId> {
    turn.parts.iter().map(|part| part.id).collect()
}

fn id(sentence: u8, index: u8) -> PartId {
    PartId { sentence, index }
}

fn bread(certainty: Certainty) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).qty(3).certainty(certainty).plan()
}

fn told_by_someone() -> SpeechPlan {
    Say::new(Act::Assert, Concept::Tell).agent(Np::Third(1)).patient(Np::Speaker).thing(Np::Third(2)).plan()
}

fn part_of(plan: SpeechPlan, basis: crate::basis::Basis) -> ReplyPart {
    let mut turn = Turn::one(plan, None, 0);
    let mut part = turn.parts.remove(0);
    part.basis = basis;
    part
}

#[test]
fn a_plan_is_answered_unknown_refused_or_a_request_to_clarify_by_its_act_and_clause() {
    let cannot_say = Say::new(Act::Assert, Concept::Say).agent(Np::Speaker).negated(true).plan();
    let cases = [
        (p(Act::Refuse), Disposition::Refused),
        (p(Act::Clarify), Disposition::NeedsClarification),
        (plan(Act::Assert, None, Certainty::DontKnow, Register::Plain), Disposition::Unknown),
        (cannot_say, Disposition::Unknown),
        (told_by_someone(), Disposition::Answered),
        (bread(Certainty::Think), Disposition::Answered),
        (p(Act::Accept), Disposition::Answered),
    ];
    for (plan, want) in cases {
        assert_eq!(Disposition::of_plan(&plan), want, "{plan:?}");
    }
}

#[test]
fn a_greeting_is_cut_before_detail_and_the_cut_is_recorded_with_the_id_of_the_part() {
    let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 0);
    let second = Turn::of(vec![p(Act::Refuse), p(Act::Offer)], 0, None, 0);
    let joined = join_sentence_answers(vec![first, second]).expect("two answers");
    assert_eq!(acts(&joined), [Act::Assert, Act::Refuse, Act::Offer]);
    assert_eq!(ids(&joined), [id(0, 1), id(1, 0), id(1, 1)], "the parts keep the sentence they answer through the join");
    assert_eq!(joined.coverage.dropped, [(id(0, 0), Omitted::OverBudget)]);
    assert_eq!(joined.plan().utt.act, Act::Assert);
}

#[test]
fn a_part_that_carries_a_doubt_is_kept_over_plain_detail() {
    let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 0);
    let doubtful = plan(Act::Exclaim, None, Certainty::Think, Register::Plain);
    let second = Turn::of(vec![p(Act::Refuse), p(Act::Offer), doubtful], 0, None, 0);
    let joined = join_sentence_answers(vec![first, second]).expect("two answers");
    assert_eq!(acts(&joined), [Act::Assert, Act::Refuse, Act::Exclaim], "the doubt stays, the plain detail goes");
    assert_eq!(joined.coverage.dropped, [(id(0, 0), Omitted::OverBudget), (id(1, 1), Omitted::OverBudget)]);
    assert_eq!(joined.parts[2].said.plan.certainty, Certainty::Think);
}

#[test]
fn the_required_parts_are_never_cut_whatever_the_budget() {
    let crowded = (0..PLAN_CAP + 2).map(|_| one(Act::Assert)).collect::<Vec<_>>();
    let joined = join_sentence_answers(crowded).expect("answers");
    assert_eq!(joined.parts.len(), PLAN_CAP + 2);
    assert!(joined.coverage.dropped.is_empty());
}

#[test]
fn a_sentence_with_no_room_or_no_answer_is_accounted_for_and_one_is_pending() {
    let answered = join_sentence_answers_of(vec![(0, one(Act::Assert)), (2, one(Act::Refuse))], vec![(1, Omitted::NoAnswer), (3, Omitted::OverBudget)])
        .expect("two answers");
    assert_eq!(answered.accounts(), [
        (0, Settled::Said(Disposition::Answered)),
        (1, Settled::Left(Omitted::NoAnswer)),
        (2, Settled::Said(Disposition::Refused)),
        (3, Settled::Left(Omitted::OverBudget)),
    ]);
    assert_eq!(answered.pending(), Some(3), "a sentence nothing was decided to say to is not pending");
    assert!(!answered.complete());

    let deed_left = join_sentence_answers_of(vec![(0, one(Act::Assert))], vec![(1, Omitted::NoAnswer), (2, Omitted::SecondDeed)]).expect("an answer");
    assert_eq!(deed_left.pending(), Some(2));

    let whole = join_sentence_answers_of(vec![(0, one(Act::Assert)), (1, one(Act::Clarify))], Vec::new()).expect("two answers");
    assert_eq!(whole.accounts(), [(0, Settled::Said(Disposition::Answered)), (1, Settled::Said(Disposition::NeedsClarification))]);
    assert!(whole.complete() && whole.pending().is_none());
}

#[test]
fn answers_put_ahead_of_a_turn_keep_distinct_part_ids_and_their_coverage() {
    for count in [1usize, 2] {
        let mut earlier: Vec<Turn> = (0..count)
            .map(|_| join_sentence_answers_of(vec![(0, one(Act::Assert)), (1, one(Act::Refuse))], vec![(2, Omitted::OverBudget)]).expect("answers"))
            .collect();
        let mut turn = one(Act::Accept);
        turn.prepend_answers(&mut earlier);
        let all = ids(&turn);
        let mut distinct = all.clone();
        distinct.sort();
        distinct.dedup();
        assert_eq!(all.len(), 2 * count + 1);
        assert_eq!(distinct.len(), all.len(), "{all:?}");
        let mut left: Vec<u8> = turn.coverage.unanswered.iter().map(|(sentence, _)| *sentence).collect();
        left.dedup();
        assert_eq!(left.len(), count, "each earlier answer keeps the sentence it left out, under its own number");
        assert_eq!(turn.main, 2 * count, "the main part is still the turn's own");
    }
}

#[test]
fn a_statement_with_no_ground_a_dropped_doubt_and_a_report_said_as_sight_are_breaches() {
    use crate::basis::Basis;
    // A proposition with nothing behind it.
    assert_eq!(breach(&part_of(bread(Certainty::Sure), Basis::Unset), None), Some(Breach::NoEvidence));
    assert_eq!(breach(&part_of(bread(Certainty::Sure), Basis::Held(1)), None), None);
    // What was only told, said as the resident's own: the report scope is lost.
    for told in [Evidence::Hearsay, Evidence::Told] {
        assert_eq!(breach(&part_of(bread(Certainty::Sure), Basis::Held(1)), Some(told)), Some(Breach::ReportAsDirect));
        assert_eq!(breach(&part_of(told_by_someone(), Basis::Told(PersonId(1))), Some(told)), None, "said as a report it stands");
    }
    // An opinion said as sure: the hedge is dropped.
    assert_eq!(breach(&part_of(bread(Certainty::Sure), Basis::Held(1)), Some(Evidence::Opinion)), Some(Breach::DroppedHedge));
    assert_eq!(breach(&part_of(bread(Certainty::Guess), Basis::Held(1)), Some(Evidence::Opinion)), None);
    // Its own sight may be said straight, and "I don't know." claims nothing.
    assert_eq!(breach(&part_of(bread(Certainty::Sure), Basis::Held(1)), Some(Evidence::Witnessed)), None);
    let unknown = plan(Act::Assert, None, Certainty::DontKnow, Register::Plain);
    assert_eq!(breach(&part_of(unknown, Basis::Unset), Some(Evidence::Told)), None);
}

#[test]
fn a_turn_names_the_parts_that_state_something_with_no_ground() {
    let turn = Turn::of(vec![p(Act::Greet), bread(Certainty::Sure)], 1, None, 0);
    assert_eq!(turn.ungrounded(), [id(0, 1)], "a greeting states nothing; the statement names no ground");
    let grounded = turn.with_basis(crate::basis::Basis::Held(7));
    assert!(grounded.ungrounded().is_empty());
}

/// A part of the answer to `sentence`, as the join leaves it: the main answer (required) or optional detail.
fn part_at(sentence: u8, index: u8, act: Act, required: bool) -> ReplyPart {
    let mut turn = Turn::of(vec![p(act), p(act)], 0, None, 0);
    let mut part = turn.parts.remove(if required { 0 } else { 1 });
    assert_eq!(part.required(), required, "the first part of a turn is its main one, the rest detail");
    part.id = id(sentence, index);
    part
}

#[test]
fn arrival_is_read_back_by_the_ids_of_the_parts_and_names_the_sentence_to_go_on_under() {
    // Three sentences answered: stock, price and who told; the price has an optional extra part.
    let parts = vec![part_at(0, 0, Act::Assert, true), part_at(1, 0, Act::Assert, true), part_at(1, 1, Act::Offer, false), part_at(2, 0, Act::Assert, true)];
    let all: Vec<PartId> = parts.iter().map(|part| part.id).collect();
    assert_eq!(all, [id(0, 0), id(1, 0), id(1, 1), id(2, 0)]);

    // Everything worded whole: nothing pending.
    let whole = arrival(&parts, (0..4).map(|at| (at, true)));
    assert_eq!(whole.whole, all);
    assert!(whole.partial.is_empty() && whole.unsaid.is_empty());
    assert_eq!(whole.pending, None);

    // The optional detail left unsaid costs the line nothing: its sentence is still answered whole.
    let no_detail = arrival(&parts, [(0, true), (1, true), (3, true)]);
    assert_eq!(no_detail.unsaid, [id(1, 1)]);
    assert_eq!(no_detail.pending, None);

    // The last sentence said short is the one the talk goes on under, and the price part kept whole is still whole.
    let short = arrival(&parts, [(0, true), (1, true), (2, true), (3, false)]);
    assert_eq!((short.partial.clone(), short.pending), (vec![id(2, 0)], Some(2)));
    assert!(short.arrived(id(1, 0)) && !short.arrived(id(2, 0)));

    // Of two sentences that did not arrive, the earlier is the pending one; an index with no part names nothing.
    let late = arrival(&parts, [(0, true), (9, true)]);
    assert_eq!(late.unsaid, [id(1, 0), id(1, 1), id(2, 0)]);
    assert_eq!(late.pending, Some(1));
}

#[test]
fn what_was_worded_is_read_back_into_the_account_of_the_turn() {
    // Sentence 1 had no room and 2 no answer; of those answered, the second was said short.
    let turn = join_sentence_answers_of(
        vec![(0, one(Act::Assert)), (3, one(Act::Refuse))],
        vec![(1, Omitted::OverBudget), (2, Omitted::NoAnswer)],
    ).expect("two answers");
    let said = arrival(&turn.parts, [(0, true), (1, false)]);
    assert_eq!(said.pending, Some(3), "the answered part of sentence 3 did not arrive whole");
    // The left-over sentence of the coverage and the undelivered answer are both named, each by its own number.
    assert_eq!(turn.pending(), Some(1));
    let lost: Vec<u8> = said.partial.iter().chain(&said.unsaid).map(|part| part.sentence).collect();
    assert_eq!(lost, [3]);
}

#[test]
fn a_talk_interrupted_after_the_stock_owes_only_the_price_and_never_the_stock_again() {
    // "Do you have bread and how much is it?": the stock (sentence 0), then its price (sentence 1) with an optional extra.
    let parts = vec![part_at(0, 0, Act::Assert, true), part_at(1, 0, Act::Assert, true), part_at(1, 1, Act::Offer, false)];
    let cut_after_the_first = arrival(&parts, [(0, true)]);
    assert_eq!(cut_after_the_first.outstanding(&parts), [id(1, 0)], "the price is owed, the stock is not, the extra never");
    // The price said short is still owed; once it arrives whole nothing is.
    let short = arrival(&parts, [(0, true), (1, false)]);
    assert_eq!(short.outstanding(&parts), [id(1, 0)]);
    let all = arrival(&parts, [(0, true), (1, true)]);
    assert!(all.outstanding(&parts).is_empty());
    // A part named twice counts once: the first mention, the whole one, settles it.
    let twice = arrival(&parts, [(0, true), (0, false), (1, true)]);
    assert!(twice.outstanding(&parts).is_empty() && twice.partial.is_empty(), "{twice:?}");
    // Nothing said at all owes every required part, and the pending sentence is the first of them.
    let silent = arrival(&parts, []);
    assert_eq!((silent.outstanding(&parts), silent.pending), (vec![id(0, 0), id(1, 0)], Some(0)));
}
