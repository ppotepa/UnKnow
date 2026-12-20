//! What a listener binds of a bare count depends on the words that reached it, not on the words said (card D01).

use super::*;
use kernel::Unit;

/// Every listener's draw is a pure function of the id, so a run over many ids meets every pattern of loss.
fn each_loss(said: &str, mut check: impl FnMut(&str, bool)) {
    for id in 0..4000u64 {
        let (heard, lost) = delivery::perceive(said, Unit(8192), 7, SpeechId(id), PersonId(3));
        check(&heard, lost);
    }
}

/// The old route read `Chat::bare_quantity(&u.text)`: the full line, whatever the listener caught. For a line that
/// lost its number or its good, that bound five bags (or asked "Which?") from words that were never heard.
#[test]
fn a_count_or_a_good_lost_on_the_way_binds_nothing() {
    let said = "Five bags.";
    let full = Chat::bare_quantity(said).expect("the line is a count in a container");
    let (mut intact, mut no_number, mut no_unit) = (0, 0, 0);
    each_loss(said, |heard, lost| {
        let got = Chat::heard_quantity(said, heard);
        if !lost {
            assert_eq!(got, Some(full), "an intact line binds as before");
            intact += 1;
            return;
        }
        // Two words, one or both lost: whatever is missing, no count is bound.
        assert_eq!(got, None, "{heard}");
        assert_eq!(Chat::bare_quantity(said), Some(full), "the old reading of the full text still bound it");
        let words: Vec<&str> = heard.split_whitespace().collect();
        if words[0] == "..." {
            no_number += 1;
        } else {
            no_unit += 1;
        }
    });
    assert!(intact > 0 && no_number > 0 && no_unit > 0, "the draws must meet all three cases: {intact} {no_number} {no_unit}");
}

#[test]
fn a_good_named_by_a_lost_word_binds_nothing_and_a_lone_number_needs_its_word() {
    for said in ["Five loaves.", "Five."] {
        let full = Chat::bare_quantity(said).expect("a count");
        let (mut intact, mut lost_some) = (0, 0);
        each_loss(said, |heard, lost| {
            let got = Chat::heard_quantity(said, heard);
            if lost {
                assert_eq!(got, None, "{said} heard as {heard}");
                lost_some += 1;
            } else {
                assert_eq!(got, Some(full), "{said}");
                intact += 1;
            }
        });
        assert!(intact > 0 && lost_some > 0, "{said}: {intact} {lost_some}");
    }
}

#[test]
fn a_line_that_is_no_count_stays_no_count() {
    assert_eq!(Chat::heard_quantity("Some flour.", "Some flour."), None);
    assert_eq!(Chat::heard_quantity("Some flour.", "Some ..."), None);
}

// --- D02: a line not understood keeps the ban on deeds ------------------------------------------

#[test]
fn a_pending_reply_to_a_line_not_understood_keeps_only_the_ban_on_deeds() {
    use interpret::{Before, Binding};
    let mut before = Before::default();
    before.information_only = true;
    before.binding = Some(Binding::Quote);
    before.greet = true;
    let kept = before.for_delivery(false);
    // The old code replaced the whole of it by `Before::default()`, whose `information_only` is false.
    assert!(kept.information_only, "the ban on deeds survives");
    assert!(kept.binding.is_none() && kept.sale.is_none() && !kept.greet && kept.question.is_none());
}

#[test]
fn a_line_understood_keeps_its_whole_reading_and_a_free_one_stays_free() {
    use interpret::{Before, Binding};
    let mut before = Before::default();
    before.binding = Some(Binding::Quote);
    before.greet = true;
    let kept = before.for_delivery(true);
    assert!(!kept.information_only && kept.binding.is_some() && kept.greet);
    assert!(!Before::default().for_delivery(false).information_only, "no ban is made up for a line that had none");
}
