//! Pins the present behaviour of `chronicle` before it moves onto claims (lingua.md 13.3, step
//! 3S3p). The golden texts are what `chronicle` did on `main` when they were recorded; a step
//! that moves one is wrong. Nothing here reads the clock or the network, and nothing is floating
//! point: every draw is the game's own `kernel::draw_below`.
//!
//! The words of the nineteen kinds and every line `spell` writes in every shape are pinned
//! (whole for a representative part, by digest for the rest), then the faults `check` and
//! `check_complete` give on good and bad logs, then `Chronicle` against a reference map.
use chronicle::{parse, spell, Chronicle, Event, Fault, Kind, Log};
use golden::check;
use kernel::{draw_below, stream, EventId, GameTime, Hash64, PersonId, PlaceId};
use know::claim::Claim;
use std::collections::BTreeMap;
use world::social::{deed, feels};
use world::{Feeling, Frame, Mode, Ref, Thing, Verb};

const TAG: u64 = 0x4348_5250;

fn at(day: u64, h: u64, m: u64, s: u64) -> GameTime {
    GameTime(day * GameTime::DAY + h * GameTime::HOUR + m * GameTime::MINUTE + s)
}

fn group(name: &str, lines: &[String], stride: usize, out: &mut String) {
    let mut h = Hash64::new();
    for l in lines {
        h.bytes(l.as_bytes()).u8(b'\n');
    }
    out.push_str(&format!("# {name}: {} lines, digest {:016x}, sample every {stride}\n", lines.len(), h.finish()));
    for (i, l) in lines.iter().enumerate().step_by(stride) {
        out.push_str(&format!("{i}: {l}\n"));
    }
}

fn whole(name: &str, lines: &[String], out: &mut String) {
    out.push_str(&format!("# {name}: {} lines\n", lines.len()));
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
}

fn faults(fs: &[Fault]) -> String {
    if fs.is_empty() {
        "none".to_string()
    } else {
        fs.iter().map(|f| format!("line {}: {}", f.line, f.message)).collect::<Vec<_>>().join(" ; ")
    }
}

#[test]
fn spell_and_parse_of_every_kind_in_every_shape() {
    let texts = ["", "x", "a because: b", "because: first", "REL edda you trust -12 [0>-12]", "two  spaces", "you vad greet plain -", "events:9 hash:0123456789abcdef"];
    let causes = [[None, None], [Some(EventId(5)), None], [Some(EventId(5)), Some(EventId(9))], [Some(EventId(0)), Some(EventId(0))]];
    let times = [at(0, 0, 0, 0), at(60, 15, 40, 0), at(60, 12, 3, 7), at(999, 23, 59, 59)];
    let mut lines = Vec::new();
    let mut words = Vec::new();
    for kind in Kind::ALL {
        words.push(format!("{} {:?} {} root {} from_word {:?}", kind as u8, kind, kind.word(), kind.may_be_root(), Kind::from_word(kind.word())));
        for place in [None, Some(PlaceId(0)), Some(PlaceId(7))] {
            for text in texts {
                for c in causes {
                    for t in times {
                        let e = Event { id: EventId(77), at: t, place, kind, text: text.to_string(), causes: c };
                        let line = spell(&e);
                        let back = parse(&line);
                        lines.push(format!("{line} => {}", back.as_ref().map_or("unparsed".to_string(), |b| format!("{} {} {:?} {:?} {:?} {:?} {:?}", b.id.0, b.at.0, b.place, b.kind, b.text, b.causes, spell(b) == line))));
                    }
                }
            }
        }
    }
    let bad = [
        "", "x", "#1", "#1 d1", "#1 d1 10:00", "#1 d1 10:00 -", "#1 d1 10:00 - NOPE", "#x d1 10:00 - KEY", "#1 dx 10:00 - KEY", "#1 d1 25:00 - KEY",
        "#1 d1 10:60 - KEY", "#1 d1 10:00:60 - KEY", "#1 d1 10:00:00:00 - KEY", "#1 d1 10:00 q3 KEY", "#1 d1 10:00 p - KEY", "#1 d1 10:00 - KEY Z because:#x",
        "#1 d1 10:00 - KEY Z because:#0,#1,#2", "#1 d1 10:00 - KEY because:#0", "#1 d1 10:00 - KEY", "#18446744073709551615 d1 10:00 - KEY",
        "#1 d18446744073709551615 10:00 - KEY",
    ];
    let bads: Vec<String> = bad.iter().map(|l| format!("{l:?} => {}", parse(l).map_or("unparsed".to_string(), |e| spell(&e)))).collect();
    let mut out = String::new();
    whole("kinds", &words, &mut out);
    whole("lines that do not read, or read oddly", &bads, &mut out);
    group("spell and parse", &lines, 97, &mut out);
    check("chronicle-pin-spelled", &out);
}

/// A log of well-formed lines made through `Chronicle::push`, then damaged in named ways.
fn good_log() -> Vec<String> {
    let mut c = Chronicle::new();
    let run = c.push(Kind::Run, at(0, 6, 0, 0), None, "seed:1 world:abcd", &[]);
    let key = c.push(Kind::Key, at(0, 6, 0, 5), None, "Z", &[]);
    let mv = c.push(Kind::Move, at(0, 6, 1, 0), Some(PlaceId(3)), "you vad greet plain -", &[key]);
    let heard = c.push(Kind::Heard, at(0, 6, 1, 0), Some(PlaceId(3)), "edda vad greet plain -", &[mv]);
    let deed_ = c.push(Kind::Deed, at(1, 9, 30, 0), Some(PlaceId(2)), "steal(agent:P1)", &[heard, key]);
    c.push(Kind::Seen, at(1, 9, 30, 0), Some(PlaceId(2)), "edda saw", &[deed_]);
    c.push(Kind::World, at(2, 0, 0, 0), None, "dawn", &[]);
    c.push(Kind::End, at(2, 0, 0, 1), None, &format!("events:{} hash:0123456789abcdef", c.len() + 1), &[run]);
    c.lines_from(0).to_vec()
}

#[test]
fn log_checks_on_good_and_bad_logs() {
    let good = good_log();
    let join = |v: &[String]| v.join("\n");
    let mut cases: Vec<(String, String)> = vec![("good".into(), join(&good))];
    // Damaged copies.
    let mut v = good.clone();
    v.swap(2, 3);
    cases.push(("two lines swapped".into(), join(&v)));
    let mut v = good.clone();
    v.remove(2);
    cases.push(("a line missing".into(), join(&v)));
    let mut v = good.clone();
    v[3] = "#3 d0 06:01 p3 HEARD edda vad greet plain -".to_string();
    cases.push(("a cause dropped".into(), join(&v)));
    let mut v = good.clone();
    v[4] = "#4 d1 09:30 p2 DEED steal because:#9".to_string();
    cases.push(("a cause in the future".into(), join(&v)));
    let mut v = good.clone();
    v.insert(3, "this is not a line".to_string());
    cases.push(("an unreadable line".into(), join(&v)));
    let mut v = good.clone();
    v.push(good[0].clone());
    cases.push(("the run again".into(), join(&v)));
    let mut v = good.clone();
    v.pop();
    cases.push(("no end".into(), join(&v)));
    let mut v = good.clone();
    let last = v.len() - 1;
    v[last] = v[last].replace("events:8", "events:3");
    cases.push(("wrong count".into(), join(&v)));
    let mut v = good.clone();
    v[last] = v[last].replace("0123456789abcdef", "xyz");
    cases.push(("wrong hash".into(), join(&v)));
    let mut v = good.clone();
    v[6] = "#6 d0 05:00 - WORLD dawn".to_string();
    cases.push(("time goes backwards".into(), join(&v)));
    let mut v = good.clone();
    v.push("#8 d2 00:00 - KEY Q".to_string());
    cases.push(("after the end".into(), join(&v)));
    cases.push(("repeated number".into(), "#0 d0 06:00 - RUN a\n#0 d0 06:01 - KEY b\n#1 d0 06:02 - KEY c because:#0,#0".to_string()));
    cases.push(("crlf and blank lines".into(), "\r\n#0 d0 06:00 - RUN a\r\n\r\n#1 d0 06:01 - KEY b\r\n".to_string()));
    cases.push(("empty".into(), String::new()));
    cases.push(("blank".into(), "\n  \n".to_string()));
    cases.push(("only junk".into(), "junk".to_string()));
    let mut lines = Vec::new();
    for (name, text) in &cases {
        match Log::read(text) {
            Err(e) => lines.push(format!("{name}: read fails: {e}")),
            Ok(log) => {
                lines.push(format!("{name}: {} events | check: {} | complete: {}", log.events().len(), faults(&log.check()), faults(&log.check_complete())));
                for id in [0u32, 1, 2, 4, 9] {
                    let id = EventId(id);
                    lines.push(format!("  #{} line {:?} causes {:?} effects {:?}", id.0, log.line_of(id), log.causes_of(id), log.effects_of(id)));
                }
            }
        }
    }
    let mut out = String::new();
    whole("logs", &lines, &mut out);
    whole("the good log", &good, &mut out);
    check("chronicle-pin-logs", &out);
}

fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
    draw_below(seed, stream::TALK, a, b, TAG, n)
}

/// A frame of a small set that mixes verbs, modes and people.
fn frame(k: u32) -> Frame {
    let p = |n: u32| PersonId(n % 5);
    match k % 6 {
        0 => deed(Verb::Steal, p(k), Ref::Person(p(k / 6 + 1)), Thing::Coins((k % 4) as u16 + 1), PlaceId(k % 3), 4),
        1 => deed(Verb::Attack, p(k), Ref::Person(p(k + 2)), Thing::None, PlaceId(k % 3), 5),
        2 => feels(p(k), Feeling::Trust, p(k + 1)),
        3 => deed(Verb::Insult, p(k), Ref::Person(p(k + 3)), Thing::None, PlaceId(1), 6).mode(Mode::Not),
        4 => world::social::incident((k % 4) as u8, PlaceId(k % 3), k % 5),
        _ => deed(Verb::Steal, p(k), Ref::Person(p(k + 1)), Thing::None, PlaceId(2), 7).mode(Mode::Maybe),
    }
}

#[test]
fn sources_and_the_retained_lines_against_a_reference() {
    let mut lines = Vec::new();
    let mut c = Chronicle::new();
    let mut reference: BTreeMap<(PersonId, Frame), EventId> = BTreeMap::new();
    let mut next = 0u32;
    for i in 0..400u64 {
        let who = PersonId(pick(1, i, 1, 5));
        let f = frame(pick(1, i, 2, 40));
        let fc = Claim::from_frame(&f);
        let was = c.source(who, &fc);
        assert_eq!(was, reference.get(&(who, f)).copied(), "call {i}: the source before");
        let event = EventId(pick(1, i, 3, 1000));
        let kept = c.source(who, &fc).is_some();
        c.set_source(who, &fc, event);
        reference.entry((who, f)).or_insert(event);
        let now = c.source(who, &fc);
        assert_eq!(now, reference.get(&(who, f)).copied(), "call {i}: the source after");
        let other = frame(pick(1, i, 4, 40));
        let looked = c.source(PersonId(pick(1, i, 5, 5)), &Claim::from_frame(&other)).map(|e| e.0);
        let mut line = format!("#{i} {} {} before {:?} set {} kept {kept} after {:?} other {:?}", who.0, f.spell(), was.map(|e| e.0), event.0, now.map(|e| e.0), looked);
        // Lines go in as events, and are released in blocks.
        if i % 7 == 0 {
            let id = c.push(if i % 2 == 0 { Kind::World } else { Kind::Go }, at(i / 50, i % 24, 0, 0), (i % 3 == 0).then_some(PlaceId(i as u32 % 4)), &format!("n{i}"), &[]);
            next += 1;
            line.push_str(&format!(" pushed #{} len {}", id.0, c.len()));
        }
        if i % 90 == 89 {
            let upto = pick(1, i, 6, next + 3) as usize;
            c.discard_through(upto);
            line.push_str(&format!(" discard_through {upto} len {} from0 {} from{upto} {}", c.len(), c.lines_from(0).len(), c.lines_from(upto).len()));
            // Sources survive a discard.
            for (k, v) in reference.iter().step_by(11) {
                assert_eq!(c.source(k.0, &Claim::from_frame(&k.1)), Some(*v));
            }
        }
        lines.push(line);
    }
    lines.push(format!("end len {} retained {} first {:?} last {:?}", c.len(), c.lines_from(0).len(), c.lines_from(0).first(), c.lines_from(0).last()));
    lines.push(format!("is_empty {} new {}", c.is_empty(), Chronicle::new().is_empty()));
    lines.push(format!("sources {}", reference.len()));
    let mut out = String::new();
    group("sources", &lines, 10, &mut out);
    check("chronicle-pin-sources", &out);
}
