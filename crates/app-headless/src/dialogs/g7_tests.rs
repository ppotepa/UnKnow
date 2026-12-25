//! The G7 trial through real talk and the leader's morning (cards S44 and B01A of the R5 batch). A line is typed to the
//! person who would hold the leader's office, in a town built as a profile builds it, goes through `route` and its
//! delivery, the reader and the hearing, and the next 06:00 runs the town's morning and the leader's. Nothing in the scene is
//! set by hand: no claim is inserted, no measure moved, no threshold changed.
//!
//! Each arm prints its observations as `G7ROW` lines (contract C1; `--nocapture`), so that the first stage where two arms
//! differ, and the first stage an arm lost its line, can be read off the output. The oracle works on typed observations
//! (`trial`), compares memory by claim before and after (`delta`) and is itself tested on observations built by hand
//! (`oracle`). Every positive claim here has a control that would fail it: no test counts zero as a pass.
//!
//! Arms: seeds 1 and 2, 09:00, the same visitor, a directed `Say`, the same small world. Lines: "I have no bread.",
//! "I have bread." and silence. Every arm is built twice (D-R5-4): `Spec::new` is the `dev-talk` town with the narrow hearing,
//! where the line is refused at the claim stage with its exact cause (`concept`); `Spec::wide` is `dev-talk+wide-memory`, where
//! the telling is admitted and its effects are read. No test forces the wide hearing without also reading the narrow arm.

mod delta;
mod full_effect;
mod oracle;
mod row;
mod trial;

use crate::leader_run::Kind;
use oracle::{admission, delivered, learned_stock, pair, summary, Loss, Pair};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use trial::{Line, Obs, Office, Spec, Stock, Where};

const SEEDS: [u64; 2] = [1, 2];

/// The most arms one test runs at once.
const AT_ONCE: usize = 6;

/// What an arm of this spec shows. A run is a function of its spec, so the tests of this module that ask for the same arm
/// share one run, kept as plain data; the key is the whole spec.
fn observed(spec: &Spec) -> Arc<Obs> {
    static RUNS: Mutex<BTreeMap<String, Arc<OnceLock<Arc<Obs>>>>> = Mutex::new(BTreeMap::new());
    let run = RUNS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry(format!("{spec:?}")).or_default().clone();
    run.get_or_init(|| Arc::new(trial::run(spec))).clone()
}

/// Runs the arms a test is about to read, [`AT_ONCE`] at a time (decision 309). The arms are independent. A worker takes the
/// next arm when it is free and keeps its thread from arm to arm, and with it what the reader kept. Nothing is asserted or
/// printed here: the test reads each arm with [`arm`] afterwards, in its own order.
fn together(specs: &[Spec]) {
    let next = AtomicUsize::new(0);
    golden::par((0..specs.len().min(AT_ONCE)).collect(), |_| {
        while let Some(spec) = specs.get(next.fetch_add(1, Ordering::Relaxed)) {
            observed(spec);
        }
    });
}

/// Runs an arm, or takes the run already made, and prints its rows.
fn arm(spec: Spec) -> Obs {
    let obs = Obs::clone(&observed(&spec));
    row::emit(&obs);
    obs
}

/// The same observation with the clerk's part changed, to ask whether the oracle can fail.
fn with_clerk(o: &Obs, change: impl FnOnce(&mut trial::Listener)) -> Obs {
    let mut copy = o.clone();
    let at = copy.listeners.iter().position(|l| l.who == copy.clerk).expect("the clerk is observed");
    change(&mut copy.listeners[at]);
    copy
}

/// The telling held by the clerk, or a message that names the stage the line was lost at.
fn held_or_lost(o: &Obs) -> Result<(), String> {
    admission(o.clerk(), o.visitor, Stock::Lacks).map(|_| ()).map_err(|loss| format!("seed {} {}: lost at {loss:?}, first absent stage {:?}", o.spec.seed, o.spec.arm(), row::first_loss(o)))
}

/// The narrow arm of a pair: the line reached the clerk and was read as an assertion, and the narrow hearing refused it with its
/// own typed cause, `concept` (`Have` is not a narrow claim concept), at the claim stage. Nothing the visitor told is held, so
/// no report of the day can be the telling. Fails with the loss it found, by name, when the line was lost anywhere else.
fn assert_refused_narrow(o: &Obs) {
    assert_eq!(o.spec.profile, trial::DIAGNOSTIC, "the narrow arm is the default profile");
    let clerk = o.clerk();
    assert!(oracle::delivered(clerk), "the narrow arm lost the line before the hearing: {:?}", row::first_loss(o));
    assert_eq!(clerk.read.map(|r| r.act), Some(Some(lingua::acts::Act::Assert)), "the line is read as an assertion: {:?}", clerk.read);
    assert_eq!(clerk.kept, Some(trial::KeptObs::Refused("concept")), "seed {} {}: the hearing's own refusal", o.spec.seed, o.spec.arm());
    assert_eq!(admission(clerk, o.visitor, Stock::Lacks).err(), Some(Loss::Refused("concept")));
    assert_eq!(row::first_loss(o), Some(("claim", "refused:concept".to_string())));
    let by_visitor = |l: &trial::Listener| [&l.line_delta, &l.day_delta].iter().any(|d| d.arrived().any(|h| h.teller == Some(o.visitor)));
    assert!(!by_visitor(clerk), "a refused line left a claim told by the visitor in the clerk's memory");
    assert_ne!(o.morning.selected.cause, town::chain::cause::Cause::Told, "a refused telling selected the day's report: {:?}", o.morning.selected);
}

/// Every arm is built as the card says: the profile's town, the office as asked, the visitor beside the clerk or not.
fn assert_built(o: &Obs, office: Option<&str>) {
    assert_eq!(o.leader, office, "the effective leader of {}", o.spec.arm());
    assert_eq!(o.speech, town::organic::SpeechMode::Organic, "dev-talk speaks organically");
    assert_eq!(o.people as usize, o.listeners.len());
    assert!(o.listeners.iter().any(|l| l.who == o.clerk), "the clerk is a resident");
    assert_ne!(o.visitor, o.clerk, "the visitor is not a resident");
}

/// The positive arm: a direct line to the office holder, beside them, is delivered, read as a claim of a stock, kept by the
/// hearing and held by the clerk as told by the visitor. Fails at the first stage that is lost, by name, and the oracle
/// fails on the same observation with the delivery dropped, the stored claim dropped or the memory change dropped.
#[test]
fn direct_line_is_actually_admitted() {
    together(&SEEDS.map(|seed| [Spec::new(seed, Line::NoBread), Spec::wide(seed, Line::NoBread), Spec::wide(seed, Line::Bread)]).concat());
    for seed in SEEDS {
        // The paired narrow arm: delivered and read, refused at the claim stage with its exact cause, nothing held.
        assert_refused_narrow(&arm(Spec::new(seed, Line::NoBread)));
        let o = arm(Spec::wide(seed, Line::NoBread));
        assert_built(&o, Some("calm"));
        assert_eq!((o.recipient, o.distance), (o.clerk, 0), "the visitor stands at the clerk's own tile");
        if let Err(lost) = held_or_lost(&o) {
            panic!("{lost}");
        }
        // The oracle can fail: each stage dropped on its own is a loss at that stage.
        let no_delivery = with_clerk(&o, |l| l.delivery = None);
        assert_eq!(admission(no_delivery.clerk(), o.visitor, Stock::Lacks).err(), Some(Loss::Route));
        let no_claim = with_clerk(&o, |l| l.kept = None);
        assert_eq!(admission(no_claim.clerk(), o.visitor, Stock::Lacks).err(), Some(Loss::Interpretation));
        let no_memory = with_clerk(&o, |l| l.line_delta = Default::default());
        assert_eq!(admission(no_memory.clerk(), o.visitor, Stock::Lacks).err(), Some(Loss::Admission));
        // The line that says there is bread is a claim of the other kind: it does not pass for the shortage.
        let bread = arm(Spec::wide(seed, Line::Bread));
        assert_eq!(bread.hash_before, o.hash_before, "the arms start from one state");
        assert!(admission(bread.clerk(), bread.visitor, Stock::Lacks).is_err(), "bread is not a shortage");
    }
}

/// The same direct line under the switches the card names, the small town of each: what the hearing does with "no bread" is
/// printed for each (`G7ROW`, stage `claim`), and a profile in which the telling is lost names the stage. The narrow
/// one loses it, at the claim stage and with the cause `concept`; the wide one admits it (D-R5-4).
#[test]
fn the_line_is_read_under_each_profile_switch_and_the_stage_of_each_loss_is_named() {
    let mut lost = Vec::new();
    let mut admitted = 0;
    together(&[trial::DIAGNOSTIC, trial::ADMITTING].map(|profile| Spec::new(1, Line::NoBread).profile(profile, true)));
    for profile in [trial::DIAGNOSTIC, trial::ADMITTING] {
        let o = arm(Spec::new(1, Line::NoBread).profile(profile, true));
        match admission(o.clerk(), o.visitor, Stock::Lacks) {
            Ok(_) => admitted += 1,
            Err(loss) => lost.push((profile, loss)),
        }
    }
    println!("G7PROFILES\tadmitted={admitted}\tlost={lost:?}");
    assert_eq!(admitted, 1, "exactly the wide profile admits a direct telling: {lost:?}");
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert_eq!(lost, vec![(trial::DIAGNOSTIC, Loss::Refused("concept"))], "the narrow profile loses it with the hearing's own typed refusal");
}

/// A line said out of the clerk's hearing, from the clerk's own place or to another person in another place, is not
/// delivered to the clerk and changes nothing the visitor told: no claim of the speaker's telling arrives at the clerk.
/// The near arm of the same seed is the control that would have shown it.
fn distant_line_cannot_update_the_clerk_over(seeds: &[u64]) {
    together(&seeds.iter().flat_map(|&seed| {
        let wide = Spec::wide(seed, Line::NoBread);
        [Spec::new(seed, Line::NoBread), wide.clone(), wide.clone().at(Where::Away(30)), wide.at(Where::Elsewhere)]
    }).collect::<Vec<_>>());
    for &seed in seeds {
        // The narrow near arm refuses the line itself, so a far arm in it would pass for no reason of distance: the far arms are wide.
        assert_refused_narrow(&arm(Spec::new(seed, Line::NoBread)));
        let near = arm(Spec::wide(seed, Line::NoBread));
        if let Err(lost) = held_or_lost(&near) {
            panic!("the control is vacuous: {lost}");
        }
        for at in [Where::Away(30), Where::Elsewhere] {
            let far = arm(Spec::wide(seed, Line::NoBread).at(at));
            assert_eq!(far.clerk, near.clerk, "the same prospective clerk");
            assert!(far.distance > 6 || !far.same_place, "the speaker really stands beyond a `Say`: {} tiles, same place {}", far.distance, far.same_place);
            let clerk = far.clerk();
            assert!(!delivered(clerk), "the clerk was delivered the line from {}: {:?}", far.spec.arm(), clerk.delivery);
            assert!(clerk.kept.is_none() && clerk.read.is_none(), "nothing was read or kept for the clerk: {clerk:?}");
            let by_visitor = |l: &trial::Listener| [&l.line_delta, &l.day_delta].iter().any(|d| d.arrived().any(|h| h.teller == Some(far.visitor)));
            assert!(!by_visitor(clerk), "a claim told by the visitor arrived at the clerk who was out of hearing");
            if learned_stock(clerk, Stock::Lacks) {
                println!("G7NOTE\t{seed}\t{}\tthe clerk learned a shortage by the eve from someone other than the visitor (a relay to read)", far.spec.arm());
            }
        }
    }
}

/// Leaves out seed 2: `slow::` runs both.
#[test]
fn distant_line_cannot_update_the_clerk_of_seed_1() {
    distant_line_cannot_update_the_clerk_over(&SEEDS[..1]);
}

/// A pair is masked when a measure of the town selects the day's Food report in an arm: the telling is counted, kept out of
/// the isolated effect, and the two arms agree on what was measured (they start from one state). Pure classification is
/// tested in `oracle`; here the real pairs are classified and none goes uncounted.
fn independent_food_report_masks_the_telling_over(seeds: &[u64]) {
    let (mut eligible, mut masked, mut lost) = (0usize, 0usize, Vec::new());
    together(&seeds.iter().flat_map(|&seed| [Spec::new(seed, Line::NoBread), Spec::new(seed, Line::Silence), Spec::wide(seed, Line::NoBread), Spec::wide(seed, Line::Silence)]).collect::<Vec<_>>());
    for &seed in seeds {
        // The narrow pair never has a telling to mask: the clerk lost it at the claim stage, counted as lost with the cause.
        let (narrow_told, narrow_quiet) = (arm(Spec::new(seed, Line::NoBread)), arm(Spec::new(seed, Line::Silence)));
        assert_eq!(narrow_told.hash_before, narrow_quiet.hash_before, "the narrow arms start from one state");
        assert_eq!(pair(summary(&narrow_told, Stock::Lacks), summary(&narrow_quiet, Stock::Lacks)), Pair::Lost(Loss::Refused("concept")));
        let told = arm(Spec::wide(seed, Line::NoBread));
        let quiet = arm(Spec::wide(seed, Line::Silence));
        assert_eq!(told.hash_before, quiet.hash_before, "the arms start from one state");
        assert_eq!(told.morning.day, quiet.morning.day, "the same calendar");
        assert!(told.morning.office && quiet.morning.office, "the office ran in both arms");
        // A measured selection is the same in both arms, and what it is made of is the same.
        assert_eq!(told.morning.cause == trial::Cause::Measured, quiet.morning.cause == trial::Cause::Measured, "a measured cause selects the report in both arms or in neither: {} / {}", told.morning.hungry_share, quiet.morning.hungry_share);
        match pair(summary(&told, Stock::Lacks), summary(&quiet, Stock::Lacks)) {
            Pair::Masked => masked += 1,
            Pair::Eligible { .. } => eligible += 1,
            Pair::Lost(loss) => lost.push((seed, loss, row::first_loss(&told))),
        }
    }
    println!("G7PAIRS\tmasked={masked}\teligible={eligible}\tlost={lost:?}");
    assert_eq!(masked + eligible + lost.len(), seeds.len(), "every pair is counted");
    assert!(masked + eligible >= 1, "no pair reached the morning with the telling held: {lost:?}");
}

/// Leaves out seed 2: `slow::` runs both.
#[test]
fn independent_food_report_masks_the_telling_of_seed_1() {
    independent_food_report_masks_the_telling_over(&SEEDS[..1]);
}

/// Same initial state and calendar, a different cause selected and a different Food decision in the eligible pair: the
/// telling alone made the leader's task. Fails when no pair is eligible (all masked or lost), naming what each lost.
fn one_report_changes_one_decision_over(seeds: &[u64]) {
    let (mut eligible, mut masked, mut lost) = (0usize, 0usize, Vec::new());
    together(&seeds.iter().flat_map(|&seed| [Line::NoBread, Line::Silence, Line::Bread].map(|line| [Spec::new(seed, line), Spec::wide(seed, line)]).concat()).collect::<Vec<_>>());
    for &seed in seeds {
        // The narrow pair: the refused telling is no cause, so no pair of it is eligible and none of its arms reports a telling.
        let narrow_told = arm(Spec::new(seed, Line::NoBread));
        assert_refused_narrow(&narrow_told);
        for control in [Line::Silence, Line::Bread] {
            let narrow_quiet = arm(Spec::new(seed, control));
            assert_eq!(narrow_told.hash_before, narrow_quiet.hash_before, "the narrow arms start from one state");
            assert_eq!(pair(summary(&narrow_told, Stock::Lacks), summary(&narrow_quiet, Stock::Lacks)), Pair::Lost(Loss::Refused("concept")), "seed {seed} against {control:?}");
            assert_ne!(narrow_quiet.morning.selected.cause, town::chain::cause::Cause::Told, "the control is not a telling either");
        }
        let told = arm(Spec::wide(seed, Line::NoBread));
        for control in [Line::Silence, Line::Bread] {
            let quiet = arm(Spec::wide(seed, control));
            assert_eq!((told.hash_before, told.clerk, told.morning.day), (quiet.hash_before, quiet.clerk, quiet.morning.day), "same state, clerk and calendar");
            match pair(summary(&told, Stock::Lacks), summary(&quiet, Stock::Lacks)) {
                Pair::Eligible { differs } => {
                    eligible += 1;
                    assert!(differs, "seed {seed} against {control:?}: eligible but no different decision: decision {:?} believed {:?} told {:?} {:?} tasks {:?}, control {:?} {:?} tasks {:?}",
                        told.morning.decision, told.morning.believed, told.morning.cause, told.morning.food_reports, told.morning.tasks, quiet.morning.cause, quiet.morning.food_reports, quiet.morning.tasks);
                    assert_eq!((told.morning.food_reports.len(), told.morning.tasks.len()), (1, 1), "one report, one decision: {:?}", told.morning);
                    assert!(quiet.morning.food_reports.is_empty() && quiet.morning.tasks.is_empty(), "the control made no Food report or task: {:?}", quiet.morning);
                    // The chain's own account: the telling was the whole cause, and the leader's act turned it into that task.
                    assert_eq!((told.morning.selected.cause, told.morning.selected.told_outranked), (town::chain::cause::Cause::Told, false), "{:?}", told.morning.selected);
                    assert!(matches!(told.morning.decision, Some(town::chain::cause::Decision::Published { task, .. }) if task == told.morning.tasks[0].id), "{:?}", told.morning.decision);
                    assert!(!matches!(quiet.morning.decision, Some(town::chain::cause::Decision::Published { .. })), "{:?}", quiet.morning.decision);
                }
                Pair::Masked => masked += 1,
                Pair::Lost(loss) => lost.push((seed, control.name(), loss, row::first_loss(&told))),
            }
        }
    }
    println!("G7PAIRS\tmasked={masked}\teligible={eligible}\tlost={lost:?}");
    assert!(eligible >= 1, "no eligible pair: {masked} masked, lost {lost:?}");
}

/// Leaves out seed 2: `slow::` runs both.
#[test]
fn one_report_changes_one_decision_of_seed_1() {
    one_report_changes_one_decision_over(&SEEDS[..1]);
}

/// The next day the clerk, who took part, holds the stage that is known (the telling) and can be asked about it; one who took
/// no part holds nothing from the visitor, and the question (which supplies no assertion) puts no telling in either memory.
/// What each says is printed; the answer about the task's progress needs the neutral reader of B01D and is not asserted.
#[test]
fn next_day_answer_obeys_participation() {
    together(&SEEDS.map(|seed| [Spec::new(seed, Line::NoBread), Spec::wide(seed, Line::NoBread)].map(|s| s.ask("What did I tell you?"))).concat());
    for seed in SEEDS {
        // The narrow arm of the pair: the refused telling is not in the clerk's memory, so there is nothing for the question to find.
        let narrow = arm(Spec::new(seed, Line::NoBread).ask("What did I tell you?"));
        assert_refused_narrow(&narrow);
        assert_eq!(narrow.answers.len(), 2, "the question was put to the clerk and to one who took no part in the narrow arm too");
        for a in &narrow.answers {
            assert!(!a.delta.arrived().any(|h| h.teller == Some(narrow.visitor)), "the question put a telling in the memory of {:?}", a.who);
        }
        let o = arm(Spec::wide(seed, Line::NoBread).ask("What did I tell you?"));
        if let Err(lost) = held_or_lost(&o) {
            panic!("the actor took no part: {lost}");
        }
        let told_by_eve = o.clerk().day_delta.arrived().any(|h| h.teller == Some(o.visitor) && trial::stock_of(h.claim.message()) == Some(Stock::Lacks));
        assert!(told_by_eve, "the clerk no longer holds the telling the next morning: {:?}", o.clerk().day_delta);
        assert_eq!(o.answers.len(), 2, "the question was put to the clerk and to one who took no part: {:?}", o.answers.iter().map(|a| a.who).collect::<Vec<_>>());
        for a in &o.answers {
            assert!(a.delivery.as_ref().is_some_and(|d| d.reach != town::speech::Reach::OutOfRange), "the question did not reach {:?}", a.who);
        }
        let outsider = &o.answers[1];
        assert_ne!(outsider.who, o.clerk);
        // A question supplies no assertion: nothing told by the visitor arrives from it, at the actor or at one outside.
        for a in &o.answers {
            assert!(!a.delta.arrived().any(|h| h.evidence == world::Evidence::Told && h.teller == Some(o.visitor)), "the question put a telling in the memory of {:?}: {:?}", a.who, a.delta);
        }
        assert!(!o.of(outsider.who).day_delta.arrived().any(|h| h.teller == Some(o.visitor)), "the outsider holds a telling of the visitor");
    }
}

/// The two lines for the office off and calm, as the first trial had them: with no office there is never a report, and the line
/// that says there is bread never makes more reports than the line that says there is none.
#[test]
fn the_lines_through_real_talk_and_the_leaders_morning_differ_first_where_the_claim_is_held() {
    together(&SEEDS.map(|seed| [Office::Off, Office::Is(Kind::Calm)].map(|office| [Line::NoBread, Line::Bread].map(|line| Spec::new(seed, line).office(office))).concat()).concat());
    for seed in SEEDS {
        for office in [Office::Off, Office::Is(Kind::Calm)] {
            let lack = arm(Spec::new(seed, Line::NoBread).office(office));
            let have = arm(Spec::new(seed, Line::Bread).office(office));
            assert_eq!(lack.clerk, have.clerk, "the same person is the clerk for both lines");
            assert!(delivered(lack.clerk()), "the line reached the clerk: {:?}", row::first_loss(&lack));
            if office == Office::Off {
                assert!(lack.morning.food_reports.is_empty() && have.morning.food_reports.is_empty(), "no office, no report");
            } else {
                assert!(have.morning.food_reports.len() <= lack.morning.food_reports.len(), "bread is not reported more than its lack");
            }
        }
    }
}

mod slow {
    use super::*;

    #[test]
    fn distant_line_cannot_update_the_clerk() {
        distant_line_cannot_update_the_clerk_over(&SEEDS);
    }

    /// With the office off the same prospective clerk may learn the fact (their memory is the same as with the office on) and no
    /// office action exists: no leader, no report, no task, no delivery, and no note the telling added to the board.
    #[test]
    fn office_off_keeps_only_personal_knowledge() {
        together(&SEEDS.map(|seed| {
            let (narrow, wide) = (Spec::new(seed, Line::NoBread), Spec::wide(seed, Line::NoBread));
            [narrow.clone(), narrow.office(Office::Off), wide.clone(), wide.office(Office::Off), Spec::wide(seed, Line::Silence).office(Office::Off)]
        }).concat());
        for seed in SEEDS {
            // The narrow pair: the office does not change what the hearing refuses, with the office on or off.
            let narrow_on = arm(Spec::new(seed, Line::NoBread));
            let narrow_off = arm(Spec::new(seed, Line::NoBread).office(Office::Off));
            assert_refused_narrow(&narrow_on);
            assert_eq!(narrow_off.clerk().kept, narrow_on.clerk().kept, "the office changed what the narrow hearing did with the line");
            assert_eq!(narrow_off.clerk().kept, Some(trial::KeptObs::Refused("concept")));
            let on = arm(Spec::wide(seed, Line::NoBread));
            let off = arm(Spec::wide(seed, Line::NoBread).office(Office::Off));
            let off_quiet = arm(Spec::wide(seed, Line::Silence).office(Office::Off));
            assert_built(&on, Some("calm"));
            assert_built(&off, None);
            assert_built(&off_quiet, None);
            assert_eq!(on.clerk, off.clerk, "the same prospective clerk");
            assert_eq!(off.hash_before, off_quiet.hash_before, "the office-off arms start from one state");
            // The control that makes the rest mean something: the clerk learned it, with the office on.
            if let Err(lost) = held_or_lost(&on) {
                panic!("the control is vacuous: {lost}");
            }
            // Personal knowledge does not depend on the office: what the clerk gained in the window is the same.
            assert_eq!(off.clerk().line_delta.added, on.clerk().line_delta.added, "the clerk's gain depends on the office");
            assert_eq!(off.clerk().line_delta.revised, on.clerk().line_delta.revised);
            assert!(held_or_lost(&off).is_ok(), "the clerk may learn the fact with the office off");
            // No office action exists.
            assert!(!off.morning.office && off.morning.food_reports.is_empty() && off.morning.tasks.is_empty());
            assert!(off.later.done.is_empty() && off.later.wages.is_empty());
            assert!(on.morning.office, "the control has an office to act");
            assert_eq!(off.board_notes, off_quiet.board_notes, "the telling put a note on the board with no office");
        }
    }

    #[test]
    fn independent_food_report_masks_the_telling() {
        independent_food_report_masks_the_telling_over(&SEEDS);
    }

    #[test]
    fn one_report_changes_one_decision() {
        one_report_changes_one_decision_over(&SEEDS);
    }

    /// A funded run is followed for six mornings: each task is delivered once (no task has two `Done`), the goods the errands
    /// moved are in the ledger as moves between places, and a hand is paid no more wages than it delivered tasks. The same arm
    /// run again gives the same deliveries, wages and debts (stable across replay).
    #[test]
    fn delivered_once_even_when_wage_waits() {
        let followed = |seed: u64| Spec::wide(seed, Line::NoBread).mornings(6);
        // The narrow and the followed arm of each seed, and beside them a second run of each followed arm for the replay.
        let replays = golden::par(vec![false, true], |replay| {
            if replay {
                return golden::par(SEEDS.to_vec(), |seed| trial::run(&followed(seed)));
            }
            together(&SEEDS.map(|seed| [Spec::new(seed, Line::NoBread), followed(seed)]).concat());
            Vec::new()
        })
        .pop()
        .expect("the replays");
        for (seed, b) in SEEDS.into_iter().zip(replays) {
            // The narrow arm of the pair: the line is refused at the claim stage, so there is no telling for the six mornings to act on.
            assert_refused_narrow(&arm(Spec::new(seed, Line::NoBread)));
            // The replay is a second run of its own, never the shared one.
            let a = arm(followed(seed));
            assert_eq!(a.later, b.later, "seed {seed}: the deliveries, wages and debts differ on replay");
            assert_eq!(a.morning.tasks, b.morning.tasks, "seed {seed}: the target morning's tasks differ on replay");
            assert!(!a.morning.tasks.is_empty(), "seed {seed}: no Food task on the target morning; the first absent stage is {:?}", row::first_loss(&a));
            let done = &a.later.done;
            assert!(!done.is_empty(), "seed {seed}: a task was made but nothing was delivered in six mornings: {:?} {:?}", a.morning.tasks, row::first_loss(&a));
            let mut tasks: Vec<u32> = done.iter().map(|d| d.0).collect();
            tasks.sort_unstable();
            tasks.dedup();
            assert_eq!(tasks.len(), done.len(), "a task was delivered twice: {done:?}");
            let moved: u32 = a.later.moved.iter().map(|q| u32::from(*q)).sum();
            assert!(a.later.carried > 0 && moved >= a.later.carried, "the goods the errands carried ({}) are not all in the ledger as moves ({moved})", a.later.carried);
            // The chain's own record of each try (B01D): asked and moved are kept apart, the moved quantity is what the ledger holds for
            // the try, and a task that was closed moved something exactly once.
            assert!(!a.later.deliveries.is_empty(), "seed {seed}: no try of an errand was recorded");
            for (d, ledger) in a.later.deliveries.iter().zip(&a.later.delivery_ledger) {
                assert!(d.moved <= d.requested, "seed {seed}: moved more than asked: {d:?}");
                assert_eq!(u32::from(d.moved), *ledger, "seed {seed}: the record and the ledger disagree on a try: {d:?}");
            }
            for &(task, _, _) in done {
                let landed = a.later.deliveries.iter().filter(|d| d.task == task && d.landed()).count();
                assert_eq!(landed, 1, "seed {seed}: task {task} landed {landed} times: {:?}", a.later.deliveries);
            }
            for t in &a.later.awaiting {
                assert!(a.later.owed.iter().any(|o| o.0 == *t) && a.later.deliveries.iter().any(|d| d.task == *t && d.landed()), "seed {seed}: task {t} awaits a wage it is not owed, or was never delivered");
            }
            let recorded: u32 = a.later.deliveries.iter().map(|d| u32::from(d.moved)).sum();
            assert!(recorded <= a.later.carried, "seed {seed}: the tries since the line moved {recorded}, more than the {} the chain carried", a.later.carried);
            for &(task, hand, day) in done {
                let by_hand = done.iter().filter(|d| d.1 == hand).count();
                let paid = a.later.wages.iter().filter(|w| w.0 == hand).count();
                let owed = a.later.owed.iter().any(|o| o.0 == task);
                assert!(paid <= by_hand, "hand {hand} was paid {paid} wages for {by_hand} deliveries (task {task}, day {day})");
                println!("G7WAGE\t{seed}\ttask={task}\thand={hand}\tday={day}\tpaid={paid}\towed={owed}");
            }
        }
    }

    /// The shipping profile at normal size, seed 1: the neurotic leader the profile itself builds, the office disabled in its
    /// control before time advances, and memory, organic switches and speech asserted in every arm. The telling must reach the
    /// clerk (a pair lost at a stage is a failure that names it); a masked pair is printed as masked, not as a pass of the effect.
    #[test]
    fn the_shipping_profile_reads_the_same_pair_with_its_own_leader_and_without_an_office() {
        let full = |line: Line, office: Office| Spec::new(1, line).profile("full", false).office(office);
        together(&[full(Line::NoBread, Office::AsBuilt), full(Line::Silence, Office::AsBuilt), full(Line::NoBread, Office::Off)]);
        let told = arm(full(Line::NoBread, Office::AsBuilt));
        let quiet = arm(full(Line::Silence, Office::AsBuilt));
        let off = arm(full(Line::NoBread, Office::Off));
        assert_built(&told, Some("neurotic"));
        assert_built(&quiet, Some("neurotic"));
        assert_built(&off, None);
        for o in [&told, &quiet, &off] {
            assert!(o.memory && o.organic.wide_memory, "the shipping profile has memory and the wide organic switches: {:?}", o.organic);
            assert_eq!(o.organic, told.organic, "one profile, one set of switches");
        }
        assert_eq!((told.hash_before, told.clerk), (quiet.hash_before, quiet.clerk));
        assert_eq!(told.clerk, off.clerk, "the same prospective clerk with and without the office");
        let class = pair(summary(&told, Stock::Lacks), summary(&quiet, Stock::Lacks));
        println!("G7PAIRS\tprofile=full\tclass={class:?}");
        assert!(!matches!(class, Pair::Lost(_)), "the telling did not become a held claim at the clerk of the shipping profile: {class:?}, first absent stage {:?}", row::first_loss(&told));
        assert!(!off.morning.office && off.morning.tasks.is_empty(), "the control has no office action");
    }

    /// The effect, not the admission: in the shipping profile at normal size, over seeds 1, 2 and 3 to 20 (declared in
    /// `full_effect`, before any arm runs), the line "I have no bread." is set against silence and against "I have bread." with
    /// the office as built, the same state, clock, target, clerk and place. Every arm's eligibility is read from the one oracle
    /// (`pair`) before its decision is looked at; every eligible miss and every lost or masked seed is printed with the stage it
    /// was lost at, and none is forced to differ. At least one seed must be eligible against both controls and differ against
    /// both; for each such seed the office-off, distant and measured controls must also hold. Zero eligible pairs fail.
    #[test]
    fn the_shipping_profile_changes_one_decision_against_silence_and_bread_and_every_control() {
        let full = |seed: u64, line: Line, office: Office| Spec::new(seed, line).profile("full", false).office(office);
        let mut classes = Vec::new();
        // First the three arms of every seed, then the two control arms of each seed that will want them.
        together(&full_effect::seeds().into_iter().flat_map(|seed| [Line::NoBread, Line::Silence, Line::Bread].map(|line| full(seed, line, Office::AsBuilt))).collect::<Vec<_>>());
        let positive = |seed: &u64| {
            let [told, silence, bread] = [Line::NoBread, Line::Silence, Line::Bread].map(|line| summary(&observed(&full(*seed, line, Office::AsBuilt)), Stock::Lacks));
            full_effect::classify(pair(told, silence), pair(told, bread)) == full_effect::Class::Positive
        };
        let controls = |seed: u64| [full(seed, Line::NoBread, Office::Off), full(seed, Line::NoBread, Office::AsBuilt).at(Where::Away(30))];
        together(&full_effect::seeds().into_iter().filter(positive).flat_map(controls).collect::<Vec<_>>());
        for seed in full_effect::seeds() {
            let told = arm(full(seed, Line::NoBread, Office::AsBuilt));
            let silence = arm(full(seed, Line::Silence, Office::AsBuilt));
            let bread = arm(full(seed, Line::Bread, Office::AsBuilt));
            for o in [&told, &silence, &bread] {
                assert_built(o, Some("neurotic"));
            }
            for control in [&silence, &bread] {
                if let Err(why) = full_effect::same_start(&told, control) {
                    panic!("{why}");
                }
            }
            let vs_silence = pair(summary(&told, Stock::Lacks), summary(&silence, Stock::Lacks));
            let vs_bread = pair(summary(&told, Stock::Lacks), summary(&bread, Stock::Lacks));
            let class = full_effect::classify(vs_silence, vs_bread);
            println!("G7FULL\tseed={seed}\tclass={class:?}\tvs_silence={vs_silence:?}\tvs_bread={vs_bread:?}\tfirst_loss={:?}", row::first_loss(&told));
            match class {
                full_effect::Class::Positive => {
                    assert_eq!((told.morning.selected.cause, told.morning.selected.told_outranked), (town::chain::cause::Cause::Told, false), "seed {seed}: {:?}", told.morning.selected);
                    assert!(matches!(told.morning.decision, Some(town::chain::cause::Decision::Published { task, .. }) if told.morning.tasks.iter().any(|t| t.id == task)), "seed {seed}: {:?}", told.morning.decision);
                    for control in [&silence, &bread] {
                        assert!(control.morning.food_reports.is_empty() && control.morning.tasks.is_empty(), "seed {seed}: the control {} made a Food report or task: {:?}", control.spec.arm(), control.morning);
                    }
                    // The bread control is a real control only when its line was heard and held as stock: a lost line equals silence.
                    assert!(delivered(bread.clerk()), "seed {seed}: the bread arm lost its line, so it does not discriminate: {:?}", row::first_loss(&bread));
                    assert!(admission(bread.clerk(), bread.visitor, Stock::Has).is_ok(), "seed {seed}: the bread line was not held as stock: {:?}", row::first_loss(&bread));
                    // The measured control: both arms saw the same hunger (a measured or recovered cause would already be a masked pair).
                    assert_eq!(told.morning.hungry_share, silence.morning.hungry_share, "seed {seed}: the arms saw different hunger");
                    // The office-off control: the same line, the same clerk and clock, and no office action at all.
                    let off = arm(full(seed, Line::NoBread, Office::Off));
                    assert_built(&off, None);
                    assert_eq!(full_effect::frozen(&off), full_effect::frozen(&told), "seed {seed}: the office-off arm has another clock or town");
                    assert!(!off.morning.office && off.morning.tasks.is_empty() && off.morning.food_reports.is_empty(), "seed {seed}: office off, yet {:?}", off.morning);
                    // The distant control: the same line said out of the clerk's hearing makes no telling and no task.
                    let far = arm(full(seed, Line::NoBread, Office::AsBuilt).at(Where::Away(30)));
                    assert_eq!(full_effect::frozen(&far), full_effect::frozen(&told), "seed {seed}: the distant arm has another clock or town");
                    assert!(far.distance > 6 || !far.same_place, "seed {seed}: the speaker is within hearing: {} tiles", far.distance);
                    assert!(!delivered(far.clerk()), "seed {seed}: the distant line reached the clerk: {:?}", far.clerk().delivery);
                    assert!(far.morning.tasks.is_empty(), "seed {seed}: a distant line made a task: {:?}", far.morning);
                }
                full_effect::Class::Miss => println!("G7FULLMISS\tseed={seed}\ttold {:?} {:?} tasks {:?}; silence {:?} tasks {:?}; bread {:?} tasks {:?}", told.morning.cause, told.morning.food_reports, told.morning.tasks, silence.morning.cause, silence.morning.tasks, bread.morning.cause, bread.morning.tasks),
                full_effect::Class::Masked | full_effect::Class::Lost(_) => println!("G7FULLSKIP\tseed={seed}\t{class:?}\tfirst_loss={:?}\tper_listener={:?}", row::first_loss(&told), row::first_losses(&told)),
            }
            classes.push((seed, class));
        }
        println!("G7FULL\tlost={}\tof={}", classes.iter().filter(|(_, c)| matches!(c, full_effect::Class::Lost(_))).count(), classes.len());
        if let Err(why) = full_effect::lost_bounded(&classes) {
            panic!("{why}");
        }
        match full_effect::verdict(&classes) {
            Ok(seeds) => println!("G7FULL\tpositive_seeds={seeds:?}"),
            Err(why) => panic!("{why}"),
        }
    }
}
