//! A small generated past, from the seed: who likes or distrusts whom, and a
//! few old deeds that some people know of. Enough that two people asked about
//! a third give two different answers.

use lingua::mcl::frame_conv::to_frame;
use lingua::mcl::Message;
use kernel::{chance, draw_below, stream, GameTime, PersonId, PlaceId, Unit};
use crate::said::{claim_from, claim_of};
use know::{Held, Minds};
use world::items::Item;
use world::social::{deed_message, owes_message};
use world::{About, Deed, Evidence, Pos, Ref, Temperament, Thing, Verb};

/// Where a person lives and works: what makes people kin or workmates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Roots {
    pub home: PlaceId,
    pub work: PlaceId,
}

/// Separates the past's draws from every other use of the talk stream.
const PAST: u64 = 0x5041_5354;

/// The kinds of old deed, harmful and kind alike.
const KINDS: [Verb; 6] = [Verb::Attack, Verb::Steal, Verb::Rescue, Verb::Give, Verb::BreakPromise, Verb::Insult];

/// What a gift between neighbours is.
const GIFTS: [Item; 4] = [Item::Bread, Item::Meat, Item::Draught, Item::Hide];

/// The thing a deed of this verb takes, drawn from the seed with `a`, `b` and
/// `what`: coins for a theft, an item for a gift, nothing for the rest.
fn thing_for(verb: Verb, seed: u64, a: u64, b: u64, what: u64) -> Thing {
    match verb {
        Verb::Steal => Thing::Coins(2 + roll(seed, a, b, what, 9) as u16),
        Verb::Give => Thing::Item(GIFTS[roll(seed, a, b, what, GIFTS.len() as u32) as usize] as u8),
        _ => Thing::None,
    }
}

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
        let thing = thing_for(what, seed, k, 14, 0);
        // The deed's truth is still a frame (4L1h holds a message there); it is read from the message, which a test of `world` pins equal to the old builder for these deeds.
        let frame = to_frame(&deed_message(what, PersonId(who as u32), Ref::Person(PersonId(to as u32)), thing, place, day)).expect("a deed of the past reads back as a frame");
        let deed = Deed { frame, at: Pos::default() };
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
    let claim = claim_of(&deed.claim());
    let then = GameTime(deed.day() as u64 * GameTime::DAY + 12 * GameTime::HOUR).min(now);
    let own = Held { claim: claim.clone(), confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: then, worn: 0 };
    let who = claim.view().doer().unwrap_or(PersonId(0));
    let to = claim.view().done_to().unwrap_or(who);
    minds.learn_held(who, own.clone());
    minds.learn_held(to, own.clone());
    let mut knowers = vec![to];
    for w in 0..1 + roll(seed, k, 10, 0, 2) as u64 {
        let p = PersonId(roll(seed, k, 11, w, n) as u32);
        if p != who && p != to && minds.held(p, &claim).is_none() {
            minds.learn_held(p, Held { evidence: Evidence::Witnessed, confidence: Unit::from_percent(95), ..own.clone() });
            knowers.push(p);
        }
    }
    for (i, &p) in knowers.iter().enumerate() {
        let friends: Vec<usize> = (0..roots.len()).filter(|&q| q != p.index() && close(roots, p.index(), q)).collect();
        if let Some(&q) = friends.get(roll(seed, k, 12, i as u64, friends.len().max(1) as u32) as usize) {
            minds.tell_held(p, PersonId(q as u32), &claim, now);
        }
    }
    let (liking, trust) = if claim.view().wrong() { (-20, -25) } else { (20, 20) };
    minds.adjust(to, who, 10, liking, trust);
}

/// Trades whose people meet many others, and trades the town depends on.
fn meets(t: &str) -> bool {
    matches!(t, "keeper" | "host" | "stallkeeper" | "warden")
}

fn needed(t: &str) -> bool {
    matches!(t, "farmer" | "smith" | "carpenter")
}

/// A deed both sides know, as it was done on a day not long gone.
fn learn_deed(minds: &mut Minds, claim: &Message, a: usize, b: usize, now: GameTime) {
    let own = Held { claim: claim_from(claim), confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
    minds.learn_held(PersonId(a as u32), own.clone());
    minds.learn_held(PersonId(b as u32), own);
}

/// The wider past: kin and households, years in the town, debts and favours, help
/// and harm between neighbours and workmates. Drawn from the seed and shaped by
/// temperament and by what a trade brings (the keeper meets many, the smith is
/// depended on). It writes relations and the frames both sides hold.
pub(crate) fn web(roots: &[Roots], trades: &[&str], temps: &[Temperament], minds: &mut Minds, seed: u64, now: GameTime) {
    let n = roots.len();
    let pc = |u: Unit| u.0 as i32 * 100 / 65535;
    let years = |i: usize| 1 + roll(seed, i as u64, 0, 20, 30);
    for a in 0..n {
        for b in a + 1..n {
            let (ra, rb) = (roots[a], roots[b]);
            let house = ra.home == rb.home;
            let kin = !house && roll(seed, a as u64, b as u64, 21, 100) < 6;
            let mates = ra.work == rb.work;
            let near = !house && ra.home.0.abs_diff(rb.home.0) <= 2;
            let tie = if house { 30 } else if kin { 20 } else if mates { 10 } else if near { 5 } else { 0 };
            let odds = 8 + if house { 100 } else { 0 } + if kin { 70 } else { 0 } + if mates { 60 } else { 0 } + if near { 30 } else { 0 } + 20 * (meets(trades[a]) as i32 + meets(trades[b]) as i32);
            if roll(seed, a as u64, b as u64, 22, 100) >= odds {
                continue;
            }
            let met = 8 + years(a).min(years(b)) * 2 + if house { 30 } else { 0 };
            for (i, (x, y)) in [(a, b), (b, a)].into_iter().enumerate() {
                let (tx, ty) = (temps[x], temps[y]);
                let trust = tie + roll(seed, x as u64, y as u64, 23 + i as u64, 46) - 15 + (pc(tx.warmth) - 50) / 5 - (pc(tx.neuroticism) - 50) / 5 + years(y) / 5 + pc(ty.warmth) / 25;
                minds.adjust(PersonId(x as u32), PersonId(y as u32), met as i16, (trust / 2 + roll(seed, x as u64, y as u64, 25 + i as u64, 21) - 10) as i16, trust as i16);
            }
            let flip = roll(seed, a as u64, b as u64, 27, 2) == 1;
            let pair = |f: bool| if f { (b, a) } else { (a, b) };
            // A debt: the one the town depends on is likelier to be owed.
            let prefer = if needed(trades[a]) != needed(trades[b]) { needed(trades[b]) } else { flip };
            if roll(seed, a as u64, b as u64, 28, 100) < 10 + 15 * (needed(trades[a]) || needed(trades[b])) as i32 {
                let (debtor, creditor) = pair(prefer);
                learn_deed(minds, &owes_message(PersonId(debtor as u32), PersonId(creditor as u32), 3 + roll(seed, a as u64, b as u64, 36, 12) as u16), debtor, creditor, now);
                minds.adjust(PersonId(debtor as u32), PersonId(creditor as u32), 0, 0, 8);
                minds.adjust(PersonId(creditor as u32), PersonId(debtor as u32), 0, 0, -4);
            }
            let day = (now.day() as u32).saturating_sub(1 + roll(seed, a as u64, b as u64, 29, 60) as u32);
            // A favour, likelier from a warm person; harm, likelier from a cold or edgy one, and only between neighbours and workmates.
            let (helper, helped) = pair(flip);
            if roll(seed, a as u64, b as u64, 30, 100) < pc(temps[helper].warmth) / 4 {
                let what = if roll(seed, a as u64, b as u64, 31, 4) == 0 { Verb::Rescue } else { Verb::Give };
                let thing = thing_for(what, seed, a as u64, b as u64, 34);
                let claim = deed_message(what, PersonId(helper as u32), Ref::Person(PersonId(helped as u32)), thing, roots[helper].work, day);
                learn_deed(minds, &claim, helper, helped, now);
                minds.adjust(PersonId(helped as u32), PersonId(helper as u32), 0, 12, 15);
            }
            let (doer, hurt) = pair(!flip);
            let edge = (100 - pc(temps[doer].warmth) + pc(temps[doer].neuroticism)) / 20;
            if (mates || near) && roll(seed, a as u64, b as u64, 32, 100) < edge {
                let what = [Verb::Attack, Verb::Steal, Verb::Insult][roll(seed, a as u64, b as u64, 33, 3) as usize];
                let thing = thing_for(what, seed, a as u64, b as u64, 35);
                let claim = deed_message(what, PersonId(doer as u32), Ref::Person(PersonId(hurt as u32)), thing, roots[doer].work, day);
                learn_deed(minds, &claim, doer, hurt, now);
                minds.adjust(PersonId(hurt as u32), PersonId(doer as u32), 0, -20, -30);
                minds.adjust(PersonId(doer as u32), PersonId(hurt as u32), 0, 0, -5);
            }
        }
    }
}


