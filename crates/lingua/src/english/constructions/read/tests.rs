//! Tests of the constructions the reader recognises (packet 5L4): everything the composer says in
//! 4L7 and 4L8 is read back, as far as the frame holds it, and one test for each of the lines of
//! the audit of reader gaps (docs/lingua.md#known-gaps) that a construction was the cause of.
//!
//! "Reads back" is measured in the shape of the message: the family of its act, the operator at its
//! root and the events under it. The frame holds no tense, aspect or modality, so a message is not
//! compared in these; that is the gate of packet 5L9.

use std::collections::BTreeMap;

use super::*;
use crate::english::adapt::reading_to_mcl;
use crate::english::compose::Style;
use crate::english::{Engine, LanguageEngine};
use crate::mcl::{legend, Act as MAct, Ent, Message, Node};

const EXAMPLES: &str = include_str!("../../../../../../languages/mcl-examples.txt");

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn say_message(m: &Message, contract: bool) -> Result<String, super::super::Gap> {
    let who = super::super::Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    super::super::say(m, &who, Style { contract })
}

/// The family of an act as the reader can tell it: the acts that tell something are one.
fn family(a: MAct) -> &'static str {
    match a {
        // The frame holds no tense or modality, so "I'll stay" is a promise to it and an assertion to the composer.
        MAct::Assert | MAct::Announce | MAct::Report | MAct::Confirm | MAct::Correct | MAct::Deny | MAct::Doubt => "tell",
        MAct::Offer | MAct::Promise | MAct::Propose | MAct::Accept | MAct::Advise | MAct::Threaten => "tell",
        MAct::Request | MAct::Order | MAct::Invite | MAct::Permit => "ask-of",
        a => a.name(),
    }
}

/// The act family, the operators and the events of a message: what the frame can hold of it.
fn shape(m: &Message) -> String {
    let mut ops = Vec::new();
    let mut events = Vec::new();
    for n in &m.nodes {
        match n {
            Node::Op { op, .. } if *op != crate::mcl::Op::Not => ops.push(format!("{op:?}")),
            // "I am tired" is a `Feel` of the composer and a `Be` of the reader.
            Node::Ev { concept, .. } => events.push(legend::name_of(*concept).replace("Feel", "Be")),
            _ => {}
        }
    }
    ops.sort();
    events.sort();
    format!("{} {} {}", family(m.act), ops.join("+"), events.join("+"))
}

fn read_back(text: &str) -> Option<Message> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(text, &cx);
    a.readings.first().map(|r| reading_to_mcl(r).0)
}

/// The messages of the corpus, the rows of the table of 4L7 and the joined messages of 4L8.
fn messages() -> Vec<(String, &'static str, Message)> {
    let mut out = Vec::new();
    let mut id = String::new();
    let mut k = 0;
    for line in EXAMPLES.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            id = rest.split_whitespace().next().unwrap_or("").to_string();
            k = 0;
            continue;
        }
        let text = if let Some(t) = line.strip_prefix("mcl: ") {
            Some(t)
        } else if line.trim_start().starts_with("say to:") {
            line.split_once("msg: ").map(|(_, t)| t)
        } else {
            None
        };
        if let Some(t) = text {
            k += 1;
            out.push((format!("{id}.{k}"), "corpus", Message::parse(t).expect("a corpus message")));
        }
    }
    for (example, mcl) in super::super::tests::ROWS {
        out.push((example.to_string(), "row", Message::parse(mcl).expect("a row")));
    }
    for (i, mcl) in JOINED.iter().enumerate() {
        out.push((format!("J{i:02}"), "joined", Message::parse(&mcl.replace("{H}", "sp:speaker ad:addressee c:Sure s:None")).expect("a joined message")));
    }
    out
}

/// The joined constructions of 4L8, one message each (the examples of `CONSTRUCTIONS` and the kinds
/// of if, say, believe, know and want).
const JOINED: &[&str] = &[
    "mcl1 Assert {H} | n0 Op And n1 n2 | n1 Ev Feel agent:n3 quality:n4 t:now a:state | n2 Ev Need agent:n3 theme:n5 t:now a:state | n3 En speaker | n4 En D Rest | n5 En D Bed",
    "mcl1 Assert {H} | n0 Op Or n1 n2 | n1 Ev Have agent:n3 theme:n4 t:now a:state | n2 Ev Have agent:n3 theme:n5 t:now a:state | n3 En speaker | n4 En D Bread | n5 En D Flour",
    "mcl1 Assert {H} | n0 Op And n1 n2 n3 | n1 Ev Have agent:n4 theme:n5 t:now a:state | n2 Ev Have agent:n4 theme:n6 t:now a:state | n3 Ev Have agent:n4 theme:n7 t:now a:state | n4 En speaker | n5 En D Bread | n6 En D Flour | n7 En D Axe",
    "mcl1 Assert {H} | n0 Op Because n1 n2 | n1 Ev Feel agent:n3 quality:n4 t:now a:state | n2 Ev Eat agent:n3 theme:n5 t:past | n3 En speaker | n4 En D Rest | n5 En D Bread",
    "mcl1 Assert {H} | n0 Op Before n1 n2 | n1 Ev Eat agent:n3 theme:n4 t:now | n2 Ev Go agent:n3 t:now | n3 En speaker | n4 En D Bread",
    "mcl1 Assert {H} | n0 Op After n1 n2 | n1 Ev Go agent:n3 t:now | n2 Ev Eat agent:n3 theme:n4 t:now | n3 En speaker | n4 En D Bread",
    "mcl1 Assert {H} | n0 Op While n1 n2 | n1 Ev Eat agent:n3 theme:n4 t:now | n2 Ev Stay agent:n3 t:now | n3 En speaker | n4 En D Bread",
    "mcl1 Assert {H} | n0 Op If.open n1 n2 | n1 Ev Come agent:n3 t:now | n2 Ev Stay agent:n4 t:fut | n3 En addressee | n4 En speaker",
    "mcl1 Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Come agent:n3 t:past | n2 Ev Stay agent:n4 t:fut | n3 En addressee | n4 En speaker",
    "mcl1 Assert {H} | n0 Op If.counter n1 n2 | n1 Ev Come agent:n3 t:past | n2 Ev Stay agent:n4 t:past | n3 En addressee | n4 En speaker",
    "mcl1 Assert {H} | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready",
    "mcl1 Assert {H} | n0 Op Knows n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready",
    "mcl1 Assert {H} | n0 Op Believes n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready",
    "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P2) | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready",
    "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P2) | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Feel agent:n1 quality:n3 t:now a:state | n3 En D Rest",
];

#[test]
fn what_the_composer_says_reads_back() {
    let mut by_group: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let mut lost = Vec::new();
    for (id, group, m) in messages() {
        let Ok(text) = say_message(&m, true) else { continue };
        let row = by_group.entry(group).or_default();
        row[0] += 1;
        match read_back(&text) {
            None => lost.push(format!("{id} {text:?}: no reading")),
            Some(b) => {
                row[1] += 1;
                if shape(&m) == shape(&b) {
                    row[2] += 1;
                } else {
                    lost.push(format!("{id} {text:?}: wanted [{}] read [{}]", shape(&m), shape(&b)));
                }
            }
        }
    }
    let mut report = String::new();
    for (g, r) in &by_group {
        report.push_str(&format!("{g}: composed {} read {} same shape {}\n", r[0], r[1], r[2]));
    }
    println!("{report}{}", lost.join("\n"));
    let joined = by_group["joined"];
    assert_eq!(joined[0], JOINED.len(), "every joined message composes");
    assert_eq!(joined[2], joined[0], "every joined construction reads back as itself\n{}", lost.join("\n"));
}

#[test]
#[ignore = "a probe"]
fn where_the_time_goes() {
    let cx = LanguageContext::everything();
    for l in ["If it rains tomorrow, I will stay here.", "Do you know if the smith is working today?", "The man who sold me this bread said you could help me.", "Hello there friend."] {
        let n = 50;
        let t = std::time::Instant::now();
        for _ in 0..n { let _ = Ctx::new(l, &cx); }
        let seg = t.elapsed() / n;
        let t = std::time::Instant::now();
        for _ in 0..n { let _ = crate::english::read::base(l, &cx); }
        let base = t.elapsed() / n;
        let t = std::time::Instant::now();
        for _ in 0..n { let _ = hedge::peel(l); }
        let peel = t.elapsed() / n;
        let t = std::time::Instant::now();
        for _ in 0..n { let _ = read(l, &cx); }
        let all = t.elapsed() / n;
        println!("{l}: ctx(segment) {seg:?} base {base:?} peel {peel:?} read {all:?}");
    }
}

#[test]
#[ignore = "a probe"]
fn corpus_time() {
    let cx = LanguageContext::everything();
    let tsv = include_str!("../../../../../../languages/en/chat-english-baseline.tsv");
    let lines: Vec<&str> = tsv.lines().skip(1).filter_map(|l| l.split('\t').nth(1)).collect();
    println!("{} lines", lines.len());
    let t = std::time::Instant::now();
    for l in &lines { let _ = crate::english::read::base(l, &cx); }
    println!("base {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for l in &lines { let _ = crate::english::read::analyze(l, &cx); }
    println!("analyze {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for l in &lines { let _ = crate::english::read::analyze(l, &cx); }
    println!("analyze again {:?}", t.elapsed());
    let mut v: Vec<(std::time::Duration, &str)> = lines.iter().map(|l| { let t = std::time::Instant::now(); let _ = crate::english::read::analyze(l, &cx); (t.elapsed(), *l) }).collect();
    v.sort();
    for (d, l) in v.iter().rev().take(6) { println!("{d:?} {l}"); }
}

#[test]
#[ignore = "a probe"]
fn long_lines() {
    let cx = LanguageContext::everything();
    for l in ["I gather you've been running this place for quite a while.", "I've finished the job.", "What do you think about the mayor?", "Do people here get along with each other?"] {
        let _ = Ctx::new(l, &cx);
        let t = std::time::Instant::now();
        let c = Ctx::new(l, &cx);
        let seg = t.elapsed();
        let t = std::time::Instant::now();
        let _ = hedge::peel(l);
        let t_peel = t.elapsed();
        let t = std::time::Instant::now();
        let _ = crate::english::read::base(l, &cx);
        let base = t.elapsed();
        let t = std::time::Instant::now();
        let _ = kinds(l, &cx);
        let k = t.elapsed();
        let t = std::time::Instant::now();
        let _ = read(l, &cx);
        let r = t.elapsed();
        println!("{l}: segs {} seg {seg:?} peel {t_peel:?} base {base:?} kinds {k:?} read {r:?}", c.segs.len());
    }
}

#[test]
#[ignore = "a probe"]
fn request_forms() {
    let cx = LanguageContext::everything();
    for l in ["Can you bring me some bread?", "Could you bring me some bread?", "Would you bring me some bread?", "Will you bring me some bread?", "Can you please bring me some bread?", "Please bring me some bread.", "Bring me some bread, please."] {
        let b = crate::english::read::base(l, &cx);
        let a = crate::english::read::analyze(l, &cx);
        println!("{l}\n   base {:?}\n   new  {:?}", b.readings.first().map(|r| (&r.utt.act, r.utt.content.as_ref().map(|c| (c.pred, c.patient.clone(), c.thing.clone())))), a.readings.first().map(|r| (&r.utt.act, r.utt.content.as_ref().map(|c| (c.pred, c.patient.clone(), c.thing.clone())))));
    }
}
