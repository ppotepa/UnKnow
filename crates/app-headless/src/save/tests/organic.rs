//! Organic speech and learning: a save in the middle of a line, a prediction or a sale.

use town::features::Organic;

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

#[test]
fn a_delivered_repair_survives_save_and_accepts_one_completion() {
    let mut o = opts("rules", "off", false, true);
    o.living = true;
    o.speech = true;
    o.features.organic = Organic::parse("turns,native-vocab,focus,repair,ladder,grammar,intent").unwrap();
    for seed in 1..=12 {
        let p = params(seed, Scenario::Town);
        let mut s = Session::new(&p, &o, false).unwrap();
        let start = at(0, 12, 0, 0);
        s.advance_to(start);
        let tavern = s.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
        let Some(who) = s.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else { continue };
        let name = s.town.sim.world().people[who].name.clone();
        let host = kernel::PersonId(who as u32);
        let visitor = kernel::PersonId(s.town.sim.world().people.len() as u32);
        let open = |s: &Session| s.town.life.chat().has_open_question(host, visitor);
        s.input(say(start, Some(&name), "I want"));
        s.advance_to(start + 14);
        if !open(&s) { continue; }
        let saved = Save::decode(&s.save().encode()).unwrap();
        let mut loaded = resume(&saved, false).unwrap();
        assert!(open(&loaded));
        assert_eq!(trace(&s), trace(&loaded));
        for session in [&mut s, &mut loaded] {
            session.input(say(start + 15, Some(&name), "Bread."));
            session.advance_to(start + 29);
            assert!(!open(session));
        }
        assert_eq!(trace(&s), trace(&loaded));
        return;
    }
    panic!("no resident delivered a repair in the fixture");
}

// ---- Organic speech and learning: a save in the middle of a line, a prediction, a sale ----

fn organic_net() -> Options {
    let mut o = opts("net", "bandit", false, false);
    o.speech = true;
    o.living = true;
    o
}

/// What a run leaves that a replay must reproduce: hash, printed events, the speech log
/// (emissions and what was heard), and every resolution and open prediction of every resident.
fn trace(s: &Session) -> (u64, Vec<String>, Vec<String>, Vec<String>) {
    let chat = s.town.life.chat();
    let mut speech: Vec<String> = chat.emissions().iter().map(|e| format!("{e:?}")).collect();
    speech.extend(chat.heard_log().iter().map(|h| format!("{h:?}")));
    let mut learning = Vec::new();
    if let Some(m) = s.town.life.minds() {
        for i in 0..s.town.sim.world().people.len() as u32 {
            if let Some(p) = m.predictor(kernel::PersonId(i)) {
                learning.extend(p.log().iter().map(|r| format!("{i} {r:?}")));
                learning.extend(p.open_predictions().iter().map(|r| format!("{i} open {r:?}")));
            }
        }
    }
    (s.town.hash(), s.events(), speech, learning)
}

fn resolved_total(s: &Session) -> usize {
    let Some(m) = s.town.life.minds() else { return 0 };
    (0..s.town.sim.world().people.len() as u32).filter_map(|i| m.predictor(kernel::PersonId(i))).map(|p| p.log().len()).sum()
}

/// The first whole minute from `from` (up to `until`) at which `hit` holds of a fresh run.
fn find_minute(mk: &dyn Fn() -> Session, from: u64, until: u64, hit: &dyn Fn(&Session) -> bool) -> Option<u64> {
    let mut s = mk();
    let mut t = from.max(s.now());
    s.advance_to(t);
    while t <= until {
        if hit(&s) {
            return Some(t);
        }
        t += 60;
        s.advance_to(t);
    }
    None
}

/// Straight run to `end`, and a run saved at `when`, written, read, resumed and run to `end`;
/// the traces must be equal. Returns the straight trace and the resumed one's learning count
/// after the save. The two runs are independent and are made at once (decision 309).
fn organic_resume_equals_straight(mk: &(dyn Fn() -> Session + Sync), when: u64, end: u64) -> (Session, usize) {
    std::thread::scope(|scope| {
        let cut = scope.spawn(|| {
            let mut b = mk();
            b.advance_to(when);
            let before = resolved_total(&b);
            let text = b.save().encode();
            let save = Save::decode(&text).unwrap();
            assert_eq!(save.encode(), text, "the save reads back to itself");
            let mut r = resume(&save, false).unwrap();
            assert_eq!(trace(&r), trace(&b), "the replay reaches the saved moment");
            r.advance_to(end);
            (trace(&r), resolved_total(&r) - before)
        });
        let mut a = mk();
        a.advance_to(end);
        let (tr, after) = cut.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        let ta = trace(&a);
        assert_eq!(tr.0, ta.0, "final hash");
        assert_eq!(tr.1, ta.1, "ordered printed events");
        assert_eq!(tr.2, ta.2, "speech log");
        assert_eq!(tr.3, ta.3, "resolutions and updates");
        (a, after)
    })
}

#[test]
fn t36_save_with_open_prediction_resumes_once() {
    let o = organic_net();
    // A prediction opens when a resident's line is taken up; the flour fixture has the sale,
    // so it is searched first, then the generated towns.
    let open = |s: &Session| s.town.life.minds().is_some_and(|m| (0..s.town.sim.world().people.len() as u32).any(|i| !m.open_predictions(kernel::PersonId(i)).is_empty()));
    let mut worlds: Vec<(Params, Option<&str>)> = [201u64, 202, 203].iter().flat_map(|&s| ["flour", "flour-far"].map(|f| (params(s, Scenario::Town), Some(f)))).collect();
    worlds.extend((1..=6u64).map(|s| (params(s, Scenario::Town), None)));
    for (p, fixture) in worlds {
        let mk = || match fixture {
            Some(f) => Session::new_fixture(&p, &o, f, false).unwrap(),
            None => Session::new(&p, &o, false).unwrap(),
        };
        let from = mk().now();
        let Some(when) = find_minute(&mk, from, from + 2 * GameTime::DAY, &open) else { continue };
        let (a, after) = organic_resume_equals_straight(&mk, when, from + 3 * GameTime::DAY);
        assert!(resolved_total(&a) >= after);
        // The resolutions after the save are the straight run's own: exactly once each.
        let log = trace(&a).3;
        let mut u = log.clone();
        u.sort();
        u.dedup();
        assert_eq!(log.len(), u.len(), "no resolution twice");
        eprintln!("open prediction at {when} ({fixture:?} seed {}): {after} resolved after the save, {} in all", p.seed, resolved_total(&a));
        return;
    }
    panic!("no seed and minute found with a prediction open");
}

#[test]
fn t36_save_mid_sale() {
    let mut o = organic_net();
    o.features.organic.turns = true;
    let p = params(201, Scenario::Town);
    let mk = || Session::new_fixture(&p, &o, "flour", false).unwrap();
    // The fixture is at noon of the second day. Save at every few minutes of the first hour
    // (before, during and after the sale), and at the first moment a line is pending.
    let start = mk().now();
    let end = start + 4 * 3600;
    let pending = |s: &Session| !s.town.life.chat().motives().scheduler().active().is_empty();
    let mut whens: Vec<u64> = find_minute(&mk, start, end, &pending).into_iter().collect();
    assert!(!whens.is_empty(), "a line is pending at some minute of the sale");
    whens.extend([start + 5 * 60, start + 15 * 60, start + 45 * 60]);
    // Each moment is two runs at once, so three moments at a time keep to six runs.
    for group in whens.chunks(3) {
        golden::par(group.to_vec(), |when| {
            organic_resume_equals_straight(&mk, when, end);
        });
    }
    // The fixture is part of the save, and a save of it names it.
    let mut s = mk();
    s.advance_to(start + 600);
    let text = s.save().encode();
    assert!(text.contains("\nfixture=flour\n"));
    assert_eq!(Save::decode(&text).unwrap().fixture.as_deref(), Some("flour"));
    // A generated town is not the fixture: the resumed run does not accept the other world.
    let edited = text.replace("fixture=flour\n", "");
    assert!(Save::decode(&edited).is_err(), "removing the line breaks the checksum");
}

/// A save taken after a sale, read and resumed, holds the same receipts and the same count of sales as the run that
/// was never interrupted: the sale was applied once, and replaying its line does not apply it again. The receipts
/// grow by one record per deed; each costs 17 bytes of the hash (`Chat::hash_into`).
#[test]
fn t36_save_after_a_sale_resumes_with_the_sale_applied_once() {
    let mut o = organic_net();
    o.features.organic.turns = true;
    let p = params(201, Scenario::Town);
    let mk = || Session::new_fixture(&p, &o, "flour", false).unwrap();
    let start = mk().now();
    let end = start + 4 * 3600;
    let sold = |s: &Session| s.town.life.chat().counters().sales > 0;
    let Some(when) = find_minute(&mk, start, end, &sold) else { panic!("the flour fixture makes no sale in four hours") };
    let sales_at = |s: &Session| (s.town.life.chat().counters().sales, s.town.life.chat().receipt_count());
    let mut a = mk();
    a.advance_to(end);
    let mut b = mk();
    b.advance_to(when);
    let at_save = sales_at(&b);
    let text = b.save().encode();
    let mut r = resume(&Save::decode(&text).unwrap(), false).unwrap();
    assert_eq!(sales_at(&r), at_save, "the replay reaches the saved moment with the same sale and receipts");
    r.advance_to(end);
    assert_eq!(sales_at(&r), sales_at(&a), "the resumed run ends with the straight run's sales and receipts");
    assert_eq!(r.town.hash(), a.town.hash());
    let (sales, receipts) = sales_at(&a);
    eprintln!("receipts: {receipts} records for {sales} sale(s); {} bytes of hash; DeedTrace is {} bytes in memory",
        17 * receipts, std::mem::size_of::<town::speech::DeedTrace>());
    assert!(receipts >= sales as usize, "every sale has its receipt");
}

mod slow {
    use super::*;

    #[test]
    fn t36_save_with_pending_reply_resumes_once() {
        let o = organic_net();
        for seed in 1..=6u64 {
            let p = params(seed, Scenario::Town);
            let mk = || Session::new(&p, &o, false).unwrap();
            let pending = |s: &Session| !s.town.life.chat().motives().scheduler().active().is_empty();
            let Some(when) = find_minute(&mk, at(0, 6, 0, 0), at(2, 6, 0, 0), &pending) else { continue };
            let (a, _) = organic_resume_equals_straight(&mk, when, at(3, 6, 0, 0));
            assert!(!a.town.life.chat().emissions().is_empty(), "the run speaks");
            // Nothing doubled: no speech id is emitted twice.
            let ids: Vec<u64> = a.town.life.chat().emissions().iter().map(|e| e.id.0).collect();
            let mut u = ids.clone();
            u.dedup();
            assert_eq!(ids, u);
            return;
        }
        panic!("no seed and minute found with a line pending");
    }
}
