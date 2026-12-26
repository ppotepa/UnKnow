//! The graph first (docs/lingua.md 22.22, round R3). Written by reading the source; not compiled or run.

use super::{graph_fallbacks, graph_first, reset_graph_fallbacks, set_graph_first};
use crate::english::read::reader_of;
use crate::english::{graph, peel, LanguageContext};

/// Switches the graph first on for a test and back to the default (on) at its end, also when it fails.
struct First;
impl First {
    fn on() -> First {
        reset_graph_fallbacks();
        set_graph_first(true);
        First
    }
}
impl Drop for First {
    fn drop(&mut self) {
        set_graph_first(true);
        peel::set_peel(false);
        reset_graph_fallbacks();
    }
}

#[test]
fn the_graph_is_first_by_default() {
    assert!(graph_first());
}

#[test]
fn a_line_the_chart_reads_is_taken_by_the_chart_and_never_reaches_the_older_readers() {
    let cx = LanguageContext::everything();
    let line = "The baker is my friend.";
    assert!(graph::read(line, &cx).is_some(), "the chart reads the line itself");
    let _first = First::on();
    assert_eq!(reader_of(line, &cx), "graph");
    assert!(graph_fallbacks().is_empty(), "no older reader was used: {:?}", graph_fallbacks());
}

#[test]
fn a_line_only_an_older_reader_reads_is_a_counted_fallback_named_in_the_trace() {
    let cx = LanguageContext::everything();
    let line = "Why not?";
    peel::set_peel(true);
    set_graph_first(false);
    let older = reader_of(line, &cx);
    assert_ne!(older, "plain", "an older reader reads the line with its words of talk");
    assert!(graph::read(line, &cx).is_none(), "the chart does not read the line: the test needs a line it does not");
    let _first = First::on();
    assert_eq!(reader_of(line, &cx), format!("fallback:{older}"));
    assert_eq!(graph_fallbacks(), vec![(older, 1)]);
    // the second use of the same reader is counted again, not listed again
    let _ = reader_of(line, &cx);
    assert_eq!(graph_fallbacks(), vec![(older, 2)]);
}

#[test]
fn with_the_switch_off_the_older_order_is_kept_and_nothing_is_counted() {
    let cx = LanguageContext::everything();
    reset_graph_fallbacks();
    set_graph_first(false);
    let _ = reader_of("Where is the inn?", &cx);
    assert!(!graph_first());
    assert!(graph_fallbacks().is_empty());
    set_graph_first(true);
}

#[test]
fn a_focus_taken_off_a_line_is_a_loss_on_the_analysis_and_holds_its_reading_back() {
    let cx = LanguageContext::everything();
    peel::set_peel(true);
    crate::english::read::set_hold_back(true);
    let kept = crate::english::read::analyze("Where is the inn, friend?", &cx);
    let lost = crate::english::read::analyze("Where is the inn exactly?", &cx);
    crate::english::read::set_hold_back(false);
    let free = crate::english::read::analyze("Where is the inn exactly?", &cx);
    peel::set_peel(false);
    assert!(free.readings.first().is_some_and(|r| r.confidence >= 50), "with the switch off the reading is as it was");
    assert!(kept.readings.first().is_some_and(|r| r.confidence >= 50), "words of address are no loss");
    assert!(lost.marks.iter().any(|m| m.sort == peel::Sort::Focus), "the focus is a mark: {:?}", lost.marks);
    assert!(lost.readings.iter().chain(&lost.sentences).all(|r| r.confidence < 50), "no deed rests on a reading that lost a focus");
}

#[test]
fn a_focus_consumed_by_the_chart_is_recorded_once_across_views() {
    let cx = LanguageContext::everything();
    peel::set_peel(true);
    crate::english::read::set_hold_back(true);
    let readings = ["inn", "mill", "well"].map(|place| {
        let line = format!("Where is the {place} exactly?");
        let a = crate::english::read::analyze(&line, &cx);
        (line, a)
    });
    crate::english::read::set_hold_back(false);
    peel::set_peel(false);
    for (line, a) in readings {
        let start = line.find("exactly").unwrap();
        assert_eq!(a.marks.iter().filter(|m| m.sort == peel::Sort::Focus && m.span == (start, start + 7)).count(), 1, "{line}");
        assert!(!a.readings.is_empty() && !a.seq.messages.is_empty(), "{line}");
        assert!(a.readings.iter().chain(&a.sentences).chain(&a.alternatives)
            .chain(a.seq.messages.iter().filter_map(|m| m.reading.as_ref())).all(|r| r.confidence < 50), "{line}");
    }
}

#[test]
fn an_unread_preference_object_does_not_make_an_order() {
    use crate::english::{read::analyze, Act, Concept};
    let cx = LanguageContext::everything();
    for object in ["cats", "dogs"] {
        let line = format!("Do you like {object}?");
        let a = analyze(&line, &cx);
        let first = &a.readings[0].utt;
        assert_eq!(first.act, Act::AskIf, "{line}: {a:?}");
        assert_eq!(first.content.as_ref().map(|c| c.pred), Some(Concept::Like));
        let span = (line.find(object).unwrap(), line.len() - 1);
        assert!(a.unsupported == Some(span) || a.unknown.contains(&span), "{line}: {a:?}");
    }
    let known = analyze("Do you like bread?", &cx);
    assert_eq!(known.readings[0].utt.act, Act::AskIf);
    assert!(known.unsupported.is_none() && known.unknown.is_empty());
}

#[test]
fn a_trailing_condition_is_the_condition() {
    let a = crate::english::read::analyze("I would buy it if it was cheaper.", &LanguageContext::everything());
    let r = a.readings.first().expect("a reading");
    let m = crate::english::adapt::reading_to_mcl(r).0;
    assert!(m.spell().contains("Op If"), "{}", m.spell());
}

#[test]
fn a_named_beast_under_a_condition_stays_in_the_message() {
    let a = crate::english::read::analyze("If I kill the boar, I will buy bread.", &LanguageContext::everything());
    let r = a.readings.first().expect("a reading");
    let m = crate::english::adapt::reading_to_mcl(r).0;
    assert!(m.spell().contains("patient:") && m.spell().contains("D Boar"), "{}", m.spell());
}

#[test]
fn a_formula_before_a_comma_is_a_part_of_its_own() {
    let a = crate::english::read::analyze("Never mind, I'll come back later.", &LanguageContext::everything());
    let said: Vec<String> = a.readings.iter().map(|r| crate::english::adapt::reading_to_mcl(r).0.spell()).collect();
    assert!(said.iter().any(|m| m.contains("Return")), "{said:?}");
}

#[test]
fn please_before_a_line_is_no_agreement() {
    let cx = LanguageContext::everything();
    let acts = |line: &str| crate::english::read::analyze(line, &cx).readings.iter().map(|r| r.utt.act).collect::<Vec<_>>();
    for line in ["Please, tell me your name.", "Please, give me a loaf."] {
        let said = acts(line);
        assert!(!said.is_empty() && !said.contains(&crate::acts::Act::Accept), "{line}: {said:?}");
    }
    assert_eq!(acts("Please."), [crate::acts::Act::Accept]);
}

#[test]
fn what_one_did_is_never_the_place_spoken_of() {
    let mut cx = LanguageContext::everything();
    let said = crate::english::read::analyze("I went to the mill.", &cx);
    crate::english::reference::note(&mut cx.mentions, &said.readings.first().expect("a reading").utt);
    let asked = crate::english::read::analyze("Who did it?", &cx);
    let c = asked.readings.first().and_then(|r| r.utt.content.as_ref()).expect("a clause");
    assert!(!matches!(c.thing, crate::english::Arg::Thing { .. }), "{:?}", c.thing);
}

#[test]
fn the_one_a_deed_is_done_for_is_never_its_patient() {
    for line in ["I will kill the boar for you.", "I can kill the boar for you.", "I can kill it for you."] {
        let a = crate::english::read::analyze(line, &LanguageContext::everything());
        let m = crate::english::adapt::reading_to_mcl(a.readings.first().expect("a reading")).0.spell();
        assert!(m.contains("beneficiary:"), "{line}: {m}");
        assert!(a.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.patient != crate::english::Arg::Addressee), "{line}: {m}");
    }
}

#[test]
fn there_in_a_second_clause_is_the_place_of_the_first() {
    for line in ["I was at the inn, but nobody was there.", "I was at the inn. Nobody was there."] {
        let a = crate::english::read::analyze(line, &LanguageContext::everything());
        let said: Vec<String> = a.sentences.iter().map(|r| crate::english::adapt::reading_to_mcl(r).0.spell()).collect();
        assert_eq!(said.len(), 2, "{line}: {said:?}");
        assert!(said[1].contains("D Inn"), "{line}: {said:?}");
    }
}

#[test]
fn the_joined_place_reaches_both_the_sentence_and_the_turn() {
    use crate::english::{adapt::reading_to_mcl, read::analyze};
    let cx = LanguageContext::everything();
    for place in ["inn", "mill", "well", "forge"] {
        let line = format!("I was at the {place}, but nobody was there.");
        let joined = analyze(&line, &cx);
        let separate = analyze(&format!("I was at the {place}. Nobody was there."), &cx);
        assert_eq!(joined.sentences.len(), 2, "{line}");
        let expected = reading_to_mcl(&separate.sentences[1]).0;
        assert_eq!(reading_to_mcl(&joined.sentences[1]).0, expected);
        let later = &joined.seq.messages[1];
        assert_eq!(later.span.0, line.find("nobody").unwrap());
        assert_eq!(reading_to_mcl(later.reading.as_ref().unwrap()).0, expected);
        assert!(expected.spell().contains(" neg"));
    }
    let different = analyze("I was at the inn, but nobody was at the mill.", &cx);
    let said = different.sentences.iter().map(|r| reading_to_mcl(r).0.spell()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("D Inn") && said.contains("D Mill"), "{said}");
    let alone = analyze("Nobody was there.", &cx);
    assert!(!reading_to_mcl(&alone.sentences[0]).0.spell().contains("D Inn"));
}

#[test]
fn a_named_topic_fills_one_open_role_without_replaying_the_question() {
    use crate::english::{adapt::reading_to_mcl, read::analyze, Act, Arg, Concept};
    let mut cx = LanguageContext::everything();
    let bare = analyze("The dark.", &cx);
    assert_eq!(bare.readings[0].utt.content.as_ref().unwrap().pred, Concept::Talk);
    for (ask, line, pred, name) in [
        ("What frightens you?", "The dark.", Concept::Frighten, "D Night"),
        ("What do you like?", "The forest.", Concept::Like, "D Forest"),
    ] {
        cx.last = Some(analyze(ask, &LanguageContext::everything()).readings[0].utt.clone());
        let reply = analyze(line, &cx);
        let first = &reply.readings[0];
        let content = first.utt.content.as_ref().unwrap();
        assert_eq!((first.utt.act, content.pred), (Act::Assert, pred));
        assert!(content.patient == Arg::Speaker || content.agent == Arg::Speaker);
        let (meaning, lost) = reading_to_mcl(first);
        assert!(lost.0.is_empty() && meaning.validate().is_ok());
        assert!(meaning.spell().contains(name) && !meaning.spell().contains("En asked"));
        assert_eq!(reading_to_mcl(&reply.sentences[0]).0, meaning);
        assert_eq!(reading_to_mcl(reply.seq.messages[0].reading.as_ref().unwrap()).0, meaning);
        for other in ["I talk about the dark.", "The dark?"] {
            let got = analyze(other, &cx);
            assert!(got.readings.iter().all(|r| r.utt.content.as_ref().is_none_or(|c| c.pred != pred)), "{other}");
        }
    }
}

#[test]
fn a_day_a_few_days_back_is_said_and_read() {
    let a = crate::english::read::analyze("I was at the inn three days ago.", &LanguageContext::everything());
    let r = a.sentences.first().or_else(|| a.readings.first()).expect("read");
    assert_eq!(r.utt.content.as_ref().map(|c| c.time.clone()), Some(crate::marks::Time::Ago(3)));
    let said = crate::english::adapt::reading_to_mcl(r).0.spell();
    assert!(said.contains("Earlier x3"), "{said}");
}


#[test]
fn a_near_place_the_town_a_day_back_and_a_fine_evening_are_worded() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let head = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None";
    let name = |e: &Ent| matches!(e, Ent::Place(_)).then(|| "Paskham Farm".to_string());
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &name };
    let said = |body: &str| {
        let m = Message::parse(&format!("{head} | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        say(&m, &who, crate::english::compose::Style { contract: true }).unwrap_or_else(|g| panic!("{body}: {g:?}"))
    };
    for (body, line) in [
        ("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Boar given | n2 En D Place of:n3 q:Near | n3 En L4", "The boar is near Paskham Farm."),
        ("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Boar given | n2 En D Town given", "The boar is in town."),
        ("n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En D Inn given | n3 En D Earlier x3 given", "I was at the inn three days ago."),
        ("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Evening given | n2 En D Good", "It's a good evening."),
        ("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Morning given | n2 En D Good", "It's a good morning."),
    ] {
        assert_eq!(said(body), line);
        let back = crate::english::read::analyze(line, &LanguageContext::everything());
        assert!(!back.sentences.is_empty() || !back.readings.is_empty(), "{line}");
    }
}

#[test]
fn coins_had_and_the_time_a_job_takes_are_worded() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    let mut out = Vec::new();
    for body in [
        "Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En speaker | n2 En D Coin | n3 Nu 37c",
        "Assert sp:speaker ad:addressee c:DontKnow s:None | n0 Op Not n1 | n1 Op Knows n2 n3 | n2 En speaker | n3 Op AsksFor.amount n2 n4 | n4 Ev Have agent:n5 theme:n6 amount:n7 t:now a:state | n5 En D Job given | n6 En D Duration | n7 En unknown",
        "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 t:now | n1 En D Job given | n2 En D Duration | n3 En asked",
    ] {
        let m = Message::parse(&format!("mcl1 {body}")).unwrap_or_else(|e| panic!("{e:?}"));
        out.push(format!("{:?}", say(&m, &who, crate::english::compose::Style { contract: true })));
    }
    assert_eq!(out, [
        "Ok(\"I have 37 coins.\")",
        "Ok(\"I don't know how long the job takes.\")",
        "Ok(\"How long does the job take?\")",
    ]);
}

#[test]
fn a_home_a_near_place_and_a_region_are_worded() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let name = |e: &Ent| matches!(e, Ent::Place(_)).then(|| "Paskham Farm".to_string());
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &name };
    let mut out = Vec::new();
    for body in [
        "n0 Ev Live agent:n1 place:n2 amount:n3 t:now a:state | n1 En speaker | n2 En D Town given | n3 En D Year x31",
        "n0 Ev Attack agent:n1 patient:n2 place:n3 time:n4 t:past | n1 En D Boar | n2 En speaker | n3 En D Place of:n5 q:Near | n4 En D Today | n5 En L4",
        "n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En entry:god | n2 En entry:heaven",
    ] {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        out.push(format!("{:?}", say(&m, &who, crate::english::compose::Style { contract: true })));
    }
    assert_eq!(out, ["Ok(\"I live in town for 31 years.\")", "Ok(\"A boar attacked me near Paskham Farm today.\")", "Ok(\"A god lives in heaven.\")"]);
}

#[test]
fn what_residents_say_is_worded_as_one_says_it() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    for (body, line) in [
        ("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Day x1 given | n2 En D Good", "It's a good day."),
        ("n0 Ev Labour agent:n1 time:n2 t:now | n1 En speaker | n2 En D Today", "I'm working today."),
        ("n0 Ev Bring agent:n1 theme:n2 recipient:n3 t:now neg | n1 En D Person x2 given | n2 En D Flour | n3 En speaker", "Nobody brings me flour."),
        ("n0 Ev Attack agent:n1 patient:n2 place:n3 t:past | n1 En D Boar | n2 En speaker | n3 En D Place of:n4 q:Near | n4 En name:0 | names Paskham Farm", "A boar attacked me near Paskham Farm."),
    ] {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        assert_eq!(say(&m, &who, crate::english::compose::Style { contract: true }).ok().as_deref(), Some(line), "{body}");
    }
}

#[test]
fn managing_has_its_own_event() {
    use crate::english::*;
    let cx = LanguageContext::everything();
    let read = |line: &str| Engine.analyze(line, &cx).readings.first().and_then(|r| crate::english::adapt::reading_to_mcl(r).0.nodes.first().cloned());
    let manage = crate::mcl::legend::concept("Manage");
    assert!(matches!(read("Who runs this inn?"), Some(crate::mcl::Node::Ev { concept, .. }) if Some(concept) == manage));
}

#[test]
fn next_to_keeps_near_and_a_day_to_come_is_a_subject() {
    use crate::english::*;
    use crate::english::say::{Np, Say};
    let cx = LanguageContext::everything();
    let read = |line: &str| Engine.analyze(line, &cx).readings.first().map(|r| crate::english::adapt::reading_to_mcl(r).0);
    let next = read("What is next to the well?").expect("next to");
    assert_eq!(Some(next), read("What is near the well?"));
    let plan = Say::new(Act::Assert, crate::concepts::Concept::Be)
        .agent(Np::Bare(crate::concepts::Concept::Tomorrow)).thing(Np::Bare(crate::concepts::Concept::Saturday)).plan();
    assert_eq!(crate::english::realize::composed(&plan, &cx, Default::default()).ok().as_deref(), Some("Tomorrow is Saturday."));
}

#[test]
fn a_clarification_about_nothing_has_a_subject() {
    use crate::english::say::{Np, Say};
    use crate::english::*;
    let plan = Say::new(Act::Clarify, crate::concepts::Concept::Be).agent(Np::Unknown).plan();
    let text = realize::composed(&plan, &LanguageContext::everything(), Default::default()).ok();
    let bare = realize::composed(&Say::bare(Act::Clarify).plan(), &LanguageContext::everything(), Default::default()).ok();
    assert_eq!(text, bare);
    let which = crate::english::say::which_of(crate::concepts::Concept::Place, Register::Plain);
    assert_eq!(realize::composed(&which, &LanguageContext::everything(), Default::default()).ok().as_deref(), Some("Which place do you mean?"));
}

#[test]
fn a_question_within_a_clause_has_the_order_of_a_statement() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Not n1 | n1 Op Knows n2 n3 | n2 En speaker | n3 Op AsksFor.theme n2 n4 | n4 Ev Be theme:n5 quality:n6 t:now a:state | n5 En unknown | n6 En D Miller given");
    let line = say(&m.expect("the message parses"), &who, crate::english::compose::Style { contract: true }).expect("it is worded");
    assert!(line.ends_with("who the miller is."), "{line}");
}

#[test]
fn english_habits_of_a_spouse_and_a_part_of_the_day() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    for (body, line) in [
        ("n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Spouse", "I'm married."),
        ("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Baker given | n2 En D Work given", "The baker is at work."),
    ] {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        let said = say(&m, &who, crate::english::compose::Style { contract: true }).ok().unwrap_or_default();
        assert_eq!(said.replace("I am", "I'm").replace("It is", "It's"), line, "{body}");
    }
}

#[test]
fn a_part_of_the_day_is_said_without_an_article_and_an_unseen_beast_is_not_counted() {
    use crate::english::constructions::{say, Who};
    use crate::mcl::{Ent, Message};
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    let said = |body: &str| {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        say(&m, &who, crate::english::compose::Style { contract: false }).ok().unwrap_or_default()
    };
    assert!(said("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Thing x1 given | n2 En D Afternoon").ends_with("is afternoon."));
    assert!(!said("n0 Ev Attack agent:n1 patient:n2 t:past | n1 En D Boar x0 | n2 En speaker").contains("ero"));
}

#[test]
fn a_question_after_a_comma_is_a_part_of_its_own_and_it_in_a_condition_is_the_beast_spoken_of() {
    use crate::english::{Act, Arg, Concept, Engine, LanguageEngine};
    let cx = LanguageContext::everything();
    let a = Engine.analyze("That looks good, how much is it?", &cx);
    assert!(a.sentences.iter().any(|r| matches!(r.utt.act, Act::AskWh(_))), "{:?}", a.sentences);
    let mut heard = cx.clone();
    for r in &Engine.analyze("I heard there is a boar around here.", &cx).sentences {
        crate::english::reference::note(&mut heard.mentions, &r.utt);
    }
    let a = Engine.analyze("What will you give me if I kill it?", &heard);
    let patient = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.link.as_ref()).and_then(|l| l.others.first()).map(|c| c.patient.clone());
    assert!(matches!(patient, Some(Arg::Thing { concept: Concept::Boar, .. })), "{patient:?}");
}

#[test]
fn being_married_brings_no_second_person_to_point_at() {
    use crate::english::{Arg, Engine, LanguageEngine};
    let mut cx = LanguageContext::everything();
    for line in ["Do you know Alta?", "What do you think of her?", "Is she married?", "Where does she live?", "Do you like her?"] {
        let a = Engine.analyze(line, &cx);
        assert!(!a.ambiguous_ref, "{line}");
        let content = a.readings.first().and_then(|r| r.utt.content.as_ref()).unwrap_or_else(|| panic!("{line}: {a:?}"));
        let alta = Arg::Name("Alta".to_string());
        assert!([&content.agent, &content.patient, &content.thing].contains(&&alta), "{line}: {content:?}");
        for r in &a.sentences {
            crate::english::reference::note(&mut cx.mentions, &r.utt);
        }
    }
}

#[test]
fn which_of_two_surnamed_people_is_meant_reads_back() {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    let line = "Do you mean Bedre Harlley or Bedre Brantham?";
    let read = Engine.analyze(line, &LanguageContext::everything());
    let m = crate::english::adapt::reading_to_mcl(&read.readings[0]).0;
    assert_eq!(m.names, ["Bedre Harlley", "Bedre Brantham"]);
    let who = crate::english::constructions::Who { speaker: &crate::mcl::Ent::Speaker, addressee: &crate::mcl::Ent::Addressee, sex: &|_| None, name: &crate::english::constructions::nobody };
    assert_eq!(crate::english::constructions::say_in(&m, &who, crate::english::compose::Style { contract: true }, crate::english::Register::Plain).as_deref().ok(), Some(line));
}

/// "I heard that ...": what is only heard keeps the deed its clause tells, with its people, place and day, under that certainty.
#[test]
fn what_one_heard_keeps_the_deed_the_clause_tells() {
    let cx = LanguageContext::everything();
    let a = crate::english::read::analyze("I heard that Kan Garr insulted Elna Vennley at the mill yesterday.", &cx);
    let m = crate::english::speech::heard(a.readings.first().expect("the line is read")).0;
    assert_eq!(m.certainty, crate::mcl::Certainty::Heard);
    assert!(matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Insult"), "{}", m.spell());
    assert_eq!(m.names, ["Kan Garr", "Elna Vennley"]);
}

/// Every wording of a doubt over a clause that the language says in some register is read back as that clause, not known.
#[test]
fn a_doubt_over_a_clause_is_read_in_each_wording_the_language_says() {
    let cx = LanguageContext::everything();
    for line in ["I do not know if the farm has flour.", "No idea if the farm has flour.", "I have no idea if the farm has flour.", "I am not certain whether the farm has flour.",
        "I am not sure if the farm has flour.", "Not sure if the farm has flour."] {
        let a = crate::english::read::analyze(line, &cx);
        let m = crate::english::speech::heard(a.readings.first().unwrap_or_else(|| panic!("{line} is not read"))).0;
        assert_eq!(m.certainty, crate::mcl::Certainty::DontKnow, "{line}: {}", m.spell());
        assert!(matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Have"), "{line}: {}", m.spell());
    }
}
