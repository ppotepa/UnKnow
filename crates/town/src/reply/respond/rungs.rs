//! The ladder of a question with no ready answer (docs/overmind.md, 19, C2 and C3): what the one asked holds nearest to it, said
//! with what it leaves open, and only then a referral or "I don't know" with the question said back (`answers/fallback.rs`).

use super::*;
use crate::reply::covering::{cover, Cover};

/// A question with no ready answer climbs the ladder when it is on; off, it is `old`.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn ladder_or(me: PersonId, asker: PersonId, now: GameTime, reg: Register, g: &Ground, tr: &Trade, utt: &Utterance, c: Option<&Content>, old: SpeechPlan) -> SpeechPlan {
    if !tr.ladder {
        return old;
    }
    let lad = answers::fallback::Lad { me, asker, now, reg, g, again: tr.again };
    // Where nothing can be said beside the answer (a reply put right after it was made) a part of the question left out cannot be
    // owned up to, so such an answer is not given.
    if let Some(near) = nearest(&answers::query::Query { me, asker, now, g, tr }, utt, reg).filter(|near| tr.beside.is_some() || !near.partial) {
        let mut plans = near.plans;
        if !near.answers {
            plans.insert(0, (answers::fallback::not_known_asked(&lad, utt.act, c), crate::basis::Basis::Inferred("nothing-held")));
        }
        let (main, basis) = plans.remove(0);
        resting_on(tr, basis);
        mark(tr.trace, if near.answers { "nearest" } else { "nearest/not-known" });
        if let (Some(out), false) = (tr.beside, plans.is_empty()) {
            out.borrow_mut().get_or_insert_with(Default::default).more = plans;
        }
        return main;
    }
    // What is the listener's own (a favourite food) nobody else is asked about.
    if c.is_some_and(|c| c.owner == Arg::Addressee) {
        resting_on(tr, crate::basis::Basis::Formula);
        return answers::fallback::dont_know(&lad);
    }
    // Packet O6: a yes-or-no question about an event is "I don't know.", not a referral to a trade.
    match tr.intent.then(|| answers::fallback::unknown_event(&lad, utt.act, c)).flatten() {
        Some(p) => { resting_on(tr, crate::basis::Basis::Formula); p }
        None => match tr.canon.then(|| c.and_then(|c| answers::fallback::far_referral(&lad, c))).flatten() {
            Some(p) => { resting_on(tr, crate::basis::Basis::Inferred("referral")); p }
            None => { resting_on(tr, crate::basis::Basis::Formula); answers::fallback::ladder(&lad, utt.act, c) }
        },
    }
}

/// What the query holds nearest to a visitor's question; an answer among it has to cover the question.
fn nearest(q: &answers::query::Query, utt: &Utterance, reg: Register) -> Option<answers::query::Near> {
    if !(q.tr.basis && q.tr.intent && q.asker.index() >= q.g.sim.bodies().len()) || !matches!(utt.act, Act::AskIf | Act::AskWh(_)) {
        return None;
    }
    let tongue = crate::speech::default_tongue();
    let asked = tongue.heard(&Reading { utt: utt.clone(), confidence: 100, certainty: Certainty::Sure }).0;
    let fits = |plan: &SpeechPlan| !matches!(cover(&asked, &tongue.said(plan).0), Cover::OffEvent | Cover::DropsRole(_));
    answers::query::near(q, &asked, direct(reg), &fits)
}
