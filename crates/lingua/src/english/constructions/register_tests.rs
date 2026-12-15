//! Tests of registers, certainty and source as wording (packet 4L9).

use super::register::{formula, register_name, rows, template};
use super::*;
use crate::english::compose::Style;
use crate::english::Register;
use crate::mcl::{Act, Certainty, Ent, Message};

const ON: Style = Style { contract: true };
const REGISTERS: [Register; 4] = [Register::Plain, Register::Warm, Register::Curt, Register::Polite];

/// The sex of the people of the tests: odd ids are men, even ids women.
fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

/// The English of a message in a register, with contractions.
fn said(text: &str, reg: Register) -> String {
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity };
    say_in(&m, &who, ON, reg).unwrap_or_else(|g| panic!("{text}: {g:?}"))
}

/// The statement "The bread is ready." with the certainty given by name.
fn bread(certainty: &str) -> String {
    format!("mcl1 Assert sp:speaker ad:addressee c:{certainty} s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready")
}

#[test]
fn four_registers() {
    // One request, "Can you give me bread?", in each of the four registers.
    let request = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 m:can | n1 En addressee | n2 En D Bread | n3 En speaker";
    assert_eq!(said(request, Register::Plain), "Can you give me bread?");
    assert_eq!(said(request, Register::Warm), "Could you please give me bread?");
    assert_eq!(said(request, Register::Curt), "Give me bread.");
    assert_eq!(said(request, Register::Polite), "Would you be so kind as to give me bread?");
    // An offer, "I can help you.", in the four registers.
    let offer = "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Aid agent:n1 recipient:n2 m:can | n1 En speaker | n2 En addressee";
    assert_eq!(said(offer, Register::Plain), "I can help you.");
    assert_eq!(said(offer, Register::Warm), "I'd be glad to help you.");
    assert_eq!(said(offer, Register::Curt), "I'll help you.");
    assert_eq!(said(offer, Register::Polite), "Would you like me to help you?");
}

#[test]
fn five_certainties() {
    // The five certainties of the legend, in the plain register.
    assert_eq!(said(&bread("Sure"), Register::Plain), "The bread is ready.");
    assert_eq!(said(&bread("Think"), Register::Plain), "I think the bread is ready.");
    assert_eq!(said(&bread("Heard"), Register::Plain), "I heard that the bread is ready.");
    assert_eq!(said(&bread("Guess"), Register::Plain), "Probably the bread is ready.");
    assert_eq!(said(&bread("DontKnow"), Register::Plain), "I don't know if the bread is ready.");
    // The same five in the polite register, where the hedges are worded differently.
    assert_eq!(said(&bread("Sure"), Register::Polite), "The bread is ready.");
    assert_eq!(said(&bread("Think"), Register::Polite), "I believe the bread is ready.");
    assert_eq!(said(&bread("Heard"), Register::Polite), "I've been told that the bread is ready.");
    assert_eq!(said(&bread("Guess"), Register::Polite), "It's possible that the bread is ready.");
    assert_eq!(said(&bread("DontKnow"), Register::Polite), "I'm not certain whether the bread is ready.");
}

#[test]
fn source_is_worded() {
    let told = |source: &str| {
        format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:{source} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready | names Mara")
    };
    // A told-by source names the one who told: "<name> told me that ...".
    assert_eq!(said(&told("Told(name:0)"), Register::Plain), "Mara told me that the bread is ready.");
    let told_person = "mcl1 Assert sp:speaker ad:addressee c:Sure s:Told(P4) | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
    assert_eq!(said(told_person, Register::Plain), "She told me that the bread is ready.");
    // The other sources, each with its wording.
    let source = |s: &str| format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:{s} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready");
    assert_eq!(said(&source("Saw"), Register::Plain), "I saw that the bread is ready.");
    assert_eq!(said(&source("Inferred"), Register::Plain), "It seems that the bread is ready.");
    assert_eq!(said(&source("Rumour"), Register::Plain), "They say that the bread is ready.");
    // A source of the speaker's own doing has no wording.
    assert_eq!(said(&source("Did"), Register::Plain), "The bread is ready.");
    // A source says how the speaker knows, so a hedge is left out with it.
    let inferred_think = "mcl1 Assert sp:speaker ad:addressee c:Think s:Inferred | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
    assert_eq!(said(inferred_think, Register::Plain), "It seems that the bread is ready.");
    // The clause of a source in a case that is a pronoun ("he's there").
    let there = "mcl1 Assert sp:speaker ad:addressee c:Sure s:Saw | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En P7 | n2 En L4";
    assert_eq!(said(there, Register::Plain), "I saw that he's there.");
}

#[test]
fn every_family_has_every_register() {
    let act_keys: Vec<&'static str> = {
        let mut keys: Vec<&'static str> = Vec::new();
        for r in rows().filter(|r| r.area == "act") {
            if !keys.contains(&r.key) {
                keys.push(r.key);
            }
        }
        keys
    };
    assert!(act_keys.len() >= 8, "only {} families", act_keys.len());
    for key in &act_keys {
        let act = Act::ALL.iter().find(|a| a.name().eq_ignore_ascii_case(key)).unwrap_or_else(|| panic!("{key} is not an act"));
        for reg in REGISTERS {
            assert!(template("act", act.name(), reg).is_some(), "{key} has no {}", register_name(reg));
        }
        // The plain row is the act's own formula, or a template with a slot for the verb phrase.
        let plain = template("act", act.name(), Register::Plain).unwrap();
        if plain.contains("{vp}") {
            assert!(matches!(act, Act::Request | Act::Offer), "{key} has a verb phrase");
        } else {
            let bare = shapes().into_iter().find(|s| s.act == *act).unwrap().bare;
            assert_eq!(plain, bare, "{key}: the plain row is the formula");
        }
    }
    for c in Certainty::ALL.into_iter().filter(|c| *c != Certainty::Sure) {
        for reg in REGISTERS {
            let t = template("certainty", c.name(), reg).unwrap_or_else(|| panic!("{} has no {}", c.name(), register_name(reg)));
            assert!(t.contains("{cl}"), "{}", c.name());
        }
    }
    for key in ["saw", "told", "rumour", "inferred"] {
        assert!(template("source", key, Register::Plain).is_some(), "{key}");
    }
}

#[test]
fn formulas_of_other_greetings_do_not_change() {
    // "Good morning." is not the family of "Hello.", so no register changes it.
    let morning = "mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En D Morning";
    for reg in REGISTERS {
        assert_eq!(said(morning, reg), "Good morning.", "{}", register_name(reg));
    }
    let thanks = "mcl1 Thank sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(thanks, Register::Plain), "Thank you.");
    assert_eq!(said(thanks, Register::Warm), "Thank you so much.");
    assert_eq!(said(thanks, Register::Curt), "Thanks.");
    assert_eq!(said(thanks, Register::Polite), "Thank you very much.");
    assert_eq!(formula(Act::Refuse, "No.", Register::Warm), "I am afraid not.");
    assert_eq!(formula(Act::Greet, "Good morning.", Register::Curt), "Good morning.");
}
