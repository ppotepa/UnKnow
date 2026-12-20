//! The wh- phrases of a line.

use super::*;

/// The question word phrase at the start of the line: what it asks and where it ends.
pub(super) fn wh_phrase(w: &[&str], cap: &[bool]) -> Option<(Asked, usize)> {
    let at = |k: usize| w.get(k).copied().unwrap_or("");
    Some(match at(0) {
        "who" | "whom" => (Asked::Who(Role::Patient), 1),
        "where" => (Asked::Role(Role::Place), 1),
        "when" => (Asked::Role(Role::Time), 1),
        "why" => (Asked::Role(Role::Cause), 1),
        "whose" => {
            let e = np_end(w, cap, 1).filter(|e| *e > 1 && !PRON.contains(&at(1)))?;
            (Asked::Owner(1..e), e)
        }
        "which" => {
            let e = np_end(w, cap, 1).filter(|_| !PRON.contains(&at(1)) && !is_aux(at(1)))?;
            if at(1) == "way" {
                // "Which way is the well?": the way to a place
                (Asked::Role(Role::Place), e)
            } else {
                (Asked::Selection(1..e), e)
            }
        }
        "what" => match at(1) {
            "time" => (Asked::TimePoint, 2),
            "kind" | "sort" if at(2) == "of" => {
                let e = np_end(w, cap, 3);
                (Asked::Kind(e.map(|e| 3..e)), e.unwrap_or(3))
            }
            // "What day of the week is it?": the week is what is selected
            "day" if at(2) == "of" && at(3) == "the" && at(4) == "week" => (Asked::Selection(4..5), 5),
            n if !is_aux(n) && !n.is_empty() && !PRON.contains(&n) && !DET.contains(&n) && is_noun(n) && !is_prep(n) => {
                (Asked::Selection(1..2), 2)
            }
            _ => (Asked::Role(Role::Theme), 1),
        },
        "how" => match at(1) {
            "long" => (Asked::Duration, 2),
            "far" => (Asked::Distance, 2),
            "often" => (Asked::Frequency, 2),
            "much" => (Asked::Amount, 2),
            "many" => {
                let e = np_end(w, cap, 2).filter(|_| !is_aux(at(2)));
                (Asked::Count(e.map(|e| 2..e)), e.unwrap_or(2))
            }
            o if is_aux(o) => (Asked::Manner, 1),
            _ => return None,
        },
        _ => return None,
    })
}
