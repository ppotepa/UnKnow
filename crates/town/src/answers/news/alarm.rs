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

/// "Where is the boar?": the place of the newest deed held of it, while its trouble is on; with it the key of that claim.
pub(crate) fn whereabouts(a: &Ask) -> Option<(SpeechPlan, u64)> {
    a.g.sim.trouble()?;
    let mut held: Vec<&know::Held> = a.g.soc.minds.held_of(a.me).iter()
        .filter(|h| { let g = h.claim.gist(); u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && (boar(&g.agent) || boar(&g.patient)) && place_of(a, g.place).is_some() })
        .collect();
    held.sort_by(|x, y| {
        let key = |h: &know::Held| (day_of(h.claim.gist().time), h.confidence.0, h.evidence);
        key(y).cmp(&key(x)).then_with(|| y.claim.cmp(&x.claim))
    });
    let h = held.first()?;
    let k = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Boar)).place(place_of(a, h.claim.gist().place)?);
    let mut key = kernel::Hash64::new();
    h.claim.hash_into(&mut key);
    Some((told_line(a, h, k), key.finish()))
}
