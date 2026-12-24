//! "Is there any trouble?", "Is there a boar?": only a threat the listener holds answers; other news never does.
use super::*;

fn boar(w: &Who) -> bool {
    matches!(w, Who::Beast(b) if *b == world::beast::BOAR)
}

pub(super) fn alarm(a: &Ask, what: Concept) -> SpeechPlan {
    let fits = |h: &know::Held| if what == Concept::Boar {
        let g = h.claim.gist();
        boar(&g.agent) || boar(&g.patient)
    } else {
        crate::weigh::threat_claim(&h.claim) > 0
    };
    let mut held: Vec<&know::Held> = a.g.soc.minds.held_of(a.me).iter()
        .filter(|h| u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && fits(h))
        .collect();
    held.sort_by(|x, y| {
        let key = |h: &know::Held| (day_of(h.claim.gist().time), h.confidence.0, h.evidence);
        key(y).cmp(&key(x)).then_with(|| y.claim.cmp(&x.claim))
    });
    held.into_iter()
        .find_map(|h| made(a, h, event).map(|k| told_line(a, h, k)))
        .or_else(|| work_request(a).filter(|r| boar(&r.want.gist().patient)).map(|r| work_line(a, r)))
        .unwrap_or_else(|| crate::answers::nonanswer::not_known(None, a.reg))
}
