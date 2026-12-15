//! Tests of knowing less, the context and the answer, and the frame converted (packets 2L6 to 2L8).

use super::answer::{Answer, DeedKind, Manner, Operation, RelPart, Register, Silence, Subject};
use super::context::{Context, Held, OpenKind, Record, MAX_RECORDS};
use super::frame_conv::{from_frame, to_frame, trade_concept};
use super::legend;
use super::*;
use crate::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};
use kernel::{PersonId, PlaceId};

const EXAMPLES: &str = include_str!("../../../../docs/mcl-examples.txt");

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

fn kind_of(p: PersonId) -> u8 {
    (p.0 % 5) as u8
}

fn full(v: Verb) -> Frame {
    let mut f = Frame::new(v);
    if v.takes(FRole::Agent) {
        f = f.agent(Ref::Beast(0));
    }
    if v.takes(FRole::Patient) {
        f = f.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(FRole::Thing) {
        f = f.thing(FThing::Coins(5));
    }
    if v.takes(FRole::Place) {
        f = f.at(Where::Near(PlaceId(4)));
    }
    if v.takes(FRole::Time) {
        f = f.on(When::Day(61));
    }
    f
}

fn boar() -> Frame {
    Frame::new(Verb::Attack)
        .agent(Ref::Beast(0))
        .patient(Ref::Person(PersonId(12)))
        .at(Where::Near(PlaceId(4)))
        .on(When::Day(61))
}

fn modes() -> [Mode; 6] {
    [
        Mode::Fact,
        Mode::Not,
        Mode::Maybe,
        Mode::Wants(Ref::Person(PersonId(3))),
        Mode::Asks(FRole::Agent),
        Mode::AsksIf,
    ]
}

fn participants() -> [Ref; 11] {
    [
        Ref::Unknown,
        Ref::Unspecified,
        Ref::Someone,
        Ref::SomeBeast,
        Ref::Kind(0),
        Ref::Kind(255),
        Ref::Person(PersonId(0)),
        Ref::Person(PersonId(u32::MAX)),
        Ref::Beast(0),
        Ref::Beast(255),
        Ref::Town,
    ]
}

/// Every frame the tests of the frame build or reach by blurring, one verb at a time.
fn frames_of(v: Verb) -> Vec<Frame> {
    let mut out = vec![full(v), Frame::new(v)];
    let f = full(v);
    for m in modes() {
        out.push(f.mode(m));
    }
    let mut g = f;
    for _ in 0..5 {
        for r in FRole::ALL {
            g = g.blur(r, &kind_of, 70);
            out.push(g);
            out.push(g.mode(Mode::Not));
            out.push(g.mode(Mode::Maybe));
        }
    }
    for a in FRole::ALL {
        for b in FRole::ALL {
            out.push(f.blur(a, &kind_of, 70).blur(b, &kind_of, 70));
        }
    }
    for r in participants() {
        if v.takes(FRole::Agent) {
            out.push(f.agent(r));
            out.push(f.agent(r).mode(Mode::Not));
        }
        if v.takes(FRole::Patient) {
            out.push(f.patient(r));
            out.push(f.patient(r).mode(Mode::Not));
        }
    }
    if v.takes(FRole::Time) {
        for t in [When::Day(62), When::About(61), When::Lately, When::LongAgo, When::Unknown] {
            out.push(f.on(t));
            out.push(f.on(t).mode(Mode::Not));
        }
    }
    if v.takes(FRole::Place) {
        for w in [Where::At(PlaceId(4)), Where::Near(PlaceId(5)), Where::InTown, Where::Outside, Where::Wild(3), Where::Unknown] {
            out.push(f.at(w));
            out.push(f.at(w).mode(Mode::Not));
        }
    }
    out.retain(|f| f.valid());
    out.sort();
    out.dedup();
    out
}

#[test]
fn every_frame_converts_and_returns() {
    let mut all: Vec<Frame> = Vec::new();
    for v in Verb::ALL {
        all.extend(frames_of(v));
        for m in modes() {
            all.push(Frame::new(v).mode(m));
        }
    }
    all.push(boar());
    all.push(boar().mode(Mode::Not));
    all.push(Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(0)).mode(Mode::Wants(Ref::Person(PersonId(12)))));
    all.push(Frame::new(Verb::Attack).patient(Ref::Person(PersonId(12))).mode(Mode::Asks(FRole::Agent)));
    all.push(Frame::new(Verb::Dwell).agent(Ref::Person(PersonId(7))).at(Where::At(PlaceId(3))).mode(Mode::AsksIf));
    for r in participants() {
        all.push(Frame::new(Verb::Give).agent(r).patient(r).thing(FThing::Help));
        all.push(Frame::new(Verb::Kill).agent(Ref::Someone).patient(r));
        all.push(Frame::new(Verb::Kill).agent(r).patient(Ref::Someone));
    }
    for value in 0..=u8::MAX {
        for r in [Ref::Kind(value), Ref::Beast(value)] {
            all.push(Frame::new(Verb::Kill).agent(Ref::Someone).patient(r));
        }
    }
    for (w, t) in [Where::Outside, Where::InTown, Where::Wild(7), Where::Near(PlaceId(1)), Where::At(PlaceId(2))]
        .into_iter()
        .zip([When::LongAgo, When::Lately, When::About(60), When::Day(0), When::Day(61)])
    {
        all.push(Frame::new(Verb::Dwell).agent(Ref::Someone).at(w).on(t));
    }
    for t in [
        FThing::Item(2),
        FThing::Coins(65535),
        FThing::Fields,
        FThing::Stores,
        FThing::Help,
        FThing::Work,
        FThing::Feeling(4),
        FThing::Item(200),
        FThing::Feeling(30),
    ] {
        all.push(Frame::new(Verb::Need).agent(Ref::Someone).thing(t));
    }
    all.push(Frame::new(Verb::Lie).agent(Ref::Someone).thing(FThing::Help));
    let mut checked = 0;
    let mut asked_filled = 0;
    for f in &all {
        let m = from_frame(f);
        // A question about a role the frame also fills holds `asked` in it: the value is lost.
        let expect = match f.mode {
            Mode::Asks(r) => {
                let filled = !f.is_absent(r);
                asked_filled += usize::from(filled);
                match r {
                    FRole::Agent => f.agent(Ref::Unknown),
                    FRole::Patient => f.patient(Ref::Unknown),
                    FRole::Thing => f.thing(FThing::None),
                    FRole::Place => f.at(Where::Unknown),
                    FRole::Time => f.on(When::Unknown),
                }
            }
            _ => *f,
        };
        if !f.valid() || !f.verb.takes(FRole::Agent) && matches!(f.mode, Mode::Asks(FRole::Agent)) {
            continue;
        }
        // A frame the verb gives no place to (Lie takes no thing) cannot return.
        let takes_all = FRole::ALL.into_iter().all(|r| f.is_absent(r) || f.verb.takes(r));
        if !takes_all {
            continue;
        }
        assert_eq!(m.validate(), Ok(()), "{f:?}\n{}", m.spell());
        assert_eq!(to_frame(&m), Ok(expect), "{f:?}\n{}", m.spell());
        let back = Message::parse(&m.spell()).unwrap();
        assert_eq!(to_frame(&back), Ok(expect), "through text: {f:?}");
        let bytes = Message::from_bytes(&m.to_bytes()).unwrap();
        assert_eq!(to_frame(&bytes), Ok(expect), "through bytes: {f:?}");
        checked += 1;
    }
    println!("frames converted and returned: {checked} (of {} built; {asked_filled} asked a role they also filled)", all.len());
    assert!(checked >= 2000, "{checked}");
}

#[test]
fn what_the_frame_cannot_hold_is_listed() {
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Think s:Told(P4) | n0 Ev Go agent:n1 goal:n2 t:past a:done | n1 En speaker | n2 En L2").unwrap();
    let err = to_frame(&m).unwrap_err();
    assert!(err.contains(&"concept"), "{err:?}");
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Think s:Told(P4) | n0 Ev Need agent:n1 theme:n2 time:n3 t:past@-1 | n1 En speaker | n2 En D Work | n3 En D Yesterday").unwrap();
    let err = to_frame(&m).unwrap_err();
    for want in ["source", "attribute", "time", "certainty"] {
        assert!(err.contains(&want), "{want} in {err:?}");
    }
    let m = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert!(to_frame(&m).is_err());
}

#[test]
fn frame_tests_hold_over_mcl() {
    let (mut covers, mut merges, mut contradicts, mut blurs) = (0, 0, 0, 0);
    let mut cannot: Vec<String> = Vec::new();
    let mut note = |what: &str, why: String| {
        if !cannot.contains(&format!("{what}: {why}")) {
            cannot.push(format!("{what}: {why}"));
        }
    };
    for v in Verb::ALL {
        let fs = frames_of(v);
        let ms: Vec<Message> = fs.iter().map(from_frame).collect();
        for (i, f) in fs.iter().enumerate() {
            for (j, g) in fs.iter().enumerate() {
                if i == j && !matches!(f.mode, Mode::Not) && j % 7 != 0 {
                    continue;
                }
                let (mf, mg) = (&ms[i], &ms[j]);
                if f.covers(g) != mf.covers(mg) {
                    note("covers", format!("{f:?} / {g:?}"));
                }
                covers += 1;
                if f.contradicts(g) != mf.contradicts(mg) {
                    note("contradicts", format!("{f:?} / {g:?}"));
                }
                contradicts += 1;
                // Frames that only differ by a question about the same role merge in both.
                let a = f.merge(g).map(|x| from_frame(&x));
                let b = mf.merge(mg);
                if a != b {
                    note("merge", format!("{f:?} / {g:?}: {:?} against {:?}", a.map(|x| x.spell()), b.map(|x| x.spell())));
                }
                merges += 1;
            }
        }
        // The ladders of knowing less: a frame blurred in a role and the message blurred at that role's node.
        let f = full(v);
        let mut g = f;
        for step in 0..6 {
            for (role, part) in [(FRole::Agent, Part::Person), (FRole::Patient, Part::Person), (FRole::Time, Part::Time)] {
                let mf = from_frame(&g);
                let Node::Ev { roles, .. } = &mf.nodes[0] else { continue };
                let wanted: &[Role] = match role {
                    FRole::Agent => &[Role::Agent],
                    FRole::Patient => &[Role::Patient, Role::Recipient, Role::Source],
                    _ => &[Role::Time],
                };
                let Some((_, id)) = roles.iter().find(|(r, _)| wanted.contains(r)) else { continue };
                let frame_next = g.blur(role, &kind_of, 70);
                let mcl_next = mf.blur(*id, part, &|id| Some(trade_concept((id % 5) as u8)));
                blurs += 1;
                if from_frame(&frame_next) != mcl_next {
                    let why = if frame_next == g && v.needs(role) {
                        "a needed role stops at its last rung in the frame, and goes to unknown in MCL"
                    } else {
                        "other"
                    };
                    let detail = if why == "other" {
                        format!(" {g:?}: {} against {}", from_frame(&frame_next).spell(), mcl_next.spell())
                    } else {
                        String::new()
                    };
                    note("blur", format!("{why} ({role:?}){detail}"));
                }
            }
            g = FRole::ALL.iter().fold(g, |h, r| h.blur(*r, &kind_of, 70));
            let _ = step;
        }
    }
    println!("covers {covers}, contradicts {contradicts}, merge {merges}, blur {blurs} compared");
    for c in cannot.iter().take(40) {
        println!("DIFFERS {c}");
    }
    let hard: Vec<&String> = cannot.iter().filter(|c| !c.starts_with("blur: a needed role")).collect();
    assert!(hard.is_empty(), "{} differences, the first: {:?}", hard.len(), hard.first());
}

#[test]
fn the_frame_rules_by_name() {
    let f = boar();
    let m = from_frame(&f);
    assert!(m.covers(&m));
    assert!(!m.covers(&from_frame(&f.mode(Mode::Maybe))));
    let less = from_frame(&f.blur(FRole::Time, &kind_of, 70));
    assert!(m.covers(&less) && !less.covers(&m));
    assert!(m.contradicts(&from_frame(&f.mode(Mode::Not))));
    assert!(!m.contradicts(&from_frame(&f.on(When::Day(62)).mode(Mode::Not))));
    let kill = |a: Ref, p: Ref| from_frame(&Frame::new(Verb::Kill).agent(a).patient(p));
    let (x, y, v) = (Ref::Person(PersonId(1)), Ref::Beast(0), Ref::Person(PersonId(9)));
    assert!(kill(x, v).contradicts(&kill(y, v)));
    assert!(!kill(x, v).contradicts(&kill(x, v)));
    assert!(!kill(x, v).contradicts(&kill(Ref::Someone, v)));
    assert_eq!(kill(Ref::Someone, v).merge(&kill(x, v)), Some(kill(x, v)));
    assert_eq!(kill(x, v).merge(&kill(y, v)), None);
    // Two half-heard versions of the news come back together.
    let today = 63;
    let t0 = boar();
    let a = t0.blur(FRole::Patient, &kind_of, today).blur(FRole::Time, &kind_of, today);
    let b = t0.blur(FRole::Place, &kind_of, today).blur(FRole::Agent, &kind_of, today);
    assert_eq!(from_frame(&a).merge(&from_frame(&b)), Some(from_frame(&t0)));
    // The merge keeps the names of both sides.
    let p = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Meet agent:n1 patient:n2 | n1 En speaker | n2 En name:0 | names Ilka").unwrap();
    let q = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Meet agent:n1 patient:n2 place:n3 | n1 En speaker | n2 En name:0 | n3 En L2 | names Ilka").unwrap();
    assert_eq!(p.merge(&q), Some(q.clone()));
    let r = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Meet agent:n1 patient:n2 | n1 En speaker | n2 En name:0 | names Tom").unwrap();
    assert_eq!(p.merge(&r), None);
}

// ------------------------------------------------------------------------- context and answer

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
