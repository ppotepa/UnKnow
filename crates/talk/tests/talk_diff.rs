//! `Talk` over 400 scripted moves with topics from a set of claims (docs/lingua.md 13.3, step 3S3c;
//! 13.9, step 4L1h1): what it admits, whether it hits a wall, whether it is over, the exchanges it
//! counts and the bytes it hashes after every move are pinned as text (`golden/talk-pin-script.txt`,
//! written from the frame oracle that stood here before the frame went).
use kernel::{Hash64, PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::gist::event_message;
use talk::{Act, Move, Outcome, Talk, Tone};
use world::{Who, Facet, Stuff};

fn topics() -> Vec<Option<Claim>> {
    let mut out = vec![None];
    for v in world::Gist::VERBS {
        let full = |agent, patient, thing, place: Option<PlaceId>, day| Claim::of(&event_message(v, agent, patient, thing, place, day, None));
        let a = if world::takes(v, Facet::Agent) { Who::Beast(0) } else { Who::Unknown };
        let p = if world::takes(v, Facet::Patient) { Who::Person(PersonId(12)) } else { Who::Unknown };
        let t = if world::takes(v, Facet::Thing) { Stuff::Coins(5) } else { Stuff::None };
        let place = world::takes(v, Facet::Place).then_some(PlaceId(4));
        let day = world::takes(v, Facet::Time).then_some(61);
        let f = full(a, p, t, place, day);
        let bare = full(Who::Unknown, Who::Unknown, Stuff::None, None, None);
        for g in [f.clone(), bare, f.not(), f.maybe(), f.asks_if(), f.asks(Facet::Agent), f.asks(Facet::Patient)] {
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

fn bytes(t: &Talk) -> u64 {
    let mut h = Hash64::new();
    t.hash_into(&mut h);
    h.finish()
}

#[test]
fn talk_over_scripted_moves_is_pinned() {
    let set = topics();
    assert!(set.len() > 100);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    let mut talk = Talk::new();
    let (mut moves, mut admitted, mut refused, mut restarts) = (0, 0, 0, 0);
    let mut lines: Vec<String> = Vec::new();
    while moves < 400 {
        let act = Act::ALL[(next() % 28) as usize];
        // Bias to Ask and Request so repeats occur.
        let act = if next() % 3 == 0 { [Act::Ask, Act::Request][(next() % 2) as usize] } else { act };
        let narrow = matches!(act, Act::Ask | Act::Request) && next() % 2 == 0;
        let topic = set[(next() as usize) % if narrow { 3 } else { set.len() }].clone();
        let mv = Move { actor: PersonId(1), target: PersonId(2), act, tone: Tone::Plain, topic };
        if talk.admits(&mv) {
            admitted += 1;
            let (o, ch) = (outcome(next()), next() % 3 == 0);
            talk.note(&mv, o, ch);
        } else {
            refused += 1;
        }
        moves += 1;
        for t in [None, mv.topic.clone(), set[(next() as usize) % set.len()].clone()] {
            let _ = talk.pushed(t.as_ref());
        }
        lines.push(format!("{moves} admitted {} wall {} over {} exchanges {} hash {:016x}", talk.admits(&mv), talk.wall(), talk.over(), talk.exchanges(), bytes(&talk)));
        if talk.over() {
            talk = Talk::new();
            restarts += 1;
        }
    }
    assert!(admitted > 100 && refused >= 3 && restarts > 20, "{admitted} {refused} {restarts}");
    lines.push(format!("set {} admitted {admitted} refused {refused} restarts {restarts}", set.len()));
    golden::check("talk-pin-script", &(lines.join("\n") + "\n"));
}
