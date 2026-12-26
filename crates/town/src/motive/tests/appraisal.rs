use super::*;
use crate::motive::appraisal::{Interest, Update, KEEP};
use kernel::EventId;
use overmind::affect::{Channel, Social};
use sim::{Happening, ShockKind, Timed};

fn hashes(f: &Fix) -> (u64, u64, u64) {
    (f.sim.hash(), f.soc.hash(), f.life.hash())
}

fn burn(f: &mut Fix, event: EventId) {
    let b = f.sim.bodies()[f.cook.index()];
    let at = world::built::tile_of(b.x, b.y);
    let t = Timed { at: f.sim.now(), what: Happening::Incident { kind: ShockKind::Fright, at } };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.happening(&t, Some(event), &mut cx);
}

#[test]
fn appraisal_cause_trace() {
    // Includes an allocated store with the gate subsequently switched off and the inverse.
    for (enabled, store, loss) in [(true, true, true), (true, true, false), (false, false, true), (false, true, true), (true, false, true)] {
        let make = || {
            let mut f = Fix::new(&[Without::Food]);
            f.sim.end_trouble();
            if store {
                f.life.set_affect(true, &mut f.soc);
            }
            f.life.set_affect(enabled, &mut f.soc);
            if enabled && !store {
                f.soc.affect = None;
            }
            f
        };
        let (mut base, mut seen) = (make(), make());
        assert!(base.life.take_appraisals().is_none());
        seen.life.watch_appraisals(true);
        assert_eq!(hashes(&base), hashes(&seen));
        let who = seen.cook;
        let affect = |f: &Fix, p| f.soc.affect_of(p, f.sim.tension(p));
        let (before, other) = (affect(&seen, who), affect(&seen, seen.other));
        let hunger = seen.life.living().map(|l| l.hunger(who));
        let event = EventId(256);
        if loss {
            burn(&mut base, event);
            burn(&mut seen, event);
        }
        let after = affect(&seen, who);
        assert_eq!(other, affect(&seen, seen.other));
        assert_eq!(hashes(&base), hashes(&seen));
        let trace = seen.life.take_appraisals().unwrap();
        assert_eq!((trace.records.len(), trace.dropped), (usize::from(loss), 0));
        if loss {
            let c = trace.records[0];
            assert_eq!((c.who, c.target, c.by), (who, Some(who), None));
            assert_eq!((c.event, c.at, c.hunger), (Some(event), seen.sim.now(), hunger));
            assert_eq!((c.interest(), c.social), (Interest::Safety, Social::Loss));
            assert!(seen.soc.minds.held_of(who).iter().any(|e| e.claim.gist().verb == "Burn" && e.claim.doer() == Some(who)));
            match c.update {
                Update::Applied { input, before: a, after: z } => {
                    assert!(enabled && store);
                    assert_eq!((input.social, input.intensity), (Social::Loss, Unit::from_percent(40)));
                    assert_eq!((Some(a), Some(z)), (before, after));
                    assert!(z.valence < a.valence && z.percent(Channel::Sadness) > a.percent(Channel::Sadness));
                }
                Update::Disabled => assert!(!enabled),
                Update::Missing => assert!(enabled && !store),
            }
        }
        if !loss || !enabled || !store {
            assert_eq!(before, after);
        }
        assert!(seen.life.take_appraisals().unwrap().records.is_empty());
        assert_eq!(hashes(&base), hashes(&seen));
        base.run(1);
        seen.run(1);
        let next = |f: &Fix| f.life.chat().motives().trace().of(who).next().copied();
        let decision = next(&seen).expect("a real opportunity for the cook");
        assert_eq!(next(&base), Some(decision));
        assert_eq!(hashes(&base), hashes(&seen));
        println!("enabled={enabled} store={store} loss={loss} trace={trace:?} next={decision:?}");
    }
}

#[test]
fn appraisal_cause_trace_bounds_and_reset() {
    let mut f = Fix::new(&[]);
    f.sim.end_trouble();
    f.life.watch_appraisals(true);
    burn(&mut f, EventId(1));
    f.life.watch_appraisals(true);
    let mut trace = f.life.take_appraisals().unwrap();
    let mut cause = trace.records[0];
    for i in 1..=KEEP {
        cause.at = GameTime(i as u64);
        trace.push(cause);
    }
    assert_eq!((trace.records.len(), trace.dropped, trace.records[0].at), (KEEP, 1, GameTime(1)));
    burn(&mut f, EventId(2));
    f.life.watch_appraisals(false);
    assert!(f.life.take_appraisals().is_none());
    f.life.watch_appraisals(true);
    assert!(f.life.take_appraisals().unwrap().records.is_empty());
}
