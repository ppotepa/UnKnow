//! Questions and statements about a shared past, round 2 (docs/lingua.md 18.6, 19.6): the gaps of the last measurement,
//! the new forms, and the composer saying the same events back in the past.

use super::adapt::reading_to_mcl;
use super::{Engine, LanguageContext, LanguageEngine, Register, Variation};
use crate::mcl::Message;

const HERE: u32 = 7;

fn cx_here() -> LanguageContext {
    LanguageContext { here: Some(HERE), ..LanguageContext::everything() }
}

/// The first reading of a line as the dialogue lab prints it, on one line.
fn spelled(cx: &LanguageContext, line: &str) -> String {
    let a = Engine.analyze(line, cx);
    let r = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
    reading_to_mcl(r).0.spell().replace('\n', " ")
}

fn check(cx: &LanguageContext, rows: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (line, want) in rows {
        let want = format!("mcl1 {want}").replace("c:DontKnow", "c:Sure");
        // a question read by a row says "I do not know"; the older reader of memory said "sure"
        let got = spelled(cx, line).replace("c:DontKnow", "c:Sure");
        if got != want {
            wrong.push(format!("{line}\n   got  {got}\n   want {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const Q: &str = "sp:speaker ad:addressee c:Sure s:None";

fn ask_if(rest: &str) -> String {
    format!("AskIf {Q} | {rest}")
}

fn ask_wh(rest: &str) -> String {
    format!("AskWh {Q} | {rest}")
}

#[test]
fn the_gaps_of_the_last_measurement_read_to_their_messages() {
    let rows: Vec<(&str, String)> = vec![
        ("Do you know who I am?", ask_if("n0 Ev Know agent:n1 topic:n2 | n1 En addressee | n2 En speaker")),
        ("Do you know me?", ask_if("n0 Ev Know agent:n1 topic:n2 | n1 En addressee | n2 En speaker")),
        ("What did you say?", "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked".to_string()),
        ("What did you say yesterday?", ask_wh("n0 Ev Say agent:n1 time:n2 topic:n3 t:past | n1 En addressee | n2 En D Yesterday | n3 En asked")),
        ("Did I pay you?", "AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En speaker | n2 En addressee".to_string()),
        ("Did anyone come in today?", ask_if("n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En D Person | n2 En L7 | n3 En D Today")),
    ];
    let rows: Vec<(&str, &str)> = rows.iter().map(|(l, m)| (*l, m.as_str())).collect();
    check(&cx_here(), &rows);
}

#[test]
fn the_new_forms_read_as_the_matching_forms() {
    let seen_me = ask_if("n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En speaker");
    let rows: Vec<(&str, String)> = vec![
        ("Have you seen me around?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now a:done | n1 En addressee | n2 En speaker".to_string()),
        ("Have you seen me before?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now a:done | n1 En addressee | n2 En speaker".to_string()),
        ("Did you notice me earlier?", seen_me),
        ("Do you recall me?", ask_if("n0 Ev Remember agent:n1 topic:n2 | n1 En addressee | n2 En speaker")),
        ("Did we speak before?", ask_if("n0 Ev Talk agent:n1 recipient:n2 t:past | n1 En speaker | n2 En addressee")),
        ("Have we spoken before?", ask_if("n0 Ev Talk agent:n1 recipient:n2 t:past | n1 En speaker | n2 En addressee")),
        ("Have I been here before?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:done | n1 En speaker | n2 En L7".to_string()),
        ("Was I here before?", ask_if("n0 Ev Be theme:n1 place:n2 t:past | n1 En speaker | n2 En L7")),
        ("When was I last here?", ask_wh("n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L7 | n3 En asked")),
        ("Did I come here yesterday?", ask_if("n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En speaker | n2 En L7 | n3 En D Yesterday")),
        ("What did we talk about?", ask_wh("n0 Ev Talk agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked")),
        ("Who did you talk to today?", ask_wh("n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today")),
        ("Did you sell anything today?", "AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En D Thing | n3 En D Today".to_string()),
        ("What did you sell today?", ask_wh("n0 Ev Sell agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today")),
        ("Who came in this morning?", ask_wh("n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En asked | n2 En L7 | n3 En D Morning x1 given")),
        ("Did I tell you about the boar?", ask_if("n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Boar given")),
        ("Did you hear about the boar?", ask_if("n0 Ev Hear agent:n1 topic:n2 t:past | n1 En addressee | n2 En D Boar given")),
        ("Did Alta buy bread from you?", ask_if("n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En name:0 | n2 En D Bread | n3 En addressee | names Alta")),
        ("Have you seen Alta today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:now a:done | n1 En addressee | n2 En name:0 | n3 En D Today | names Alta".to_string()),
    ];
    let rows: Vec<(&str, &str)> = rows.iter().map(|(l, m)| (*l, m.as_str())).collect();
    check(&cx_here(), &rows);
}

#[test]
fn the_questions_of_the_place_need_the_place_of_the_talk() {
    // with no `here` the place is not known: "here" is left to the older reader, as it was
    let none = LanguageContext::everything();
    for line in ["Have I been here before?", "Was I here before?", "When was I last here?"] {
        let a = Engine.analyze(line, &none);
        let s = a.readings.first().map(|r| reading_to_mcl(r).0.spell()).unwrap_or_default();
        // a construction may read it: the place is then unknown, never an invented one
        assert!(!s.contains("Ev Be theme:n1 place:n2 t:past") || s.contains("n2 En unknown"), "{line}: {s}");
    }
    // anyone who came in with no place known: the goal is unknown, as it was
    let s = spelled(&none, "Did anyone come in today?");
    assert!(s.contains("goal:n2") && s.contains("En unknown") && s.contains("En D Person"), "{s}");
}

#[test]
fn a_line_with_a_word_more_is_still_not_taken_whole() {
    for line in ["Did anyone come in today at noon?", "Who came in this morning with Alta?", "Did you sell anything to the baker today?", "Did I pay you ten coins?"] {
        let a = super::recall::read_in(line, Some(HERE));
        assert!(a.is_none(), "{line}");
    }
}

/// What the composer says of a message in the town's voice, in a talk held at the place `HERE`.
fn said(m: &Message) -> String {
    super::speech::realize_message(m, Register::Plain, &cx_here(), Variation::default(), 0)
        .unwrap_or_else(|| panic!("not worded: {}", m.spell()))
        .text
}

#[test]
fn the_composer_says_the_events_in_the_past_and_the_reader_reads_them_back() {
    let rows: [(&str, &str); 7] = [
        ("Assert | n0 Ev See agent:n1 theme:n2 place:n3 time:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Well given | n4 En D Morning x1 given", "I saw you at the well this morning."),
        ("Assert | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday", "I talked to you yesterday."),
        ("Assert | n0 Ev Buy agent:n1 theme:n2 amount:n3 t:past | n1 En addressee | n2 En D Bread x1 | n3 Nu 2c", "You bought one loaf for 2 coins."),
        ("Assert | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En addressee | n2 En speaker | n3 En D Apple", "You asked me about an apple."),
        ("Assert | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Today | names Alta", "I sold Alta bread today."),
        ("Assert | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En name:0 | n2 En name:1 | n3 En D Morning x1 given | names Alta,Market Square", "Alta was at Market Square this morning."),
        ("Assert | n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En addressee | n2 En L7 | n3 En D Yesterday", "You came here yesterday."),
    ];
    let cx = cx_here();
    for (rest, line) in rows {
        let text = format!("mcl1 {} | {}", rest.split_once(" | ").unwrap().0.replace("Assert", &format!("Assert {Q}")), rest.split_once(" | ").unwrap().1);
        let m = Message::parse(&text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert!(m.validate().is_ok(), "{text}");
        assert_eq!(said(&m), line, "{text}");
        assert_eq!(spelled(&cx, line), m.spell().replace('\n', " "), "{line}");
    }
    // the other wordings of the packet read to the same messages
    assert_eq!(spelled(&cx, "We talked yesterday."), spelled(&cx, "I talked to you yesterday.").replace("I talked", "We talked"));
    // apples said are apples heard: the plural stays with the thing
    assert_eq!(spelled(&cx, "You asked me about apples."), spelled(&cx, "You asked me about an apple.").replace("D Apple", "D Apple q:Plural"));
}

#[test]
fn the_questions_are_said_and_read_back_too() {
    let cx = cx_here();
    let rows: [(&str, &str); 11] = [
        ("AskWh | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked", "What did you say?"),
        ("AskIf | n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En speaker | n2 En addressee", "Did I pay you?"),
        ("AskIf | n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En D Person | n2 En L7 | n3 En D Today", "Did a person come here today?"),
        ("AskWh | n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En asked | n2 En L7 | n3 En D Morning x1 given", "Who came here this morning?"),
        ("AskWh | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L7 | n3 En asked", "When was I here?"),
        ("AskIf | n0 Ev Be theme:n1 place:n2 t:past | n1 En speaker | n2 En L7", "Was I here?"),
        ("AskIf | n0 Ev Sell agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En unknown | n3 En D Today", "Did you sell something today?"),
        ("AskWh | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today", "Who did you talk to today?"),
        ("AskWh | n0 Ev Sell agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today", "What did you sell today?"),
        ("AskWh | n0 Ev Say agent:n1 time:n2 topic:n3 t:past | n1 En addressee | n2 En D Yesterday | n3 En asked", "What did you say yesterday?"),
        ("AskIf | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En name:0 | n3 En D Today | names Alta", "Did you see Alta today?"),
    ];
    for (rest, line) in rows {
        let (act, body) = rest.split_once(" | ").unwrap();
        let m = Message::parse(&format!("mcl1 {act} {Q} | {body}")).unwrap();
        assert!(m.validate().is_ok(), "{line}");
        assert_eq!(said(&m), line);
        // read back, a question has the certainty "do not know" where a construction reads it
        // "something" is read as a thing, unnamed, where a construction reads it
        let got = spelled(&cx, line).replace("c:DontKnow", "c:Sure").replace("n2 En D Thing | n3 En D Today", "n2 En unknown | n3 En D Today");
        assert_eq!(got, m.spell().replace('\n', " "), "{line}");
    }
}

#[test]
fn a_message_without_the_new_parts_keeps_its_bytes_and_its_text() {
    // no place of the talk: a place by its id is still "there"
    let m = Message::parse(&format!("mcl1 Assert {Q} | n0 Ev Come agent:n1 goal:n2 time:n3 t:past | n1 En addressee | n2 En L7 | n3 En D Yesterday")).unwrap();
    assert_eq!(super::speech::said_back(&m).as_deref(), Some("You came there yesterday."));
    let there = super::speech::realize_message(&m, Register::Plain, &LanguageContext::everything(), Variation::default(), 0).unwrap();
    assert_eq!(there.text, "You came there yesterday.");
    // another place than the one of the talk is "there" in it
    let other = LanguageContext { here: Some(8), ..LanguageContext::everything() };
    assert_eq!(super::speech::realize_message(&m, Register::Plain, &other, Variation::default(), 0).unwrap().text, "You came there yesterday.");
    // a stranded preposition with no adjunct after it is where it was
    let give = Message::parse(&format!("mcl1 AskWh {Q} | n0 Ev Talk agent:n1 recipient:n2 t:past | n1 En addressee | n2 En asked")).unwrap();
    assert_eq!(said(&give), "Who did you talk to?");
    // the older lines read as they did
    let cx = LanguageContext::everything();
    assert_eq!(spelled(&cx, "Did we talk yesterday?").replace("c:DontKnow", "c:Sure"), format!("mcl1 {}", ask_if("n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday")));
    // "Pay" with an amount keeps its amount, and "Say" with a proposition stays valid
    assert!(Message::parse(&format!("mcl1 Assert {Q} | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En addressee | n3 Nu 2c")).unwrap().validate().is_ok());
    assert!(Message::parse(&format!("mcl1 Request {Q} | n0 Ev Say agent:n1 topic:n2 | n1 En addressee | n2 Nx 0+0")).unwrap().validate().is_ok());
    // a topic that is unknown is still no topic of a Say
    assert!(Message::parse(&format!("mcl1 Assert {Q} | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 En unknown")).unwrap().validate().is_err());
}

#[test]
fn an_asking_with_just_or_a_moment_ago_reads_as_the_plain_one() {
    let cx = cx_here();
    let first = |line: &str| {
        let a = Engine.analyze(line, &cx);
        let r = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
        // what is asked, not how sure the reader of the line was
        crate::mcl::Message { certainty: crate::mcl::Certainty::Sure, ..reading_to_mcl(r).0 }.canonical()
    };
    // without "you" the line is read as the plain one without "you"
    let bare = first("What did I ask?");
    assert_eq!(first("What did I just ask?"), bare, "What did I just ask?");
    let plain = first("What did I ask you?");
    for line in ["What did I just ask you?", "What did I ask you just now?", "What did I ask you a moment ago?", "What did I ask you a minute ago?"] {
        assert_eq!(first(line), plain, "{line}");
    }
}

#[test]
fn a_deed_with_coins_is_said_with_for_and_read_back() {
    let cx = cx_here();
    let text = format!("mcl1 Assert {Q} | n0 Ev Kill agent:n1 patient:n2 amount:n3 | n1 En speaker | n2 En D Boar given | n3 Nu 13c");
    let m = Message::parse(&text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert!(m.validate().is_ok(), "{text}");
    let line = said(&m);
    assert!(line.contains("the boar for 13 coins"), "{line}");
    assert_eq!(spelled(&cx, &line), m.spell().replace('\n', " "), "{line}");
}

#[test]
fn a_negated_past_of_post_is_said_and_read_back() {
    use super::say::{Np, Say};
    use super::Act;
    let cx = cx_here();
    let say = Say::new(Act::Assert, super::Concept::Post)
        .agent(Np::Speaker)
        .thing(Np::A(super::Concept::Notice))
        .no()
        .verb_group(Some(crate::mcl::Tense::Past), None, crate::mcl::Modality::None);
    let m = say.message();
    assert!(m.validate().is_ok(), "{}", m.spell());
    let line = said(&m);
    // a deed not done is no lack, so the notice stays one; the plain register contracts ("I don't have rooms.")
    assert_eq!(line, "I didn't post a notice.", "{line}");
    assert_eq!(spelled(&cx, &line).replace(" sp:speaker ad:addressee c:Sure s:None", ""), m.spell().replace('\n', " ").replace(" sp:speaker ad:addressee c:Sure s:None", ""), "{line}");
}
