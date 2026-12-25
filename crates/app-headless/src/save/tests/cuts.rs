//! Resume cuts (card B02B, the integration part): a save taken before a clarification, after the slot it asked for is bound,
//! and before and after a settlement resumes to the uninterrupted play. What must match the straight run: the printed events
//! (the next messages and who heard each), the speech and hearing logs (the recipients), the said rows decoded strictly
//! (parts and what the wording left out), the balances of everyone, the counts of what was done (lines, replies, sales,
//! receipts, lines per act) and the digests of the world and of the ledger.
//!
//! Nothing here writes a file: the save is encoded, decoded and resumed in memory.

use town::features::Organic;
use town::said_record::SaidRecord;

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

/// What a play leaves that a resume must reproduce, read from the session at one moment.
#[derive(Debug, PartialEq)]
struct Play {
    events: Vec<String>,
    spoken: Vec<String>,
    heard: Vec<String>,
    counters: town::speech::Counters,
    receipts: usize,
    /// The coins of every resident and of the visitor (the last).
    coins: Vec<u32>,
    state: u64,
    ledger: u64,
}

fn play(s: &Session) -> Play {
    let chat = s.town.life.chat();
    let people = s.town.sim.world().people.len() as u32;
    let coins = s.town.life.living().map_or_else(Vec::new, |l| (0..=people).map(|i| l.ledger.coins(town::ledger::Account::Person(kernel::PersonId(i)))).collect());
    let save = s.save();
    Play {
        events: s.events(),
        spoken: chat.emissions().iter().map(|e| format!("{e:?}")).collect(),
        heard: chat.heard_log().iter().map(|h| format!("{h:?}")).collect(),
        counters: chat.counters(),
        receipts: chat.receipt_count(),
        coins,
        state: save.state,
        ledger: save.ledger,
    }
}

/// The said rows after `when`, each decoded strictly (a row that does not decode is a failure, not a skip).
fn said_after(rows: Vec<String>, when: u64) -> Vec<SaidRecord> {
    rows.iter()
        .map(|row| SaidRecord::decode(row).unwrap_or_else(|| panic!("a said row that does not decode strictly: {row}")))
        .filter(|record| record.at > when)
        .collect()
}

/// The straight play to `end`, and the play cut at `when`: saved, written, read, resumed and run to `end` with the inputs
/// that were not yet due.
struct Cut {
    straight: Play,
    resumed: Play,
    at_cut: Play,
    said_straight: Vec<SaidRecord>,
    said_resumed: Vec<SaidRecord>,
    /// What `look` read at the cut, at the end of the straight play and at the end of the resumed one (empty for `cut`).
    look: [String; 3],
}

fn cut(mk: &(dyn Fn() -> Session + Sync), inputs: &[Cmd], when: u64, end: u64) -> Cut {
    cut_looking(mk, inputs, when, end, &|_| String::new())
}

/// `cut`, and what `look` reads of each session at the three moments, so that a test can say what the play did to a mind.
/// The straight play and the cut one are independent runs, played at once (decision 309); each gives back plain data.
fn cut_looking(mk: &(dyn Fn() -> Session + Sync), inputs: &[Cmd], when: u64, end: u64, look: &(dyn Fn(&Session) -> String + Sync)) -> Cut {
    std::thread::scope(|scope| {
        let straight = scope.spawn(|| {
            let mut a = mk();
            a.town.life.record_said(true);
            for c in inputs {
                a.input(c.clone());
            }
            a.advance_to(end);
            (play(&a), said_after(a.town.life.take_said_records(), when), look(&a))
        });
        let mut b = mk();
        for c in inputs.iter().filter(|c| c.due() <= when) {
            b.input(c.clone());
        }
        b.advance_to(when);
        let at_cut = play(&b);
        let looked_at_cut = look(&b);
        let text = b.save().encode();
        let saved = Save::decode(&text).expect("the save reads back");
        assert_eq!(saved.encode(), text, "the save reads back to itself");
        let mut r = resume(&saved, false).expect("the save resumes");
        assert_eq!(play(&r), at_cut, "the replay reaches the saved moment with the same play");
        r.town.life.record_said(true);
        for c in inputs.iter().filter(|c| c.due() > when) {
            r.input(c.clone());
        }
        r.advance_to(end);
        let (straight, said_straight, looked_straight) = straight.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        Cut {
            straight,
            resumed: play(&r),
            at_cut,
            said_straight,
            said_resumed: said_after(r.town.life.take_said_records(), when),
            look: [looked_at_cut, looked_straight, look(&r)],
        }
    })
}

/// The resumed play is the straight one in every part, said so part by part.
fn assert_same(c: &Cut, label: &str) {
    assert_eq!(c.resumed.events, c.straight.events, "{label}: the next messages and who heard them");
    assert_eq!(c.resumed.spoken, c.straight.spoken, "{label}: the recipients of what was said");
    assert_eq!(c.resumed.heard, c.straight.heard, "{label}: what was heard");
    assert_eq!(c.said_resumed, c.said_straight, "{label}: the said rows after the cut, parts and what wording left out");
    assert_eq!(c.resumed.coins, c.straight.coins, "{label}: the balances");
    assert_eq!((c.resumed.counters, c.resumed.receipts), (c.straight.counters, c.straight.receipts), "{label}: the counts of what was done");
    assert_eq!((c.resumed.state, c.resumed.ledger), (c.straight.state, c.straight.ledger), "{label}: the digests of the world and the ledger");
}

fn open_between(s: &Session, host: kernel::PersonId) -> bool {
    let visitor = kernel::PersonId(s.town.sim.world().people.len() as u32);
    s.town.life.chat().has_open_question(host, visitor)
}

/// The scene of [`find_visitor_scene`], searched for once: two tests play it.
fn visitor_scene() -> (Params, Options, String, u64) {
    static SCENE: std::sync::OnceLock<(Params, Options, String, u64)> = std::sync::OnceLock::new();
    SCENE.get_or_init(find_visitor_scene).clone()
}

/// The first town (of twelve seeds) where, at noon, the one in the inn is asked "I want" and the play shows all three
/// moments: a reply pending with no question open (in the second of the line), then a question open, then, after
/// "Bread.", the question closed.
fn find_visitor_scene() -> (Params, Options, String, u64) {
    let mut o = opts("rules", "off", false, true);
    o.living = true;
    o.speech = true;
    o.features.organic = Organic::parse("turns,native-vocab,focus,repair,ladder,grammar,intent").unwrap();
    let start = at(0, 12, 0, 0);
    // What each seed showed, so that a run with no scene says which moment was missing and where.
    let mut tried: Vec<(u64, &str)> = Vec::new();
    for seed in 1..=12u64 {
        let p = params(seed, Scenario::Town);
        let mut s = Session::new(&p, &o, false).unwrap();
        s.advance_to(start);
        let tavern = s.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
        let Some(who) = s.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else {
            tried.push((seed, "nobody in the inn at noon"));
            continue;
        };
        let name = s.town.sim.world().people[who].name.clone();
        let host = kernel::PersonId(who as u32);
        s.input(say(start, Some(&name), "I want"));
        // The host's question is open a second after the line: the pending reply is seen in the second of the line.
        s.advance_to(start);
        let pending = s.town.life.chat().waiting() && !open_between(&s, host);
        s.advance_to(start + 14);
        let asked = open_between(&s, host);
        s.input(say(start + 15, Some(&name), "Bread."));
        s.advance_to(start + 29);
        let bound = !open_between(&s, host);
        tried.push((seed, match (pending, asked, bound) {
            (false, _, _) => "no reply pending (or a question already open) in the second of the line",
            (_, false, _) => "no question open after fourteen seconds",
            (_, _, false) => "the question is still open after the answer",
            _ => "all three",
        }));
        if pending && asked && bound {
            return (p, o, name, start);
        }
    }
    panic!("no seed of twelve shows a reply pending, a question open and the question closed by its answer: {tried:?}");
}

fn visitor_inputs(name: &str, start: u64) -> Vec<Cmd> {
    vec![say(start, Some(name), "I want"), say(start + 15, Some(name), "Bread."), say(start + 40, Some(name), "Do you have bread?")]
}

#[test]
fn a_save_cut_before_a_clarification_resumes_to_the_uninterrupted_play() {
    let (p, o, name, start) = visitor_scene();
    let mk = || Session::new(&p, &o, false).unwrap();
    let c = cut(&mk, &visitor_inputs(&name, start), start, start + 120);
    // The cut is before the question: the play still has the question, the answer and the later reply to say.
    assert!(c.straight.events.len() > c.at_cut.events.len(), "nothing was printed after the cut");
    assert!(c.straight.spoken.len() >= c.at_cut.spoken.len() + 2, "the clarification and what follows were said after the cut");
    assert!(!c.said_straight.is_empty(), "no said row after the cut: the comparison would be of nothing");
    assert_same(&c, "before the clarification");
}

/// The flour fixture sells flour in the first hours: a cut a minute before the first sale and a cut at the minute it is seen
/// resume to the same sale applied once, the same receipts, balances and digests.
#[test]
fn a_save_cut_before_and_after_a_settlement_resumes_with_the_sale_applied_once() {
    let mut o = opts("net", "bandit", false, false);
    o.speech = true;
    o.living = true;
    o.features.organic.turns = true;
    let p = params(201, Scenario::Town);
    let mk = || Session::new_fixture(&p, &o, "flour", false).unwrap();
    let start = mk().now();
    let end = start + 4 * 3600;
    let sold = |s: &Session| s.town.life.chat().counters().sales > 0;
    let mut probe = mk();
    let mut t = start;
    let when = loop {
        probe.advance_to(t);
        if sold(&probe) {
            break t;
        }
        t += 60;
        assert!(t <= end, "the flour fixture makes no sale in four hours");
    };
    assert!(when > start, "the sale was already made at the start: there is no moment before it");
    let before = cut(&mk, &[], when - 60, end);
    assert_eq!(before.at_cut.counters.sales, 0, "the cut a minute before is before the sale");
    assert!(before.straight.counters.sales >= 1, "the straight play sells");
    assert_same(&before, "before the settlement");
    let after = cut(&mk, &[], when, end);
    assert!(after.at_cut.counters.sales >= 1, "the cut at the minute the sale is seen is after it");
    assert_eq!(after.resumed.counters.sales, after.straight.counters.sales, "the sale is applied once, not again by the replay");
    assert_same(&after, "after the settlement");
}

/// A save cut one second before the visitor takes back what it told ("I was wrong about that.") resumes to the play in which the telling is
/// then withdrawn, once: what the host holds of the claim (its sources, live and withdrawn) and every digest are the straight play's.
#[test]
fn a_save_cut_just_before_a_retraction_resumes_with_the_telling_withdrawn_once() {
    let mut o = opts("rules", "off", false, true);
    o.living = true;
    o.speech = true;
    o.features.organic = Organic::parse("turns,native-vocab,focus,repair,ladder,grammar,intent,wide-memory").unwrap();
    let start = at(0, 12, 0, 0);
    let mut scene = None;
    for seed in 1..=12u64 {
        let p = params(seed, Scenario::Town);
        let mut s = Session::new(&p, &o, false).unwrap();
        s.advance_to(start);
        let tavern = s.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
        let Some(who) = s.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else { continue };
        let name = s.town.sim.world().people[who].name.clone();
        let (host, visitor) = (kernel::PersonId(who as u32), kernel::PersonId(s.town.sim.world().people.len() as u32));
        s.input(say(start, Some(&name), "I have no bread."));
        s.advance_to(start + 29);
        let Some(claim) = s.town.soc.minds.all_held(host).iter().find(|h| h.teller == Some(visitor)).map(|h| h.claim.clone()) else { continue };
        s.input(say(start + 30, Some(&name), "I was wrong about that."));
        s.advance_to(start + 60);
        if s.town.soc.minds.sources_of(host, &claim).iter().any(|x| x.withdrawn) {
            scene = Some((p, name, host, claim));
            break;
        }
    }
    let (p, name, host, claim) = scene.expect("no seed of twelve keeps the told line and withdraws it when it is taken back");
    let mk = || Session::new(&p, &o, false).unwrap();
    let inputs = vec![say(start, Some(&name), "I have no bread."), say(start + 30, Some(&name), "I was wrong about that.")];
    let look = |s: &Session| format!("{:?}", s.town.soc.minds.sources_of(host, &claim));
    let c = cut_looking(&mk, &inputs, start + 29, start + 120, &look);
    let [at_cut, straight, resumed] = &c.look;
    assert!(at_cut.contains("withdrawn: false") && !at_cut.contains("withdrawn: true"), "at the cut the telling stands and nothing is withdrawn: {at_cut}");
    assert!(straight.contains("withdrawn: true"), "the straight play withdraws it: {straight}");
    assert_eq!(resumed, straight, "the resumed play withdraws it the same way, once");
    assert_same(&c, "before the retraction");
}

mod slow {
    use super::*;

    #[test]
    fn a_save_cut_after_the_slot_is_bound_resumes_to_the_uninterrupted_play() {
        let (p, o, name, start) = visitor_scene();
        let mk = || Session::new(&p, &o, false).unwrap();
        let c = cut(&mk, &visitor_inputs(&name, start), start + 29, start + 120);
        assert!(c.at_cut.counters.replies >= 2, "the question and its answer were both said before the cut: {:?}", c.at_cut.counters);
        assert!(c.straight.events.len() > c.at_cut.events.len() && !c.said_straight.is_empty(), "the line after the cut was answered");
        assert_same(&c, "after the slot is bound");
    }
}
