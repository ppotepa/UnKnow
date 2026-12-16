//! Tests of the B2 constructions, both ways (packet 6L1): each row of docs/lingua-constructions.tsv
//! at level B2 that the composer writes and the reader reads has a line here, with the message the
//! line means. The test says the message and reads the line back; the two must agree, and the
//! message read must be the same MCL (by its canonical text), not merely the same words.

use super::*;
use crate::english::adapt::reading_to_mcl;
use crate::english::compose::Style;
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Ent, Message};

const TABLE: &str = include_str!("../../../../../docs/lingua-constructions.tsv");

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn said(m: &Message) -> Result<String, Gap> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
    say(m, &who, Style { contract: true })
}

fn read_back(text: &str) -> Option<Message> {
    let cx = LanguageContext::everything();
    Engine.analyze(text, &cx).readings.first().map(|r| reading_to_mcl(r).0)
}

const H: &str = "sp:speaker ad:addressee c:Sure s:None";

/// A row of the table, the line that stands for it, and the message the line means. `{H}` is the header.
struct Case {
    row: &'static str,
    text: &'static str,
    mcl: &'static str,
}

const fn case(row: &'static str, text: &'static str, mcl: &'static str) -> Case {
    Case { row, text, mcl }
}

const CASES: &[Case] = &[
    case("You must be tired.", "You must be tired.", "Assert {H} | n0 Ev Be theme:n1 quality:n2 t:now m:must | n1 En addressee | n2 En D Tired"),
    case("He can't be the mayor.", "The baker can't be the mayor.", "Assert {H} | n0 Ev Be theme:n1 quality:n2 t:now m:can neg | n1 En D Baker given | n2 En D Mayor given"),
    case("That might be the smith.", "The baker may be the smith.", "Assert {H} | n0 Ev Be theme:n1 quality:n2 t:now m:may | n1 En D Baker given | n2 En D Smith given"),
    case("She must have left already.", "You must have started.", "Assert {H} | n0 Ev Start agent:n1 t:past m:must | n1 En addressee"),
    case("I should have come earlier.", "I should have started earlier.", "Assert {H} | n0 Ev Start agent:n1 time:n2 t:past m:should | n1 En speaker | n2 En D Earlier"),
    case("I will be working here next week.", "I'll be eating bread.", "Assert {H} | n0 Ev Eat agent:n1 theme:n2 t:fut a:ong | n1 En speaker | n2 En D Bread"),
    case("By tomorrow I will have finished the work.", "I'll have eaten bread.", "Assert {H} | n0 Ev Eat agent:n1 theme:n2 t:fut a:done | n1 En speaker | n2 En D Bread"),
    case("If I had more money, I would rent a room.", "If I had an axe, I'd cut wood.", "Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Have agent:n3 theme:n4 t:past | n2 Ev Cut agent:n3 theme:n5 t:fut | n3 En speaker | n4 En D Axe | n5 En D Wood"),
    case("If you had told me, I would have come.", "If you'd sold bread, I'd have bought bread.", "Assert {H} | n0 Op If.counter n1 n2 | n1 Ev Sell agent:n3 theme:n5 t:past | n2 Ev Buy agent:n4 theme:n6 t:past | n3 En addressee | n4 En speaker | n5 En D Bread | n6 En D Bread"),
    case("If I had left earlier, I would be at home now.", "If you'd sold bread, I'd buy bread.", "Assert {H} | n0 Op If.counter n1 n2 | n1 Ev Sell agent:n3 theme:n5 t:past | n2 Ev Buy agent:n4 theme:n6 | n3 En addressee | n4 En speaker | n5 En D Bread | n6 En D Bread"),
    case("The baker said he would be here tomorrow.", "The baker said that you'd sell bread tomorrow.", "Report sp:speaker ad:addressee c:Heard s:Told(unknown) | n0 Op Says n1 n2 | n1 En D Baker given | n2 Ev Sell agent:n3 theme:n5 time:n4 t:fut | n3 En addressee | n4 En D Tomorrow | n5 En D Bread"),
    case("I wonder whether the shop is open.", "I wonder whether the shop is ready.", "Assert {H} | n0 Op AsksWhether n1 n2 | n1 En speaker | n2 Ev Be theme:n3 quality:n4 | n3 En D Shop given | n4 En D Ready"),
];

/// The message of a case.
fn message(c: &Case) -> Message {
    Message::parse(&format!("mcl1 {}", c.mcl.replace("{H}", H))).unwrap_or_else(|e| panic!("{}: {e:?}", c.text))
}

/// The same line in full ("I'd eaten" as "I had eaten") for the reader, which must not depend on a contraction.
fn said_in_full(m: &Message) -> Result<String, Gap> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
    say(m, &who, Style { contract: false })
}

#[test]
fn every_case_is_valid_and_composes_its_line() {
    for c in CASES {
        let m = message(c);
        m.validate().unwrap_or_else(|e| panic!("{}: {e:?}", c.text));
        assert_eq!(said(&m).as_deref(), Ok(c.text), "{}", c.row);
    }
}

#[test]
fn every_case_reads_back_as_the_same_mcl() {
    let mut wrong = Vec::new();
    for c in CASES {
        let m = message(c);
        for line in [Some(c.text.to_string()), said_in_full(&m).ok()].into_iter().flatten() {
            match read_back(&line) {
                Some(r) if r.spell() == m.spell() => {}
                other => wrong.push(format!("{line}\n   want {}\n   got  {:?}", m.spell(), other.map(|r| r.spell()))),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[ignore = "a probe"]
fn probe_cases() {
    for c in CASES {
        let m = message(c);
        let r = read_back(c.text);
        let same = r.as_ref().map(|r| r.spell() == m.spell());
        println!("{}\n   say  {:?}\n   read {}", c.text, said(&m), if same == Some(true) { "SAME".to_string() } else { format!("{:?}", r.map(|r| r.spell())) });
    }
}