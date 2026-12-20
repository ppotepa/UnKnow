//! The G7 observation rows (contract C1): one tab-separated line per observation, prefixed `G7ROW`, printed for
//! `--nocapture`; the lead collects them. A row is built from the typed `Obs`, never from the words of a reply.
//!
//! Fields: `seed profile arm tick line listener stage value reason`. A stage that is absent has the value `-` and a reason
//! (`not_run`, `not_delivered`, `out_of_range`, `refused:<why>`, `no_claim`, `no_report`, `masked`, `not_reached`, ...).
//! `G7ARM` lines (not part of C1) carry what an arm was built as: the effective leader, the organic switches, the memory, the
//! speech mode and the real distance and place of the speaker.

use super::oracle::{delivered, learned_stock};
use super::trial::{Cause, KeptObs, Later, Listener, Obs, Stock};
use know::Held;
use town::speech::Reach;

/// The stages of C1, in the order a line travels.
pub(super) const STAGES: [&str; 10] = ["delivery", "heard", "reading", "claim", "held_delta", "cause", "task", "move", "payment", "answer"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub who: u32,
    pub stage: &'static str,
    pub value: String,
    pub reason: String,
}

fn present(value: impl Into<String>) -> (String, String) {
    (value.into(), "ok".to_string())
}

fn absent(reason: impl Into<String>) -> (String, String) {
    ("-".to_string(), reason.into())
}

fn held_text(h: &Held) -> String {
    let stock = super::trial::stock_of(h.claim.message());
    format!("{stock:?}/{:?}/{}%/teller={}/acquired={}", h.evidence, u32::from(h.confidence.0) * 100 / 65_535, h.teller.map_or(-1, |t| i64::from(t.0)), h.acquired.0)
}

fn why_not_delivered(o: &Obs, l: &Listener) -> &'static str {
    match (&o.spec.line.text(), &l.delivery) {
        (None, _) => "not_run",
        (_, None) => "not_delivered",
        (_, Some(d)) if d.reach == Reach::OutOfRange => "out_of_range",
        _ => "not_heard",
    }
}

/// The five stages every addressed or bystanding listener has, up to what their memory gained.
fn listener_stages(o: &Obs, l: &Listener) -> Vec<(&'static str, (String, String))> {
    let delivery = match &l.delivery {
        _ if o.spec.line.text().is_none() => absent("not_run"),
        Some(d) if d.reach != Reach::OutOfRange => present(format!("{:?}", d.reach)),
        _ => absent(why_not_delivered(o, l)),
    };
    let heard = match &l.delivery {
        Some(d) if !d.heard.is_empty() => present(d.heard.replace(['\t', '\n'], " ")),
        _ => absent(why_not_delivered(o, l)),
    };
    let reading = match l.read {
        Some(r) => present(format!("{}:{:?}", r.readings, r.act)),
        None => absent(if delivered(l) { "not_read" } else { why_not_delivered(o, l) }),
    };
    let claim = match &l.kept {
        Some(KeptObs::Stored { stock, evidence, percent, teller }) => present(format!("{stock:?}/{evidence:?}/{percent}%/teller={}", teller.map_or(-1, |t| i64::from(t.0)))),
        Some(KeptObs::Refused(why)) => absent(format!("refused:{why}")),
        None if delivered(l) => absent("no_claim"),
        None => absent(why_not_delivered(o, l)),
    };
    let held = if o.spec.line.text().is_none() {
        absent("not_run")
    } else if l.line_delta.is_empty() {
        absent("no_claim")
    } else {
        let d = &l.line_delta;
        present(format!("+{} ~{} -{} first={}", d.added.len(), d.revised.len(), d.removed.len(), d.arrived().next().map_or("-".to_string(), held_text)))
    };
    vec![("delivery", delivery), ("heard", heard), ("reading", reading), ("claim", claim), ("held_delta", held)]
}

/// The payment stage: present only when the ledger holds a wage paid to a hand (a receipt exists only after a ledger success).
/// A wage still owed, or none paid, is absent with its reason and never a marker of success.
fn payment_stage(office: bool, later: &Later, mornings: u32) -> (String, String) {
    if !office {
        absent("not_run")
    } else if !later.wages.is_empty() {
        present(format!("{:?}", later.wages))
    } else if !later.owed.is_empty() {
        absent("waits")
    } else {
        absent(if mornings > 1 { "no_wage" } else { "not_reached" })
    }
}

/// The stages after the clerk's memory: the leader's morning, its task, the move, the wage and the answer.
fn office_stages(o: &Obs) -> Vec<(&'static str, (String, String))> {
    let m = &o.morning;
    let clerk = o.clerk();
    let cause = match m.cause {
        _ if !m.office => absent("not_run"),
        Cause::NoReport => absent("no_report"),
        Cause::Measured => (format!("Measured/{:?}/share={}/reports={:?}", m.selected.cause, m.hungry_share, m.food_reports), (if learned_stock(clerk, Stock::Lacks) { "masked" } else { "ok" }).to_string()),
        Cause::Recovery => present(format!("Recovery/reports={:?}", m.food_reports)),
        Cause::Told => present(format!("Told/reports={:?}", m.food_reports)),
    };
    let task = if !m.office {
        absent("not_run")
    } else if m.tasks.is_empty() {
        absent(if m.food_reports.is_empty() { "no_report" } else { "no_task" })
    } else {
        present(m.tasks.iter().map(|t| format!("{}:{}:{}", t.id, t.deed, t.budget)).collect::<Vec<_>>().join(","))
    };
    let later = &o.later;
    let moved = if !m.office {
        absent("not_run")
    } else if later.done.is_empty() && later.moved.is_empty() {
        absent(if o.spec.mornings > 1 { "no_move" } else { "not_reached" })
    } else {
        let tries: Vec<(u32, u16, u16)> = later.deliveries.iter().map(|d| (d.task, d.requested, d.moved)).collect();
        present(format!("done={:?}/moved={:?}/carried={}/tries(task,asked,moved)={tries:?}/awaiting={:?}", later.done, later.moved, later.carried, later.awaiting))
    };
    let payment = payment_stage(m.office, later, o.spec.mornings);
    let answer = match o.answers.iter().find(|a| a.who == o.clerk) {
        Some(a) => match a.replies.first() {
            Some(r) => present(format!("{}:{:?}/{:?}/content={}", a.replies.len(), r.act, r.certainty, r.has_content)),
            None => absent("no_reply"),
        },
        None => absent("not_run"),
    };
    vec![("cause", cause), ("task", task), ("move", moved), ("payment", payment), ("answer", answer)]
}

/// Every row of an arm: the clerk's ten stages, the addressed person's first five, and the memory change of anyone else whose
/// memory changed (a relay or a witness).
pub(super) fn rows(o: &Obs) -> Vec<Row> {
    let mut out = Vec::new();
    let mut push = |who: u32, stages: Vec<(&'static str, (String, String))>| {
        out.extend(stages.into_iter().map(|(stage, (value, reason))| Row { who, stage, value, reason }));
    };
    let mut clerk = listener_stages(o, o.clerk());
    clerk.extend(office_stages(o));
    push(o.clerk.0, clerk);
    if o.recipient != o.clerk {
        push(o.recipient.0, listener_stages(o, o.of(o.recipient)));
    }
    for l in o.listeners.iter().filter(|l| l.who != o.clerk && l.who != o.recipient && !(l.line_delta.is_empty() && l.day_delta.is_empty())) {
        let stages = listener_stages(o, l).into_iter().filter(|(stage, _)| *stage == "held_delta").collect();
        push(l.who.0, stages);
    }
    out
}

/// The first stage of the clerk's rows that is absent, with its reason: where this arm's line was lost.
pub(super) fn first_loss(o: &Obs) -> Option<(&'static str, String)> {
    first_loss_in(&rows(o), o.clerk.0)
}

/// The first absent stage of one listener's rows, in the order a line travels.
fn first_loss_in(all: &[Row], who: u32) -> Option<(&'static str, String)> {
    STAGES.iter().find_map(|stage| all.iter().find(|r| r.who == who && r.stage == *stage && r.value == "-").map(|r| (r.stage, r.reason.clone())))
}

/// The first lost transition of every listener that has rows, as (listener, stage, reason), the clerk first.
pub(super) fn first_losses(o: &Obs) -> Vec<(u32, &'static str, String)> {
    let all = rows(o);
    let mut who: Vec<u32> = Vec::new();
    for r in &all {
        if !who.contains(&r.who) {
            who.push(r.who);
        }
    }
    who.into_iter().filter_map(|w| first_loss_in(&all, w).map(|(stage, why)| (w, stage, why))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(who: u32, stage: &'static str, value: &str, reason: &str) -> Row {
        Row { who, stage, value: value.to_string(), reason: reason.to_string() }
    }

    #[test]
    fn an_absent_receipt_is_absent_with_its_reason_and_never_a_success_marker() {
        let none = Later::default();
        assert_eq!(payment_stage(true, &none, 1), ("-".to_string(), "not_reached".to_string()));
        assert_eq!(payment_stage(true, &none, 6), ("-".to_string(), "no_wage".to_string()));
        assert_eq!(payment_stage(false, &none, 6), ("-".to_string(), "not_run".to_string()));
        // A wage still owed is not a receipt.
        let owed = Later { owed: vec![(1, 2, 3)], ..Later::default() };
        assert_eq!(payment_stage(true, &owed, 6), ("-".to_string(), "waits".to_string()));
        // Only a wage the ledger paid is present, and with it the value is not the absent marker.
        let paid = Later { wages: vec![(2, 3)], owed: vec![(1, 2, 3)], ..Later::default() };
        let (value, reason) = payment_stage(true, &paid, 6);
        assert_eq!((value.as_str() != "-", reason.as_str()), (true, "ok"));
        assert!(value.contains('2') && value.contains('3'), "{value}");
    }

    #[test]
    fn each_listeners_first_lost_transition_is_found_in_the_order_a_line_travels() {
        let all = vec![
            row(1, "delivery", "Heard", "ok"),
            row(1, "claim", "-", "refused:concept"),
            row(1, "heard", "-", "not_heard"),
            row(2, "delivery", "-", "out_of_range"),
            row(2, "claim", "-", "no_claim"),
            row(3, "delivery", "Heard", "ok"),
        ];
        assert_eq!(first_loss_in(&all, 1), Some(("heard", "not_heard".to_string())), "heard comes before claim in the order of travel");
        assert_eq!(first_loss_in(&all, 2), Some(("delivery", "out_of_range".to_string())));
        assert_eq!(first_loss_in(&all, 3), None, "a listener with nothing absent lost nothing");
        assert_eq!(first_loss_in(&all, 9), None, "a listener with no rows lost nothing here");
    }
}

/// The line of C1 for one row.
pub(super) fn tsv(o: &Obs, r: &Row) -> String {
    let line = o.spec.line.text().unwrap_or("<silence>");
    format!("G7ROW\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", o.spec.seed, o.spec.profile, o.spec.arm(), o.tick, line, r.who, r.stage, r.value, r.reason)
}

/// Prints the arm's build and its rows.
pub(super) fn emit(o: &Obs) {
    println!(
        "G7ARM\t{}\t{}\t{}\tleader={:?}\tspeech={:?}\tmemory={}\torganic={:?}\tclerk={}\trecipient={}\tdistance={}\tsame_place={}\tpeople={}",
        o.spec.seed, o.spec.profile, o.spec.arm(), o.leader, o.speech, o.memory, o.organic, o.clerk.0, o.recipient.0, o.distance, o.same_place, o.people
    );
    for r in rows(o) {
        println!("{}", tsv(o, &r));
    }
    for a in &o.answers {
        println!("G7ANS\t{}\t{}\t{}\t{}\treplies={:?}\tdelta_empty={}", o.spec.seed, o.spec.profile, o.spec.arm(), a.who.0, a.replies, a.delta.is_empty());
    }
    println!("G7LOSS\t{}\t{}\t{}\t{:?}", o.spec.seed, o.spec.profile, o.spec.arm(), first_loss(o));
}
