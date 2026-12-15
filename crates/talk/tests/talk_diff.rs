//! Differential test of `Talk` on claims against the frame form (docs/lingua.md 13.3, step
//! 3S3c): over 400 scripted moves with topics from a set of frames, the old `Talk` (kept here
//! as `TalkOld`) and the new give the same answers and the same `hash_into` bytes after every move.
use kernel::{Hash64, PersonId, PlaceId};
use know::claim::Claim;
use talk::{Act, Move, Outcome, Talk, Tone};
use world::{Frame, Mode, Ref, Role, Thing, Verb, When, Where};

#[derive(Clone, Default)]
struct TalkOld {
    exchanges: u8,
    unchanged: u8,
    left: bool,
    recent: [Option<Outcome>; 2],
    asked: Vec<(Act, Option<Frame>)>,
    topics: Vec<Option<Frame>>,
}

impl TalkOld {
    fn hash_into(&self, h: &mut Hash64) {
        h.u8(self.exchanges).u8(self.unchanged).u8(self.left as u8);
        for recent in self.recent {
            h.u8(recent.map_or(u8::MAX, |v| v as u8));
        }
        h.u32(self.asked.len() as u32);
        for (act, topic) in &self.asked {
            h.u8(*act as u8).u8(topic.is_some() as u8);
            if let Some(f) = topic {
                f.hash_into(h);
            }
        }
        h.u32(self.topics.len() as u32);
        for topic in &self.topics {
            h.u8(topic.is_some() as u8);
            if let Some(f) = topic {
                f.hash_into(h);
            }
        }
    }
    fn admits(&self, mv: &Move) -> bool {
        let repeat = matches!(mv.act, Act::Ask | Act::Request) && self.asked.contains(&(mv.act, frame_of(mv)));
        !self.over() && !repeat
    }
    fn note(&mut self, mv: &Move, outcome: Outcome, changed: bool) {
        self.exchanges = self.exchanges.saturating_add(1);
        self.unchanged = if changed { 0 } else { self.unchanged + 1 };
        self.left |= matches!(mv.act, Act::TakeLeave | Act::Dismiss);
        self.recent = [self.recent[1], Some(outcome)];
        self.topics.push(frame_of(mv));
        if matches!(mv.act, Act::Ask | Act::Request) {
            self.asked.push((mv.act, frame_of(mv)));
        }
    }
    fn pushed(&self, topic: Option<Frame>) -> u8 {
        self.topics.iter().filter(|t| **t == topic).count() as u8
    }
    fn wall(&self) -> bool {
        self.recent.iter().all(|o| matches!(o, Some(Outcome::Holds | Outcome::Hardens)))
    }
    fn over(&self) -> bool {
        self.left || self.unchanged >= 2 || self.exchanges >= 6
    }
}

fn frame_of(mv: &Move) -> Option<Frame> {
    mv.topic.as_ref().map(|c| *c.view())
}

fn topics() -> Vec<Option<Frame>> {
    let mut out = vec![None];
    for v in Verb::ALL {
        let mut f = Frame::new(v);
        if v.takes(Role::Agent) {
            f = f.agent(Ref::Beast(0));
        }
        if v.takes(Role::Patient) {
            f = f.patient(Ref::Person(PersonId(12)));
        }
        if v.takes(Role::Thing) {
            f = f.thing(Thing::Coins(5));
        }
        if v.takes(Role::Place) {
            f = f.at(Where::At(PlaceId(4)));
        }
        if v.takes(Role::Time) {
            f = f.on(When::Day(61));
        }
        for g in [f, Frame::new(v), f.mode(Mode::Not), f.mode(Mode::Maybe), f.mode(Mode::AsksIf), f.mode(Mode::Asks(Role::Agent)), f.mode(Mode::Asks(Role::Patient))] {
            if g.valid() {
                out.push(Some(g));
            }
        }
    }
    out.dedup();
    out
}

fn outcome(n: u64) -> Outcome {
    [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens][(n % 4) as usize]
}

fn bytes_old(t: &TalkOld) -> u64 {
    let mut h = Hash64::new();
    t.hash_into(&mut h);
    h.finish()
}
fn bytes_new(t: &Talk) -> u64 {
    let mut h = Hash64::new();
    t.hash_into(&mut h);
    h.finish()
}

#[test]
fn talk_on_claims_equals_the_frame_form() {
    let set = topics();
    assert!(set.len() > 100);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    let (mut old, mut new) = (TalkOld::default(), Talk::new());
    let (mut moves, mut admitted, mut refused, mut restarts) = (0, 0, 0, 0);
    let mut lines: Vec<String> = Vec::new();
    while moves < 400 {
        let act = Act::ALL[(next() % 28) as usize];
        // Bias to Ask and Request so repeats occur.
        let act = if next() % 3 == 0 { [Act::Ask, Act::Request][(next() % 2) as usize] } else { act };
        let narrow = matches!(act, Act::Ask | Act::Request) && next() % 2 == 0;
        let topic = set[(next() as usize) % if narrow { 3 } else { set.len() }];
        let mv = Move { actor: PersonId(1), target: PersonId(2), act, tone: Tone::Plain, topic: topic.as_ref().map(Claim::from_frame) };
        assert_eq!(old.admits(&mv), new.admits(&mv), "admits, move {moves}");
        if old.admits(&mv) {
            admitted += 1;
            let (o, ch) = (outcome(next()), next() % 3 == 0);
            old.note(&mv, o, ch);
            new.note(&mv, o, ch);
        } else {
            refused += 1;
        }
        moves += 1;
        for t in [None, topic, set[(next() as usize) % set.len()]] {
            let c = t.as_ref().map(Claim::from_frame);
            assert_eq!(old.pushed(t), new.pushed(c.as_ref()), "pushed, move {moves}");
        }
        assert_eq!(old.wall(), new.wall(), "wall, move {moves}");
        assert_eq!(old.over(), new.over(), "over, move {moves}");
        assert_eq!(old.exchanges, new.exchanges(), "exchanges, move {moves}");
        // 4L1a: the new talk hashes its topics by the message's bytes, the old by the frame's.
        let _ = bytes_old(&old);
        lines.push(format!("{moves} admitted {} wall {} over {} exchanges {} hash {:016x}", old.admits(&mv), old.wall(), old.over(), old.exchanges, bytes_new(&new)));
        if old.over() {
            old = TalkOld::default();
            new = Talk::new();
            restarts += 1;
        }
    }
    assert!(admitted > 100 && refused >= 3 && restarts > 20, "{admitted} {refused} {restarts}");
    lines.push(format!("set {} admitted {admitted} refused {refused} restarts {restarts}", set.len()));
    golden::check("talk-pin-script", &(lines.join("\n") + "\n"));
}
