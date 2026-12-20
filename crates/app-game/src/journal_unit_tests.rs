use super::*;

#[test]
fn release_waits_for_both_write_and_flush() {
    struct Broken { on_flush: bool, accepted: bool }
    impl Write for Broken {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            if self.on_flush { return Ok(data.len()); }
            if self.accepted { return Err(std::io::Error::other("disk full")); }
            self.accepted = true;
            Ok(1.min(data.len()))
        }
        fn flush(&mut self) -> std::io::Result<()> { Err(std::io::Error::other("flush failed")) }
    }
    let mut j = Journal::on("test");
    j.push(Kind::Run, None, "start", &[]);
    let mut written = 0;
    for on_flush in [false, true] {
        let mut out = Broken { on_flush, accepted: false };
        assert!(write_batch(&mut out, &mut j, &mut written, false).is_err());
        assert_eq!(written, 0);
        assert_eq!(j.lines_from(0).len(), 1);
    }
    let mut fresh = Vec::new();
    write_batch(&mut fresh, &mut j, &mut written, false).unwrap();
    assert_eq!(written, 1);
    assert!(j.lines_from(0).is_empty());
    j.end(42);
    write_batch(&mut fresh, &mut j, &mut written, false).unwrap();
    assert_eq!(written, 2);
    let text = String::from_utf8(fresh).unwrap();
    assert!(chronicle::Log::read(&text).unwrap().check_complete().is_empty());
}

// ---- the writer on claims, over 400 calls, pinned ----
//
// Until 4L1f this test drove the old code on frames and the code on claims side by side and
// required equal lines, causes and queries over the same 400 calls. They were equal (the
// last run of the old oracle, with `claim_cause_claim` reading through `reads`), and the
// lines of the claim code are pinned here as a digest, so that the old code could go.

use crate::claims;
use crate::scribe::LogNames;
use know::Told;
use town::{Act, Cause, Report, Section, What};
use world::{Evidence, Feeling};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// A claim of the shape of the deed builders, with the place and the day left out as asked.
fn deed(concept: &str, recipient_role: &str, theme: bool, who: u32, to: &str, place: Option<u32>, day: Option<u32>) -> Claim {
    let mut nodes = format!("n0 Ev {concept} agent:n1 {recipient_role}:n2");
    let mut rest = format!(" | n1 En P{who} | n2 En {to}");
    let mut next = 3;
    if theme {
        nodes += &format!(" theme:n{next}");
        rest += &format!(" | n{next} En unknown");
        next += 1;
    }
    if let Some(p) = place {
        nodes += &format!(" place:n{next}");
        rest += &format!(" | n{next} En L{p}");
        next += 1;
    }
    if let Some(d) = day {
        nodes += &format!(" time:n{next}");
        rest += &format!(" | n{next} Nu {d}");
    }
    let text = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}{rest}");
    overmind::claim_from(&lingua::mcl::Message::parse(&text).expect("the pool's text parses"))
}

/// Deeds, blurred deeds, feelings, incidents, the ruin of a beast and the question of a feeling.
fn pool() -> Vec<Claim> {
    let mut out = Vec::new();
    let events = [("Kill", "patient", false), ("Give", "recipient", true), ("Steal", "source", true), ("Insult", "patient", false), ("Aid", "recipient", false)];
    for (i, (concept, role, theme)) in events.into_iter().enumerate() {
        for who in 0..3u32 {
            for day in 0..2u32 {
                let to = if i % 2 == 0 { format!("P{}", (who + 1) % 3) } else { "D Boar".to_string() };
                out.push(deed(concept, role, theme, who, &to, Some(who % 2), Some(day)));
                out.push(deed(concept, role, theme, who, &to, None, Some(day)));
                out.push(deed(concept, role, theme, who, &to, None, None));
            }
        }
    }
    for a in 0..3u32 {
        for b in 0..3u32 {
            if a != b {
                out.push(claims::felt(PersonId(a), Feeling::Contempt, PersonId(b)));
                out.push(claims::felt(PersonId(a), Feeling::Liking, PersonId(b)));
                out.push(claims::asks_about(PersonId(a), PersonId(b)));
            }
        }
    }
    for code in 0..4 {
        for day in 0..2u32 {
            out.push(claims::incident_seen(code, PlaceId(1), day));
        }
    }
    for day in 0..3u32 {
        out.push(claims::incident_seen(3, PlaceId(1), day));
    }
    out
}

fn journal_of_three() -> Journal {
    let mut j = Journal::on("t");
    j.names = vec!["edda".into(), "bram".into(), "cas".into()];
    j.at = GameTime(100);
    j.root = j.push(Kind::Run, None, "run", &[]);
    j
}

/// FNV-1a over the lines and the sources, to pin a long run in one number.
fn digest(parts: &[String]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in parts.iter().flat_map(|p| p.bytes().chain(std::iter::once(b'\n'))) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn the_claim_writer_over_400_calls_is_pinned() {
    let fs = pool();
    let mut rng = Lcg(7);
    let mut j = journal_of_three();
    let mut mark = 0u32;
    let mut answers: Vec<String> = Vec::new();
    for step in 0..400 {
        let c = fs[rng.next(fs.len())].clone();
        let g = fs[rng.next(fs.len())].clone();
        let (a, b) = (PersonId(rng.next(3) as u32), PersonId(rng.next(3) as u32));
        let trouble = rng.next(2) == 0;
        let told = Told {
            heard: match rng.next(4) {
                0 => know::Heard::New,
                1 => know::Heard::Known,
                2 => know::Heard::Doubted,
                _ => know::Heard::Refuted { liar: a },
            },
            new_belief: rng.next(2) == 0,
            contradicted: (rng.next(2) == 0).then_some(know::Held { claim: g.clone(), confidence: kernel::Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(5), worn: 0 }),
        };
        let whole = (rng.next(2) == 0).then(|| g.clone());
        let (place, cause) = ((rng.next(2) == 0).then_some(PlaceId(1)), (rng.next(2) == 0).then_some(EventId(0)));
        match rng.next(9) {
            0 => {
                let id = j.push(Kind::Op, None, "tick", &[]);
                j.set_source_claim(a, &c, id);
            }
            1 => {
                j.learnt_claim(a, &c, whole.as_ref(), "saw", place, &[cause, None]);
            }
            2 => {
                let causes = [cause, rng.next(2).checked_sub(1).map(|_| EventId(0))];
                j.tell_claim(a, b, &c, told, whole.as_ref(), place, causes);
            }
            3 => {
                j.refuted_claim(a, &c, b, whole.as_ref(), place, cause);
            }
            4 => {
                j.rumour_claim(&c, 3, 10, 13, cause);
            }
            5 => {
                // A deed, an incident, a quarrel and a trouble reported by an event.
                let id = j.push(Kind::Deed, None, "deed", &[]).unwrap();
                match rng.next(4) {
                    0 => j.deeds.push((c.clone(), id)),
                    1 => j.incidents.push((c.clone(), id)),
                    2 => j.quarrels.push(((a, b), id)),
                    _ => {
                        j.trouble = Some(id);
                        j.snap = Some(id);
                    }
                }
            }
            6 => j.spoken.push((a, b, c.clone(), "some words".to_string())),
            7 => {
                // A batch of reports of every kind that carries a claim.
                mark += 1;
                let whole_form = whole.clone();
                let (f, g_form) = (c.clone(), g.clone());
                let kinds = vec![
                    What::Learnt { who: a, claim: f.clone(), whole: whole_form.clone(), how: "from:board".into() },
                    What::Seen { who: b, took: g_form.clone(), new: step % 2 == 0 },
                    What::Told { from: a, to: b, claim: f.clone(), told: told.clone(), whole: whole_form.clone() },
                    What::Paper { from: b, to: a, claim: g_form.clone(), told: told.clone() },
                    What::Rumour { claim: f.clone(), by: -2, before: 9, after: 7 },
                    What::Faded { who: a, was: f.clone(), now: whole_form.clone() },
                    What::Entry { id: mark, section: Section::News, claim: whole_form, author: Some(a), backers: vec![b], reward: 4, text: "word".into() },
                    What::Deed { who: b, claim: Some(g_form.clone()), text: "struck".into() },
                    What::Deed { who: b, claim: None, text: "struck".into() },
                    What::GroupTold { id: 1, from: a, to: b, claim: g_form.clone(), told, private: false, primary: true },
                ];
                let list: Vec<Report> = kinds
                    .into_iter()
                    .enumerate()
                    .map(|(i, what)| Report {
                        mark: mark * 20 + i as u32,
                        place,
                        what,
                        because: [if i % 3 == 0 { Cause::Claim(Box::new(g_form.clone())) } else { Cause::Source(a, Box::new(f.clone())) }, if i % 4 == 0 { Cause::Event(EventId(0)) } else { Cause::Claim(Box::new(f.clone())) }],
                    })
                    .collect();
                j.write_reports(&list, trouble);
            }
            _ => {
                let id = j.push(Kind::Op, None, "x", &[]);
                j.trouble = id;
            }
        }
        // The queries, after every call, for four claims.
        let (qf, qg) = (fs[rng.next(fs.len())].clone(), fs[rng.next(fs.len())].clone());
        for q in [qf, qg, c, g] {
            let sources: Vec<Option<EventId>> = (0..4u32).map(|who| j.source_claim(PersonId(who), &q)).collect();
            answers.push(format!("{sources:?} {:?} {:?} {:?} {:?} {}", j.anyone_source_claim(&q), j.deed_event_claim(&q), j.claim_cause_claim(&q, false), j.claim_cause_claim(&q, true), j.said_claim(&q)));
        }
    }
    assert!(j.lines_from(0).len() > 400);
    let lines = j.lines_from(0).to_vec();
    assert_eq!(digest(&lines), PINNED_LINES, "the lines the writer wrote ({} of them)", lines.len());
    assert_eq!(digest(&answers), PINNED_ANSWERS, "what the queries answered");
    // The names the lines carry are the journal's.
    let _ = LogNames { journal: &j };
}

/// Recorded at 4L1f from this code. The same driver over a pool of frames gave the same lines
/// and answers from the old frame code and from the claim code (the oracle test of 3G1b, last
/// run at 4L1f's first step), which is what these two numbers stand on.
const PINNED_LINES: u64 = 17535293033432055238;
const PINNED_ANSWERS: u64 = 6664414915631320745;

#[test]
fn the_report_kinds_without_a_frame_are_written_the_same() {
    let mut j = journal_of_three();
    let list = vec![
        Report { mark: 1, place: None, what: What::Tale { from: PersonId(0), to: PersonId(1), origin: PersonId(2), words: "a \"tale\"".into() }, because: [Cause::None, Cause::None] },
        Report { mark: 2, place: None, what: What::Down { id: 3, why: "old" }, because: [Cause::Snap, Cause::None] },
        Report { mark: 3, place: None, what: What::Read { who: PersonId(1), entries: 4 }, because: [Cause::None, Cause::None] },
        Report { mark: 4, place: None, what: What::Act(Act::Seek { who: PersonId(0), to: PersonId(1) }), because: [Cause::None, Cause::None] },
        Report { mark: 5, place: None, what: What::Op { op: overmind::Op::End, before: 0, after: 1 }, because: [Cause::None, Cause::None] },
    ];
    j.write_reports(&list, false);
    let lines = j.lines_from(0).to_vec();
    assert!(lines.iter().any(|l| l.contains("TALE edda bram origin:cas")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("down e3 why:old")));
    assert!(lines.iter().any(|l| l.contains("SEEK edda bram")));
    assert_eq!(j.marks.len(), 5);
}

#[test]
fn dates_are_counted_from_1970() {
    assert_eq!(civil(0), (1970, 1, 1));
    assert_eq!(civil(20_801), (2026, 12, 14));
}
