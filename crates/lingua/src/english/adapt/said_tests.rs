//! Events of the legend that the English side holds no concept of its own for are worded from their message, and the
//! lines of the writer that say what a kind is and several values of one role (packet S).

use super::*;
use crate::english::{speech, Engine, LanguageContext, LanguageEngine, Variation};

const HEAD: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | ";

fn message(body: &str) -> Message {
    Message::parse(&format!("{HEAD}{body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"))
}

/// The line the town says of a message: the composer's, from the plan the adapter makes of it.
fn said(m: &Message) -> Option<String> {
    speech::realize_message(m, Register::Plain, &LanguageContext::everything(), Variation::default(), 0).map(|r| r.text)
}

/// What the reader gives back of a line: the first reading as a message, if it is the same message.
fn read_back(line: &str, m: &Message) -> bool {
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.readings.first().is_some_and(|r| speech::heard(r).0 == *m)
}

/// Every event made sayable, in the shapes the town holds it: (message, line).
const EVENTS: &[(&str, &str)] = &[
    ("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K Wolf | n2 En K Deer", "Wolves hunt deer."),
    ("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En D Wolf | n2 En K Deer", "A wolf hunts deer."),
    ("n0 Ev Owe agent:n1 recipient:n2 amount:n3 t:now a:state | n1 En speaker | n2 En name:0 | n3 Nu 14c | names Fana Haskley", "I owe Fana Haskley 14 coins."),
    ("n0 Ev Earn agent:n1 amount:n2 t:past | n1 En name:0 | n2 Nu 5c | names Kas Yarr", "Kas Yarr earned 5 coins."),
    ("n0 Ev Wait agent:n1 theme:n2 t:now a:ong | n1 En speaker | n2 En name:0 | names Vad", "I am awaiting Vad."),
    ("n0 Ev Hire agent:n1 patient:n2 t:past | n1 En D Smith given | n2 En D Helper", "The smith hired a helper."),
    ("n0 Ev Flee agent:n1 t:past | n1 En D Stranger given", "The stranger fled."),
    ("n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Rest", "I am tired."),
    ("n0 Ev Stop agent:n1 theme:n2 t:past | n1 En name:0 | n2 En D Fight given | names Jod Vennley", "Jod Vennley stopped the fight."),
    ("n0 Ev Insult agent:n1 patient:n2 t:past | n1 En speaker | n2 En addressee", "I insulted you."),
    ("n0 Ev Lie agent:n1 recipient:n2 t:past | n1 En speaker | n2 En addressee", "I lied to you."),
    ("n0 Ev Trespass agent:n1 place:n2 t:past | n1 En D Stranger given | n2 En D Farm given", "The stranger trespassed at the farm."),
    ("n0 Ev Offer agent:n1 theme:n2 recipient:n3 t:now a:state | n1 En speaker | n2 En D Bread | n3 En addressee", "I offer you bread."),
    ("n0 Ev Store agent:n1 theme:n2 place:n3 t:now a:state | n1 En speaker | n2 En D Grain | n3 En D Barrel given", "I store grain in the barrel."),
    ("n0 Ev Examine agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Door given", "I examined the door."),
    ("n0 Ev Avoid agent:n1 patient:n2 t:now a:state | n1 En speaker | n2 En addressee", "I avoid you."),
    ("n0 Ev Shun agent:n1 patient:n2 t:now a:state | n1 En D Stranger given | n2 En addressee", "The stranger shuns you."),
    ("n0 Ev Trade agent:n1 recipient:n2 t:now a:state | n1 En speaker | n2 En addressee", "I trade with you."),
    ("n0 Ev Get agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Bread", "I obtained bread."),
    ("n0 Ev Believe agent:n1 topic:n2 t:now a:state | n1 En speaker | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Bread given | n4 En D Ready", "I believe that the bread is ready."),
    ("n0 Ev Learn agent:n1 topic:n2 t:past | n1 En speaker | n2 Ev Have agent:n3 theme:n4 t:now a:state | n3 En addressee | n4 En D Bread", "I learned that you have bread."),
    // Use had a concept of its own all along: a smith's hammer, as a kind and as one smith
    ("n0 Ev Use agent:n1 theme:n2 t:now a:hab | n1 En K Smith | n2 En K Hammer", "Smiths use hammers."),
    ("n0 Ev Use agent:n1 theme:n2 t:now a:hab | n1 En D Smith | n2 En D Hammer", "A smith uses a hammer."),
];

#[test]
fn an_event_the_english_side_has_no_concept_of_is_worded_from_its_message() {
    for (body, line) in EVENTS {
        assert_eq!(said(&message(body)).as_deref(), Some(*line), "{body}");
    }
}

#[test]
fn the_plan_of_such_an_event_carries_its_message() {
    for (body, _) in EVENTS {
        let m = message(body);
        let (plan, _) = mcl_to_plan(&m);
        let plan = plan.unwrap_or_else(|| panic!("no plan: {body}"));
        // what the plan leaves out is carried: the message comes back whole
        assert_eq!(speech::said(&plan).0, m, "{body}");
    }
}

#[test]
fn an_event_with_no_verb_in_the_lexicon_stays_unsaid() {
    for body in [
        "n0 Ev BreakPromise agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 Ev Give agent:n4 theme:n5 t:fut | n4 En speaker | n5 En D Bread",
        "n0 Ev BusinessOpen theme:n1 t:now | n1 En D Shop given",
        "n0 Ev BusinessClose theme:n1 t:now | n1 En D Shop given",
    ] {
        let m = message(body);
        assert_eq!(mcl_to_plan(&m).0, None, "{body}");
        assert_eq!(said(&m), None, "{body}");
    }
}

/// Which of the lines the reader gives back as the same message: printed for the report, not asserted.
#[test]
fn what_the_reader_gives_back_of_these_lines() {
    for (body, line) in EVENTS {
        println!("READBACK {} {line}", if read_back(line, &message(body)) { "same" } else { "not " });
    }
}

/// What a thing is, as an entry of the world's files or as a kind of the legend, affirmed and denied.
const KINDS: &[(&str, &str)] = &[
    ("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En K Wolf | n2 En entry:beast", "A wolf is a beast."),
    ("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En K Boar | n2 En K Animal", "A boar is an animal."),
    ("n0 Ev Be theme:n1 quality:n2 t:now a:state neg | n1 En K Wolf | n2 En entry:bird", "A wolf isn't a bird."),
];

#[test]
fn what_a_thing_is_is_said_as_an_entry_or_a_kind_affirmed_and_denied() {
    for (body, line) in KINDS {
        let m = message(body);
        assert_eq!(said(&m).as_deref(), Some(*line), "{body}");
        println!("READBACK {} {line}", if read_back(line, &m) { "same" } else { "not " });
    }
}

fn statement(body: &str) -> Message {
    message(body)
}

/// The line of several statements that differ in one role: the joined message, worded.
fn together(bodies: &[&str]) -> Option<String> {
    let ms: Vec<Message> = bodies.iter().map(|b| statement(b)).collect();
    speech::joined_values(&ms).and_then(|m| said(&m))
}

#[test]
fn up_to_three_values_of_one_role_are_one_sentence_and_a_difference_in_two_roles_is_none() {
    let hunt = |who: &str, what: &str| format!("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K {who} | n2 En K {what}");
    assert_eq!(together(&[&hunt("Wolf", "Deer"), &hunt("Wolf", "Boar")]).as_deref(), Some("Wolves hunt boars and deer."));
    let both = speech::joined_values(&[message(&hunt("Wolf", "Deer")), message(&hunt("Wolf", "Boar"))]).unwrap();
    println!("READBACK {} Wolves hunt boars and deer.", if read_back("Wolves hunt boars and deer.", &both) { "same" } else { "not " });
    let sell = |what: &str| format!("n0 Ev Sell agent:n1 theme:n2 t:now a:hab | n1 En K Host | n2 En D {what}");
    assert_eq!(together(&[&sell("Bread"), &sell("Meat"), &sell("Milk")]).as_deref(), Some("Hosts sell bread, meat and milk."));
    // the subject is the role that differs: the verb agrees with all of them
    let live = |who: &str| format!("n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En K {who} | n2 En D Forest given");
    assert_eq!(together(&[&live("Wolf"), &live("Boar")]).as_deref(), Some("Boars and wolves live in the forest."));
    // two roles differ, or an event, a tense or a number of values is not the same: none
    assert_eq!(together(&[&hunt("Wolf", "Deer"), &hunt("Boar", "Boar")]), None);
    assert_eq!(together(&[&hunt("Wolf", "Deer"), &hunt("Wolf", "Deer")]), None);
    assert_eq!(together(&[&hunt("Wolf", "Deer"), &hunt("Wolf", "Boar").replace("t:now", "t:past")]), None);
    assert_eq!(together(&[&hunt("Wolf", "Deer")]), None);
    assert_eq!(
        together(&[&hunt("Wolf", "Deer"), &hunt("Wolf", "Boar"), &hunt("Wolf", "Squirrel"), &hunt("Wolf", "Wolf")]),
        None
    );
}

#[test]
fn what_a_visitor_types_with_wait_is_still_read_as_stay() {
    for line in ["Wait here.", "Wait.", "Wait for me.", "Can you wait?", "I will wait."] {
        let a = Engine.analyze(line, &LanguageContext::everything());
        let r: Vec<String> = a.readings.iter().map(|r| speech::heard(r).0.spell()).collect();
        // the waiting verb and the staying one are kept apart; "Wait." alone is the first of them
        let verb = if line == "Wait." { "Ev Wait" } else { "Ev Stay" };
        assert!(r[0].contains(verb), "{line}: {r:?}");
    }
}

#[test]
fn a_pruned_stand_in_plan_keeps_its_message() {
    let m = message("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K Wolf | n2 En K Deer");
    let plan = speech::plan_of_message(&m, Register::Plain).unwrap();
    let pruned = crate::english::realize::pruned(&plan, &[crate::speech_plan::Role::Patient]).unwrap();
    assert_eq!(speech::said(&pruned).0, m);
    let joined = speech::joined_values(&[message("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K Wolf | n2 En K Deer"), message("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K Wolf | n2 En K Boar")]).unwrap();
    assert!(mcl_to_plan(&joined).1 .0.contains(&"joined"));
}

#[test]
fn a_list_in_a_statement_about_a_kind_takes_one_number() {
    let hunt = |what: &str| format!("n0 Ev Hunt agent:n1 patient:n2 t:now a:hab | n1 En K Wolf | n2 En {what}");
    assert_eq!(together(&[&hunt("K Deer"), &hunt("entry:sheep")]).as_deref(), Some("Wolves hunt deer and sheep."));
    let uses = |what: &str| format!("n0 Ev Use agent:n1 theme:n2 t:now a:hab | n1 En D Smith | n2 En {what}");
    assert_eq!(together(&[&uses("D Bow q:Plural"), &uses("entry:crossbow"), &uses("entry:hound")]).as_deref(), Some("A smith uses bows, crossbows and hounds."));
    // a mass noun stays as it is
    assert_eq!(together(&[&uses("D Hammer q:Plural"), &uses("D Iron")]).as_deref(), Some("A smith uses hammers and iron."));
    // one entry alone keeps its article
    assert_eq!(said(&message(&uses("entry:crossbow"))).as_deref(), Some("A smith uses a crossbow."));
}
