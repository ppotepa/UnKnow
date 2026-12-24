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
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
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
    assert_eq!(said(&bread("Guess"), Register::Plain), "I guess the bread is ready.");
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
    // "It seems that" is itself the hedge, so no further hedge follows it.
    let inferred_think = "mcl1 Assert sp:speaker ad:addressee c:Think s:Inferred | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
    assert_eq!(said(inferred_think, Register::Plain), "It seems that the bread is ready.");
    // With a hedge: what one saw keeps it as a tail; a named teller carries the doubt, so no tail follows.
    let told_think = "mcl1 Assert sp:speaker ad:addressee c:Think s:Told(name:0) | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready | names Mara";
    assert_eq!(said(told_think, Register::Plain), "Mara told me that the bread is ready.");
    let saw_guess = "mcl1 Assert sp:speaker ad:addressee c:Guess s:Saw | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
    assert_eq!(said(saw_guess, Register::Plain), "I saw that the bread is ready, I guess.");
    let saw_dontknow = "mcl1 Assert sp:speaker ad:addressee c:DontKnow s:Saw | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
    assert_eq!(said(saw_dontknow, Register::Plain), "I saw that the bread is ready, I'm not sure.");
    // A heard certainty adds nothing to a told source: the source already says it was heard.
    let told_heard = "mcl1 Assert sp:speaker ad:addressee c:Heard s:Told(name:0) | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready | names Mara";
    assert_eq!(said(told_heard, Register::Plain), "Mara told me that the bread is ready.");
    // Sure with a told source has no tail.
    let told_sure = "mcl1 Assert sp:speaker ad:addressee c:Sure s:Told(name:0) | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready | names Mara";
    assert_eq!(said(told_sure, Register::Plain), "Mara told me that the bread is ready.");
    // The clause of a source in a case that is a pronoun ("he's there").
    let there = "mcl1 Assert sp:speaker ad:addressee c:Sure s:Saw | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En P7 | n2 En L4";
    assert_eq!(said(there, Register::Plain), "I saw that he's there.");
}

/// Checks the eight acts that have families (greet, farewell, thank, apologise, accept, refuse,
/// request, offer), not every act of the legend: each has all four registers, its plain row is
/// its own formula (or a template with a slot for the verb phrase), and each certainty and each
/// source has its wording.
#[test]
fn family_acts_have_every_register() {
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

#[test]
fn bare_formulas_contract_except_polite() {
    // Plain and warm (and curt) contract as the rest of compose does; polite keeps full forms.
    let apologise = "mcl1 Apologise sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(apologise, Register::Warm), "I'm so sorry.");
    assert_eq!(said(apologise, Register::Polite), "I am very sorry.");
    let refuse = "mcl1 Refuse sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(refuse, Register::Warm), "I'm afraid not.");
    assert_eq!(said(refuse, Register::Polite), "No, thank you.");
    let accept = "mcl1 Accept sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(accept, Register::Warm), "Yes, I'd love to.");
    let greet = "mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(greet, Register::Plain), "Hello.");
    assert_eq!(said(greet, Register::Warm), "Hello, it's good to see you.");
    assert_eq!(said(greet, Register::Polite), "Good day.");
    let farewell = "mcl1 Farewell sp:speaker ad:addressee c:Sure s:None | n0 En unknown";
    assert_eq!(said(farewell, Register::Polite), "Goodbye.");
    // With no contraction asked for, the warm formula keeps its full forms.
    let m = Message::parse(apologise).unwrap();
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    let full = Style { contract: false };
    assert_eq!(say_in(&m, &who, full, Register::Warm).unwrap(), "I am so sorry.");
}

#[test]
fn every_certainty_has_its_wording_of_a_statement() {
    // The hedge of each level, in the plain register: the rule is the table's, not a case per line.
    for (c, want) in [
        ("Sure", "The bread is ready."),
        ("Think", "I think the bread is ready."),
        ("Guess", "I guess the bread is ready."),
        ("Heard", "I heard that the bread is ready."),
        ("DontKnow", "I don't know if the bread is ready."),
    ] {
        assert_eq!(said(&bread(c), Register::Plain), want, "{c}");
    }
}

#[test]
fn not_knowing_is_said_by_its_content_whatever_the_certainty_is_called() {
    // "I don't know where the smith is." under DontKnow, and the same words under Sure: the
    // certainty adds no hedge to a content that already denies knowing.
    for c in ["DontKnow", "Sure"] {
        let m = format!(
            "mcl1 Assert sp:speaker ad:addressee c:{c} s:None | n0 Op Not n1 | n1 Op Knows n2 n3 | n2 En speaker | n3 Op AsksFor.place n2 n4 | n4 Ev Be theme:n5 place:n6 t:now a:state | n5 En D Smith given | n6 En unknown"
        );
        assert_eq!(said(&m, Register::Plain), "I don't know where the smith is.", "{c}");
    }
    let what = "mcl1 Assert sp:speaker ad:addressee c:DontKnow s:None | n0 Op Not n1 | n1 Op Knows n2 n3 | n2 En speaker | n3 Op AsksFor.theme n2 n4 | n4 Ev Look agent:n2 theme:n5 t:now a:ong | n5 En unknown";
    assert_eq!(said(what, Register::Plain), "I don't know what I'm looking for.");
}

#[test]
fn the_name_of_the_speaker_is_the_name_the_world_gives() {
    let m = Message::parse("mcl1 Introduce sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Name of:n1").unwrap();
    let tomas = |e: &Ent| (*e == Ent::Speaker).then(|| "Tomas".to_string());
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &tomas };
    assert_eq!(say_in(&m, &who, ON, Register::Plain).unwrap(), "My name is Tomas.");
    // a world that names no one: a gap, as before
    let none = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
    assert!(say_in(&m, &none, ON, Register::Plain).is_err());
}

/// The English of a message with no contractions.
fn whole(text: &str) -> String {
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    say_in(&m, &who, Style { contract: false }, Register::Plain).unwrap_or_else(|g| panic!("{text}: {g:?}"))
}

#[test]
fn a_standing_liking_is_of_the_kind() {
    assert_eq!(whole("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Fish"), "I like fish.");
    assert_eq!(whole("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Apple"), "I sell apples.");
}

#[test]
fn anger_has_someone() {
    let line = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 patient:n2 quality:n3 t:now a:state | n1 En speaker | n2 En addressee | n3 En D Angry";
    assert_eq!(whole(line), "I am angry with you.");
}

#[test]
fn born_and_left() {
    let born = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Born agent:n1 place:n2 t:past | n1 En speaker | n2 En name:0 | names Ravmere";
    assert_eq!(whole(born), "I was born in Ravmere.");
    let left = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Leave agent:n1 source:n2 t:past | n1 En speaker | n2 En name:0 | names Ravmere";
    assert_eq!(whole(left), "I left Ravmere.");
}

#[test]
fn a_named_dweller_agrees_the_verb() {
    let line = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En name:0 | n2 En name:1 | names Malin Marler,Marler house";
    assert_eq!(whole(line), "Malin Marler lives at the Marler house.");
}

/// What `Engine.realize` words for a plan of the town.
fn realized(plan: &crate::english::SpeechPlan) -> String {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    Engine.realize(plan, &LanguageContext::everything()).text
}

#[test]
fn a_line_with_one_wording_is_worded_so_from_the_plan_too() {
    use crate::concepts::Concept;
    use crate::acts::Act as Said;
    use crate::marks::Det;
    use crate::say::{Np, Say};
    let alive = |kin| Say::new(Said::AskIf, Concept::Live).agent(Np::Det(kin, Det::Your, None)).plan();
    assert_eq!(realized(&alive(Concept::Father)), "Is your father still alive?");
    assert_eq!(realized(&alive(Concept::Parent)), "Is your parent still alive?");
    let spear = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Spear given | n2 En D Better";
    assert_eq!(said(spear, Register::Plain), "The spear is better.");
    assert_eq!(said(spear, Register::Curt), "The spear.");
    let greeted = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Greet agent:n1 t:past | n1 En speaker";
    assert_eq!(said(greeted, Register::Plain), "I said hello.");
}
