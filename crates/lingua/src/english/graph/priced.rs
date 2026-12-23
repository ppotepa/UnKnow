//! The thing an objection to a price is about. "Too steep." names none: a recipe leaves it open and the talk gives it,
//! as the older reader's "it" is given (`analyze/noun_phrases.rs`, `resolve_it`).

use super::super::{Act, Arg, Concept, Det, LanguageContext, Reading};

pub(super) fn fill(r: &mut Reading, cx: &LanguageContext) {
    if r.utt.act != Act::Refuse {
        return;
    }
    let Some(c) = r.utt.content.as_mut().filter(|c| c.pred == Concept::Buy && c.thing == Arg::Unknown) else { return };
    let last = cx.last.as_ref().and_then(|u| u.content.as_ref()).and_then(|c| match &c.thing {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    });
    let things: Vec<_> = cx.referents.iter().filter(|t| !t.person).collect();
    let spoken: Vec<_> = things.iter().filter(|t| Some(t.concept) == last).collect();
    let picked = match spoken.as_slice() {
        [one] => Some(**one),
        _ => things.last().copied(),
    };
    c.thing = match (picked, last) {
        (Some(t), _) => Arg::Thing { concept: t.concept, det: Det::The, referent: Some(t.id) },
        (None, Some(concept)) => Arg::Thing { concept, det: Det::The, referent: None },
        (None, None) => Arg::Third(2),
    };
}
