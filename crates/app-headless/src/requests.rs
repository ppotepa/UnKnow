//! The test of stage 6, packet D2, with no window and no player: a request
//! on the board is taken up by a townsperson, done, known and paid, and the
//! entry comes down. Every link is found in the chronicle by its causes.

use chronicle::{Event, Kind, Log};
use kernel::EventId;
use world::Params;

use crate::journal::Journal;
use crate::Town;

/// A town of seed 23, where a townsperson takes up the request for the boar and kills it in time.
/// (The hunt is dice and who reads which entry is a draw, so a change in what the town does may need another seed.)
fn run(days: u32) -> (Town, Log) {
    let mut town = Town::new(&Params { seed: 23, size: 44, people: 16, ..Params::default() }, Journal::on("test "), None);
    town.run_days(days);
    let text = town.journal.lines_from(0).join("\n");
    (town, Log::read(&text).expect("a log"))
}

/// True when `id` follows from `from` by a chain of causes.
fn descends(log: &Log, id: EventId, from: EventId) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![id];
    while let Some(e) = stack.pop() {
        if e == from {
            return true;
        }
        if e.0 < from.0 || !seen.insert(e.0) {
            continue;
        }
        stack.extend(log.causes_of(e));
    }
    false
}

fn find(log: &Log, kind: Kind, wanted: impl Fn(&str) -> bool) -> Option<&Event> {
    log.events().iter().find(|e| e.kind == kind && wanted(&e.text))
}

#[test]
fn a_townsperson_takes_up_the_request_does_it_and_is_paid() {
    let (town, log) = run(5);
    let done = find(&log, Kind::Op, |t| t.starts_with("DONE r1 by:")).expect("the request is done");
    let by = done.text.split("by:").nth(1).and_then(|r| r.split(' ').next()).unwrap().to_string();
    let offer = find(&log, Kind::Op, |t| t.starts_with(&format!("OFFER {by} "))).expect("the offer of help");
    let intent = find(&log, Kind::Intent, |t| t.starts_with(&format!("{by} offer "))).expect("the intent to offer");
    let takeup = find(&log, Kind::Op, |t| t.starts_with(&format!("TAKEUP {by} "))).expect("the taking up");
    let agree = find(&log, Kind::Op, |t| t.starts_with("AGREE ") && t.contains(&format!(" {by} r1"))).expect("the agreement");
    let kill = find(&log, Kind::Deed, |t| t.starts_with(&format!("{by} strike boar killed"))).expect("the kill");
    let entry = find(&log, Kind::Board, |t| t.contains(" requests about:wants(")).expect("the entry");
    assert!(descends(&log, offer.id, intent.id) && descends(&log, takeup.id, offer.id) && log.causes_of(takeup.id).contains(&entry.id));
    assert!(descends(&log, agree.id, takeup.id) && descends(&log, kill.id, agree.id), "{}", kill.text);
    assert!(descends(&log, done.id, kill.id) && descends(&log, done.id, agree.id), "{}", done.text);
    let request = &town.life.requests()[0];
    let pays: Vec<&Event> = log.events().iter().filter(|e| e.kind == Kind::Op && e.text.starts_with("PAY ") && log.causes_of(e.id).contains(&done.id)).collect();
    let payers = request.backers.iter().filter(|b| town.journal.name(b.0) != by).count();
    assert_eq!(pays.len(), payers, "every backer but the taker pays");
    assert!(pays.iter().all(|p| p.text.split(' ').nth(2) == Some(by.as_str())));
    let down = find(&log, Kind::Board, |t| t.ends_with("why:done")).expect("the entry comes down");
    assert!(log.causes_of(down.id).contains(&done.id) && log.causes_of(down.id).contains(&entry.id));
    assert!(town.sim.trouble().is_none());
    assert!(log.check().is_empty(), "{:?}", log.check());
}

/// A town of middle characters (so the traits' draw does not decide the scenario) on seed `SEED`.
/// The first telling loses the species. Only the subsequent
/// direct answer to a backer's question can establish the contracted deed.
/// The chain needs the hunt, the vague telling and the question to fall out in that order, so a change to what people
/// choose may move the seed (`--middle` of the lab tool builds this town).
const SEED: u64 = 877;

#[test]
fn the_hunter_is_asked_which_animal_before_anyone_pays() {
    let mut town = Town::new_middle(&Params { seed: SEED, size: 44, people: 16, ..Params::default() }, Journal::on("test "));
    town.run_days(7);
    let log = Log::read(&town.journal.lines_from(0).join("\n")).unwrap();
    let deed = find(&log, Kind::Deed, |s| s.contains(" strike boar killed")).unwrap();
    let hunter = deed.text.split(' ').next().unwrap().to_string();
    let vague = find(&log, Kind::Move, |s| s.starts_with(&format!("{hunter} ")) && s.contains(" tell plain kill(agent:") && s.contains("patient:some-beast")).unwrap();
    let backer = vague.text.split(' ').nth(1).unwrap().to_string();
    let asked = find(&log, Kind::Op, |s| s.starts_with(&format!("ASKED {backer} {hunter} got:kill(agent:{hunter} patient:boar"))).unwrap();
    let exact = find(&log, Kind::Move, |s| s.starts_with(&format!("{hunter} {backer} tell plain kill(agent:{hunter} patient:boar"))).unwrap();
    let done = find(&log, Kind::Op, |s| s.starts_with(&format!("DONE r1 by:{hunter} known:{backer}"))).unwrap();
    for (from, to) in [(deed, vague), (vague, asked), (asked, exact), (exact, done)] {
        assert!(descends(&log, to.id, from.id));
    }
    let payments: Vec<_> = log.events().iter().filter(|e| e.kind == Kind::Op && e.text.starts_with("PAY ")).collect();
    assert!(!payments.is_empty() && payments.iter().all(|e| log.causes_of(e.id).contains(&done.id)));
    assert_eq!(log.events().iter().filter(|e| e.kind == Kind::Op && e.text.starts_with("DONE r1 ")).count(), 1);
    assert!(!log.events().iter().any(|e| e.text.contains(&format!("kill(agent:{hunter} patient:someone"))));
    assert!(log.check().is_empty());
}

#[test]
fn two_runs_with_requests_give_the_same_chronicle() {
    let (a, b) = (run(2), run(2));
    assert_eq!(a.0.journal.lines_from(0), b.0.journal.lines_from(0));
    assert_eq!(a.0.hash(), b.0.hash());
}
