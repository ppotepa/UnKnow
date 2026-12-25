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
    let mut held: Vec<&know::Held> = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && fits(h))
        .collect();
    held.sort_by(|x, y| {
        let key = |h: &know::Held| (day_of(h.claim.gist().time), h.confidence.0, h.evidence);
        key(y).cmp(&key(x)).then_with(|| y.claim.cmp(&x.claim))
    });
    // The notice is public: it outranks an older trouble, and is all that one who saw and heard nothing has.
    let today = a.now.day() as u32 + 1;
    match held.into_iter().find_map(|h| made(a, h, event).map(|k| (day_of(h.claim.gist().time), told_line(a, h, k)))) {
        Some((day, line)) if day == today || what == Concept::Boar => line,
        older => posted_boar(a).or(older.map(|(_, line)| line)).unwrap_or_else(|| crate::answers::nonanswer::not_known(None, a.reg)),
    }
}

/// The newest belief that has the beast in it, among those `old` lets through.
pub(crate) fn beast_belief<'a>(a: &Ask<'a>, old: &dyn Fn(&know::Held) -> bool) -> Option<&'a know::Held> {
    crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| { let g = h.claim.gist(); u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && (boar(&g.agent) || boar(&g.patient)) && old(h) })
        .max_by_key(|h| (day_of(h.claim.gist().time), h.confidence.0, h.evidence))
}

/// "Bedre Brantham killed the boar.": its death as held, when no such trouble is on.
pub(crate) fn beast_killed(a: &Ask) -> Option<SpeechPlan> {
    if a.g.sim.trouble().is_some() {
        return None;
    }
    let dead = |h: &know::Held| { let g = h.claim.gist(); g.verb == "Kill" && boar(&g.patient) };
    beast_belief(a, &dead).and_then(|h| belief_line(a, h))
}

/// The open notice against the beast, as its work line.
pub(crate) fn posted_boar(a: &Ask) -> Option<SpeechPlan> {
    a.g.requests.iter().find(|r| r.open() && !r.beast_gone(a.g.sim) && boar(&r.want.gist().patient)).map(|r| work_line(a, r))
}

/// "Where is the boar?": the place of the newest deed held of it, while its trouble is on; with it the key of that claim.
pub(crate) fn whereabouts(a: &Ask) -> Option<(SpeechPlan, u64)> {
    a.g.sim.trouble()?;
    let mut held: Vec<&know::Held> = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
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
