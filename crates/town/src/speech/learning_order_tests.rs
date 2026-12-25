// Included into `speech::tests` (it uses its fixture). Card D03: a question about a new form that was never said
// leaves no guess behind, so a later "yes" teaches nothing.

fn d3_learning() -> crate::features::Organic {
    crate::features::Organic { learning: true, grammar: true, intent: true, ..Default::default() }
}

fn d3_guesses(f: &Fix) -> usize {
    f.life.chat.convs.iter().filter(|c| c.guess.is_some()).count()
}

fn d3_rules(f: &Fix) -> usize {
    f.life.chat.repertoires.get(&f.host.0).map_or(0, |r| r.learned_rules().len())
}

#[test]
fn d3_a_question_cancelled_before_it_is_said_leaves_no_guess_and_a_yes_teaches_nothing() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Covet some bread?", Volume::Say, to);
    // Out of the door before the clarifying question is due: it is cancelled, never said.
    f.place_visitor(None, Some(Pos::new(0, 0)));
    assert!(f.wait(15).is_empty());
    assert_eq!(f.life.chat().counters().cancelled, 1);
    assert_eq!(d3_guesses(&f), 0, "no guess is left by a question nobody heard");
    // Back within the ten minutes: an accidental "yes" confirms nothing.
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.place_visitor(Some(inn), Some(tile));
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "no pattern is learnt from a question that was not asked");
    assert_eq!(d3_guesses(&f), 0);
}

#[test]
fn d3_a_question_that_is_said_keeps_its_guess_and_a_yes_confirms_it() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Covet some bread?", Volume::Say, to);
    let spoken = f.wait(15);
    assert_eq!(f.life.chat().counters().cancelled, 0);
    assert!(spoken.iter().any(|s| s.utter.text.starts_with("Do you mean")), "{:?}", spoken.iter().map(|s| s.utter.text.clone()).collect::<Vec<_>>());
    assert_eq!(d3_guesses(&f), 1, "the delivered question waits for its answer");
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_guesses(&f), 0, "the answer spends the guess");
    assert!(d3_rules(&f) >= 1, "and the form is learnt");
}

fn d42_commitments(f: &Fix) -> (usize, usize, usize) {
    (f.life.chat.bonds.len(), f.life.chat.taken_up.len(), f.life.chat.meat.len())
}

/// Card D42: the reply is checked against the way it is delivered. The guest steps away in the same room, beyond
/// what a spoken line carries (7 tiles for "say"; the older `hearing` let the whole room hear), before the question is due.
#[test]
fn d42_a_guest_out_of_range_in_the_same_room_is_not_asked_and_a_later_yes_teaches_nothing() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.say("Covet some bread?", Volume::Say, to);
    f.place_visitor(Some(inn), Some(Pos::new(tile.x + 7, tile.y)));
    assert!(f.wait(15).is_empty(), "nothing is said to a guest who cannot be reached");
    assert_eq!(f.life.chat().counters().cancelled, 1);
    assert_eq!(d3_guesses(&f), 0, "no hypothesis is left");
    let commitments = d42_commitments(&f);
    f.place_visitor(Some(inn), Some(tile));
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "no pattern is learnt from a question that was not delivered");
    assert_eq!(d3_guesses(&f), 0);
    assert_eq!(d42_commitments(&f), commitments, "no commitment changed");
}

/// The edge: at 6 tiles the same room still hears the question (the control of the test above).
#[test]
fn d42_a_guest_at_the_edge_of_a_say_is_still_asked() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.say("Covet some bread?", Volume::Say, to);
    f.place_visitor(Some(inn), Some(Pos::new(tile.x + 6, tile.y)));
    let spoken = f.wait(15);
    assert!(spoken.iter().any(|s| s.utter.text.starts_with("Do you mean")), "{:?}", spoken.iter().map(|s| s.utter.text.clone()).collect::<Vec<_>>());
    assert_eq!(d3_guesses(&f), 1);
}

// Cards B06C and B07B (wave 5): a guess about a new form is answered only by the one asked, to a question that was said and
// heard whole, by a plain yes or no; evidence of a learnt form is shared and counted once for each speech; a word taught is
// testimony and a name a resident makes is its own entry; a resident says a learnt form at three or six uses and not before.

/// The guess about "Covet some bread?", asked by the host of the visitor and heard whole: the state the answers below start from.
fn d5_asked(f: &mut Fix) -> Option<PersonId> {
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Covet some bread?", Volume::Say, to);
    let spoken = f.wait(15);
    assert!(spoken.iter().any(|s| s.utter.text.starts_with("Do you mean")), "{:?}", spoken.iter().map(|s| s.utter.text.clone()).collect::<Vec<_>>());
    assert_eq!(d3_guesses(f), 1, "the delivered question waits for its answer");
    to
}

fn d5_hyp() -> lingua::learn_kinds::Hypothesis {
    lingua::learn_kinds::Hypothesis { head: "covet".into(), pattern: "covet {x}".into(), canonical: "Do you want {x}?".into(), line: "Do you want a drink?".into(), group: "a drink".into() }
}

/// A talk is open (the visitor greeted the host); a guess is put into it by hand.
fn d5_with_guess(f: &mut Fix, from: PersonId, thread: u64) {
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Good day.", Volume::Say, to);
    f.wait(15);
    let ci = f.life.chat.conv_of(f.host, f.visitor).expect("the greeting opened a talk");
    let (me, at, conv) = (f.host, f.sim.now(), f.life.chat.convs[ci].id);
    f.life.chat.convs[ci].guess = Some(Guess { me, from, at, hyp: d5_hyp(), thread, conv });
}

#[test]
fn d5_a_plain_yes_to_the_question_that_was_heard_teaches_the_form_and_no_commitment_changes() {
    let mut f = Fix::new();
    let to = d5_asked(&mut f);
    let commitments = d42_commitments(&f);
    f.say("Yes.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 1, "the form is learnt once");
    assert_eq!(d3_guesses(&f), 0, "the answer spends the guess");
    assert_eq!(d42_commitments(&f), commitments, "a clarification of wording accepts no deal and promises nothing");
}

#[test]
fn d5_a_no_drops_the_guess_and_teaches_nothing() {
    let mut f = Fix::new();
    let to = d5_asked(&mut f);
    f.say("No.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0);
    assert_eq!(d3_guesses(&f), 0);
}

#[test]
fn d5_an_acceptance_of_a_proposal_or_a_line_that_is_more_than_a_plain_yes_confirms_nothing() {
    for line in ["Sounds good.", "Yes, but not that."] {
        let mut f = Fix::new();
        let to = d5_asked(&mut f);
        let commitments = d42_commitments(&f);
        f.say(line, Volume::Say, to);
        f.wait(15);
        assert_eq!(d3_rules(&f), 0, "{line:?} learns no form");
        assert_eq!(d42_commitments(&f), commitments, "{line:?} accepts no deal");
    }
}

#[test]
fn d5_the_answer_is_typed_agreement_or_refusal_and_never_an_acceptance_or_a_longer_line() {
    use crate::speech::learning::{answer_of, Answer};
    for yes in ["yes", "Yes.", "YEAH!", "sure", "exactly", "that's right"] {
        assert_eq!(answer_of(crate::test_tongue::tongue(), yes), Some(Answer::Yes), "{yes}");
    }
    for no in ["no", "No.", "nope", "not really", "I don't think so"] {
        assert_eq!(answer_of(crate::test_tongue::tongue(), no), Some(Answer::No), "{no}");
    }
    for other in ["sounds good", "works for me", "yes but not that", "no yes", "bread", "", "maybe"] {
        assert_eq!(answer_of(crate::test_tongue::tongue(), other), None, "{other:?}");
    }
}

#[test]
fn d5_a_guess_whose_question_was_never_said_cannot_be_confirmed() {
    let mut f = Fix::new();
    let from = f.visitor;
    d5_with_guess(&mut f, from, 0);
    assert_eq!(d3_guesses(&f), 1);
    let to = Some(f.host);
    f.say("Yes.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "no question of the host's was said or heard after the guess was made");
    assert_eq!(d3_guesses(&f), 0, "the answer spends it all the same");
}

#[test]
fn d5_a_guess_made_for_a_later_line_is_not_answered_by_an_earlier_one() {
    let mut f = Fix::new();
    let from = f.visitor;
    d5_with_guess(&mut f, from, u64::MAX);
    let to = Some(f.host);
    f.say("Yes.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "an answer is a line after the one the question was about");
}

#[test]
fn d5_a_guess_for_another_teacher_is_neither_answered_nor_spent_by_this_one() {
    let mut f = Fix::new();
    let other = PersonId(f.visitor.0 + 7);
    d5_with_guess(&mut f, other, 0);
    let to = Some(f.host);
    f.say("Yes.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0);
    assert_eq!(d3_guesses(&f), 1, "the question was for someone else, and stays for them");
}

#[test]
fn d5_a_yes_for_a_line_that_does_not_read_whole_teaches_nothing_and_upgrades_no_reading() {
    let mut f = Fix::new();
    let to = d5_asked(&mut f);
    let ci = f.life.chat.conv_of(f.host, f.visitor).expect("the talk");
    f.life.chat.convs[ci].guess.as_mut().expect("the guess").hyp.line = "Flibber the glorp?".into();
    f.say("Yes.", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "a form is not learnt for a line the reader cannot read");
    assert_eq!(d3_guesses(&f), 0);
}

#[test]
fn d5_a_yes_after_the_guess_window_confirms_nothing_and_the_same_yes_in_time_does() {
    // Card F220: the answer counts only within `GUESS_WINDOW` of the question being heard. The short wait is the control: it
    // shows that this very set-up learns the form, so the long wait cannot pass for want of a talk or a question.
    let after = |seconds: u32| {
        let mut f = Fix::new();
        let to = d5_asked(&mut f);
        f.wait(seconds);
        f.say("Yes.", Volume::Say, to);
        f.wait(15);
        (d3_rules(&f), d3_guesses(&f))
    };
    assert_eq!(after(60), (1, 0), "in time: learnt, and the guess is spent");
    assert_eq!(after(9 * 60), (1, 0), "a minute before the window ends the talk and the guess still stand, so only the window can refuse the 11-minute yes");
    let (rules, guesses) = after(11 * 60);
    assert_eq!((rules, guesses), (0, 0), "a late yes teaches nothing and leaves no guess standing");
}

/// A line of a resident, as the listener's pending reply holds it.
fn d5_pending(me: PersonId, speaker: PersonId, because: u64, line: &str, understood: bool) -> Pending {
    Pending {
        work: None,
        before: Default::default(),
        conv: 1,
        me,
        speaker,
        because,
        heard_at: GameTime(0),
        due: GameTime(0),
        volume: Volume::Say,
        heard: Default::default(),
        dialogue: reply::Dialogue::Ordinary,
        gap: None,
        understood,
        reconstructed: false,
        filled: false,
        report: Report::None,
        line: line.into(),
        completed: None,
        bias: 0,
        decision: None,
        looking: false,
        stages: None,
    }
}

#[test]
fn d5_an_accepted_reading_is_evidence_of_a_learnt_form_whoever_said_it_and_counts_once_for_each_speech() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let (host, resident) = (f.host, PersonId(f.visitor.0 + 9));
    let rep = f.life.chat.repertoires.entry(host.0).or_default();
    assert!(rep.learn_pattern("covet {x}", "Do you want {x}?", f.visitor.0, 0));
    let uses = |f: &Fix| f.life.chat.repertoires[&f.host.0].learned_uses("covet {x}");
    // A resident's accepted line, a player's, and the same speech read again.
    f.life.chat.note_form_use(&d5_pending(host, resident, 11, "Covet a drink?", true));
    assert_eq!(uses(&f), Some(1), "a resident's line is evidence too");
    f.life.chat.note_form_use(&d5_pending(host, resident, 11, "Covet a drink?", true));
    assert_eq!(uses(&f), Some(1), "the same speech is the same use");
    f.life.chat.note_form_use(&d5_pending(host, f.visitor, 12, "Covet a drink?", true));
    assert_eq!(uses(&f), Some(2));
    // A line that was not understood, or that does not use the form, is no evidence of it.
    f.life.chat.note_form_use(&d5_pending(host, resident, 13, "Covet a drink?", false));
    f.life.chat.note_form_use(&d5_pending(host, resident, 14, "Is the bread fresh?", true));
    assert_eq!(uses(&f), Some(2));
    assert!(f.life.chat.repertoires[&host.0].own_forms(255).is_empty(), "two uses are not yet enough to say it oneself");
}

#[test]
fn d5_a_resident_says_a_learnt_form_just_at_three_uses_when_curious_and_six_when_not_and_not_a_use_before() {
    let mut f = Fix::new();
    let me = f.host;
    let curious = f.sim.world().people[me.index()].character.curiosity >= crate::repertoire::CURIOUS_FROM;
    let at = if curious { crate::repertoire::OWN_CURIOUS } else { crate::repertoire::OWN_PLAIN };
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let rep = f.life.chat.repertoires.entry(me.0).or_default();
    assert!(rep.learn_pattern("covet {x}", "Do you want {x}?", f.visitor.0, 0));
    for n in 1..=at {
        let said = f.life.chat.own_form(me, "Do you want a drink?", f.sim.world());
        assert_eq!(said, None, "after {} uses of {at}", n - 1);
        f.life.chat.note_form_use(&d5_pending(me, f.visitor, 100 + u64::from(n), "Covet a drink?", true));
    }
    assert_eq!(f.life.chat.own_form(me, "Do you want a drink?", f.sim.world()), Some("Covet a drink?".to_string()), "at {at} uses");
    // The line it says is read back as the line it replaces, and a line that is no question of that form stays as it was.
    assert_eq!(f.life.chat.own_form(me, "Do you want a drink.", f.sim.world()), None);
    assert_eq!(f.life.chat.own_form(me, "How much is bread?", f.sim.world()), None);
}

#[test]
fn d5_a_resident_that_needs_a_name_makes_one_from_its_own_facts_and_it_is_its_own_entry() {
    use lingua::learn_kinds::{Attr, Known, Refusal};
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    // `names_of` reads the chat's own mode (a line sets it from the life when it is said); this test never says a line.
    f.life.chat.set_mode(crate::organic::SpeechMode::Organic);
    let me = f.host;
    let axe = |attrs: Vec<Attr>| Known { kind: Concept::Axe, attrs };
    let (mine, other) = (axe(vec![Attr::Quality(lingua::marks::Quality::Red)]), axe(vec![]));
    let now = f.sim.now();
    let made = {
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: &f.life.projects, stands: Vec::new(), quote: None, requests: &[] };
        f.life.chat.coin_name(me, &mine, std::slice::from_ref(&other), 5, &g, now, 77)
    };
    assert_eq!(made, Ok("the red axe".to_string()));
    let rep = &f.life.chat.repertoires[&me.0];
    let entry = rep.coined_of(crate::repertoire::word_key("the red axe")).expect("the name is kept");
    // Its own: taught by itself, in this speech, for this thing, and grounded because it knows the thing.
    assert_eq!((entry.from, entry.origin, entry.sense, entry.parent), (me.0, 77, Some(5), Concept::Axe));
    assert!(rep.speaks_name(entry.key), "a resident says the name of a thing it knows");
    assert!(rep.productive().is_empty() && rep.receptive().is_empty(), "no word of the vocabulary changed");
    // The one who hears it reads it by its ordinary words; it has no entry of its own, and the namer's reads it back.
    assert_eq!(f.life.chat.names_of(me), vec![("the red axe".to_string(), Concept::Axe)]);
    assert!(f.life.chat.names_of(f.visitor).is_empty());
    // Asked again it collides with itself; with nothing to tell it from, no name is needed; and nothing is kept for either.
    let again = {
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: &f.life.projects, stands: Vec::new(), quote: None, requests: &[] };
        let twin = f.life.chat.coin_name(me, &mine, std::slice::from_ref(&other), 5, &g, now, 78);
        let alone = f.life.chat.coin_name(me, &mine, &[], 5, &g, now, 79);
        (twin, alone)
    };
    assert_eq!(again.0, Err(Refusal::Collides("the red axe".to_string())));
    assert_eq!(again.1, Err(Refusal::Unneeded));
    assert_eq!(f.life.chat.repertoires[&me.0].coined().len(), 1);
}

#[test]
fn d5_a_word_taught_is_told_as_testimony_naming_its_teacher_and_a_disputed_one_is_not_told_at_all() {
    use crate::repertoire::{Repertoire, Teaching};
    let mut rep = Repertoire::new();
    let teach = |from: u32, parent| Teaching { parent, from, day: 1, entry: None, sense: None, origin: u64::from(from) };
    rep.teach("croissant", teach(7, Concept::Bread));
    rep.teach("croissant", teach(8, Concept::Bread));
    let told = |rep: &Repertoire, who: u32| crate::answers::coined::reply(rep, PersonId(who), "Croissant").map(|(said, basis)| (said, basis == crate::basis::Basis::Told(PersonId(who))));
    // To a teacher: "you told me", resting on that teacher; to anyone else: "I was told", resting on the latest.
    assert_eq!(told(&rep, 7), Some(("You told me a croissant is a kind of bread.".to_string(), true)));
    assert_eq!(told(&rep, 8), Some(("You told me a croissant is a kind of bread.".to_string(), true)));
    let other = crate::answers::coined::reply(&rep, PersonId(9), "croissant").expect("told to a stranger");
    assert_eq!(other.0, "I was told a croissant is a kind of bread.");
    assert_eq!(other.1, crate::basis::Basis::Told(PersonId(8)));
    // Said only of the kind: no stock, no price, no recipe in it. And none at all while two senses are in dispute.
    assert!(!other.0.contains(char::is_numeric));
    rep.teach("croissant", teach(9, Concept::Salt));
    assert_eq!(crate::answers::coined::reply(&rep, PersonId(9), "croissant"), None);
}
