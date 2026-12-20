//! Tests of knowing less, the context and the answer, and the frame converted (packets 2L6 to 2L8).

use super::answer::{Answer, DeedKind, Manner, Operation, RelPart, Register, Silence, Subject};
use super::context::{Context, Held, OpenKind, Record, MAX_RECORDS};
use super::legend;
use super::*;

const EXAMPLES: &str = include_str!("../../../../languages/mcl-examples.txt");

fn example_messages() -> Vec<&'static str> {
    let mut v = Vec::new();
    for line in EXAMPLES.lines() {
        if let Some(r) = line.strip_prefix("mcl: ") {
            v.push(r);
        } else if let Some((_, r)) = line.split_once(" msg: ") {
            v.push(r);
        }
    }
    v
}

fn kind_for_world_id(id: u32) -> Option<Concept> {
    match id % 4 {
        0 => legend::concept("Smith"),
        1 => legend::concept("Inn"),
        2 => legend::concept("Bread"),
        _ => None,
    }
}

const PARTS: [Part; 7] =
    [Part::Person, Part::Place, Part::Thing, Part::Time, Part::Amount, Part::Event, Part::Source];

#[test]
fn ladders_never_add() {
    let mut steps = 0usize;
    let mut changed_parts = [0usize; 7];
    for text in example_messages() {
        let m = Message::parse(text).unwrap();
        assert!(m.covers(&m), "reflexive: {text}");
        for i in 0..m.nodes.len() {
            for (k, part) in PARTS.into_iter().enumerate() {
                let b = m.blur(NodeId(i as u8), part, &kind_for_world_id);
                assert!(b.validate().is_ok(), "{part:?} at n{i} of {text}\n -> {}", b.spell());
                assert!(b.specificity() <= m.specificity(), "{part:?} at n{i} of {text}");
                assert!(m.covers(&b), "{part:?} at n{i} of {text}\n -> {}", b.spell());
                if b != m {
                    steps += 1;
                    changed_parts[k] += 1;
                    assert!(b.specificity() < m.specificity() || part == Part::Source, "{part:?} at n{i}: {text}");
                }
                // A node at the bottom stays: blurring the result again still never adds.
                let c = b.blur(NodeId(i as u8), part, &kind_for_world_id);
                assert!(c.validate().is_ok() && c.specificity() <= b.specificity() && b.covers(&c));
            }
        }
    }
    println!("blur steps taken on the examples: {steps}, by part {changed_parts:?}");
    assert!(steps >= 300, "only {steps} steps changed anything");
    for (k, n) in changed_parts.iter().enumerate() {
        assert!(*n > 0, "{:?} never changed anything", PARTS[k]);
    }
}

#[test]
fn the_ladders_step_as_the_brief_says() {
    let msg = |s: &str| Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:Saw | {s}")).unwrap();
    let kind = |id: u32| match id {
        4 => legend::concept("Smith"),
        7 => legend::concept("Inn"),
        9 => legend::concept("Axe"),
        _ => None,
    };
    // A person: id, kind, "a person", unknown.
    let m = msg("n0 Ev Hunt agent:n1 patient:n2 | n1 En P4 | n2 En D Wolf");
    let a = m.blur(NodeId(1), Part::Person, &kind);
    assert!(a.spell().contains("En D Smith"));
    let b = a.blur(NodeId(1), Part::Person, &kind);
    assert!(b.spell().contains("En D Person"));
    let c = b.blur(NodeId(1), Part::Person, &kind);
    assert!(c.spell().contains("En unknown"));
    assert_eq!(c.blur(NodeId(1), Part::Person, &kind), c);
    // A place: id, kind of place, "a place", unknown.
    let m = msg("n0 Ev Be theme:n1 place:n2 | n1 En P4 | n2 En L7");
    let a = m.blur(NodeId(2), Part::Place, &kind);
    assert!(a.spell().contains("En D Inn"));
    assert!(a.blur(NodeId(2), Part::Place, &kind).spell().contains("En D Place"));
    // A thing: id, kind, class, unknown.
    let m = msg("n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En T9");
    let a = m.blur(NodeId(2), Part::Thing, &kind);
    assert!(a.spell().contains("En D Axe"));
    let b = a.blur(NodeId(2), Part::Thing, &kind);
    assert!(b.spell().contains("En D Tool"));
    assert!(b.blur(NodeId(2), Part::Thing, &kind).spell().contains("En unknown"));
    // A time: day number, day about, near, far, unknown; and a tense with a day loses the day.
    let m = msg("n0 Ev Go agent:n1 goal:n2 time:n3 t:past@-1 | n1 En speaker | n2 En L7 | n3 Nu 61");
    let a = m.blur(NodeId(3), Part::Time, &kind);
    assert!(a.spell().contains("En D Day x61"));
    let b = m.blur(NodeId(0), Part::Time, &kind);
    assert!(b.spell().contains("t:past") && !b.spell().contains("@-1"));
    assert!(b.blur(NodeId(0), Part::Time, &kind).spell().find(" t:").is_none());
    // An amount: exact to unknown; a description's count to none.
    let m = msg("n0 Ev Cost theme:n1 amount:n2 | n1 En T9 | n2 Nu 12c");
    assert!(m.blur(NodeId(2), Part::Amount, &kind).spell().contains("En unknown"));
    // An event: its concept, the generic one, unknown.
    let m = msg("n0 Ev Take agent:n1 theme:n2 | n1 En speaker | n2 En D Axe");
    let a = m.blur(NodeId(0), Part::Event, &kind);
    assert!(a.spell().contains("Ev Do"));
    assert!(a.blur(NodeId(0), Part::Event, &kind).spell().contains("Nx"));
    // A source: Saw, Told(someone), Rumour.
    let a = m.blur(NodeId(0), Part::Source, &kind);
    assert_eq!(a.source, Source::Told(Ent::Unknown));
    assert_eq!(a.blur(NodeId(0), Part::Source, &kind).source, Source::Rumour);
    assert_eq!(m.blur(NodeId(1), Part::Source, &kind), m, "the source belongs to the root");
    // A question keeps the asked part.
    let q = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En P7 | n2 En asked").unwrap();
    assert_eq!(q.blur(NodeId(0), Part::Event, &kind), q, "the asked part may not go");
    assert!(q.blur(NodeId(1), Part::Person, &kind).validate().is_ok());
}

// ------------------------------------------------------------------------- the frame's tests


fn msg(s: &str) -> Message {
    Message::parse(s).unwrap()
}

fn records() -> Vec<Record> {
    let c = |n: &str| legend::concept(n).unwrap();
    vec![
        Record::SelfRec {
            person: 3,
            trade: Some(c("Keeper")),
            place: 2,
            holds: vec![Held { thing: 9, kind: c("Bread"), amount: 6 }],
            traits: [50, 40, 70, 30, 20],
        },
        Record::Facing { who: Ent::Addressee, familiarity: 0 },
        Record::Place { place: Ent::Place(2), kind: Some(c("Inn")), keeper: Some(Ent::Person(3)), open: true },
        Record::Thing { thing: Ent::Thing(9), amount: 6, holder: Some(Ent::Person(3)), price: Some(2) },
        Record::Heard {
            from: Ent::Addressee,
            message: msg("mcl1 AskIf sp:addressee ad:speaker c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread x1"),
            clarity: 100,
            addressed: true,
        },
        Record::Memory {
            proposition: msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En P7 | n2 En L4"),
            source: Source::Saw,
            sureness: 80,
            day: 0,
        },
        Record::Relation {
            to: Ent::Addressee,
            liking: 0,
            trust: 50,
            familiarity: 0,
            respect: 0,
            resentment: 0,
            obligation: 0,
            reliability: 0,
            suspicion: 0,
        },
        Record::Open {
            kind: OpenKind::Request,
            proposition: msg("mcl1 Request sp:addressee ad:speaker c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 t:fut | n1 En speaker | n2 En T9"),
            from: Ent::Addressee,
            to: Ent::Person(3),
            since: -1,
        },
        Record::Need { need: c("Hunger"), pressure: 70 },
        Record::Feeling { feeling: c("Anxiety"), strength: 30 },
        Record::Now { minute: 600, day: 12, season: 1, silence: 20, cooldown: 0 },
        Record::Candidate {
            motive: 2,
            urgency: 60,
            relevance: 80,
            cost: 10,
            message: msg("mcl1 Announce sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En T9 | n2 Nu 2c"),
        },
        Record::Near { who: Ent::Person(8), busy: true, distance: 4 },
    ]
}

fn manner() -> Manner {
    Manner { register: Register::Plain, brevity: 1, broken: false, cut_off: false }
}

/// An answer written against a context whose records are numbered by `at` (the number of the record i).
fn answer(at: &dyn Fn(usize) -> u8) -> Answer {
    Answer {
        ops: vec![
            Operation::Say {
                to: Some(at(1)),
                message: msg("mcl1 Confirm sp:speaker ad:addressee c:Sure s:Saw | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En T9"),
                manner: manner(),
                delay: 20,
            },
            Operation::Say {
                to: None,
                message: msg("mcl1 Announce sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En T9 | n2 Nu 2c"),
                manner: Manner { register: Register::Warm, ..manner() },
                delay: 0,
            },
            Operation::Believe { what: Subject::Record(at(4)), change: 10 },
            Operation::Relate { person: at(6), part: RelPart::Trust, change: 2 },
            Operation::Deed { kind: DeedKind::Sell, person: Some(at(1)), thing: Some(at(3)), amount: 2 },
            Operation::Promise { what: Subject::Record(at(7)), to: Some(at(1)) },
            Operation::Hold(1),
        ],
    }
}

#[test]
fn reordered_context_same_fingerprint_same_answer() {
    let recs = records();
    let n = recs.len();
    let mut a = Context::default();
    for r in &recs {
        assert!(a.push(r.clone()).is_some());
    }
    // A fixed shuffle: record i of the first order is record perm[i] of the second.
    let perm: Vec<usize> = (0..n).map(|i| (i * 5 + 3) % n).collect();
    let mut seen = perm.clone();
    seen.sort();
    assert_eq!(seen, (0..n).collect::<Vec<_>>(), "the shuffle is a permutation");
    let mut b = Context { records: vec![recs[0].clone(); n] };
    for (i, r) in recs.iter().enumerate() {
        b.records[perm[i]] = r.clone();
    }
    assert_ne!(a.records, b.records);
    assert_eq!(a.fingerprint(), b.fingerprint());
    let ans_a = answer(&|i| i as u8);
    let ans_b = answer(&|i| perm[i] as u8);
    assert_ne!(ans_a, ans_b);
    assert_eq!(ans_a.check(&a), Ok(()));
    assert_eq!(ans_b.check(&b), Ok(()));
    let (ra, rb) = (ans_a.resolved(&a).unwrap(), ans_b.resolved(&b).unwrap());
    assert_eq!(ra, rb);
    assert_eq!(ra.len(), 7);
    // The same numbers against the other order mean something else.
    assert_ne!(ans_a.resolved(&b).unwrap(), ra);
    // A change of one record changes the fingerprint; so does one record more.
    let mut c = a.clone();
    if let Record::Need { pressure, .. } = &mut c.records[8] {
        *pressure = 71;
    }
    assert_ne!(c.fingerprint(), a.fingerprint());
    let mut d = a.clone();
    d.push(Record::Need { need: legend::concept("Safety").unwrap(), pressure: 0 });
    assert_ne!(d.fingerprint(), a.fingerprint());
    // A message inside a record counts by its meaning, not its numbering.
    let mut e = a.clone();
    if let Record::Candidate { message, .. } = &mut e.records[11] {
        *message = msg("mcl1 Announce sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost amount:n2 theme:n1 t:now a:state | n1 En T9 | n2 Nu 2c");
    }
    assert_eq!(e.fingerprint(), a.fingerprint());
    // The context holds 64 records and refuses the next.
    let mut full = Context::default();
    for k in 0..MAX_RECORDS {
        assert_eq!(full.push(Record::Need { need: legend::concept("Hunger").unwrap(), pressure: k as u8 }), Some(k as u8));
    }
    assert_eq!(full.push(Record::Near { who: Ent::Unknown, busy: false, distance: 0 }), None);
}

#[test]
fn answer_check_refuses() {
    let mut cx = Context::default();
    for r in records() {
        cx.push(r);
    }
    let good = || answer(&|i| i as u8);
    assert_eq!(good().check(&cx), Ok(()));
    let say = |to: Option<u8>, m: Message| Operation::Say { to, message: m, manner: manner(), delay: 0 };
    let ok_msg = || msg("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown");
    // A record that is not there.
    let a = Answer { ops: vec![say(Some(40), ok_msg())] };
    assert_eq!(a.check(&cx), Err("no such record"));
    let a = Answer { ops: vec![Operation::Relate { person: 13, part: RelPart::Liking, change: 1 }] };
    assert_eq!(a.check(&cx), Err("no such record"));
    // Silent together with a Say, and two Silent.
    let a = Answer { ops: vec![Operation::Silent(Silence::Busy), say(None, ok_msg())] };
    assert_eq!(a.check(&cx), Err("silence with a say"));
    let a = Answer { ops: vec![Operation::Silent(Silence::Busy), Operation::Silent(Silence::Cooling)] };
    assert_eq!(a.check(&cx), Err("more than one silence"));
    assert_eq!(Answer { ops: vec![Operation::Silent(Silence::Unwilling), Operation::Hold(1)] }.check(&cx), Ok(()));
    // A message that is not valid: an event without the roles it needs.
    let mut bad = ok_msg();
    bad.nodes = vec![Node::Ev { concept: legend::concept("Give").unwrap(), roles: vec![], attrs: Attrs::NONE }];
    assert!(bad.validate().is_err());
    let a = Answer { ops: vec![say(None, bad.clone())] };
    assert_eq!(a.check(&cx), Err("invalid message"));
    let a = Answer { ops: vec![Operation::Believe { what: Subject::Said(bad), change: 1 }] };
    assert_eq!(a.check(&cx), Err("invalid message"));
    // Thirteen operations.
    let a = Answer { ops: vec![Operation::Hold(0); 13] };
    assert_eq!(a.check(&cx), Err("more than 12 operations"));
    assert_eq!(Answer { ops: vec![Operation::Hold(0); 12] }.check(&cx), Ok(()));
    // The manner and the hold have their bounds.
    let a = Answer { ops: vec![Operation::Say { to: None, message: ok_msg(), manner: Manner { brevity: 4, ..manner() }, delay: 0 }] };
    assert_eq!(a.check(&cx), Err("brevity above 3"));
    assert_eq!(Answer { ops: vec![Operation::Hold(2)] }.check(&cx), Err("hold above 1 minute"));
    assert_eq!(Answer { ops: vec![Operation::Leave, Operation::End] }.check(&cx), Ok(()));
    assert_eq!(Answer { ops: vec![Operation::Feel { feeling: legend::concept("Joy").unwrap(), change: 5 }] }.resolved(&cx).map(|v| v.len()), Some(1));
}
