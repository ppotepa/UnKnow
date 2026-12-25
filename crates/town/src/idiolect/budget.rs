//! How often a resident opens a reply with its own filler ("Hm, ..."), counted for one talk (`Conv::manner`): at most one
//! reply in three, so never two in a row.

use kernel::PersonId;

/// The replies without the filler that must follow one that had it.
const GAP: u8 = 2;

/// Whether the next reply of `who` may open with its filler. `opened` holds, for one who has used it, the replies given
/// since.
pub(crate) fn allowed(opened: &[(PersonId, u8)], who: PersonId) -> bool {
    opened.iter().find(|o| o.0 == who).is_none_or(|o| o.1 >= GAP)
}

/// A reply of `who` was worded, with the filler (`opens`) or without.
pub(crate) fn note(opened: &mut Vec<(PersonId, u8)>, who: PersonId, opens: bool) {
    match opened.iter_mut().find(|o| o.0 == who) {
        Some(o) => o.1 = if opens { 0 } else { o.1.saturating_add(1) },
        None if opens => opened.push((who, 0)),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_reply_in_three_may_open_with_the_filler() {
        let (a, b) = (PersonId(1), PersonId(2));
        let mut opened = Vec::new();
        let used: Vec<bool> = (0..7)
            .map(|_| {
                let opens = allowed(&opened, a);
                note(&mut opened, a, opens);
                opens
            })
            .collect();
        assert_eq!(used, [true, false, false, true, false, false, true]);
        assert!(allowed(&opened, b), "each speaker has its own count");
    }
}
