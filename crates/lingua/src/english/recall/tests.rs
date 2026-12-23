use super::*;
use crate::english::adapt::reading_to_mcl;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// The first reading of a line as the dialogue lab prints it (`read-mcl`), on one line.
fn spelled(line: &str) -> String {
    let a = Engine.analyze(line, &cx());
    let r = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
    reading_to_mcl(r).0.spell().replace('\n', " ")
}

fn spelled_with(line: &str, speaker: Option<&str>, addressee: Option<&str>) -> (Analysis, String) {
    let mut c = cx();
    c.speaker_name = speaker.map(str::to_string);
    c.addressee_name = addressee.map(str::to_string);
    let a = Engine.analyze(line, &c);
    let s = a.readings.first().map(|r| reading_to_mcl(r).0.spell().replace('\n', " ")).unwrap_or_default();
    (a, s)
}

#[test]
fn implicit_recall_matches_the_explicit_question_with_original_spans() {
    let context = cx();
    for (text, explicit) in [
        ("Did i ask about bread?", "Did I ask you about bread?"),
        ("Did I ask about wood yesterday?", "Did I ask you about wood yesterday?"),
        ("Have I asked about bread?", "Have I asked you about bread?"),
        ("What did I ask about?", "What did I ask you?"),
        ("What did I ask?", "What did I ask you?"),
        ("What did I ask about yesterday?", "What did I ask you yesterday?"),
        ("When did I ask about wood?", "When did I ask you about wood?"),
        ("  What did I ask yesterday?  ", "What did I ask you yesterday?"),
    ] {
        let got = super::super::read::implicit_recall(text, &context).unwrap_or_else(|| panic!("{text}"));
        let want = Engine.analyze(explicit, &context);
        // the confidence is each reader's own mark (the explicit question is a construction's now): what is said is the same
        let said = |r: &[super::super::Reading]| r.iter().map(|r| (r.utt.clone(), r.certainty)).collect::<Vec<_>>();
        assert_eq!(said(&got.readings), said(&want.readings), "{text}");
        assert_eq!(said(&got.sentences), said(&want.sentences), "{text}");
        assert_eq!(got.seq.messages.len(), 1, "{text}");
        let (start, end) = got.seq.messages[0].span;
        assert_eq!(&text[start..end], text.trim(), "{text}");
        let (message, lost) = reading_to_mcl(&got.readings[0]);
        assert!(lost.0.is_empty() && message.validate().is_ok(), "{text}");
        assert!(message.spell().contains("t:past"), "{text}");
    }
}

#[test]
fn implicit_recall_leaves_other_constructions_to_the_regular_reader() {
    for text in ["Did I ask about bread before yesterday?", "Did I ask about bread earlier?",
        "What did I last ask?", "\"Did I ask about bread?\"", "Did I ask about wood again?"] {
        assert!(super::super::read::implicit_recall(text, &cx()).is_none(), "{text}");
    }
    let context = cx();
    for text in [
        "Did I ask you about bread?",
        "Did I ask him about bread?",
        "Did I ask Alta about bread?",
        "Did I ask the clerk about bread?",
        "Did I ask the clerk?",
        "Did I ask bread?",
        "Did I ask to you about bread?",
        "Did I ask from you about bread?",
        "Who did I ask about bread?",
        "My friend asked about bread.",
        "Did you ask about bread?",
        "Do I ask about bread?",
        "Ask about bread!",
        "Did I ask about bread and wood?",
        "Did I ask about bread? Did I ask about wood?",
        "Did I ask about?",
    ] {
        assert!(super::super::read::implicit_recall(text, &context).is_none(), "{text}");
    }
    let implicit = "Did I ask about bread?";
    let regular = Engine.analyze(implicit, &context);
    let candidate = super::super::read::implicit_recall(implicit, &context).unwrap();
    assert_ne!(regular.readings, candidate.readings);
}

/// One table: each line of the packet, with the message it must give.
#[test]
fn the_lines_about_a_talk_and_memory_are_read_with_their_meaning() {
    const HEAD: &str = "mcl1 ";
    let rows: &[(&str, &str)] = &[
        ("Have we met before?", "AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Meet agent:n1 patient:n2 t:past | n1 En speaker | n2 En addressee"),
        ("Have you seen me before?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now a:done | n1 En addressee | n2 En speaker"),
        ("When did we last talk?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
        ("Did we talk yesterday?", "AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday"),
        ("We talked yesterday.", "Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday"),
        ("We talked about bread.", "Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Bread"),
        ("Do you remember when we talked?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
        ("Do you remember when we spoke?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
        ("Do you remember me?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Remember agent:n1 topic:n2 | n1 En addressee | n2 En speaker"),
        ("Do you remember what I asked you?", "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
        ("What did I ask you yesterday?", "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Ask agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday | n4 En asked"),
        ("Did I ask you about apples?", "AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Apple q:Plural"),
        ("Did I ask you today about apples?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Today | n4 En D Apple q:Plural"),
        ("What did I tell you?", "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
        ("What did you tell me yesterday?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En addressee | n2 En speaker | n3 En D Yesterday | n4 En asked"),
        ("Did I tell you my name?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Name of:n4 given | n4 En speaker"),
        ("Who did you see today?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today"),
        ("Do I owe you anything?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Owe agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Thing | n3 En addressee"),
        ("Who was at the market this morning?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En asked | n2 En D Market given | n3 En D Morning x1 given"),
        ("Do you remember when you sold me bread?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En addressee | n2 En D Bread | n3 En speaker | n4 En asked"),
    ];
    let mut wrong = Vec::new();
    for (line, want) in rows {
        // how sure a question is said differs by its reader: what is asked is the same
        let (got, want) = (spelled(line).replace("c:DontKnow", "c:Sure"), want.replace("c:DontKnow", "c:Sure"));
        if got != format!("{HEAD}{want}") {
            wrong.push(format!("{line}\n   got  {got}\n   want {HEAD}{want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn past_trade_questions_keep_their_item_participant_and_time() {
    const HEAD: &str = "mcl1 ";
    let rows: &[(&str, &str)] = &[
        ("Did I buy anything from you?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En addressee"),
        ("Did I buy anything from Alta?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En name:0 | names Alta"),
        ("Did I buy anything from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Thing | n3 En addressee | n4 En D Yesterday"),
        ("Did I buy anything today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Thing | n3 En D Today"),
        ("Did I buy any wood from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Wood | n3 En addressee | n4 En D Yesterday"),
        ("Did I buy two loaves from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Bread x2 | n3 En addressee | n4 En D Yesterday"),
        ("Didn't I buy anything yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past neg | n1 En speaker | n2 En D Thing | n3 En D Yesterday"),
        ("Did I not buy two loaves from you today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past neg | n1 En speaker | n2 En D Bread x2 | n3 En addressee | n4 En D Today"),
        ("Did you buy any from me today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En addressee | n2 En D Thing | n3 En speaker | n4 En D Today"),
        ("Have I given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past | n1 En speaker | n2 En D Wood | n3 En addressee"),
        ("Have I given any wood to you yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past | n1 En speaker | n2 En D Wood | n3 En addressee"),
        ("Haven't I given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past neg | n1 En speaker | n2 En D Wood | n3 En addressee"),
        ("Have I not given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past neg | n1 En speaker | n2 En D Wood | n3 En addressee"),
    ];
    for (line, want) in rows {
        let expected = format!("{HEAD}{want}");
        let direct = read(line).unwrap_or_else(|| panic!("{line}: no recall reading"));
        let (message, lost) = reading_to_mcl(&direct);
        assert!(lost.0.is_empty(), "{line}: {lost:?}");
        assert!(message.validate().is_ok(), "{line}: {}", message.spell());
        assert_eq!(message.spell().replace('\n', " "), expected, "{line}");
        // a question has the certainty "do not know" where a construction reads it
        assert_eq!(spelled(line).replace("c:DontKnow", "c:Sure"), expected, "{line} through Engine::analyze");
    }
}

#[test]
fn negative_trade_assertions_are_not_questions() {
    for line in ["I didn't buy anything yesterday.", "I haven't given you any wood yet."] {
        assert!(read(line).is_none(), "{line}");
        let analysis = Engine.analyze(line, &cx());
        assert!(analysis.readings.iter().all(|reading| reading.utt.act != Act::AskIf), "{line}");
    }
}

#[test]
fn trade_recall_does_not_broaden_unmodelled_or_unspecified_forms() {
    let buy = legend::concept("Buy").unwrap();
    let thing = legend::concept("Thing").unwrap();
    for line in [
        "Did I buy?",
        "Did I buy anything from him?",
        "Did I buy anything from you before yesterday?",
        "Did I buy anything earlier today?",
        "Have I given you anything yet?",
        "Did you buy any today?",
        "Did you buy any from him today?",
        "Didn't I buy anything from him yesterday?",
        "Didn't he buy anything from me yesterday?",
        "Have I given wood with you?",
        "Have I given you any wood before yesterday?",
    ] {
        assert!(read(line).is_none(), "{line}");
        let analysis = Engine.analyze(line, &cx());
        for reading in &analysis.readings {
            let (message, _) = reading_to_mcl(reading);
            assert!(
                !message.nodes.iter().any(|node| match node {
                    // with the other side said, known or not, it asks of no deal with just anybody
                    Node::Ev { concept, roles, .. } if *concept == buy && !roles.iter().any(|(r, _)| *r == MRole::Source) => roles.iter().any(|(role, id)| {
                        *role == MRole::Theme
                            && matches!(message.nodes.get(id.0 as usize), Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })) if *concept == thing && qualities.is_empty())
                    }),
                    _ => false,
                }),
                "unsupported form fell through as an unrestricted Buy: {line}: {}",
                message.spell()
            );
        }
    }
}

#[test]
fn a_talk_has_no_empty_topic_and_the_lines_lose_nothing() {
    for line in ["Did we talk yesterday?", "We talked yesterday.", "When did we last talk?", "Have we met before?", "Do I owe you anything?"] {
        let a = Engine.analyze(line, &cx());
        let (m, lost) = reading_to_mcl(&a.readings[0]);
        assert!(lost.0.is_empty(), "{line}: {lost:?}");
        assert!(!m.spell().contains("Nx"), "{line}: {}", m.spell());
        assert!(m.validate().is_ok(), "{line}");
        assert!(a.unknown.is_empty() && a.unsupported.is_none(), "{line}");
    }
}

#[test]
fn we_is_read_so_only_for_a_talk_and_a_meeting() {
    // elsewhere "we" stays as it was (no speaker and addressee as one doer)
    for line in ["We saw you.", "We asked you about bread.", "We told you my name."] {
        assert!(read(line).is_none(), "{line}");
    }
    assert!(read("We met yesterday.").is_some());
    assert!(read("Did we meet today?").is_some());
    assert!(read("We quarrelled yesterday.").is_some());
}

#[test]
fn a_line_with_a_word_more_is_not_taken_whole() {
    for line in ["Did we talk yesterday at the inn?", "Did I ask you about apples and pears?", "Do you remember me well?", "What did I ask you here?"] {
        assert!(read(line).is_none(), "{line}");
    }
}

#[test]
fn the_four_requests_to_repeat_read_as_before() {
    let before = [
        // (round 2, docs/lingua.md 19.6: "What did you say?" is the question of the event, the Say of the addressee)
        ("What did you say?", "AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked"),
        ("Could you repeat that?", "Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 | n1 En addressee | n2 Nx 0+0"),
        ("Pardon?", "Clarify sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
        ("Repeat that.", "Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 | n1 En addressee | n2 Nx 0+0"),
    ];
    for (line, want) in before {
        assert_eq!(spelled(line), format!("mcl1 {want}"), "{line}");
    }
}

#[test]
fn the_new_topics_are_valid_in_the_legend() {
    // an entity as the topic of Remember, Ask, Tell and Talk (decision 59); the others still need a proposition
    let ok = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Remember agent:n1 topic:n2 | n1 En addressee | n2 En speaker";
    assert!(crate::mcl::Message::parse(ok).unwrap().validate().is_ok());
    let bad = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 topic:n2 | n1 En addressee | n2 En speaker";
    assert!(crate::mcl::Message::parse(bad).map(|m| m.validate().is_err()).unwrap_or(true));
}

// ---- the three small faults (packet L1)

#[test]
fn a_capital_that_began_a_sentence_is_lowered_after_a_lead_in() {
    use crate::english::lead::{asked_before, Asked};
    for (said, want) in [
        ("My name is Wina.", "As I said, my name is Wina."),
        ("Your bread is ready.", "As I said, your bread is ready."),
        ("Our inn is full.", "As I said, our inn is full."),
        ("His name is Bran.", "As I said, his name is Bran."),
        ("Her shop is shut.", "As I said, her shop is shut."),
        ("Their road is long.", "As I said, their road is long."),
        ("Many people live here.", "As I said, many people live here."),
        ("Good bread costs 2 coins.", "As I said, good bread costs 2 coins."),
        ("Hello, friend.", "As I said, hello, friend."),
        ("Hi there.", "As I said, hi there."),
        // never "I", never a name
        ("I have no bread.", "As I said, I have no bread."),
        ("Wina has bread.", "As I said, Wina has bread."),
    ] {
        assert_eq!(asked_before(Asked::AsSaid, said, 0), want);
    }
}

#[test]
fn a_name_typed_in_lower_case_is_the_name() {
    let (a, s) = spelled_with("hello wina", None, Some("Wina"));
    let (b, t) = spelled_with("Hello Wina", None, Some("Wina"));
    assert_eq!((&a.readings, &a.unknown, &a.unsupported), (&b.readings, &b.unknown, &b.unsupported));
    assert!(a.unknown.is_empty() && s.starts_with("mcl1 Greet"), "{s}");
    assert_eq!(s, t);
    // the two parts of a greeting with a question
    let (a, _) = spelled_with("hi wina, how are you?", None, Some("Wina"));
    let (b, _) = spelled_with("Hi Wina, how are you?", None, Some("Wina"));
    assert!(a.unknown.is_empty());
    assert_eq!((&a.readings, &a.unknown, &a.unsupported), (&b.readings, &b.unknown, &b.unsupported));
    let parts = |x: &Analysis| x.seq.messages.iter().map(|m| m.reading.as_ref().map(|r| reading_to_mcl(r).0.spell())).collect::<Vec<_>>();
    assert_eq!(parts(&a), parts(&b));
    assert_eq!(a.seq.messages.len(), 2);
    assert!(a.seq.messages.iter().all(|m| m.clear()));
    // the speaker's name too, and a word of the lexicon is not made a name
    let (a, _) = spelled_with("my name is ilka", Some("Ilka"), None);
    assert!(a.unknown.is_empty());
    let (a, _) = spelled_with("is the baker here?", None, Some("Baker"));
    assert!(a.unknown.is_empty());
}

#[test]
fn i_would_like_is_a_want_never_a_liking() {
    let want = spelled("I want two loaves.");
    assert!(want.contains("Ev Want"), "{want}");
    assert_eq!(spelled("I'd like two loaves please."), want);
    assert_eq!(spelled("I would like two loaves."), want);
    // "would like" is said of now, as a state: the want is the same whether a reader says so or not
    let wanted = |line: &str| spelled(line).replace(" t:now a:state", "");
    assert_eq!(wanted("I would like a loaf."), wanted("I want a loaf."));
    for line in ["I'd like two loaves please.", "I would like a loaf."] {
        assert!(!spelled(line).contains("Like"), "{line}");
    }
    // a liking stays a liking
    assert!(spelled("I like bread.").contains("Ev Like"));
}

#[test]
fn full_names_are_one_transfer_participant_and_keep_roles_and_time() {
    const HEAD: &str = "mcl1 ";
    let rows: &[(&str, &str, &str)] = &[
        (
            "Did I buy any from Bedre Harlley?",
            "Bedre Harlley",
            "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En name:0 | names Bedre Harlley",
        ),
        (
            "Did I buy bread from Bedre Brantham yesterday?",
            "Bedre Brantham",
            "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
        ),
        (
            "Did I sell bread to Bedre Brantham yesterday?",
            "Bedre Brantham",
            "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
        ),
        (
            "Did I give bread to Bedre Brantham yesterday?",
            "Bedre Brantham",
            "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
        ),
    ];
    for (line, name, want) in rows {
        let reading = read(line).unwrap_or_else(|| panic!("{line}: no recall reading"));
        let (message, lost) = reading_to_mcl(&reading);
        assert!(lost.0.is_empty(), "{line}: {lost:?}");
        assert!(message.validate().is_ok(), "{line}: {}", message.spell());
        assert_eq!(message.spell().replace('\n', " "), format!("{HEAD}{want}"), "{line}");
        assert!(message.spell().contains(&format!("names {name}")), "{line}: {}", message.spell());
    }
}

#[test]
fn named_transfers_still_require_a_complete_and_valid_source() {
    for line in [
        "Did I buy any yesterday?",
        "Did I buy bread from Bedre Harlley Gaulm Sherv yesterday?",
        "Did I buy bread from Bedre Brantham yesterday at noon?",
        "Did I sell bread to Bedre Brantham maybe yesterday?",
    ] {
        assert!(read(line).is_none(), "{line}");
    }
}
