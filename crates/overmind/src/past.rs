//! A small generated past, from the seed: who likes or distrusts whom, and a
//! few old deeds that some people know of. Enough that two people asked about
//! a third give two different answers.

use kernel::{chance, draw_below, stream, GameTime, PersonId, PlaceId, Unit};
use know::Minds;
use world::{Belief, Deed, DeedKind, Evidence, Pos};

/// Where a person lives and works: what makes people kin or workmates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Roots {
    pub home: PlaceId,
    pub work: PlaceId,
}

/// Separates the past's draws from every other use of the talk stream.
const PAST: u64 = 0x5041_5354;

/// The kinds of old deed, harmful and kind alike.
const KINDS: [DeedKind; 6] = [DeedKind::Beating, DeedKind::Theft, DeedKind::Rescue, DeedKind::Gift, DeedKind::BrokenPromise, DeedKind::Insult];

fn roll(seed: u64, a: u64, b: u64, what: u64, n: u32) -> i32 {
    draw_below(seed, stream::TALK, a, PAST + b, what, n) as i32
}

fn close(r: &[Roots], a: usize, b: usize) -> bool {
    r[a].home == r[b].home || r[a].work == r[b].work
}

/// Writes the past into `minds` for people `0..roots.len()` and returns the deeds as they happened.
pub fn past(roots: &[Roots], minds: &mut Minds, seed: u64, now: GameTime) -> Vec<Deed> {
    let n = roots.len();
    feelings(roots, minds, seed);
    if n < 3 {
        return Vec::new();
    }
    let count = 2 + n / 4;
    let mut deeds = Vec::with_capacity(count);
    for k in 0..count as u64 {
        let who = roll(seed, k, 1, 0, n as u32) as usize;
        let to = (who + 1 + roll(seed, k, 2, 0, n as u32 - 1) as usize) % n;
        let what = KINDS[roll(seed, k, 3, 0, KINDS.len() as u32) as usize];
        let place = roots[who].work;
        // Between one and forty-five days before today, as far as the calendar reaches back.
        let day = (now.day() as u32).saturating_sub(1 + roll(seed, k, 13, 0, 45) as u32);
        let deed = Deed { who: PersonId(who as u32), what, to: Some(PersonId(to as u32)), place, at: Pos::default(), day };
        spread(&deed, roots, minds, seed, k, now);
        deeds.push(deed);
    }
    deeds
}

/// Kin and workmates know each other and mostly hold a feeling; a few others do too.
fn feelings(roots: &[Roots], minds: &mut Minds, seed: u64) {
    let n = roots.len();
    for a in 0..n {
        for b in a + 1..n {
            let near = close(roots, a, b);
            let p = if near { 75 } else { 12 };
            if !chance(seed, stream::TALK, a as u64, PAST + b as u64, 4, Unit::from_percent(p)) {
                continue;
            }
            // A shared base, so that the two sides mostly agree, and a little each.
            let base = roll(seed, a as u64, b as u64, 5, 100) - if near { 30 } else { 50 };
            let known = if near { 50 } else { 15 } + roll(seed, a as u64, b as u64, 6, 30);
            for (i, (x, y)) in [(a, b), (b, a)].into_iter().enumerate() {
                let liking = base + roll(seed, x as u64, y as u64, 7 + i as u64, 31) - 15;
                let trust = base + roll(seed, x as u64, y as u64, 9 + i as u64, 41) - 20;
                minds.adjust(PersonId(x as u32), PersonId(y as u32), known as i16, liking as i16, trust as i16);
            }
        }
    }
}

/// The doer and the one done to know the deed; one or two others saw it; each
/// who knows tells one of their own; the one done to now feels it.
fn spread(deed: &Deed, roots: &[Roots], minds: &mut Minds, seed: u64, k: u64, now: GameTime) {
    let n = roots.len() as u32;
    let claim = deed.claim();
    let then = GameTime(deed.day as u64 * GameTime::DAY + 12 * GameTime::HOUR).min(now);
    let own = Belief { claim, confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: then };
    let (who, to) = (deed.who, deed.to.unwrap_or(deed.who));
    minds.learn(who, own);
    minds.learn(to, own);
    let mut knowers = vec![to];
    for w in 0..1 + roll(seed, k, 10, 0, 2) as u64 {
        let p = PersonId(roll(seed, k, 11, w, n) as u32);
        if p != who && p != to && minds.holds(p, &claim).is_none() {
            minds.learn(p, Belief { evidence: Evidence::Witnessed, confidence: Unit::from_percent(95), ..own });
            knowers.push(p);
        }
    }
    for (i, &p) in knowers.iter().enumerate() {
        let friends: Vec<usize> = (0..roots.len()).filter(|&q| q != p.index() && close(roots, p.index(), q)).collect();
        if let Some(&q) = friends.get(roll(seed, k, 12, i as u64, friends.len().max(1) as u32) as usize) {
            minds.tell(p, PersonId(q as u32), claim, now);
        }
    }
    let (liking, trust) = if deed.what.wrong() { (-20, -25) } else { (20, 20) };
    minds.adjust(to, who, 10, liking, trust);
}
