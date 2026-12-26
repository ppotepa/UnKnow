//! Going on is not repeating, why has an answer, and the uncertain answer keeps its words (decision 379).
use super::*;

fn reproach(text: &str) -> bool {
    ["told you already", "Like I said", "As I said", "As I told", "As you heard"].iter().any(|w| text.contains(w))
}

fn talk() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { basis: true, worldgraph: true, ..conversation_on() });
    f
}

#[test]
fn asked_to_go_on_after_news_each_reply_is_new_until_there_is_nothing_more() {
    let mut f = talk();
    let first = asked(&mut f, "What is new?");
    let mut told = vec![first];
    for line in ["Tell me more.", "Go on.", "What else?", "Anything else?", "Tell me more.", "Go on.", "What else?", "Tell me more."] {
        let said = asked(&mut f, line);
        assert!(!reproach(&said), "{line}: {said}");
        told.push(said);
    }
    let end = told.iter().position(|t| t.contains("any more news")).unwrap_or_else(|| panic!("{told:?}"));
    assert!(end >= 1, "{told:?}");
    for (i, a) in told[..end].iter().enumerate() {
        assert!(told[..i].iter().all(|b| a != b), "a report was told twice: {told:?}");
    }
    assert!(told[end..].iter().all(|t| t.contains("any more news")), "{told:?}");
}

#[test]
fn asked_what_else_after_a_whole_list_there_is_nothing_more() {
    let mut f = talk();
    let list = asked(&mut f, "What do you sell?");
    let more = asked(&mut f, "What else?");
    let again = asked(&mut f, "Anything else?");
    assert!(!reproach(&more) && !reproach(&again), "{list} | {more} | {again}");
    assert_ne!(more, again, "{list} | {more} | {again}");
    assert_eq!(again, lingua::response::Response::NothingMore.words(), "{list} | {more}");
}

#[test]
fn why_has_a_reason_or_says_it_cannot_say_and_is_not_reproached_twice() {
    let mut f = talk();
    let _ = asked(&mut f, "Do you have bread?");
    let first = asked(&mut f, "Why?");
    let second = asked(&mut f, "Why?");
    assert!(!first.contains("Why what") && !reproach(&first), "{first}");
    assert!(!second.contains("Why what") && !reproach(&second), "{second}");
    let mut g = talk();
    let said = asked(&mut g, "What do you do?");
    let why = asked(&mut g, "Why?");
    assert!(!why.contains("Why what") && !reproach(&why), "{said} | {why}");
    // why one is of one's trade is not held
    assert!(why == lingua::response::Response::NoReason.words() || why == "I don't know.", "{said} | {why}");
}

#[test]
fn an_uncertain_answer_says_the_question_with_the_parties_turned() {
    for (line, said) in [
        ("Is the forest dangerous?", "the forest is dangerous."),
        ("Is the road safe?", "the road is safe."),
    ] {
        let mut f = talk();
        let reply = asked(&mut f, line);
        assert!(reply.ends_with(said) && reply != said, "{line}: {reply}");
    }
}

#[test]
fn to_be_told_about_a_thing_is_to_be_told_what_it_is() {
    let (mut about, mut what) = (talk(), talk());
    assert_eq!(asked(&mut about, "Tell me about the inn."), asked(&mut what, "What is the inn?"));
    let wolves = asked(&mut talk(), "Tell me about wolves.");
    assert!(wolves.contains("Wolves are dangerous"), "{wolves}");
}

#[test]
fn where_one_lives_is_a_home_the_resident_knows_or_does_not() {
    let mut f = talk();
    let said = asked(&mut f, "Where does Zed live?");
    assert!(said.contains("know") && !said.contains("day "), "{said}");
}

#[test]
fn news_event_identity_after_delivery() {
    let mut f = talk();
    f.life.set_lab(true);
    let _ = only(tell_host(&mut f, "Hi."));
    let actor = f.sim.world().people.iter().find(|p| p.id != f.host && p.id != f.visitor).unwrap().id;
    let now = f.sim.now();
    f.soc.minds.cap_held(0);
    let gist = world::Gist::new("Kill").agent(world::Who::Person(actor)).patient(world::Who::Beast(world::social::beast::BOAR))
        .at(world::Site::At(f.inn)).on(world::Moment::Day(now.day() as u32));
    let claim = know::claim::Claim::from_gist(&gist);
    let held = know::Held::own(claim, world::Evidence::Witnessed, Unit::ONE, now);
    f.soc.minds.learn_held(f.host, held);
    let first = only(tell_host(&mut f, "What's the news?"));
    assert!(first.delivered_parts.iter().any(|(_, m)| m.spell().contains("Ev Kill")), "{:?}", first.delivered_parts);
    let second = only(tell_host(&mut f, "Anything else?"));
    assert!(!second.delivered_parts.iter().any(|(_, m)| m.spell().contains("Ev Kill")));
    assert!(second.utter.text.contains("any more news"), "{}", second.utter.text);
}

#[test]
fn another_news_skips_delivered() {
    fn hold(f: &mut Fix, verb: &'static str) {
        let now = f.sim.now();
        let actor = f.sim.world().people.iter().find(|p| p.id != f.host && p.id != f.visitor).unwrap().id;
        let gist = world::Gist::new(verb).agent(world::Who::Person(actor)).patient(world::Who::Beast(world::social::beast::BOAR))
            .at(world::Site::At(f.inn)).on(world::Moment::Day(now.day() as u32));
        let fact = know::claim::Claim::from_gist(&gist);
        f.soc.minds.learn_held(f.host, know::Held::own(fact, world::Evidence::Witnessed, Unit::ONE, now));
    }
    let contains = |line: &Spoken, meaning: &str| line.delivered_parts.iter().any(|(_, m)| m.spell().contains(meaning));
    for next in ["Anything else?", "Any other news?", "Repeat that."] {
        let mut f = talk();
        f.life.set_lab(true);
        let _ = only(tell_host(&mut f, "Hi."));
        f.soc.minds.cap_held(0);
        hold(&mut f, "Attack");
        let first = only(tell_host(&mut f, "What's the news?"));
        assert!(contains(&first, "Ev Attack"), "{}", first.utter.text);
        // Learn this only now so a speaker who volunteers an extra could not tell it in the first turn.
        hold(&mut f, "Kill");
        let reply = only(tell_host(&mut f, next));
        if next == "Repeat that." {
            assert_eq!(reply.utter.text, crate::test_tongue::tongue().reported_answer(&first.utter.text));
            assert!(contains(&only(tell_host(&mut f, "Any other news?")), "Ev Kill"));
        } else {
            assert!(contains(&reply, "Ev Kill") && !contains(&reply, "Ev Attack"), "{next} {}", reply.utter.text);
        }
        let exhausted = only(tell_host(&mut f, "Any other news?"));
        assert!(exhausted.utter.text.contains("any more news"), "{}", exhausted.utter.text);
        assert!(!contains(&exhausted, "Ev Attack") && !contains(&exhausted, "Ev Kill"));
    }
}

#[test]
fn story_cursor_survives_interrupt() {
    fn learn(f: &mut Fix, mut message: lingua::mcl::Message) {
        message.source = lingua::mcl::Source::Legend;
        let claim = know::claim::Claim::try_from_message_wide(&message.canonical()).unwrap();
        f.soc.minds.learn_held(f.host, know::Held::own(claim, world::Evidence::Hearsay, Unit::from_percent(55), f.sim.now()));
    }
    fn cursor(f: &Fix) -> crate::reply::TaleCursor {
        let c = f.life.chat();
        c.convs[c.conv_of(f.host, f.visitor).unwrap()].story.as_ref().and_then(|story| story.tale).expect("a delivered tale")
    }
    let mut f = talk();
    f.life.set_organic(crate::features::Organic { canon: true, basis: true, worldgraph: true, ..conversation_on() });
    f.life.set_lab(true);
    let _ = only(tell_host(&mut f, "Hi."));
    f.soc.minds.cap_held(0);
    let canon = &f.sim.world().canon;
    let mut stories: Vec<_> = canon.tales.iter().map(|t| (t.legend.0, crate::canon_claims::tale_messages(canon, t.legend))).collect();
    stories.sort_by_key(|s| s.0);
    let [(first, a), (second, b), ..] = stories.as_slice() else { panic!("two tales") };
    learn(&mut f, a[0].clone());
    learn(&mut f, b[0].clone());
    let _ = only(tell_host(&mut f, "Tell me a legend."));
    assert_eq!((cursor(&f).legend, cursor(&f).heard), (*first, 1));
    let _ = only(tell_host(&mut f, "Tell me another legend."));
    let before = cursor(&f);
    assert_eq!((before.legend, before.heard), (*second, 1));
    assert!(before.shared(f.host, f.visitor));
    assert!(!before.shared(f.visitor, f.host));
    let _ = only(tell_host(&mut f, "What is your name?"));
    assert_eq!(cursor(&f), before);
    // The host learns the second episode only after the aside.
    learn(&mut f, b[1].clone());
    let more = only(tell_host(&mut f, "Go on."));
    assert_eq!((cursor(&f).legend, cursor(&f).heard), (*second, 3), "{}", more.utter.text);
    for line in ["Go on.", "And then what happened?", "What happened next?"] {
        let next = only(tell_host(&mut f, line));
        assert_eq!((cursor(&f).legend, cursor(&f).heard), (*second, 3));
        assert!(!next.delivered_parts.iter().any(|(_, m)| m.spell().contains(" D Boar")), "{line}: {}", next.utter.text);
        assert!(next.utter.text.contains("all I remember"), "{line}: {}", next.utter.text);
    }
}

#[test]
fn story_cursor_survives_interrupt_only_commits_delivered_episodes() {
    use crate::basis::Basis;
    use crate::speech::story::Story;
    let (a, b) = (PersonId(1), PersonId(4));
    let part = |episode| Basis::Tale { legend: 8, episode };
    let mut story = None;
    Story::hear_tale(&mut story, a, b, None, std::iter::empty(), GameTime(0));
    assert!(story.is_none());
    Story::hear_tale(&mut story, a, b, None, [part(Some(0)), part(Some(2))].into_iter(), GameTime(0));
    let before = story.as_ref().unwrap().tale.unwrap();
    assert_eq!(before.heard, 5);
    assert!(!before.unknown_end);
    Story::hear_tale(&mut story, a, b, Some(before), std::iter::empty(), GameTime(1));
    assert_eq!(story.as_ref().unwrap().tale, Some(before));
    Story::hear_tale(&mut story, b, a, Some(before), [part(Some(1))].into_iter(), GameTime(1));
    assert_eq!(story.as_ref().unwrap().tale, Some(before));
    Story::hear_tale(&mut story, a, b, None, [part(None)].into_iter(), GameTime(1));
    assert_eq!(story.as_ref().unwrap().tale, Some(before));
    Story::hear_tale(&mut story, a, b, Some(before), [part(Some(1))].into_iter(), GameTime(2));
    let done = story.as_ref().unwrap();
    assert_eq!(done.tale.unwrap().heard, 7);
    assert!(done.alive(GameTime(302)));
    assert!(!done.alive(GameTime(303)));
}
