//! Style: the wits level, tension, tone openers and closers, capitals and marks. Style dresses a
//! finished plan; it never changes the act, the people, the quantity or the words of what is said,
//! and it adds no deed.

use super::*;

pub(super) const HEDGE: [[&str; 2]; 3] = [
    ["maybe", "maybe"],
    ["I am not sure, but", "I think"],
    ["although I cannot be certain,", "if I am not mistaken,"],
];
pub(super) const INTRO: [[&str; 3]; 6] = [
    ["", "", ""],
    ["hear this", "between us", "keep this to yourself"],
    ["careful", "be careful", "take care"],
    ["yes", "yes, it is so", "it is so, indeed"],
    ["trust me", "you can trust me", "I can vouch for this"],
    ["believe me", "I insist", "I must insist upon this"],
];
pub(super) const VOC: [&str; 3] = ["friend", "my friend", "my dear friend"];
pub(super) const FIRM: [&str; 3] = ["look", "mark me", "mark my words"];
pub(super) const SLY: [&str; 3] = ["heh", "well now", "ah, well now"];


/// The wits level (0 clipped, 1 plain, 2 wide) and whether tension shortens.
pub(super) fn level(sp: &Speaker) -> (usize, bool) {
    let t = &sp.tension;
    let tense = t.anxiety.0.max(t.irritability.0).max(t.suspicion.0) >= 45000;
    (if tense { 0 } else { [0, 0, 0, 0, 1, 1, 1, 1, 2][(sp.wits as usize).min(8)] }, tense)
}

/// Stage: tone, tension, capitals and marks. A tone adds one opener or one
/// closer, and only where the sentence has none yet.
pub(super) fn dress(mut ss: Vec<String>, b: (bool, bool), tone: Tone, (l, tense): (usize, bool)) -> String {
    let (opened, closed) = b;
    ss.retain(|s| !s.trim().is_empty());
    if ss.is_empty() {
        ss.push("hm".into());
    }
    let echo = split(&ss[0]).0.split(' ').next_back().unwrap_or("").to_string();
    let (core, p) = split(&ss[0]);
    ss[0] = match tone {
        Tone::Warm if !closed => format!("{core}, {}{p}", VOC[l]),
        Tone::Warm if !opened => format!("{}, {core}{p}", VOC[l]),
        Tone::Firm if !opened => format!("{}, {core}{p}", FIRM[l]),
        Tone::Sly if !opened => format!("{}, {core}{p}", SLY[l]),
        _ => ss[0].clone(),
    };
    if tense {
        ss.truncate(2);
        ss.push(format!("{echo}!"));
    }
    let last = ss.len() - 1;
    let done: Vec<String> = ss
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (t, p) = split(s);
            let p = if p == '.' && tone == Tone::Firm && i == last { '!' } else { p };
            format!("{}{p}", cap(t))
        })
        .collect();
    done.join(" ")
}
