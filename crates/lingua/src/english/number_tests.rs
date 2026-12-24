//! Number, "here" and "there", and frequency (docs/lingua.md 19.6): a plural with no number survives the round trip,
//! "here" is the place of the talk, and "often" and "how often" are read.

use super::adapt::{mcl_to_plan, reading_to_mcl};
use super::reference::{Kind, Mention};
use super::say::{Np, Say};
use super::{Act, Concept as C, Engine, LanguageContext, LanguageEngine};
use crate::mcl::{self, Message};

/// The message the reader makes of the first reading of a line.
fn read(cx: &LanguageContext, line: &str) -> Message {
    let a = Engine.analyze(line, cx);
    let r = a.readings.first().unwrap_or_else(|| panic!("no reading for {line:?}"));
    reading_to_mcl(r).0
}

/// The line the composer says of a message.
fn worded(m: &Message) -> String {
    super::frame::worded(m).unwrap_or_else(|| panic!("not worded: {}", m.spell()))
}

fn has_plural(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, mcl::Node::En(mcl::Ent::Desc { qualities, .. }) if qualities.iter().any(|q| mcl::legend::name_of(*q) == "Plural")))
}

fn here(id: u32) -> LanguageContext {
    LanguageContext { here: Some(id), ..LanguageContext::everything() }
}

fn spoken_of(id: u32) -> Mention {
    Mention { kind: Kind::Place, concept: C::Market, name: None, id: Some(id), coins: None, plural: false, said: None, quality: None, ago: 0 }
}

#[test]
fn the_four_lines_of_number() {
    let cx = LanguageContext::everything();
    // "Where can I buy apples?": the reader marks the plural, the composer says it back, the answer keeps it.
    let ask = read(&cx, "Where can I buy apples?");
    assert!(has_plural(&ask), "{}", ask.spell());
    assert_eq!(worded(&ask), "Where can I buy apples?");
    let sells = Say::new(Act::Assert, C::Sell).agent(Np::Name("Jola Marler".into())).thing(Np::Bare(C::Apple)).place(Np::Name("Market Square".into()));
    let said = Engine.realize(&sells.plan(), &cx).text;
    assert!(said.contains("Jola Marler sells apples at Market Square"), "{said}");
    // "Who sells apples?"
    let who = read(&cx, "Who sells apples?");
    assert!(has_plural(&who));
    assert_eq!(worded(&who), "Who sells apples?");
    let said = Engine.realize(&Say::new(Act::Assert, C::Sell).agent(Np::Name("Jola Marler".into())).thing(Np::Bare(C::Apple)).plan(), &cx).text;
    assert!(said.contains("Jola Marler sells apples") && !said.contains("an apple"), "{said}");
    // "Do you have any apples?" is read as the plural ("any" is no part of MCL) and answered "I don't have apples."
    let any = read(&cx, "Do you have any apples?");
    assert!(has_plural(&any));
    let none = Engine.realize(&Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Apple)).no().plan(), &cx).text;
    assert_eq!(none, "I don't have apples.");
    // "Who sells an axe?" keeps the singular
    let axe = read(&cx, "Who sells an axe?");
    assert!(!has_plural(&axe), "{}", axe.spell());
    assert_eq!(worded(&axe), "Who sells an axe?");
    let said = Engine.realize(&Say::new(Act::Assert, C::Sell).agent(Np::Name("Vad Venner".into())).thing(Np::A(C::Axe)).plan(), &cx).text;
    assert!(said.contains("sells an axe"), "{said}");
}

#[test]
fn a_plural_goes_through_a_message_and_back_by_the_plan() {
    let cx = LanguageContext::everything();
    for (text, want) in [
        ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Want agent:n1 theme:n2 | n1 En speaker | n2 En D Apple q:Plural", "I want apples."),
        ("mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En D Apple q:Plural", "some apples"),
    ] {
        let m = Message::parse(text).unwrap();
        assert_eq!(m.validate(), Ok(()));
        let (plan, lost) = mcl_to_plan(&m);
        assert!(lost.0.is_empty(), "{lost:?}");
        let said = Engine.realize(&plan.unwrap(), &cx).text;
        assert!(said.contains(want), "{said}");
        assert!(!said.contains("an apple"), "{said}");
    }
}

#[test]
fn a_message_without_a_plural_keeps_its_bytes_and_text() {
    // The legend only grew at its end: the rows before keep their numbers, so no old byte moves.
    for (i, name) in [(0u16, "Be"), (231, "LoreSkill"), (326, "Nearest"), (327, "Plural"), (328, "Often"), (329, "Daily")] {
        assert_eq!(mcl::legend::name_of(mcl::Concept(i)), name);
    }
    let cx = LanguageContext::everything();
    for (line, text) in [
        ("Who sells an axe?", "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En asked | n2 En D Axe"),
        ("I would like two loaves please.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Want agent:n1 theme:n2 | n1 En speaker | n2 En D Bread x2"),
        ("I need loaves.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 | n1 En speaker | n2 En D Bread"),
    ] {
        let (m, want) = (crate::mcl::implied::fill(read(&cx, line)), crate::mcl::implied::fill(Message::parse(text).unwrap()));
        assert_eq!(m.spell(), want.spell(), "{line}");
        assert_eq!(want.to_bytes(), m.to_bytes(), "{line}");
    }
    // The bytes of a description without the mark are those of version 2 written before the mark: concept, flags 0, no quality.
    let axe = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En asked | n2 En D Axe").unwrap();
    let plain = axe.to_bytes();
    assert_eq!(plain, [2, 0, 18, 0, 5, 4, 5, 3, 0, 14, 2, 0, 1, 2, 2, 0, 0, 0, 0, 2, 7, 2, 9, 95, 0, 0, 0]);
    let marked = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En asked | n2 En D Axe q:Plural").unwrap().to_bytes();
    // the mark is one quality: a count byte of one and the two bytes of its number
    assert_eq!(marked.len(), plain.len() + 2);
}

#[test]
fn a_plural_round_trips_through_bytes_and_text() {
    let cx = LanguageContext::everything();
    for line in ["Where can I buy apples?", "Who sells apples?", "Do you have any apples?"] {
        let m = read(&cx, line);
        assert!(has_plural(&m), "{line}");
        assert_eq!(Message::from_bytes(&m.to_bytes()).unwrap(), m, "bytes of {line}");
        assert_eq!(Message::parse(&m.spell()).unwrap(), m, "text of {line}");
        assert!(m.spell().contains("D Apple q:Plural"), "{}", m.spell());
    }
    // a plural is not the singular
    let one = read(&cx, "Who sells an apple?");
    let many = read(&cx, "Who sells apples?");
    assert_ne!(one, many);
}

#[test]
fn here_is_the_place_of_the_talk_when_the_context_has_it() {
    let m = read(&here(7), "Was I here yesterday?");
    assert_eq!(
        m.spell(),
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L7 | n3 En D Yesterday"
    );
    let m = read(&here(7), "Do I come here often?");
    assert!(m.spell().contains("Ev Come agent:n1 goal:n2") && m.spell().contains("n2 En L7"), "{}", m.spell());
    // with no place the line stays as it was read: no place of the talk is made up
    let none = read(&LanguageContext::everything(), "Was I here yesterday?");
    assert!(!none.spell().contains("L7") && !none.spell().contains(" En L"), "{}", none.spell());
}

#[test]
fn there_is_the_place_last_spoken_of() {
    let mut cx = LanguageContext::everything();
    cx.mentions.insert(0, spoken_of(9));
    let m = read(&cx, "Do I go there?");
    assert!(m.spell().contains("n2 En L9"), "{}", m.spell());
    // the one spoken of last: a place of the talk before an older one
    cx.mentions.insert(0, spoken_of(11));
    let m = read(&cx, "Was I there yesterday?");
    assert!(m.spell().contains("place:n2") && m.spell().contains("n2 En L11"), "{}", m.spell());
    // nothing spoken of: "there" stays unread, as before
    let none = read(&LanguageContext::everything(), "Do I go there?");
    assert!(!none.spell().contains(" En L"), "{}", none.spell());
}

#[test]
fn often_and_how_often() {
    let cx = here(7);
    let often = read(&cx, "Do I come here often?");
    assert_eq!(
        often.spell(),
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:now | n1 En speaker | n2 En L7 | n3 En D Often"
    );
    assert_eq!(worded(&often), "Do I come there often?");
    let how = read(&cx, "How often do I come here?");
    assert_eq!(
        how.spell(),
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Come agent:n1 goal:n2 time:n3 a:hab | n1 En speaker | n2 En L7 | n3 En asked"
    );
    assert_eq!(worded(&how), "How often do I come there?");
    let daily = read(&cx, "Do I come here every day?");
    assert!(daily.spell().contains("D Daily"), "{}", daily.spell());
    assert_eq!(worded(&daily), "Do I come there every day?");
    for m in [&often, &how, &daily] {
        assert_eq!(Message::from_bytes(&m.to_bytes()).unwrap(), *m);
        assert_eq!(Message::parse(&m.spell()).unwrap(), *m);
    }
    // a plain question about when stays a question about when
    let when = read(&cx, "When do I come here?");
    assert!(!when.spell().contains("a:hab"), "{}", when.spell());
}

// ---- R5.1 S1.6: a count is a count, and one the message cannot hold is no count (O04.02) ----

#[test]
fn a_count_that_fits_is_kept_and_one_that_overflows_is_never_narrowed_into_another_count() {
    let cx = LanguageContext::everything();
    // Controls: the number is the count of the thing, and a number of another thing is another count.
    for (line, want) in [("I need 300 loaves.", "Bread x300"), ("I need two loaves.", "Bread x2"), ("I need 65535 loaves.", "Bread x65535")] {
        let m = read(&cx, line);
        assert!(m.spell().contains(want), "{line}: {}", m.spell());
    }
    // 65536 and 70000 are past the count of a message (16 bits): wrapping them would say 0 and 4464 loaves.
    for line in ["I need 65536 loaves.", "I need 70000 loaves.", "I need 99999999999 loaves."] {
        for r in &Engine.analyze(line, &cx).readings {
            let spelled = reading_to_mcl(r).0.spell();
            for wrapped in ["Bread x0", "Bread x4464"] {
                assert!(!spelled.contains(wrapped), "{line} was narrowed: {spelled}");
            }
        }
    }
}
