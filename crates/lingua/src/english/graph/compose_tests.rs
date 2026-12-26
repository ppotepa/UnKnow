//! Tests of the clause made of parts (docs/lingua.md 22.24): the verb group, the noun group, the edge pieces and coordination.

use crate::english::graph::{classify, meaning, run, with_grammar};
use crate::english::LanguageContext;

/// The message the row `name` reads the line as; none when it does not read it.
fn read(name: &str, line: &str) -> Option<String> {
    let words = classify(line);
    with_grammar(|g| {
        let out = run(g, line, &words).outcome.clone();
        out.parses.iter().filter(|p| g.constructions()[p.construction].name == name).find_map(|p| match meaning::of(g, p, &words, line, &LanguageContext::everything()) {
            Ok(meaning::Meaning::Reading(_, m)) => Some(m.spell()),
            _ => None,
        })
    })
    .expect("the English grammar compiles")
}

/// Each line is read by the row, and its message has the part.
fn each(name: &str, lines: &[(&str, &str)]) {
    let wrong: Vec<String> = lines.iter().filter_map(|(line, part)| match read(name, line) {
        None => Some(format!("{name} does not read {line}")),
        Some(message) => (!message.contains(part)).then(|| format!("{line}: no `{part}` in {message}")),
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_modal_says_how_sure_a_deed_gone_by_is() {
    each("modal-perfect-statement", &[
        ("He might have taken the axe.", "Ev Take agent:n1 theme:n2 t:past m:may"),
        ("She must have seen the wolf.", "Ev See agent:n1 theme:n2 t:past m:must"),
        ("You should not have sold the bread.", "t:past m:should neg"),
    ]);
    each("modal-perfect-question", &[
        ("Could he have stolen the bread?", "AskIf"),
        ("What should I have done?", "Ev Do agent:n1 theme:n2 t:past m:should"),
        ("Why should I have helped you?", "cause:n3 t:past m:should"),
    ]);
    each("modal-perfect-subject-question", &[
        ("Who might have taken them?", "Ev Take agent:n1 theme:n2 t:past m:may | n1 En asked"),
        ("What could have killed the boar?", "Ev Kill agent:n1 patient:n2 t:past m:can | n1 En asked"),
        ("Who should have helped the smith?", "Ev Aid agent:n1 recipient:n2 t:past m:should | n1 En asked"),
    ]);
    // what would have been is against what was, and the legend has no word for it here
    assert_eq!(read("modal-perfect-statement", "I would have come."), None);
}

#[test]
fn a_modal_stands_over_a_deed_under_way() {
    each("modal-progressive-statement", &[
        ("I might be working tomorrow.", "a:ong m:may"),
        ("She will be baking bread.", "Ev Make agent:n1 theme:n2 t:fut a:ong"),
        ("He must be sleeping.", "Ev Sleep agent:n1 t:now a:ong m:must"),
    ]);
    each("modal-progressive-question", &[
        ("Will you be working tomorrow?", "Ev Labour agent:n1 time:n2 t:fut a:ong"),
        ("Could he be hiding in the inn?", "Ev Conceal agent:n1 place:n2 t:now a:ong m:can"),
        ("What will she be baking?", "n2 En asked"),
    ]);
}

#[test]
fn a_deed_goes_on_till_now() {
    each("perfect-progressive-statement", &[
        ("I have been sleeping in the inn for a week.", "Ev Sleep agent:n1 place:n2 time:n3 t:now a:doneong"),
        ("He has been stealing bread.", "Ev Steal"),
        ("She has not been working.", "a:doneong neg"),
    ]);
    each("perfect-progressive-question", &[
        ("Have you been waiting for me?", "a:doneong"),
        ("What has he been selling?", "Ev Sell"),
        ("Has she been working here?", "Ev Labour"),
    ]);
    each("how-long-have-been-question", &[
        ("How long have you been working with wood?", "Ev Labour agent:n1 time:n2 instrument:n3 amount:n4 t:now a:doneong"),
        ("How long has he been living here?", "Ev Live"),
        ("How long have they been waiting?", "a:doneong"),
    ]);
}

#[test]
fn the_one_who_does_it_is_asked_with_any_verb_group() {
    each("modal-subject-question", &[("Who will come tomorrow?", "Ev Come agent:n1"), ("Who would buy an axe?", "Ev Buy agent:n1 theme:n2 t:fut"), ("Who might need help?", "m:may")]);
    each("perfect-subject-question", &[("Who has seen him?", "Ev See agent:n1 theme:n2 t:now a:done"), ("Who has bought an axe?", "Ev Buy"), ("What has killed the boar?", "Ev Kill")]);
    each("subject-progressive-question", &[("Who is working here?", "a:ong"), ("Who else is coming?", "Ev Come"), ("Who is baking bread?", "Ev Make")]);
}

#[test]
fn what_would_be_is_to_come() {
    each("modal-question", &[
        ("Would you come with me to the inn?", "Request"),
        ("Would she lend me the axe?", "Ev Lend"),
        ("What would you pay me for the axe?", "Ev Pay agent:n1 recipient:n2 purpose:n3 amount:n4 t:fut"),
    ]);
    // it binds nobody: neither a promise nor a refusal
    each("modal-statement", &[("I would not blame you.", "Assert"), ("I would not sell it.", "Assert"), ("She would help you.", "Ev Aid agent:n1 recipient:n2 t:fut")]);
    // what one would like is what one wants now
    each("modal-question", &[("What would you like?", "Ev Want agent:n1 theme:n2 t:now")]);
}

#[test]
fn a_question_within_the_clause_takes_any_verb_group() {
    each("told-statement", &[
        ("I know what he has been selling.", "Ev Sell agent:n3 theme:n4 t:now a:doneong"),
        ("I know where she will be sleeping.", "Ev Sleep agent:n3 place:n4 t:fut a:ong"),
        ("I know who might have taken it.", "Ev Take agent:n3 theme:n4 t:past m:may"),
    ]);
}

#[test]
fn a_thing_is_someones_or_a_measure_of_something() {
    each("simple-statement", &[
        ("I met a friend of yours.", "of:n"),
        ("She sold an axe of mine.", "of:n"),
        ("He found a horse of my brother's.", "of:n"),
        ("I bought a bag of flour.", "Ev Buy"),
        ("She sold two sacks of flour.", "x2"),
        ("He ate a piece of bread.", "D Bread"),
    ]);
    // "a small one" is a thing of a kind the talk says
    each("simple-statement", &[("I bought a small one.", "D Thing q:Small"), ("She sold the old one.", "D Thing q:Old given"), ("He took that one.", "D Thing given")]);
}

#[test]
fn a_house_is_called_by_its_family_and_a_place_by_its_name() {
    each("do-question", &[("Does the Brantham house sell bread?", "D Home of:n"), ("Do you know the Rusk house?", "names Rusk"), ("Did he see the Kellham forge?", "names Kellham")]);
    each("how-get-to", &[("How do I get to the Shrine of Aelur?", "names Aelur"), ("How do I get to Cordham Farm?", "names Cordham Farm"), ("How do I get to the mill?", "D Mill")]);
}

#[test]
fn what_stands_before_the_verb_is_set_apart_by_its_place() {
    each("do-question-of-one", &[("Do the people at the mill sell bread?", "of:n"), ("Does the man from the inn buy wood?", "of:n"), ("Do the guards near the well help you?", "of:n")]);
    each("copula-question-of-one", &[("Is the bread from the inn good?", "D Bread of:n"), ("Is that man over there your brother?", "D Man given"), ("Is the water in this well cold?", "D Water of:n")]);
}

#[test]
fn a_preposition_may_be_more_than_one_word() {
    each("simple-statement", &[
        ("She ran out of bread.", "Ev Lack"),
        ("He came out of the inn.", "source:n"),
        ("I walked from the inn to the mill.", "source:n2 goal:n3"),
        ("She slept next to the well.", "place:n"),
        ("He worked in front of the inn.", "place:n"),
    ]);
    // of two places the second says which one the first is
    each("simple-statement", &[("She slept in the house next to the well.", "of:n"), ("He worked at the mill near the inn.", "of:n"), ("I live on the farm beside the well.", "of:n")]);
}

#[test]
fn a_quality_has_a_grade_and_an_equal() {
    each("copula-question", &[("Is it always this cold?", "D Cold"), ("Is it warm enough?", "D Warm"), ("Is she as old as the mayor?", "D Old of:n")]);
    each("copula-statement", &[("It was that bad.", "D Bad"), ("The bread is good enough.", "D Good"), ("He is as tall as my brother.", "of:n")]);
}

#[test]
fn a_time_comes_back_and_a_time_is_of_a_kind() {
    each("do-question", &[("Do you sleep here every night?", "D Night"), ("Do you work every morning?", "D Morning"), ("Do you walk the square every evening?", "D Evening")]);
    each("going-to-question", &[("Is it going to be a dry week?", "D Week q:Dry"), ("Is it going to be a cold night?", "D Night q:Cold"), ("Is it going to be a long day?", "D Day q:Long")]);
}

#[test]
fn a_clause_closes_with_one_within_it() {
    each("do-question-told", &[("What do you need to make bread?", "Op SoThat"), ("What do you do to help people?", "Op SoThat"), ("Why did you come to see me?", "Op SoThat")]);
    each("going-to-question-told", &[("Are you going to teach me to hunt?", "t:fut"), ("Are you going to ask him to come?", "t:fut"), ("Is she going to tell him to wait?", "t:fut")]);
    // what is to come is no going for a purpose
    assert_eq!(read("progressive-question-told", "Are you going to help me?"), None);
}

#[test]
fn how_long_and_how_far_are_asked_of_the_deed_and_the_way() {
    each("how-long-it-takes-to", &[("How long does it take to walk from here to the mill?", "source:n"), ("How long would it take you to bake bread?", "Ev Make"), ("How long will it take to repair the axe?", "Ev Repair")]);
    each("how-long-a-thing-takes-to", &[("How long does an axe take you to make?", "theme:n2"), ("How long does the bread take to bake?", "D Bread"), ("How long will the axe take to repair?", "D Axe")]);
    each("how-long-it-lasts", &[("How long does the night last?", "D Night"), ("How long do the days last in summer?", "D Summer"), ("How long does the winter last here?", "D Winter")]);
    each("is-it-far-to", &[("Is it far from here to the mill?", "D Mill"), ("Is it a long walk to Cordham Farm?", "names Cordham Farm"), ("Is it a long way from the inn to the well?", "D Well")]);
    each("what-does-one-think-of", &[("What does she think of the shrine?", "Ev Like"), ("What do they think about the mayor?", "D Mayor"), ("What did he think of my bread?", "t:past")]);
}

#[test]
fn a_piece_at_the_edge_leaves_the_clause_as_it_is() {
    let alone = |line: &str| crate::english::graph::view(line, &LanguageContext::everything()).message;
    let same = |name: &str, lines: &[(&str, &str)]| {
        for (line, clause) in lines {
            assert!(read(name, line).is_some(), "{name} does not read {line}");
            assert_eq!(alone(line), alone(clause), "{name}: {line}");
        }
    };
    same("line-before-a-closing", &[
        ("Where is the smith, do you know?", "Where is the smith?"),
        ("What did he buy, do you remember?", "What did he buy?"),
        ("Why are you sad, if I may ask?", "Why are you sad?"),
        ("I have no bread, to be honest.", "I have no bread."),
    ]);
    same("line-after-an-opening", &[
        ("One more thing, where is the inn?", "Where is the inn?"),
        ("To be honest, I have no bread.", "I have no bread."),
        ("By the way, do you sell wood?", "Do you sell wood?"),
    ]);
    same("line-after-a-lead", &[("And what did he buy?", "What did he buy?"), ("So do you sell wood?", "Do you sell wood?"), ("But I have no bread.", "I have no bread.")]);
    // an open question stays open, whatever answer is offered with it
    same("question-with-an-answer-offered", &[
        ("Who took the axe, the smith?", "Who took the axe?"),
        ("What did he buy, bread or wood?", "What did he buy?"),
        ("Where did you see him, near the inn?", "Where did you see him?"),
    ]);
    same("line-with-one-named-again", &[
        ("Do you know Ada, the smith?", "Do you know Ada?"),
        ("I want an axe, a small one.", "I want an axe."),
        ("I saw Bran, your brother.", "I saw Bran."),
    ]);
    // without the pause the words are a part of the clause, and a list stays a list
    assert_eq!(read("line-before-a-closing", "Where is the smith do you know?"), None);
    assert_eq!(read("question-with-an-answer-offered", "Do you sell bread, wood?"), None);
}

#[test]
fn a_statement_is_put_to_be_confirmed() {
    each("statement-to-be-confirmed", &[("You sell bread, is that right?", "AskIf"), ("The smith lives here, is that true?", "Ev Live"), ("He killed the wolf, is it so?", "Ev Kill")]);
}

#[test]
fn what_a_line_is_to_speak_of_stands_where_its_pronoun_is() {
    each("line-about-a-thing", &[("As for the bread, is it fresh?", "D Bread given"), ("Back to the axe, do you sell it?", "theme:n2"), ("About the smith, where does he live?", "D Smith")]);
    each("line-about-a-thing-named-first", &[("The smith, where does he live?", "D Smith"), ("The axe, do you sell it?", "D Axe given"), ("Your brother, is he at home?", "D Brother of:n")]);
    // a name before a line is the one spoken to, whom "it" does not mean
    each("line-about-a-thing-named-first", &[("Ada, is it far?", "D Far"), ("Bran, is the bread fresh?", "D Bread given"), ("Ada, I have no wood.", "D Wood")]);
}

#[test]
fn clauses_are_joined_by_the_word_between_them() {
    each("question-of-two-deeds", &[("Should I sell it or keep it?", "Op Or"), ("Can you bake bread and sell it?", "Op And"), ("Will you stay here or go home?", "Op Or")]);
    each("statement-of-two-deeds", &[("I can bake bread and carry wood.", "Op And"), ("You could wait here or go home.", "Op Or"), ("They sell bread and buy wood.", "Op And")]);
    each("two-commands", &[("Come here or go home.", "Op Or"), ("Take the axe and then go home.", "Op And"), ("Sit down and eat.", "Op And")]);
    each("statement-against", &[("He sells bread, but he has no flour.", "Op And"), ("I looked for him, but he was not at home.", "Op And"), ("She is old, but she works.", "Op And")]);
    each("question-until", &[("Where did you live before you came here?", "Op Before"), ("Can I see it before I pay?", "Op Before"), ("Will you wait until I come back?", "Op Before")]);
    each("order-so-that", &[("Hide the axe so he does not find it.", "Op SoThat"), ("Speak so that I can hear you.", "Op SoThat"), ("Open the door so she can work.", "Op SoThat")]);
}

#[test]
fn a_line_is_read_with_each_of_the_parts_joined_in_it() {
    each("simple-statement", &[("I bought a bag of flour and an old axe.", "Op And"), ("She sold wood or bread.", "Op Or"), ("He slept at the inn and at the mill.", "Op And")]);
    each("copula-question", &[("Is it near the well or the inn?", "Op Or"), ("Is he old or young?", "Op Or"), ("Is she a smith or a baker?", "Op Or")]);
    // what is denied of the one or the other is denied of both
    each("negative-command", &[("Do not tell the smith or the mayor.", "Op And")]);
}

/// The message of a line said when an axe and a bowl were spoken of.
fn after_things(line: &str) -> String {
    use crate::{english::Concept, mentions};
    let mut cx = LanguageContext::everything();
    let thing = |concept| mentions::Mention { kind: mentions::Kind::Thing, concept, name: None, id: None, coins: None, plural: false, said: None, quality: None, ago: 0 };
    cx.mentions = vec![thing(Concept::Bowl)];
    let was = crate::english::read::graph_first();
    crate::english::read::set_graph_first(true);
    let a = crate::english::read::analyze(line, &cx);
    crate::english::read::set_graph_first(was);
    a.readings.iter().map(|r| crate::english::speech::heard(r).0.spell()).collect::<Vec<_>>().join(" || ")
}

#[test]
fn an_it_that_is_nobodys_means_nothing_of_the_talk() {
    for line in ["Is it going to be a dry week?", "How long does it take on foot?", "How long does it take to walk to the mill?", "Is it safe to go there?", "Is it a cold day?"] {
        let m = after_things(line);
        assert!(!m.is_empty() && !m.contains("D Bowl"), "{line}: {m}");
    }
    // what is asked of a thing stays the thing's
    for line in ["Is it heavy?", "Do you sell it?", "How much is it?"] {
        let m = after_things(line);
        assert!(m.contains("D Bowl"), "{line}: {m}");
    }
}

#[test]
fn one_is_the_noun_of_its_clause() {
    for (line, noun) in [("Is your house the one with the red door?", "D Home"), ("Is this axe the one you made?", "D Axe"), ("Is the door the one with the small key?", "D Door")] {
        let m = after_things(line);
        assert!(m.matches(noun).count() == 2 && !m.contains("D Bowl"), "{line}: {m}");
    }
}

/// The messages of a line by the readers of any line, spoken to one called `who`.
fn heard(who: &str, line: &str) -> String {
    let mut cx = LanguageContext::everything();
    cx.addressee_name = Some(who.to_string());
    let was = crate::english::read::graph_first();
    crate::english::read::set_graph_first(true);
    let a = crate::english::read::analyze(line, &cx);
    crate::english::read::set_graph_first(was);
    a.sentences.iter().map(|r| crate::english::speech::heard(r).0.spell()).collect::<Vec<_>>().join(" || ")
}

/// Each line has every part of the row in its messages.
fn says(lines: &[(&str, &[&str])]) {
    let wrong: Vec<String> = lines.iter().filter_map(|(line, parts)| {
        let m = heard("Leric", line);
        parts.iter().find(|p| !m.contains(**p)).map(|p| format!("{line}: no `{p}` in {m}"))
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn one_is_told_a_thing_and_the_place_after_says_whom() {
    says(&[
        ("Please do not tell anyone in the town.", &["Ev Tell", "D Person of:n3", "D Town given"]),
        ("Did you tell anyone at the inn?", &["D Person of:n3", "D Inn given"]),
        ("Do not tell anyone at the mill.", &["D Person of:n3", "D Mill given"]),
    ]);
}

#[test]
fn the_weather_is_asked_of_no_thing() {
    says(&[
        ("Leric, is it going to rain today, do you think?", &["Ev Be", "D Rain", "D Today"]),
        ("Is it going to rain tomorrow, do you think?", &["Ev Be", "D Tomorrow"]),
        ("Is it going to be hot tomorrow?", &["theme:n1", "D Weather given", "D Hot"]),
        ("Will it be foggy tomorrow?", &["D Weather given", "D Foggy"]),
        ("Is it going to be cold in the winter?", &["D Weather given", "D Cold"]),
    ]);
    // with no time said it may be a thing
    assert!(!heard("Leric", "Will it be dry?").contains("D Weather"));
}

#[test]
fn how_long_the_way_takes_is_how_far_it_is() {
    says(&[
        ("How long does it take on foot?", &["D Distance given", "quality:n3"]),
        ("How long would it take me from here?", &["D Distance given"]),
        ("How long does it take to walk from here to the inn?", &["D Distance given", "D Inn given"]),
        ("How long will it take to ride from here to the mill?", &["D Distance given", "D Mill given"]),
        ("How long does it take to get from here to Cordham Farm?", &["D Distance given", "names Cordham Farm"]),
    ]);
}

#[test]
fn a_line_keeps_what_it_says_beside_what_is_called_before_and_after_it() {
    says(&[
        ("And where is the Brantham Forge?", &["Ev Be", "place:n2", "names Brantham Forge"]),
        ("So where is Cordham Farm?", &["place:n2", "names Cordham Farm"]),
        ("When do you usually get up, Leric?", &["Ev Wake", "time:n2", "n2 En asked"]),
        ("When does the smith get up?", &["Ev Wake", "D Smith"]),
        ("What time did she get up?", &["Ev Wake"]),
        ("Thanks, Leric, I could eat a horse, honestly.", &["Thank", "D Hungry"]),
        ("Thanks, I have bread, to be honest.", &["Thank", "Ev Have"]),
    ]);
}

#[test]
fn parts_joined_are_said_as_they_are_alone() {
    for (line, alone) in [("I'll take the axe and the bread.", ["I'll take the axe.", "I'll take the bread."]), ("I'll take the flour and the wood.", ["I'll take the flour.", "I'll take the wood."]), ("I sold the axe or the bread.", ["I sold the axe.", "I sold the bread."])] {
        let (m, clauses) = (heard("Leric", line), alone.map(|a| heard("Leric", a)));
        for c in &clauses {
            let thing = c.split("En D ").nth(1).unwrap_or_else(|| panic!("no thing in {c}"));
            assert!(m.contains(&format!("D {thing}")), "{line}: no `{thing}` in {m}");
        }
    }
}

#[test]
fn a_preposition_at_the_end_is_said_of_what_the_line_names() {
    says(&[
        ("I just need someone to talk to.", &["Op SoThat", "Ev Need", "Ev Talk", "recipient:n3"]),
        ("I want someone to talk to.", &["Ev Want", "Ev Talk", "recipient:"]),
        ("She needs someone to work with.", &["Ev Need", "Ev Labour"]),
        ("I need a house to live in.", &["Ev Need", "Ev Live", "place:"]),
    ]);
}

#[test]
fn whom_a_thing_is_for_is_whose_it_is_to_be() {
    says(&[
        ("Who is the bread for?", &["Ev Belong", "D Bread given", "En asked"]),
        ("Who are the axes for?", &["Ev Belong", "D Axe"]),
        ("The bread is for the smith.", &["Ev Belong", "D Smith given"]),
        ("Is it for you?", &["Ev Belong", "En addressee"]),
        ("The wood is for my brother.", &["Ev Belong", "D Brother of:"]),
    ]);
}

#[test]
fn the_kind_that_is_liked_is_kept() {
    says(&[
        ("What is your favourite food?", &["Op Rel", "D Food", "Ev Like"]),
        ("Which is your favourite season?", &["Op Rel", "Ev Like"]),
        ("What animal do you like best?", &["Op Rel", "Ev Like"]),
        ("What bread do you like most?", &["Op Rel", "D Bread", "Ev Like"]),
    ]);
}

#[test]
fn a_verb_has_the_deed_its_object_gives_it() {
    says(&[
        ("Who runs the mill?", &["Ev Own", "D Mill given"]),
        ("Do the smith and the baker share a house?", &["Ev Have", "D Home"]),
        ("Did you share a room?", &["Ev Have", "D Room"]),
        ("I share my bread with her.", &["Ev Give", "recipient:"]),
        ("They would send me away.", &["Ev Bring", "En speaker"]),
        ("What is it made of?", &["Ev Make", "source:"]),
        ("What is this axe made of?", &["Ev Make", "D Axe", "source:"]),
        ("Is the door made of wood?", &["Ev Make", "D Door", "D Wood"]),
    ]);
}

#[test]
fn one_is_born_as_one_does_a_deed() {
    says(&[
        ("I was born here.", &["Ev Born agent:n1", "n1 En speaker"]),
        ("They were born here.", &["Ev Born agent:n1", "place:n2"]),
        ("She was born in winter.", &["Ev Born", "D Winter"]),
    ]);
}

#[test]
fn what_one_is_there_for_and_what_a_thing_is_good_for() {
    says(&[
        ("I am not here to steal bread.", &["Op SoThat", "Ev Be", "Ev Steal agent:n2"]),
        ("I am here to help the smith.", &["Ev Aid"]),
        ("Is the water good to drink?", &["Ev Be", "D Good", "Ev Drink"]),
        ("Is this bread safe to eat?", &["Ev Be", "D Bread", "Ev Eat"]),
    ]);
}

#[test]
fn a_pronoun_is_what_it_is_however_many_of_it() {
    for (line, alone) in [("Do you make them all?", "Do you make them?"), ("Did you sell it all?", "Did you sell it?")] {
        assert_eq!(heard("Leric", line), heard("Leric", alone), "{line}");
    }
    says(&[("Would you teach me to weave one?", &["Ev Teach"]), ("Can you teach me to make one?", &["Ev Teach", "Ev Make"]), ("I want to buy one.", &["Ev Buy"])]);
}

#[test]
fn whether_it_is_true_asks_what_is_said() {
    each("is-it-true-that", &[("Is it true that the smith sells bread?", "Ev Sell"), ("Is it true you killed the wolf?", "Ev Kill"), ("Are you sure that he lives here?", "Ev Live")]);
}

#[test]
fn a_thing_the_message_does_not_hold_is_told_as_left_out() {
    use crate::english::graph::left_out;
    let read = |line: &str| crate::english::read::analyze(line, &LanguageContext::everything());
    // the message of another line, which holds nothing of this one's thing
    for (line, other, lost) in [("Is the axe old?", "Is it old?", "axe"), ("Do you sell the axe?", "Do you sell it?", "axe"), ("Where is the inn?", "Where is he?", "inn")] {
        assert_eq!(left_out(line, &read(other)).and_then(|(a, b)| line.get(a..b)), Some(lost), "{line}");
        assert_eq!(left_out(line, &read(line)), None, "{line}");
    }
}

/// The rows made of parts, each with the examples of its file.
const ROWS: &[&str] = &[
    "modal-perfect-statement", "modal-perfect-question", "modal-perfect-subject-question", "modal-progressive-statement", "modal-progressive-question",
    "modal-progressive-subject-question", "perfect-progressive-statement", "perfect-progressive-question", "perfect-progressive-subject-question",
    "modal-subject-question", "perfect-subject-question", "passive-perfect-statement", "passive-modal-perfect-statement", "how-long-have-been-question",
    "do-question-told", "modal-question-told", "perfect-question-told", "progressive-question-told", "going-to-question-told", "perfect-statement-told",
    "progressive-statement-told", "going-to-statement-told", "do-question-of-one", "modal-question-of-one", "perfect-question-of-one", "progressive-question-of-one",
    "passive-question-of-one", "do-statement-of-one", "modal-statement-of-one", "perfect-statement-of-one", "progressive-statement-of-one", "passive-statement-of-one",
    "simple-statement-of-one", "copula-question-of-one", "copula-statement-of-one", "wh-copula-question-of-one", "is-there-any", "how-long-it-takes-to",
    "how-long-a-thing-takes-to", "how-long-it-lasts", "how-long-the-way-takes", "how-long-on-foot", "is-it-far-to", "who-is-it-for", "what-is-it-made-of", "is-it-true-that", "what-does-one-think-of",
    "line-after-a-lead", "line-after-an-opening", "line-before-a-closing", "statement-to-be-confirmed", "question-with-an-answer-offered",
    "line-with-one-named-again", "line-about-a-thing", "line-about-a-thing-named-first", "line-about-a-thing-at-a-place-named-first", "two-questions",
    "question-of-two-deeds", "statement-of-two-deeds", "two-statements", "two-deeds-of-one", "two-commands", "copula-question-told", "copula-question-of-one-told", "copula-statement-told", "which-is-liked-better", "which-do-question-told", "is-it-so-or-just",
    "statement-against", "though-statement", "statement-though", "question-until", "question-after",
    "question-once", "order-so-that", "question-so-that",
];

#[test]
fn every_row_made_of_parts_reads_its_examples() {
    let examples = |name: &str| with_grammar(|g| g.constructions().iter().find(|c| c.name == name).map(|c| c.examples.clone())).flatten().unwrap_or_else(|| panic!("no row {name}"));
    let silent: Vec<(&str, String)> = ROWS.iter().flat_map(|name| examples(name).into_iter().map(move |line| (*name, line))).filter(|(name, line)| read(name, line).is_none()).collect();
    assert_eq!(silent, Vec::new());
}

#[test]
fn a_house_that_is_open_sells() {
    says(&[
        ("The inn is open.", &["Ev BusinessOpen theme:n1", "D Inn given"]),
        ("Is the mill open today?", &["AskIf", "Ev BusinessOpen", "D Mill given", "D Today"]),
        ("Will the shop be open tomorrow?", &["Ev BusinessOpen", "t:fut"]),
        ("Is the farm open now?", &["Ev BusinessOpen", "D Farm"]),
    ]);
}

#[test]
fn one_yet_to_be_met_is_told_when_met() {
    says(&[
        ("Tell the smith if you see her.", &["Op If", "Ev Tell", "Ev See"]),
        ("Could you tell the mayor if he comes?", &["Op If", "D Mayor", "Ev Come"]),
        ("Tell your brother if you find it.", &["Op If", "Ev Find"]),
    ]);
}

#[test]
fn the_end_of_a_time_is_that_time() {
    says(&[
        ("Can I stay until the end of the week?", &["until:", "D Week"]),
        ("Will you work until the end of the day?", &["until:", "D Day"]),
        ("Can I stay until the end of winter?", &["until:", "D Winter"]),
    ]);
}

#[test]
fn what_it_is_like_is_no_thing_and_feels_nothing() {
    says(&[
        ("That is good to know.", &["quality:", "D Good", "Ev Know"]),
        ("It is hard to find.", &["D Hard", "Ev Find"]),
        ("This is safe to eat.", &["D Safe", "Ev Eat"]),
    ]);
    for line in ["That is good to know.", "It is hard to find.", "This is safe to eat."] {
        let read = heard("Bran", line);
        assert!(!read.contains("Ev Feel") && !read.contains("D Illness"), "{line}: {read}");
    }
}

#[test]
fn a_line_whose_dropped_words_carry_its_sense_is_not_read_without_them() {
    for (line, wrong) in [
        ("May I ask you something about yourself?", "D Thing"),
        ("What did you get up to yesterday?", "Ev Take"),
        ("Could you make something like that for a traveller?", "D Thing |"),
        ("Who runs things around here?", "Ev Own"),
        ("I do not have coins to replace what was lost.", "D Coin"),
    ] {
        let read = heard("Bran", line);
        assert!(!read.contains(wrong), "{line}: {read}");
    }
}

#[test]
fn a_lone_thing_of_ones_own_leaves_nothing_out() {
    let cx = LanguageContext::everything();
    let was = crate::english::read::graph_first();
    crate::english::read::set_graph_first(true);
    let left: Vec<(&str, Option<(usize, usize)>)> = ["Your age?", "Your name?", "I am looking for the mayor of the town.", "I would like to know the price of bread.", "What do you eat when you are off duty?"]
        .into_iter()
        .map(|line| (line, crate::english::read::analyze(line, &cx).unsupported))
        .collect();
    crate::english::read::set_graph_first(was);
    assert!(left.iter().all(|(_, left)| left.is_none()), "{left:?}");
}

#[test]
fn a_sum_said_by_its_number_is_not_left_out() {
    let cx = LanguageContext::everything();
    let was = crate::english::read::graph_first();
    crate::english::read::set_graph_first(true);
    let lines = ["The two measures of flour cost 6 coins.", "Two measures of flour cost 6 coins.", "The two loaves of bread cost 3 coins.", "I will kill the boar for 15 coins."];
    let left: Vec<(&str, Option<(usize, usize)>)> = lines.into_iter().map(|line| (line, crate::english::read::analyze(line, &cx).unsupported)).collect();
    crate::english::read::set_graph_first(was);
    assert!(left.iter().all(|(_, left)| left.is_none()), "{left:?}");
}

#[test]
fn every_day_is_a_time_and_a_house_has_an_owner() {
    for (line, right) in [
        ("I give you a loaf every day.", "D Daily"),
        ("I will kill the boar for 15 coins.", "amount:n3"),
        ("Are you the owner of Jorl Forge?", "Ev Own agent:n1 theme:n2"),
        ("Are you happy with your life here?", "D Happy"),
    ] {
        let read = heard("Bran", line);
        assert!(read.contains(right), "{line}: {read}");
    }
}
