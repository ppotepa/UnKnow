//! A phrase asked alone, with no question under discussion for it to go on from: it is read as the question it is short
//! for (`dialogue/supply.rs`). The message is that of the whole question; the places are those of the line said.

use super::*;

/// The reading of the first whole question the readers take; none when the line is short for none.
pub(super) fn resolve_nominal(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    for supplied in super::super::dialogue::supplied(text) {
        if supplied.only_unread && asks(&super::super::read::analyze_plain(text, cx), SURE) {
            continue;
        }
        let whole = super::super::read::analyze(&supplied.line, cx);
        if !asks(&whole, READ) {
            continue;
        }
        let first = whole.readings.into_iter().next()?;
        return Some(reading(first.utt.act, first.utt.content, first.confidence.min(85)));
    }
    None
}

/// The confidence from which a line is read, and that from which it is read whole.
const READ: u8 = 50;
const SURE: u8 = 80;

/// A question read with nothing left out.
fn asks(a: &Analysis, least: u8) -> bool {
    matches!(a.readings.first(), Some(r) if r.confidence >= least && matches!(r.utt.act, Act::AskWh(_) | Act::AskIf))
        && a.unknown.is_empty()
        && a.unsupported.is_none()
}
