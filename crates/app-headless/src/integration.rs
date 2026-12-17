//! E-14, a newcomer's integration: how far one person is trusted, known and talked with, beside
//! the usual villager. Read-only: nothing here changes the run.

use kernel::PersonId;
use know::other::TrustDomain;
use know::Minds;

/// The five domains of trust, in the order the trust table keeps them.
const DOMAINS: [TrustDomain; 5] = [TrustDomain::StockReport, TrustDomain::Promise, TrustDomain::Price, TrustDomain::Gossip, TrustDomain::Directions];

/// The person to measure: a person number, or the word `newcomer` for the first person whose trade is
/// "newcomer". `None` when the word names nobody or the number is outside the town.
pub fn choose(word: &str, people: &[world::Person]) -> Option<PersonId> {
    if word == "newcomer" {
        return people.iter().position(|p| p.trade == "newcomer").map(|i| PersonId(i as u32));
    }
    let n = word.parse::<usize>().ok()?;
    (n < people.len()).then_some(PersonId(n as u32))
}

/// Whether `holder` trusts `about`: over all five domains together, more successes than failures.
fn trusts(minds: &Minds, holder: PersonId, about: PersonId) -> bool {
    let (mut s, mut f) = (0u32, 0u32);
    for d in DOMAINS {
        let t = minds.trust(holder, about, d);
        s += u32::from(t.successes);
        f += u32::from(t.failures);
    }
    s > f
}

/// Whether `holder` holds at least one belief that is about `about` (the doer or the one done to).
fn knows(minds: &Minds, holder: PersonId, about: PersonId) -> bool {
    minds.held_of(holder).iter().any(|h| h.claim.involves(about))
}

/// The upper median of a list (the element at half its length once sorted); 0 for an empty list.
fn median(mut v: Vec<u32>) -> u32 {
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(0)
}

/// The three numbers of one person: trusted by, known by, talks that day.
fn numbers(minds: &Minds, n: usize, who: PersonId, talks: &[u32]) -> (u32, u32, u32) {
    let others = (0..n as u32).map(PersonId).filter(|&o| o != who);
    let (mut trusted, mut known) = (0, 0);
    for o in others {
        trusted += u32::from(trusts(minds, o, who));
        known += u32::from(knows(minds, o, who));
    }
    (trusted, known, talks.get(who.index()).copied().unwrap_or(0))
}

/// The line of the end of a day: the person's numbers and the medians of every other person's.
pub fn line(minds: &Minds, n: usize, who: PersonId, day: u32, talks: &[u32]) -> String {
    let (t, k, c) = numbers(minds, n, who, talks);
    let rest: Vec<(u32, u32, u32)> = (0..n as u32).map(PersonId).filter(|&o| o != who).map(|o| numbers(minds, n, o, talks)).collect();
    let (m_t, m_k, m_c) = (median(rest.iter().map(|r| r.0).collect()), median(rest.iter().map(|r| r.1).collect()), median(rest.iter().map(|r| r.2).collect()));
    format!("integration day={day} person={} trusted_by={t} known_by={k} talks={c} median_trusted_by={m_t} median_known_by={m_k} median_talks={m_c}", who.0)
}
