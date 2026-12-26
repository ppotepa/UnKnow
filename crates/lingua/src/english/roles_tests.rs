//! Tests of the roles (packet 5L3): one per verb class, one per kind of question, and one per line
//! of the acceptance list (the reading it gives, or the gap that stops it).

use super::read::{content_of, gap};
use super::roles::{assign, Asked, Role, Roles};
use super::*;

fn roles(l: &str) -> Roles {
    assign(l).unwrap_or_else(|| panic!("no roles for {l:?}"))
}

/// The words that fill a role.
fn at(r: &Roles, role: Role) -> String {
    r.text(r.get(role).unwrap_or_else(|| panic!("no {role:?} in {r:?}")))
}

fn read(l: &str) -> Option<(Act, Content)> {
    content_of(&roles(l), &LanguageContext::everything())
}

fn gap_of(l: &str) -> Option<&'static str> {
    gap(&roles(l), &LanguageContext::everything())
}

// ---- one line for each class of verb ----

#[test]
fn transfer_gives_theme_and_recipient() {
    let r = roles("Will you sell the bread to Anna?");
    assert_eq!(r.class, Some(frames::VerbClass::Transfer));
    assert_eq!((at(&r, Role::Agent), at(&r, Role::Theme), at(&r, Role::Recipient)), ("you".into(), "the bread".into(), "anna".into()));
    let r = roles("Did you give Anna bread?");
    assert_eq!((at(&r, Role::Recipient), at(&r, Role::Theme)), ("anna".into(), "bread".into()));
}

#[test]
fn motion_gives_goal_and_source() {
    let r = roles("Did you go to the inn?");
    assert_eq!(r.class, Some(frames::VerbClass::Motion));
    assert_eq!(at(&r, Role::Goal), "the inn");
    assert_eq!(at(&roles("Do you come from the farm?"), Role::Source), "the farm");
}

#[test]
fn communication_gives_recipient_and_topic() {
    let r = roles("Did you tell Anna about the bread?");
    assert_eq!(r.class, Some(frames::VerbClass::Communication));
    assert_eq!((at(&r, Role::Recipient), at(&r, Role::Topic)), ("anna".into(), "the bread".into()));
}

#[test]
fn cognition_and_perception() {
    let r = roles("Do you know the baker?");
    assert_eq!(r.class, Some(frames::VerbClass::Cognition));
    assert_eq!(at(&r, Role::Topic), "the baker");
    let r = roles("Did you see the baker?");
    assert_eq!(r.class, Some(frames::VerbClass::Perception));
    assert_eq!(at(&r, Role::Theme), "the baker");
}

#[test]
fn creation_gives_theme_and_beneficiary() {
    let r = roles("Do you bake bread for Anna?");
    assert_eq!(r.class, Some(frames::VerbClass::Creation));
    assert_eq!((at(&r, Role::Theme), at(&r, Role::Recipient)), ("bread".into(), "anna".into()));
}

#[test]
fn change_possession_consumption() {
    let r = roles("Will you open the door?");
    assert_eq!((r.class, at(&r, Role::Theme)), (Some(frames::VerbClass::Change), "the door".into()));
    let r = roles("Do you own a farm?");
    assert_eq!((r.class, at(&r, Role::Theme)), (Some(frames::VerbClass::Possession), "a farm".into()));
    let r = roles("Did you eat the bread?");
    assert_eq!((r.class, at(&r, Role::Theme)), (Some(frames::VerbClass::Consumption), "the bread".into()));
}

#[test]
fn contact_labour_social_stative() {
    let r = roles("Do you use the axe for wood?");
    assert_eq!((r.class, at(&r, Role::Theme), at(&r, Role::Purpose)), (Some(frames::VerbClass::Contact), "the axe".into(), "wood".into()));
    let r = roles("Do you work at the farm?");
    assert_eq!((r.class, at(&r, Role::Place)), (Some(frames::VerbClass::Labour), "the farm".into()));
    let r = roles("Will you meet Anna?");
    assert_eq!((r.class, at(&r, Role::Patient)), (Some(frames::VerbClass::Social), "anna".into()));
    let r = roles("Do you live in the town?");
    assert_eq!((r.class, at(&r, Role::Place)), (Some(frames::VerbClass::Stative), "the town".into()));
}

#[test]
fn emotion_gives_the_patient_and_be_the_quality() {
    let r = roles("Do you like Anna?");
    assert_eq!((r.class, at(&r, Role::Patient)), (Some(frames::VerbClass::Emotion), "anna".into()));
    let r = roles("Is the bread fresh?");
    assert_eq!((at(&r, Role::Agent), at(&r, Role::Quality)), ("the bread".into(), "fresh".into()));
}

#[test]
fn the_verb_group_is_read() {
    let r = roles("Have you lived here?");
    let g = r.group.expect("a group");
    assert!(g.perfect && g.lemma == "live");
    assert!(roles("What are you doing?").group.expect("a group").progressive);
    assert_eq!(at(&roles("Have you lived here?"), Role::Place), "here");
}

// ---- one line for each kind of question ----

#[test]
fn who_what_where_when_why() {
    assert_eq!(roles("Who sells bread?").asked, Some(Asked::Who(Role::Agent)));
    assert_eq!(roles("Who did you give the bread?").asked, Some(Asked::Who(Role::Recipient)));
    assert_eq!(roles("What do you need?").asked, Some(Asked::Role(Role::Theme)));
    assert_eq!(roles("Where do you live?").asked, Some(Asked::Role(Role::Place)));
    assert_eq!(roles("When will you open the shop?").asked, Some(Asked::Role(Role::Time)));
    assert_eq!(roles("Why did you sell the axe?").asked, Some(Asked::Role(Role::Cause)));
}

#[test]
fn how_long_far_often() {
    assert_eq!(roles("How long have you lived here?").asked, Some(Asked::Duration));
    assert_eq!(roles("How far is the inn?").asked, Some(Asked::Distance));
    assert_eq!(roles("How often do you bake?").asked, Some(Asked::Frequency));
}

#[test]
fn how_much_many_and_manner() {
    assert_eq!(roles("How much does the bread cost?").asked, Some(Asked::Amount));
    assert!(matches!(roles("How many loaves do you bake?").asked, Some(Asked::Count(Some(_)))));
    assert_eq!(roles("How are you?").asked, Some(Asked::Manner));
}

#[test]
fn which_whose_kind_and_time_point() {
    let r = roles("Which bread is fresh?");
    assert!(matches!(r.asked, Some(Asked::Selection(_))));
    assert_eq!((at(&r, Role::Theme), at(&r, Role::Quality)), ("bread".into(), "fresh".into()));
    let r = roles("Whose axe is that?");
    assert!(matches!(r.asked, Some(Asked::Owner(_))));
    assert_eq!(at(&r, Role::Agent), "that");
    let r = roles("What kind of bread is it?");
    assert!(matches!(r.asked, Some(Asked::Kind(Some(_)))));
    assert_eq!(at(&r, Role::Theme), "bread");
    assert_eq!(roles("What time is it?").asked, Some(Asked::TimePoint));
}

#[test]
fn opinion_and_quality() {
    let r = roles("What do you think of Anna?");
    assert_eq!((r.asked.clone(), at(&r, Role::Topic)), (Some(Asked::Opinion), "anna".into()));
    let r = roles("What is Anna like?");
    assert_eq!((r.asked.clone(), at(&r, Role::Theme)), (Some(Asked::Like), "anna".into()));
}

#[test]
fn yes_no_has_no_asked_role() {
    let r = roles("Do you have a family?");
    assert!(r.yes_no && r.asked.is_none());
    assert!(!roles("Where is the inn?").yes_no);
}

#[test]
fn what_is_not_a_question_gives_none() {
    assert!(assign("The bread is fresh.").is_none());
    assert!(assign("Hello. Is it far?").is_none());
}

// ---- the acceptance list: the reading each line gives, or why it gives none ----

#[test]
fn what_time_is_it() {
    assert_eq!(read("What time is it?").map(|(a, c)| (a, c.pred, c.agent)), Some((Act::AskWh(Wh::When), Concept::Be, Arg::Third(2))));
}

#[test]
fn what_day_is_it() {
    let (a, c) = read("What day is it?").expect("a reading");
    assert_eq!(a, Act::AskWh(Wh::What));
    assert!(matches!(c.agent, Arg::Thing { concept: Concept::Day, .. }) && c.thing == Arg::Asked);
}

#[test]
fn what_season_is_it() {
    let (a, c) = read("What season is it?").expect("a reading since 5L3b");
    assert_eq!(a, Act::AskWh(Wh::What));
    assert!(matches!(c.agent, Arg::Thing { concept: Concept::Season, .. }) && c.thing == Arg::Asked);
    assert!(gap_of("What season is it?").is_none());
}

#[test]
fn is_it_winter() {
    let (a, c) = read("Is it winter?").expect("a reading");
    assert_eq!((a, c.pred, c.agent), (Act::AskIf, Concept::Be, Arg::Third(2)));
    assert!(matches!(c.thing, Arg::Thing { concept: Concept::Winter, .. }));
}

#[test]
fn will_it_rain() {
    let (a, c) = read("Will it rain?").expect("a reading");
    assert_eq!((a, c.pred), (Act::AskIf, Concept::Be));
    assert!(matches!(c.thing, Arg::Thing { concept: Concept::Rain, .. }));
}

#[test]
fn how_is_the_weather() {
    let (a, c) = read("How is the weather?").expect("a reading");
    assert_eq!(a, Act::AskIf);
    assert!(matches!(c.thing, Arg::Thing { concept: Concept::Weather, .. }));
}

#[test]
fn the_opinion_lines_ask_what_is_thought() {
    for l in ["What do you think of Anna?", "Do you like Anna?", "What is Anna like?"] {
        let (a, c) = read(l).unwrap_or_else(|| panic!("no reading of {l}"));
        assert_eq!((a, c.pred, c.agent, c.patient, c.thing), (Act::Request, Concept::Tell, Arg::Addressee, Arg::Speaker, Arg::Name("Anna".into())), "{l}");
    }
}

#[test]
fn which_way_is_the_well() {
    let (a, c) = read("Which way is the well?").expect("a reading");
    assert_eq!((a, c.pred, c.place), (Act::AskWh(Wh::Where), Concept::Be, Arg::Asked));
    assert!(matches!(c.agent, Arg::Thing { concept: Concept::Well, .. }));
}

#[test]
fn lines_the_legend_cannot_carry_say_why() {
    let why = |l: &str| gap_of(l).unwrap_or_else(|| panic!("no gap for {l}"));
    // 5L3b: these six are read now (see `the_six_questions_are_read_and_spelled_back`)
    for l in ["What are you doing?", "What do you like?", "Do you have a family?", "How long have you lived here?", "Is it far?", "How far is the inn?"] {
        assert!(read(l).is_some() && gap_of(l).is_none(), "{l}");
    }
    assert!(why("How often do you bake?").contains("frequency"));
    assert!(why("What kind of bread is it?").contains("kind"));
}

// ---- through the engine: the older parser's reading is replaced only where it fails ----

#[test]
fn the_engine_reads_the_acceptance_lines() {
    let cx = LanguageContext::everything();
    for l in ["What time is it?", "What day is it?", "Is it winter?", "Will it rain?", "How is the weather?", "What do you think of Anna?", "Do you like Anna?", "What is Anna like?", "Which way is the well?"] {
        let a = Engine.analyze(l, &cx);
        assert!(!a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none(), "{l}: {a:?}");
    }
}

#[test]
fn a_line_the_older_parser_reads_is_left_alone() {
    let cx = LanguageContext::everything();
    let mut a = Engine.analyze("Where is the inn?", &cx);
    // The engine adds the sequence of messages (5L6); the reading itself is the older parser's.
    assert_eq!(a.seq.messages.len(), 1);
    a.seq = Default::default();
    assert_eq!(a, super::analyze::analyze("Where is the inn?", &cx));
}

// ---- 5L3b: the concepts the questions lacked, read and spelled from the same tables ----

/// A context that says every concept, as a speaker of the future would.
fn says_all() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    let mut all = crate::concepts::Concept::every();
    all.sort();
    cx.says = all.clone();
    cx.knows = all;
    cx
}

#[test]
fn the_six_questions_are_read_and_spelled_back() {
    let cx = LanguageContext::everything();
    let say = says_all();
    for l in [
        "What season is it?",
        "What are you doing?",
        "What do you like?",
        "Do you like bread?",
        "Do you have a family?",
        "How long have you lived here?",
        "How far is the inn?",
        "Is it far?",
        "Is the inn near?",
    ] {
        let a = Engine.analyze(l, &cx);
        assert!(a.unknown.is_empty() && a.unsupported.is_none(), "{l}: {a:?}");
        let r = a.readings.first().unwrap_or_else(|| panic!("no reading of {l}"));
        let plan = SpeechPlan { utt: r.utt.clone(), certainty: r.certainty, register: Register::Plain, emoji: false };
        let said = Engine.realize(&plan, &say);
        let want = if l.contains("here?") && l.starts_with("How long") { "How long have you lived in this town?" } else { l };
        assert_eq!(said.text, want, "{l}");
        // and the message of MCL carries it: the plan of the message reads as the same content
        // (the older reading's own message: the frame reader's message beside it is another reading)
        let mut older = r.clone();
        if let Some(c) = older.utt.content.as_mut() {
            c.frame = None;
        }
        let (m, lost) = crate::english::adapt::reading_to_mcl(&older);
        assert!(m.validate().is_ok(), "{l}: {m:?}");
        if lost.0.is_empty() {
            // and back: the message gives the content the reader read (a family sits in the theme of "have")
            let (back, lost_back) = crate::english::adapt::mcl_to_plan(&m);
            let back = back.unwrap_or_else(|| panic!("{l}: no plan back, lost {:?}", lost_back.0));
            let mut want = r.utt.content.clone().unwrap();
            if want.pred == Concept::Have && want.patient != Arg::None {
                want.thing = std::mem::replace(&mut want.patient, Arg::None);
                if let Arg::Thing { det, .. } = &mut want.thing {
                    *det = Det::A;
                }
            }
            // "this town" comes back as "the town": a given thing is told by "the"
            if let Arg::Thing { det, .. } = &mut want.place {
                *det = Det::The;
            }
            assert_eq!(back.utt.content.as_ref(), Some(&want), "{l}: {:?}", lost_back.0);
            assert_eq!(back.utt.act, r.utt.act, "{l}");
        }
    }
}

#[test]
fn the_composer_and_the_old_realizer_say_the_new_concepts_alike() {
    use super::realize::{realize_by, Variation};
    let cx = LanguageContext::everything();
    let say = says_all();
    let mut plans: Vec<(String, SpeechPlan)> = Vec::new();
    for l in ["What season is it?", "What are you doing?", "What do you like?", "Do you have a family?", "How long have you lived here?", "How far is the inn?", "Is the inn far?"] {
        let a = Engine.analyze(l, &cx);
        let r = a.readings.first().unwrap();
        plans.push((l.to_string(), SpeechPlan { utt: r.utt.clone(), certainty: r.certainty, register: Register::Plain, emoji: false }));
    }
    let mut c = Content::new(Concept::Go);
    c.agent = Arg::Speaker;
    c.ongoing = true;
    c.place = Arg::Thing { concept: Concept::Work, det: Det::Bare, referent: None };
    plans.push(("going".into(), SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c.clone()), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false }));
    c.place = Arg::Name("The Ember Plow".into());
    plans.push(("going2".into(), SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c.clone()), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false }));
    let mut c = Content::new(Concept::WorkV);
    c.agent = Arg::Speaker;
    c.ongoing = true;
    c.place = Arg::Name("The Ember Plow".into());
    plans.push(("working".into(), SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c.clone()), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false }));
    for (cn, v) in [("Sleep", Concept::Sleep), ("Eat", Concept::Eat), ("Stay", Concept::Stay)] {
        let mut c = Content::new(v);
        c.agent = Arg::Speaker;
        c.ongoing = true;
        c.place = Arg::Name("Harlley Farm".into());
        plans.push((cn.into(), SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false }));
    }
    for (n, q, th) in [("near", Some(Quality::Near), Arg::None), ("walk", None, Arg::Name("a short walk".into())), ("far", Some(Quality::Far), Arg::None)] {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Third(2);
        c.quality = q;
        c.thing = th;
        plans.push((n.into(), SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false }));
    }
    for (l, p) in plans {
        let old = realize_by(&p, &say, Variation::default(), 0, false).text;
        let new = realize_by(&p, &say, Variation::default(), 0, true).text;
        // the composer says "nearby" of what is near nothing named; the older realizer keeps "near"
        assert_eq!(old.replace("It is near.", "It is nearby.").replace("I am ", "I'm ").replace("It is ", "It's "), new, "{l}");
        // a speaker who has the verbs of the answers says them whatever else they lack
        if !matches!(l.as_str(), "What do you like?" | "Do you have a family?") {
            assert_eq!(realize_by(&p, &cx, Variation::default(), 0, true).text, new, "{l}");
        }
    }
}

/// The act and content of the first reading of a line, in the words of the contract, on one line.
fn content_of_line(l: &str) -> String {
    let a = Engine.analyze(l, &LanguageContext::everything());
    match a.readings.first().and_then(|r| r.utt.content.as_ref().map(|c| (r.utt.act, c))) {
        Some((act, c)) => format!("{act:?} {:?} agent:{:?} thing:{:?}", c.pred, c.agent, c.thing),
        None => "none".into(),
    }
}

/// The lines whose reading is not the wanted one.
fn misread(rows: &[(&str, &str)]) -> Vec<String> {
    rows.iter()
        .map(|(l, want)| (l, want.to_string(), content_of_line(l)))
        .filter(|(_, want, got)| want != got)
        .map(|(l, want, got)| format!("{l}\n   got  {got}\n   want {want}"))
        .collect()
}

fn the(c: &str) -> String {
    format!("Thing {{ concept: {c}, det: The, referent: None }}")
}

#[test]
fn the_year_the_week_and_the_day_are_asked_as_the_season_is() {
    let be = |c: &str| format!("AskWh(What) Be agent:{} thing:Asked", the(c));
    let bad = misread(&[
        ("What season is it?", &be("Season")),
        ("What year is it?", &be("Year")),
        ("What day of the week is it?", &be("Week")),
        ("What day is it?", &be("Day")),
        ("What day is it today?", &be("Day")),
        ("What day is today?", &be("Day")),
    ]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_weekday_in_a_line_is_a_time_and_does_not_break_the_reading() {
    for line in ["Will you work on Monday?", "Will you be at the inn on Monday?", "When do you open?", "When will you be at the inn?"] {
        assert_ne!(content_of_line(line), "none", "{line}");
    }
    for line in ["Will you work on Monday?", "Will you be at the inn on Monday?"] {
        assert!(spelled(line).contains("time:") && spelled(line).contains("D Monday"), "{line}: {}", spelled(line));
    }
}

#[test]
fn the_notice_and_the_reward_are_asked_about() {
    let post = format!("AskIf Post agent:Addressee thing:{}", the("Notice").replace("det: The", "det: A"));
    let reward = format!("AskWh(What) Be agent:{} thing:Asked", the("Reward"));
    let bad = misread(&[
        ("Did you post a notice?", &post),
        ("Is the notice yours?", &post),
        ("What is the reward?", &reward),
        ("How much does it pay?", &reward),
        ("What does it pay?", &reward),
    ]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_work_asked_in_other_words_is_one_question() {
    let bad = misread(&[
        ("Do you have any jobs?", &content_of_line("Is there work?")),
        ("Any jobs?", &content_of_line("Is there work?")),
        ("Is there any work?", &content_of_line("Is there work?")),
    ]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert_ne!(content_of_line("Is there work?"), "none");
}

/// The first reading of a line, as the dialogue lab prints it on one line.
fn spelled(l: &str) -> String {
    use super::adapt::reading_to_mcl;
    let a = Engine.analyze(l, &LanguageContext::everything());
    a.readings.first().map(|r| reading_to_mcl(r).0.spell().replace('\n', " ")).unwrap_or_else(|| "none".into())
}

#[test]
fn past_purchase_and_future_intent_keep_their_time_and_force() {
    let past = spelled("Did you buy it from me?");
    assert!(past.contains("AskIf") && past.contains("Ev Buy") && past.contains("t:past"), "{past}");
    for (line, role) in [
        ("I will buy flour for three coins.", "amount:"),
        ("I will buy flour for the smith.", "beneficiary:"),
    ] {
        let future = spelled(line);
        assert!(future.contains("Assert") && future.contains("t:fut") && future.contains(role), "{future}");
    }
}

#[test]
fn fight_and_attack_are_distinct_and_carry_means_bring() {
    for (line, pred) in [
        ("Will you fight the wolf?", "Fight"),
        ("Did you fight the boar?", "Fight"),
        ("I fought the boar.", "Fight"),
        ("I fought against a wolf.", "Fight"),
        ("I attacked the boar.", "Attack"),
        ("Do you carry bread?", "Bring"),
        ("I carried the bread.", "Bring"),
    ] {
        let got = content_of_line(line);
        assert!(got.contains(&format!(" {pred} ")), "{line}: {got}");
    }
}

#[test]
fn the_wolf_is_the_opponent_of_a_past_fight() {
    use crate::mcl::{legend, Ent, Node, Role, Tense};
    let line = "I fought against a wolf.";
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let (m, _) = super::adapt::reading_to_mcl(analysis.readings.first().expect(line));
    m.validate().expect(line);
    let Node::Ev { concept, roles, attrs } = &m.nodes[0] else { panic!("{line}: {m:?}") };
    assert_eq!(legend::name_of(*concept), "Fight");
    assert_eq!(attrs.tense, Some((Tense::Past, None)));
    let child = |role| roles.iter().find(|(r, _)| *r == role).map(|(_, n)| &m.nodes[n.0 as usize]);
    assert_eq!(child(Role::Agent), Some(&Node::En(Ent::Speaker)));
    assert!(matches!(child(Role::Patient), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Wolf"), "{m:?}");
    assert!(child(Role::Instrument).is_none());
}

#[test]
fn somebody_is_a_subject_after_do_does_and_did() {
    for line in ["Does somebody buy bread every day?", "Did somebody buy bread?", "Did somebody give a loaf?", "Will somebody give a loaf?", "Does Kana buy bread every day?"] {
        assert_ne!(content_of_line(line), "none", "{line}");
        assert!(assign(line).is_some_and(|r| r.subject.is_some()), "{line}: no subject");
    }
}

#[test]
fn will_you_with_a_state_is_a_question_of_the_future() {
    for line in ["Will you see the river?", "Will you arrive at noon?", "Will you need help?", "Will you be tired?", "Will you be a baker?"] {
        assert!(content_of_line(line).starts_with("AskIf "), "{line}: {}", content_of_line(line));
    }
    // a favour stays a request
    assert!(content_of_line("Will you bring bread?").starts_with("Request "));
}

#[test]
fn a_habit_of_giving_is_read_with_an_open_recipient() {
    for line in ["I give a loaf every day.", "Kana gives a loaf every day.", "Somebody gives a loaf every day.", "I fight the boar every day.", "I carry the wood every day."] {
        let got = spelled(line);
        assert!(got.contains("D Daily"), "{line}: {got}");
    }
    assert!(spelled("I give a loaf every day.").contains("recipient:"), "{}", spelled("I give a loaf every day."));
}

#[test]
fn a_person_in_a_family_attachment_is_not_an_implied_counterparty() {
    use crate::mcl::{Ent, Node, Role};
    for (line, participant, absent) in [
        ("I buy bread for John.", Role::Beneficiary, Role::Source),
        ("I sell bread for John.", Role::Beneficiary, Role::Recipient),
        ("I fought alongside John.", Role::Side, Role::Patient),
    ] {
        let analysis = Engine.analyze(line, &LanguageContext::everything());
        let (m, _) = super::adapt::reading_to_mcl(analysis.readings.first().expect(line));
        m.validate().expect(line);
        let Node::Ev { roles, .. } = &m.nodes[0] else { panic!("{line}: {m:?}") };
        let child = roles.iter().find(|(r, _)| *r == participant).unwrap_or_else(|| panic!("{line}: {m:?}")).1;
        let Node::En(Ent::Name(n)) = m.nodes[usize::from(child.0)] else { panic!("{line}: {m:?}") };
        assert_eq!(m.names[usize::from(n)], "John", "{line}");
        assert!(!roles.iter().any(|(r, _)| *r == absent), "{line}: {m:?}");
    }
}

#[test]
fn ambiguous_fight_participants_have_separate_graphs() {
    use crate::english::port::English;
    use crate::mcl::{Context, Ent, Node, Role};
    use crate::plan::LanguagePort;

    let reader = English::without_settings();
    for (line, expected) in [
        ("I fought with John.", vec![Role::Patient, Role::Side]),
        ("I fought alongside John.", vec![Role::Side]),
    ] {
        let readings = reader.read_turn(line, &Context::default());
        let mut actual = Vec::new();
        for turn in &readings.turns {
            let [source] = turn.moves.as_slice() else { panic!("{line}: {turn:?}") };
            let graph = &source.meaning;
            let Node::Ev { roles, .. } = &graph.nodes[0] else { panic!("{line}: {graph:?}") };
            let participant: Vec<_> = roles.iter().filter(|(r, _)| matches!(r, Role::Patient | Role::Side)).collect();
            let [&(role, id)] = participant.as_slice() else { panic!("{line}: {graph:?}") };
            let Node::En(Ent::Name(n)) = graph.nodes[usize::from(id.0)] else { panic!("{line}: {graph:?}") };
            assert_eq!(graph.names[usize::from(n)], "John");
            actual.push(role);
        }
        actual.sort();
        assert_eq!(actual, expected, "{line}: {readings:?}");
        assert_eq!(readings.only().is_some(), expected.len() == 1, "{line}: {readings:?}");
    }
}
