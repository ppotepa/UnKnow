//! Tests of what the general clause holds inside itself (docs/lingua.md 22.25): a clause or a deed after the verb, two clauses in one
//! line, a quality in a degree with its measure, and a thing with its owner.

use super::clause_tests::{holds, read};

#[test]
fn a_quality_has_a_degree_and_a_measure() {
    holds("copula-question", "Is the inn bigger than the shop?", &["quality:n2", "n2 En D Big q:Better of:n3", "n3 En D Shop given"]);
    holds("copula-question", "Is bread more expensive than meat?", &["En D Dear q:Better of:n3", "n3 En D Meat"]);
    holds("copula-question", "Is the smith better than the carpenter?", &["En D Better of:n3"]);
    holds("topmost-subject-question", "Who is the oldest in town?", &["AskWh", "Ev Be theme:n1 place:n2 quality:n3", "En D Old q:Best"]);
    holds("subject-question", "Who has the oldest axe?", &["En D Axe q:Old q:Best given"]);
    holds("which-of-two", "Who is older, you or the smith?", &["Op Or n1 n4", "En D Old"]);
    holds("how-so-is-it", "How big is the inn?", &["AskWh", "En D Big of:n3", "n3 En asked"]);
    assert_eq!(read("copula-statement", "The inn is big than the shop."), None, "a plain quality has no measure");
}

#[test]
fn a_clause_is_what_is_said_hoped_or_known() {
    holds("told-command", "Tell the smith I'm looking for him.", &["Request", "Ev Say agent:n1 recipient:n2 topic:n3", "n3 Ev Look agent:n4 theme:n5"]);
    holds("told-statement", "I hope you feel better.", &["Op Wants n1 n2", "Ev Feel agent:n3 quality:n4 t:fut"]);
    holds("told-do-question", "Do you think he is right?", &["AskIf", "Op Believes n1 n2", "n1 En addressee"]);
    holds("said-statement", "He told me that you are the mayor.", &["Report", "c:Heard", "Op Says n1 n2", "En D Mayor given"]);
    assert_eq!(read("told-command", "Say, I have work."), None, "a pause parts the two");
    holds("told-statement", "He told me to wait.", &["Ev Say agent:n1 recipient:n2 topic:n3 t:past", "Ev Stay agent:n2"]);
    holds("said-statement", "He says the inn is closed.", &["Report", "c:Heard", "Op Says n1 n2"]);
    holds("told-statement", "I heard there is a dragon.", &["Assert", "c:Heard", "n0 Ev Be"]);
}

#[test]
fn a_deed_after_the_verb_has_its_doer_from_the_clause() {
    holds("told-statement", "I like talking to you.", &["Ev Like agent:n1 topic:n2", "n2 Ev Talk agent:n1 recipient:n3"]);
    holds("told-modal-question", "Could you teach me to hunt?", &["Ev Teach agent:n1 recipient:n2 topic:n3", "n3 Ev Hunt agent:n2"]);
    holds("told-command", "Tell him to come here.", &["n2 En unknown", "Ev Come agent:n2"]);
    holds("told-subject-question", "Who taught you to hunt?", &["n1 En asked", "Ev Hunt agent:n2"]);
    holds("bare-modal-question", "Can you help me find the mill?", &["Ev Aid agent:n1 recipient:n2 topic:n3", "n3 Ev Find agent:n2"]);
    holds("would-like-to", "I would like to buy an axe.", &["Op Wants n1 n2", "Ev Buy agent:n1 theme:n3 t:fut"]);
    holds("told-do-question", "Do you have time to talk?", &["Op SoThat n1 n4", "Ev Talk agent:n2"]);
    holds("it-is-so-to-do", "It was nice talking to you.", &["Ev Seem theme:n1 quality:n2 topic:n3 t:past", "Ev Talk agent:n4 recipient:n5", "n4 En speaker"]);
    assert_eq!(read("told-statement", "I sold him to buy that he is here."), None);
}

#[test]
fn two_clauses_and_two_deeds_keep_both() {
    holds("condition-order", "If you see the smith, tell him I'm at the inn.", &["Request", "Op If.open n1 n4", "En D Smith given", "Ev Say"]);
    holds("question-condition", "Would you help me if I asked?", &["Request", "Op If.unlikely", "Ev Aid"]);
    assert_eq!(read("question-condition", "Do you know if he is at home?"), None, "what is asked is whether, and no condition");
    holds("two-deeds-command", "Take the axe and go home.", &["Op And", "Ev Take", "Ev Go"]);
    holds("told-statement", "I want to go home and sleep.", &["Op Wants n1 n2", "n2 Op And", "Ev Sleep agent:n1"]);
    holds("two-deeds-command", "Come and see me tomorrow.", &["Request", "Op And", "Ev Come", "Ev See"]);
    holds("two-deeds-statement", "He is tall and wears a green coat.", &["Op And", "En D Tall", "En D Coat q:Green"]);
}

#[test]
fn a_thing_has_its_owner_in_any_role() {
    let name = ["AskWh", "Ev Be theme:n1 quality:n3", "n1 En D Name of:n2 given", "n2 En D Mayor given", "n3 En asked"];
    holds("wh-copula-question", "What is the mayor's name?", &name);
    holds("wh-copula-question", "Where is the smith's house?", &["place:n3", "En D Home of:n2 given"]);
    holds("copula-question", "Is this Alta's shop?", &["quality:n2", "En D Shop of:n3 given", "names Alta"]);
    holds("simple-statement", "I talked to the mayor's wife.", &["recipient:n2", "En D Spouse of:n3 given", "n3 En D Mayor given"]);
    holds("wh-copula-question", "What is the name of the inn?", &["En D Name of:n2 given", "n2 En D Inn given"]);
    assert!(!read("simple-statement", "I want a loaf of bread.").unwrap_or_default().contains("of:"), "bread is no owner");
    holds("wh-copula-question", "What is your brother's name?", &["En D Name of:n2 given", "En D Brother of:n3 given", "n3 En addressee"]);
}

#[test]
fn how_many_there_are_is_asked_of_the_kind() {
    holds("how-many-there-are", "How many mills are there in town?", &["AskWh", "Ev Have agent:n1 theme:n2 place:n3 amount:n4", "En D Mill q:Plural", "n4 En asked"]);
}

#[test]
fn a_feeling_is_about_a_thing_or_a_deed() {
    holds("feels-toward-question", "Are you afraid of it?", &["Ev Feel agent:n1 patient:n2 quality:n3", "En D Afraid"]);
    holds("feels-so-to-do", "I am happy that you came.", &["Ev Feel agent:n1 quality:n2 topic:n3", "Ev Come"]);
}

#[test]
fn a_bare_auxiliary_stands_for_the_deed_just_said() {
    holds("carried-do-subject-question", "Who does?", &["AskWh", "Ev Do agent:n1 theme:n2 t:now", "n1 En asked", "n2 En unknown"]);
    holds("carried-do-question", "Don't you?", &["AskIf", "Ev Do agent:n1 theme:n2 t:now neg", "n1 En addressee", "n2 En unknown"]);
    holds("carried-do-question", "Why did he?", &["AskWh", "theme:n2 cause:n3 t:past", "n3 En asked"]);
    holds("carried-modal-subject-question", "Who can?", &["AskWh", "Ev Do agent:n1 theme:n2 t:now m:can"]);
}

#[test]
fn a_thought_left_open_is_that_something_is_so() {
    let open = ["Op Believes", "n2 Ev Be theme:n3 quality:n4", "n3 En unknown"];
    holds("do-question", "What do you think?", &[&["AskWh", "n4 En asked"][..], &open].concat());
    holds("do-question", "Do you think so?", &[&["AskIf", "n4 En unknown"][..], &open].concat());
    holds("do-question", "Don't you think?", &["AskIf", "Op Not n1", "n1 Op Believes"]);
    holds("do-question", "What do you know?", &["Ev Know agent:n1 topic:n2", "n2 En asked"]);
    holds("do-statement", "I don't believe in dragons.", &["Ev Believe agent:n1 topic:n2 neg", "n2 Ev Exist agent:n3", "En D Dragon"]);
}

#[test]
fn what_may_be_done_to_one_is_done_by_anybody() {
    holds("passive-modal-question", "Can the mayor be trusted?", &["AskIf", "Ev Have agent:n1 theme:n2 t:now m:can", "n1 En unknown", "n2 En D Trust of:n3", "n3 En D Mayor given"]);
    holds("passive-subject-question", "Who was killed yesterday?", &["AskWh", "Ev Kill agent:n1 patient:n2", "n1 En unknown", "n2 En asked"]);
    holds("passive-modal-subject-question", "What must be done?", &["AskWh", "theme:n2 t:now m:must", "n2 En asked"]);
    holds("passive-modal-statement", "Bread will be sold here tomorrow.", &["Assert", "Ev Sell agent:n1 theme:n2", "t:fut"]);
}

#[test]
fn time_until_then_and_the_last_time() {
    holds("how-long-until", "How long until evening?", &["AskWh", "Ev Have agent:n1 theme:n2 amount:n3 until:n4", "n2 En D Duration", "n3 En asked", "n4 En D Evening"]);
    holds("how-many-until", "How many days until winter?", &["Ev Have agent:n1 theme:n2 amount:n3 until:n4", "n2 En D Day", "n4 En D Winter"]);
    holds("when-last-question", "When did you last see her?", &["AskWh", "time:n3 t:past", "n3 En asked"]);
    holds("what-time-do-question", "What time do you close?", &["AskWh", "Ev Close agent:n1 time:n2", "n2 En asked"]);
}

#[test]
fn a_wish_may_hold_a_clause_with_no_verb() {
    holds("subject-question", "Who wants it dead?", &["AskWh", "Op Wants n1 n2", "n1 En asked", "n2 Ev Be theme:n3 quality:n4 t:fut", "n4 En D Dead"]);
}

#[test]
fn what_belongs_to_one_is_said_in_one_way() {
    holds("do-question", "Who does the well belong to?", &["AskWh", "Ev Belong theme:n1 recipient:n2", "n1 En D Well given", "n2 En asked"]);
    holds("copula-statement", "This axe is mine.", &["Assert", "Ev Belong theme:n1 recipient:n2", "n2 En speaker"]);
    assert_eq!(heard("Whose axe is this?").0, crate::english::Act::AskWh(crate::english::Wh::Whose));
}

#[test]
fn a_question_asks_one_of_a_kind() {
    let which = ["AskWh", "Op Rel n1 n4", "n1 Ev Be theme:n2 quality:n3", "n3 En asked"];
    holds("which-do-question", "What kind of bread do you sell?", &[&which[..], &["n2 En D Bread", "n4 Ev Sell agent:n5 theme:n2"]].concat());
    holds("which-subject-question", "Which man stole the bread?", &[&which[..], &["n2 En D Man", "n4 Ev Steal agent:n2"]].concat());
    holds("which-topmost-question", "Which smith is the best?", &[&which[..], &["n4 Ev Be theme:n2"]].concat());
}

#[test]
fn all_of_a_group_and_one_more() {
    holds("do-question", "Do all of you work here?", &["AskIf", "Ev Labour agent:n1", "n1 En D Person q:Plural of:n2 given", "n2 En addressee"]);
    holds("simple-statement", "We all work here.", &["n1 En D Person q:Plural of:n2 given", "n2 En speaker"]);
    holds("one-more-thing", "One more thing.", &["Ev Tell agent:n1 recipient:n2 topic:n3 t:fut", "n3 En D Thing"]);
    holds("another-one-please", "Another one, please.", &["Request", "Ev Have agent:n1 theme:n2", "n2 En unknown"]);
    holds("simple-statement", "I need two more axes.", &["En D Axe x2"]);
}

#[test]
fn a_question_within_the_clause_leaves_open_what_it_asks() {
    holds("told-statement", "I know where the axe is.", &["Assert", "Op Knows n1 n2", "n2 Ev Be theme:n3 place:n4", "n4 En unknown"]);
    holds("told-do-statement", "I don't know what to do.", &["Op Not n1", "Op Knows", "Ev Do agent:n2 theme:n4 t:now m:should"]);
    assert_eq!(read("told-do-question", "Do you know who stole it?"), None, "that asks who did");
}

#[test]
fn two_clauses_stand_in_the_order_of_their_times() {
    holds("statement-until", "I will wait until you come back.", &["Promise", "Op Before n1 n4", "Ev Stay", "Ev Come"]);
    holds("since-then", "I have lived here since I was a boy.", &["Op After n1 n4", "Ev Live", "En D Child"]);
    holds("order-until", "Wait here until I come back.", &["Request", "Op Before"]);
}

#[test]
fn what_is_eaten_may_be_left_unsaid() {
    holds("perfect-question", "Have you eaten?", &["AskIf", "Ev Eat agent:n1 theme:n2", "n2 En unknown"]);
    assert_eq!(read("do-question", "Did you sell?"), None, "what is sold may not");
}

#[test]
fn since_a_past_deed_is_a_cause_of_what_is_to_come() {
    holds("since-so", "I will help you since you asked.", &["Promise", "Op Because n1 n4", "n1 Ev Aid", "n4 Ev Ask"]);
    holds("statement-after", "I will go after you eat.", &["Op After n1 n4", "n1 Ev Go", "Ev Eat"]);
}

#[test]
fn an_inner_question_takes_names_and_irregular_verbs() {
    holds("told-statement", "I know what Marek sold.", &["Op Knows n1 n2", "n2 Ev Sell agent:n3 theme:n4", "t:past", "n3 En name:0"]);
    holds("told-statement", "I know where he went.", &["n2 Ev Go agent:n3 goal:n4 t:past", "n4 En unknown"]);
    holds("told-do-statement", "I don't know who you are.", &["Op Not n1", "Ev Be theme:n4 quality:n5", "n4 En addressee", "n5 En unknown"]);
}

#[test]
fn a_wish_put_as_a_condition_keeps_its_link() {
    let message = heard("If you want, I will go.").1;
    for part in ["Promise", "Op If.open n1 n4", "n1 Ev Want agent:n2 theme:n3 t:now", "n4 Ev Go agent:n5"] {
        assert!(message.contains(part), "{part} in {message}");
    }
}

#[test]
fn who_asks_for_a_person_and_what_for_a_thing() {
    use crate::english::{Act, Wh};
    assert_eq!(heard("Who was hurt?").0, Act::AskWh(Wh::Who));
    assert_eq!(heard("Who can be trusted?").0, Act::AskWh(Wh::Who));
    assert_eq!(heard("Who was killed?").0, Act::AskWh(Wh::Who));
    assert_eq!(heard("What was stolen?").0, Act::AskWh(Wh::What));
}

/// The act of the only reading of a line, and the message of it.
fn heard(line: &str) -> (crate::english::Act, String) {
    let a = crate::english::read::analyze(line, &crate::english::LanguageContext::everything());
    let reading = &a.readings[0];
    (reading.utt.act, crate::english::speech::heard(reading).0.spell())
}

#[test]
fn long_after_a_verb_is_how_long() {
    let span = ["AskWh", "Ev Live agent:n1 place:n2 time:n3 amount:n4 t:now a:done", "n3 En D Duration", "n4 En asked"];
    holds("perfect-question", "Have you lived here long?", &span);
    assert_eq!(read("simple-statement", "I don't want wood later."), None, "a time is no quality of the wood");
}

#[test]
fn a_clause_with_when_beside_a_main_clause_is_its_time() {
    let told = ["Promise", "Op After n1 n4", "n1 Ev Pay agent:n2 recipient:n3 t:fut", "n4 Ev Come agent:n2"];
    holds("once-statement", "When I come back, I will pay you.", &told);
    holds("statement-once", "I will pay you when I come back.", &told);
    holds("until-statement", "Until you pay me, I will wait here.", &["Op Before n1 n4", "n1 Ev Stay"]);
    assert_eq!(read("which-subject-question", "When I come back."), None, "\"when\" asks for no kind");
}
