//! The saved layout of a memory, and the one record of how a promise ended (R5.1 cards F174, F175, F176, F177).

use super::*;
use world::{Params, Sheet, Skill};

fn profile() -> Profile {
    let mut p = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() }).people[0].clone();
    p.trade = "keeper".to_string();
    p.sheet = Sheet::new([5, 5, 5, 5, 5, 5, 5], [Skill::Speak, Skill::Read, Skill::Charm]);
    Profile::of(&p)
}

fn at(day: u32, minute: u16) -> When {
    When { day, minute }
}

fn digest(mem: &Memory) -> u64 {
    let mut h = Hash64::new();
    mem.hash_into(&mut h);
    h.finish()
}

/// A sale and a decision that carries a reason, so that both line layouts are in one file.
fn sale_and_decision() -> (Mem, Mem) {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let sale = trade(a, b, true, "Bread", 2, 7, at(4, 600), &p).unwrap();
    let mut decided = sale.clone();
    decided.kind = Kind::Decision;
    decided.fp = fingerprint(Kind::Decision, 4, b"refused");
    decided.why = Some(sale.msg.clone());
    (sale, decided)
}

#[test]
fn a_file_with_a_reasoned_decision_loads_back_and_every_other_layout_is_refused_and_changes_nothing() {
    let a = PersonId(3);
    let (sale, decided) = sale_and_decision();
    let mut mem = Memory::new();
    mem.note(a, sale.clone());
    mem.note(a, decided.clone());
    let text = mem.file(a, "Nela Ash", 4);
    // The current layouts: a plain record is `UK-MEM-1`, one with a reason `UK-MEM-2`.
    assert!(text.contains("UK-MEM-1|trade|") && text.contains("UK-MEM-2|decision|"), "{text}");
    let mut back = Memory::new();
    assert_eq!(back.load(&text), Ok(a));
    assert_eq!(back.of(a), mem.of(a), "both kinds of line come back as they were");
    assert_eq!(back.of(a).iter().filter(|m| m.why.is_some()).count(), 1);
    assert_eq!(digest(&back), digest(&mem));

    // An older or a newer layout of a line, or of the file, is not guessed at: the whole file is refused and the
    // memory that was there stays as it was.
    let held_before = digest(&back);
    for (from, to) in [("UK-MEM-1|", "UK-MEM-0|"), ("UK-MEM-2|", "UK-MEM-3|"), ("UK-MEMFILE-1|", "UK-MEMFILE-0|"), ("UK-MEMFILE-1|", "UK-MEMFILE-2|")] {
        let other = text.replacen(from, to, 1);
        assert_ne!(other, text, "{from} -> {to}");
        let err = back.load(&other).expect_err(to);
        assert!(err.contains("UK-MEM"), "{to}: {err}");
        assert_eq!(digest(&back), held_before, "{to}: the refused file changed the memory");
        assert_eq!(back.of(a), mem.of(a), "{to}");
    }
    // A line of the second layout whose length does not fit its message is refused too, not cut to fit.
    let line = decided.line();
    let text = decided.msg.spell();
    let at = line.find(&text).expect("the message is in the line");
    let head = line[..at].strip_suffix(&format!("{}|", text.len())).expect("the length precedes the message");
    let bad_len = format!("{head}9999|{}", &line[at..]);
    assert!(Mem::parse_line(&bad_len).is_err(), "{bad_len}");
}

/// How a promise ended, as `Chat::retain_outcome` asks for it.
fn ended(me: PersonId, speaker: PersonId, promise: u32, due: u32, kept: bool) -> Mem {
    let bread = lingua::mcl::legend::concept("Bread").expect("bread is in the legend");
    outcome(me, speaker, promise, bread, due, kept, &profile()).expect("an outcome of a described item")
}

#[test]
fn a_promise_settled_twice_or_both_ways_leaves_the_first_record_and_changes_no_other() {
    let (me, speaker) = (PersonId(3), PersonId(5));
    let p = profile();
    let kept = ended(me, speaker, 7, 4, true);
    let broken = ended(me, speaker, 7, 4, false);
    // One record per promise: the same key whichever way it ended; dated at the end of the due day, so a late
    // settlement gives the same record.
    assert_eq!(kept.fp, broken.fp);
    assert_eq!((kept.day, kept.first, kept.last, kept.n), (4, 1439, 1439, 1));
    assert_eq!((kept.ev, broken.ev), (Ev::Got, Ev::Saw));
    // The source ids are the two people of the promise, in the right roles.
    let text = kept.msg.spell();
    let people: Vec<u32> = kept.msg.nodes.iter().filter_map(|n| if let Node::En(Ent::Person(id)) = n { Some(*id) } else { None }).collect();
    assert!(people.contains(&speaker.0) && people.contains(&me.0), "both people of the promise are entity nodes: {text}");
    assert!(matches!(kept.msg.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, id)| *r == Role::Agent && kept.msg.nodes.get(id.0 as usize) == Some(&Node::En(Ent::Person(speaker.0))))), "{text}");

    let mut mem = Memory::new();
    let talk_with = talk(me, speaker, None, at(4, 600), &p).unwrap();
    mem.note(me, talk_with.clone());
    mem.note_outcome(me, kept.clone());
    let once = digest(&mem);
    mem.note_outcome(me, kept.clone());
    mem.note_outcome(me, broken.clone());
    assert_eq!(digest(&mem), once, "a second settlement of the same promise, even the other way, leaves the memory as it was");
    let held: Vec<&Mem> = mem.of(me).into_iter().filter(|m| m.fp == kept.fp).collect();
    assert_eq!(held, vec![&kept], "the first evidence stands");
    assert!(mem.of(me).contains(&&talk_with), "no other record changed");
    assert_eq!(mem.of(me).len(), 2);
    assert!(mem.of(speaker).is_empty(), "the one who promised is given nothing");
    assert_eq!(mem.people(), vec![me]);
}

#[test]
fn outcomes_of_different_promises_are_different_records_whatever_the_order_they_are_settled_in() {
    let (me, speaker) = (PersonId(3), PersonId(5));
    let all = [ended(me, speaker, 7, 4, true), ended(me, speaker, 8, 4, false), ended(me, speaker, 7, 5, true), ended(me, PersonId(6), 7, 4, true)];
    let mut fps: Vec<u64> = all.iter().map(|m| m.fp).collect();
    fps.sort_unstable();
    fps.dedup();
    assert_eq!(fps.len(), all.len(), "another promise, another due day or another promiser is another record");
    let fill = |order: &[usize]| {
        let mut mem = Memory::new();
        for &i in order {
            mem.note_outcome(me, all[i].clone());
        }
        mem
    };
    let (forward, reversed) = (fill(&[0, 1, 2, 3]), fill(&[3, 2, 1, 0]));
    assert_eq!(forward.of(me).len(), 4);
    assert_eq!(forward.of(me), reversed.of(me), "the records come back in the order of the fingerprints");
    assert_eq!(digest(&forward), digest(&reversed));
}

#[test]
fn an_arrival_memory_that_is_full_and_tied_keeps_what_was_noted_after_a_save_and_a_reload() {
    // Thirty-three arrivals at one instant tie on day and minute; the lowest fingerprint goes (see the test of the order
    // in `tests.rs`). What stays is what a reload gives back, and a further arrival still evicts exactly one.
    let (who, p) = (PersonId(1), Profile::plain());
    let mut mem = Memory::new();
    for place in 0..33 {
        mem.note_arrival(who, PlaceId(place), GameTime(5 * 60), &p);
    }
    assert_eq!(mem.of(who).len(), 32);
    let text = mem.file(who, "Nela Ash", 0);
    let mut back = Memory::new();
    assert_eq!(back.load(&text), Ok(who));
    let fps = |m: &Memory| m.of(who).iter().map(|r| r.fp).collect::<Vec<u64>>();
    assert_eq!(fps(&back), fps(&mem), "the restored memory holds the same thirty-two");
    let before: Vec<u64> = back.of(who).iter().map(|m| m.fp).collect();
    back.note_arrival(who, PlaceId(40), GameTime(6 * 60), &p);
    assert_eq!(back.of(who).len(), 32, "a full memory stays at its capacity after a reload");
    let after: Vec<u64> = back.of(who).iter().map(|m| m.fp).collect();
    assert_eq!(after.iter().filter(|fp| !before.contains(fp)).count(), 1, "the newest arrival came in");
    assert_eq!(before.iter().filter(|fp| !after.contains(fp)).count(), 1, "and exactly one went");
    // A person with nothing noted has an empty file that loads back as an empty memory.
    let empty = Memory::new().file(PersonId(9), "No One", 0);
    let mut none = Memory::new();
    assert_eq!(none.load(&empty), Ok(PersonId(9)));
    assert!(none.of(PersonId(9)).is_empty());
}
