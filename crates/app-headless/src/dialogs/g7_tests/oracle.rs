//! The oracle of the G7 trial, over typed observations only.
//!
//! The first oracle let a missing delivery pass (`"-"` is not empty), looked for a "Told" among whatever the listener held
//! later and guessed hunger from a count. Here a stage that is absent is a loss with the stage's name, and a claim counts only
//! when it arrived in the listener's memory (added or revised, matched by claim) as told by the speaker and says what the line
//! said of a stock. Every function is pure and is tested on observations built by hand, so that an oracle that cannot fail is
//! caught before the town is asked.

use super::trial::{Cause, KeptObs, Listener, Obs, Stock};
use kernel::PersonId;
use know::Held;
use town::speech::Reach;
use world::Evidence;

/// The first stage at which a line did not become a held claim, as the card classifies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Loss {
    /// The line never reached the listener, or reached them and was not taken up (out of range, ignored, none said).
    Route,
    /// The hearing refused the line, with the reason it gave.
    Refused(&'static str),
    /// The line was delivered and nothing, or something else, was read as a claim of a stock.
    Interpretation,
    /// A claim was read and kept by the hearing but the listener's memory did not gain it.
    Admission,
}

impl Loss {
    /// The reason a row gives for a missing stage.
    pub(super) fn reason(self) -> String {
        match self {
            Loss::Route => "not_delivered".to_string(),
            Loss::Refused(why) => format!("refused:{why}"),
            Loss::Interpretation => "no_claim".to_string(),
            Loss::Admission => "not_admitted".to_string(),
        }
    }
}

/// Whether the line was heard at all by the listener: delivered with some of its words and not set aside.
pub(super) fn delivered(l: &Listener) -> bool {
    l.delivery.as_ref().is_some_and(|d| matches!(d.reach, Reach::Heard | Reach::Understood | Reach::Attentive | Reach::Responding) && !d.heard.is_empty())
}

/// What arrived in the listener's memory at the end of the answer window as told by `teller` and saying `want` of a stock.
pub(super) fn told_change<'a>(l: &'a Listener, teller: PersonId, want: Stock) -> Option<&'a Held> {
    l.line_delta.arrived().find(|h| h.evidence == Evidence::Told && h.teller == Some(teller) && super::trial::stock_of(h.claim.message()) == Some(want))
}

/// The positive oracle: the listener took the line in as a held claim of `want`, told by `teller`; else the first stage lost.
pub(super) fn admission<'a>(l: &'a Listener, teller: PersonId, want: Stock) -> Result<&'a Held, Loss> {
    if !delivered(l) {
        return Err(Loss::Route);
    }
    match &l.kept {
        Some(KeptObs::Refused(why)) => return Err(Loss::Refused(*why)),
        Some(KeptObs::Stored { stock, .. }) if *stock == Some(want) => {}
        Some(KeptObs::Stored { .. }) | None => return Err(Loss::Interpretation),
    }
    told_change(l, teller, want).ok_or(Loss::Admission)
}

/// Whether anything of the stock `want` reached the listener's memory by the eve of the morning, told or relayed, from the
/// speaker or from anyone (what a distant control must not show for the clerk).
pub(super) fn learned_stock(l: &Listener, want: Stock) -> bool {
    [&l.line_delta, &l.day_delta].iter().flat_map(|d| d.arrived()).any(|h| matches!(h.evidence, Evidence::Told | Evidence::Hearsay) && super::trial::stock_of(h.claim.message()) == Some(want))
}

/// How a pair of arms counts: a lost telling, a measured cause that masks it, or an eligible pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pair {
    /// The telling did not become a held claim at the clerk (so the pair says nothing of the leader).
    Lost(Loss),
    /// A measure of the town selected the Food report in at least one arm: counted, and kept out of the isolated effect.
    Masked,
    /// Same state, same calendar, the telling held and nothing measured: `differs` when the cause and the Food decision differ.
    Eligible { differs: bool },
}

/// What one arm shows of the telling and the morning, small enough to build by hand in a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    /// Whether the clerk took the line in as a held claim of `want`, or the first stage lost.
    pub admitted: Result<(), Loss>,
    pub cause: Cause,
    /// Food tasks made on the target morning.
    pub tasks: usize,
}

/// The arm as the pairing reads it: the clerk's admission of a `want` told by the visitor, the cause and the tasks.
pub(super) fn summary(o: &Obs, want: Stock) -> Summary {
    Summary { admitted: admission(o.clerk(), o.visitor, want).map(|_| ()), cause: o.morning.cause, tasks: o.morning.tasks.len() }
}

/// Classifies the arm that tells against its control, by what each arm did on the target morning.
pub(super) fn pair(told: Summary, control: Summary) -> Pair {
    if let Err(loss) = told.admitted {
        return Pair::Lost(loss);
    }
    // A measure of the town, or a recovery the people reported, selects the day's report whatever was told: masked.
    let independent = |c: Cause| matches!(c, Cause::Measured | Cause::Recovery);
    if independent(told.cause) || independent(control.cause) {
        return Pair::Masked;
    }
    let decided = told.cause == Cause::Told && told.tasks > 0;
    let quiet = control.cause == Cause::NoReport && control.tasks == 0;
    Pair::Eligible { differs: decided && quiet }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogs::g7_tests::delta::Delta;
    use town::speech::Delivery;

    fn heard(reach: Reach, words: &str) -> Delivery {
        Delivery { listener: PersonId(1), reach, understood: true, heard: words.to_string() }
    }

    fn listener(delivery: Option<Delivery>, kept: Option<KeptObs>) -> Listener {
        Listener { who: PersonId(1), delivery, read: None, kept, line_delta: Delta::default(), day_delta: Delta::default() }
    }

    fn stored(stock: Option<Stock>) -> KeptObs {
        KeptObs::Stored { stock, evidence: Evidence::Told, percent: 80, teller: Some(PersonId(9)) }
    }

    #[test]
    fn a_missing_delivery_does_not_pass_the_positive_oracle() {
        // The old test read the reach as a string and "-" passed `!reach.is_empty()`.
        let l = listener(None, Some(stored(Some(Stock::Lacks))));
        assert_eq!(admission(&l, PersonId(9), Stock::Lacks).err(), Some(Loss::Route));
        let out = listener(Some(heard(Reach::OutOfRange, "")), None);
        assert_eq!(admission(&out, PersonId(9), Stock::Lacks).err(), Some(Loss::Route));
        let ignored = listener(Some(heard(Reach::Ignored, "I have no bread.")), None);
        assert_eq!(admission(&ignored, PersonId(9), Stock::Lacks).err(), Some(Loss::Route));
    }

    #[test]
    fn a_delivered_line_with_no_stored_claim_or_the_wrong_one_is_a_loss_at_its_own_stage() {
        let said = Some(heard(Reach::Attentive, "I have no bread."));
        assert_eq!(admission(&listener(said.clone(), None), PersonId(9), Stock::Lacks).err(), Some(Loss::Interpretation));
        assert_eq!(admission(&listener(said.clone(), Some(stored(None))), PersonId(9), Stock::Lacks).err(), Some(Loss::Interpretation));
        assert_eq!(admission(&listener(said.clone(), Some(stored(Some(Stock::Has)))), PersonId(9), Stock::Lacks).err(), Some(Loss::Interpretation));
        assert_eq!(admission(&listener(said.clone(), Some(KeptObs::Refused("no stock"))), PersonId(9), Stock::Lacks).err(), Some(Loss::Refused("no stock")));
        // Kept by the hearing but not in the memory: the held delta is empty.
        assert_eq!(admission(&listener(said, Some(stored(Some(Stock::Lacks)))), PersonId(9), Stock::Lacks).err(), Some(Loss::Admission));
    }

    fn arm(admitted: Result<(), Loss>, cause: Cause, tasks: usize) -> Summary {
        Summary { admitted, cause, tasks }
    }

    #[test]
    fn a_pair_whose_telling_was_lost_is_never_eligible_whatever_the_morning_shows() {
        let told = arm(Err(Loss::Route), Cause::Told, 1);
        let quiet = arm(Ok(()), Cause::NoReport, 0);
        assert_eq!(pair(told, quiet), Pair::Lost(Loss::Route));
        assert_eq!(Loss::Refused("x").reason(), "refused:x");
    }

    #[test]
    fn a_measured_cause_in_both_arms_masks_the_telling_and_leaves_the_isolated_effect() {
        // The same measure selects the report in both arms: the telling is counted but is not the effect.
        let both = pair(arm(Ok(()), Cause::Measured, 1), arm(Ok(()), Cause::Measured, 1));
        assert_eq!(both, Pair::Masked);
        // One arm measured and the other not is still masked: the isolated effect is not read from it.
        assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), Cause::Measured, 1)), Pair::Masked);
        // A recovery report is no telling's effect either.
        assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), Cause::Recovery, 0)), Pair::Masked);
        assert!(!matches!(both, Pair::Eligible { .. }));
    }

    #[test]
    fn a_held_telling_against_a_quiet_control_is_an_eligible_pair_that_differs() {
        assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), Cause::NoReport, 0)), Pair::Eligible { differs: true });
        // A report in both arms, or a telling that made no task, is eligible but shows no different decision.
        assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), Cause::Told, 1)), Pair::Eligible { differs: false });
        assert_eq!(pair(arm(Ok(()), Cause::Told, 0), arm(Ok(()), Cause::NoReport, 0)), Pair::Eligible { differs: false });
    }

    #[test]
    fn the_decision_differs_only_when_both_the_cause_and_the_task_delta_say_so() {
        // A task with no told cause, a told cause with a control that also made a task, and a quiet cause with a task are no effect.
        assert_eq!(pair(arm(Ok(()), Cause::NoReport, 1), arm(Ok(()), Cause::NoReport, 0)), Pair::Eligible { differs: false });
        assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), Cause::NoReport, 1)), Pair::Eligible { differs: false });
        assert_eq!(pair(arm(Ok(()), Cause::NoReport, 0), arm(Ok(()), Cause::NoReport, 0)), Pair::Eligible { differs: false });
        // Whatever the task counts, a measured or recovered arm on either side stays masked, never eligible.
        for (cause, tasks) in [(Cause::Measured, 0), (Cause::Measured, 2), (Cause::Recovery, 0), (Cause::Recovery, 1)] {
            assert_eq!(pair(arm(Ok(()), cause, tasks), arm(Ok(()), Cause::NoReport, 0)), Pair::Masked, "{cause:?}/{tasks} in the telling arm");
            assert_eq!(pair(arm(Ok(()), Cause::Told, 1), arm(Ok(()), cause, tasks)), Pair::Masked, "{cause:?}/{tasks} in the control");
        }
    }
}
