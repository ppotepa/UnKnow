//! A quality of the legend with an adjective in the lexicon and no variant of `Quality` is read and said from data (packet S3).

use super::*;
use crate::english::{speech, Engine, LanguageContext, LanguageEngine, Variation};

const HEAD: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | ";

fn message(act_head: &str, body: &str) -> Message {
    Message::parse(&format!("{act_head}{body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"))
}

fn said(m: &Message) -> Option<String> {
    speech::realize_message(m, Register::Plain, &LanguageContext::everything(), Variation::default(), 0).map(|r| r.text)
}

fn asked(line: &str) -> Message {
    let a = Engine.analyze(line, &LanguageContext::everything());
    speech::heard(a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"))).0
}

/// The twelve of S3 and ten of B3 part 3.
const THIRTEEN: [&str; 22] = ["Brave", "Clever", "Wise", "Beautiful", "Pretty", "Gentle", "Polite", "Friendly", "Lazy", "Stupid", "Ugly", "Foolish", "Tall", "Strong", "Weak", "Sweet", "Calm", "Tasty", "Dead", "Rare", "Terrible", "Perfect"];

fn be(subject: &str, q: &str, neg: bool) -> Message {
    let n = if neg { " neg" } else { "" };
    message(HEAD, &format!("n0 Ev Be theme:n1 quality:n2 t:now a:state{n} | n1 En {subject} | n2 En D {q}"))
}

#[test]
fn a_quality_with_no_variant_is_said_in_four_shapes_positive_and_negated() {
    for q in THIRTEEN {
        let w = q.to_lowercase();
        assert_eq!(said(&be("speaker", q, false)).as_deref(), Some(format!("I am {w}.").as_str()));
        assert_eq!(said(&be("speaker", q, true)).as_deref(), Some(format!("I am not {w}.").as_str()));
        assert_eq!(said(&be("addressee", q, false)).as_deref(), Some(format!("You are {w}.").as_str()));
        assert_eq!(said(&be("addressee", q, true)).as_deref(), Some(format!("You aren't {w}.").as_str()));
        let named = message(HEAD, &format!("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En name:0 | n2 En D {q} | names Fana"));
        assert_eq!(said(&named).as_deref(), Some(format!("Fana is {w}.").as_str()));
        let ask = message("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | ", &format!("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D {q}"));
        assert_eq!(said(&ask).as_deref(), Some(format!("Are you {w}?").as_str()));
    }
}

#[test]
fn are_you_x_is_read_with_the_quality_x() {
    for q in THIRTEEN {
        let m = asked(&format!("Are you {}?", q.to_lowercase()));
        let want = message("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | ", &format!("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D {q}"));
        assert_eq!(m, want, "{q}");
    }
}

#[test]
fn the_plan_of_such_a_quality_keeps_its_message() {
    let t = crate::tongues::english();
    for q in THIRTEEN {
        let m = be("speaker", q, false);
        let plan = t.plan_of(&m, Register::Plain).expect("a plan");
        assert!(t.preserves_plan(&m, &plan), "{q}");
    }
}
