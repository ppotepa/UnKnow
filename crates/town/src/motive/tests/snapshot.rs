//! One snapshot feeding the readers, rule arms, reviews and given-up tellings.

use super::*;

#[test]
fn one_snapshot_feeds_policy_will_and_motives() {
    use overmind::{Moment, Society as _S};
    let _ = std::marker::PhantomData::<_S>;
    let mut f = two_listeners(Some(cfg(Mode::Net, Mask::none())));
    // Run until a motive look has read the cook's snapshot, then use that very instant.
    let mut found = None;
    for _ in 0..90 {
        f.run(1);
        let now = f.sim.now();
        if readers_at(&f, f.cook, now).iter().any(|r| r.0 == Reader::Motive) {
            found = Some(now);
            break;
        }
    }
    let now = found.expect("a motive look reads the cook's snapshot");
    let (cook, other) = (f.cook, f.other);
    // Will: a frame about the cook is weighed at this instant.
    let place = f.life.place_of(cook, &f.sim);
    let deed = world::social::deed("Attack", other, world::Who::Person(cook), world::Stuff::None, place.unwrap_or(f.inn), now.day() as u32);
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.weigh(cook, &know::claim::Claim::from_gist(&deed), &mut cx);
    }
    // Policy: one exchange with the cook as the listener.
    let mut policy = {
        let cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.policy_for(&[cook, other], &cx)
    };
    let n = f.sim.world().people.len();
    let mut tension: Vec<world::Tension> = (0..n as u32).map(|i| f.sim.tension(PersonId(i))).collect();
    tension.push(world::Tension::ZERO);
    let mut talk = talk::Talk::new();
    let mut m = Moment { now, seed: 7, mood: f.sim.mood(), place: f.inn, tension: &mut tension, near: &[], deal: None };
    let ex = f.soc.exchange(&mut policy, &mut talk, talk::Move { actor: other, target: cook, act: talk::Act::Greet, tone: talk::Tone::Plain, topic: None }, &mut m);
    assert!(ex.is_some(), "the exchange was admitted");
    assert!(policy.read > 0, "the policy found its snapshot");
    assert_eq!(policy.tension_differs, 0, "the situation's tension is the snapshot's");
    let seen = readers_at(&f, cook, now);
    for r in [Reader::Motive, Reader::Will, Reader::Policy] {
        assert!(seen.iter().any(|s| s.0 == r), "{r:?} read the snapshot");
    }
    assert!(seen.iter().all(|s| s.1 == seen[0].1), "all three read the same picture: {seen:?}");
}

#[test]
fn rules_arm_unchanged() {
    let run = |minds: Option<Config>| {
        let mut f = two_listeners(minds);
        f.run(60);
        let will_reads = f.life.snaps.reads.iter().filter(|r| r.0 == Reader::Will).count();
        (f.life.chat().emissions().to_vec(), will_reads)
    };
    let (none, w0) = run(None);
    let (rules, w1) = run(Some(Config::rules()));
    assert!(!none.is_empty());
    assert_eq!(none, rules);
    assert_eq!((w0, w1), (0, 0), "the rule arm reads the world, not the shared picture");
}

#[test]
fn review_reports_state_conflicts() {
    let mut f = Fix::new(&[]);
    let now = f.sim.now();
    let early = GameTime(now.0.saturating_sub(GameTime::HOUR));
    let key = place_key(Stuff::Flour, f.inn);
    let (a, b, c) = (f.cook, f.other, PersonId(if f.other.0 == 2 { 3 } else { 2 }));
    f.soc.minds.observe_state(a, key, 10, early, early, Stability::Mutable);
    f.soc.minds.observe_state(b, key, 7, now, now, Stability::Mutable);
    f.soc.minds.tell_state(a, c, key, true, now);
    f.soc.minds.tell_state(b, c, key, true, now);
    let before = f.life.hash();
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.review(&mut cx);
    assert_eq!(f.life.snaps.conflicts().iter().filter(|x| x.who == c && x.key == key).count(), 1);
    assert_eq!(f.life.hash(), before, "the review only records");
}

#[test]
fn organic_tell_is_given_up_not_done() {
    use crate::intent::Intent as I;
    let mut f = Fix::new(&[]);
    let (who, to) = (f.cook, f.other);
    let now = f.sim.now();
    let claim = world::social::deed("Attack", to, world::Who::Person(who), world::Stuff::None, f.inn, now.day() as u32);
    f.life.plans[who.index()].push(crate::Plan { intent: I::Tell { to, claim: know::claim::Claim::from_gist(&claim) }, mark: 0, until: now.plus(GameTime::DAY), told: Vec::new(), sought: None });
    for _ in 0..(6 * 60) {
        f.run(1);
        if f.life.plans[who.index()].is_empty() { break; }
    }
    assert!(f.life.plans[who.index()].is_empty(), "the telling ended");
    assert!(f.soc.minds.holds(to, &claim).is_none(), "nothing was transferred");
}
