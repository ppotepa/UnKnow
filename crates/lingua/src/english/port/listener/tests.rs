//! The English side of the neutral listener read: the view in neutral terms and the English context it stands for.

use super::*;
use crate::english::{compat, Act, LanguageContext};
use crate::mcl::{Message, Record};
use crate::plan::LanguagePort;

const LINE: &str = "Do you have bread?";

/// An English context with something in every field, so that no field can be dropped without a test noticing.
fn rich() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 4, concept: Concept::Man, person: true, name: Some("Hera".to_string()) },
        Referent { id: 9, concept: Concept::Bread, person: false, name: None },
    ];
    let said = Utterance { act: Act::Assert, content: None, cue: None };
    cx.last = Some(said.clone());
    cx.mentions = vec![
        Mention { kind: Kind::Refusal, concept: Concept::Thing, name: None, id: None, coins: None, plural: false, said: Some(Box::new(said)), quality: None, ago: 0 },
        Mention { kind: Kind::Thing, concept: Concept::Axe, name: None, id: Some(2), coins: Some(7), plural: true, said: None, quality: Some(Quality::Red), ago: 0 },
        Mention { kind: Kind::Person, concept: Concept::Man, name: Some("Hera".to_string()), id: Some(4), coins: None, plural: false, said: None, quality: None, ago: 0 },
    ];
    cx.speaker_name = Some("Ilka".to_string());
    cx.addressee_name = Some("Hera".to_string());
    cx.daypart = Some(Daypart::Night);
    cx.here = Some(6);
    cx.learned = vec![("got any".to_string(), "do you have".to_string())];
    cx.coined = vec![("zork".to_string(), Concept::Bread)];
    cx
}

#[test]
fn the_facts_of_an_english_context_give_the_same_context_back_and_lose_nothing() {
    let cx = rich();
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Refusal && m.said.is_some()), "the fixture has a refusal with its words");
    assert!(!cx.learned.is_empty() && !cx.coined.is_empty() && cx.last.is_some() && cx.daypart.is_some());
    let facts = listener_facts(&cx);
    let (back, lost) = context_of(&facts.view());
    assert_eq!(back, cx);
    assert_eq!(lost, Vec::<Loss>::new());
    assert_eq!(losses(&facts.view()), lost);
}

#[test]
fn every_part_of_the_day_goes_there_and_back() {
    for part in [Daypart::Morning, Daypart::Day, Daypart::Evening, Daypart::Night] {
        assert_eq!(Daypart::from(PartOfDay::from(part)), part);
    }
    assert_eq!(PartOfDay::from(Daypart::Day), PartOfDay::Afternoon);
    assert_eq!(Daypart::from(PartOfDay::Afternoon), Daypart::Day);
}

#[test]
fn what_english_cannot_take_from_a_view_is_a_named_loss() {
    let none = Attachment::default();
    let clean = ListenerView::bare(&none);
    assert!(losses(&clean).is_empty());

    let prior = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert_eq!(losses(&ListenerView { prior: Some(&prior), ..clean }), [Loss::PriorMeaning]);
    // English keeps its own last utterance beside the view: then the prior meaning is not missing.
    let own = taught(Vec::new(), Vec::new(), Some(Utterance { act: Act::Assert, content: None, cue: None }));
    assert!(losses(&ListenerView { prior: Some(&prior), taught: &own, ..clean }).is_empty());

    let nameless = [ViewReferent { id: 12, concept: None, person: false, name: None }];
    assert_eq!(losses(&ListenerView { referents: &nameless, ..clean }), [Loss::ReferentWithoutConcept(12)]);

    let refusal = [ViewMention { kind: MentionKind::Thing, concept: Concept::Bread, name: None, id: None, coins: None, plural: false, quality: None, ago: 0, said: Attachment::default() }, ViewMention { kind: MentionKind::Refusal, concept: Concept::Thing, name: None, id: None, coins: None, plural: false, quality: None, ago: 0, said: Attachment::default() }];
    assert_eq!(losses(&ListenerView { mentions: &refusal, ..clean }), [Loss::RefusalWithoutWords(1)]);

    // a quality that is no word of the reader (a legend row of a thing) is named, and the mention is read without it
    let unworded = [ViewMention { kind: MentionKind::Thing, concept: Concept::Bread, name: None, id: None, coins: None, plural: false, quality: Some(Concept::Bread.mcl()), ago: 0, said: Attachment::default() }];
    assert!(Quality::from_mcl(Concept::Bread.mcl()).is_none(), "bread is no quality");
    assert_eq!(losses(&ListenerView { mentions: &unworded, ..clean }), [Loss::QualityWithoutWord(0)]);
    assert_eq!(context_of(&ListenerView { mentions: &unworded, ..clean }).0.mentions[0].quality, None);

    let unordered = [Concept::Bread, Concept::Person, Concept::Bread];
    assert_eq!(losses(&ListenerView { knows: &unordered, ..clean }), [Loss::VocabularyOrder]);
    let (back, _) = context_of(&ListenerView { knows: &unordered, ..clean });
    assert_eq!(back.knows, [Concept::Person, Concept::Bread], "the copy English reads is in order and without doubles");

    let foreign = Attachment::of(5u8);
    assert_eq!(losses(&ListenerView { taught: &foreign, ..clean }), [Loss::ForeignTaught]);
}

#[test]
fn an_empty_vocabulary_is_a_listener_who_knows_nothing_and_not_one_who_knows_everything() {
    let none = Attachment::default();
    let bare = ListenerView::bare(&none);
    let adapter = English::without_settings();
    let context = Context::default();
    let ignorant = adapter.read_for_listener(LINE, &context, &bare);
    let facts = listener_facts(&LanguageContext::everything());
    let knowing = adapter.read_for_listener(LINE, &context, &facts.view());
    let hints = &ignorant.hints;
    assert!(!hints.unknown.is_empty() || !hints.class_only.is_empty() || !hints.missing.is_empty(), "{ignorant:?}");
    assert_ne!(ignorant.hints, knowing.hints);
}

#[test]
fn one_english_read_gives_the_graph_the_hints_and_the_analysis_of_the_same_pass() {
    let adapter = English::without_settings();
    let context = Context::default();
    let mut nothing = LanguageContext::everything();
    nothing.knows.clear();
    for cx in [LanguageContext::everything(), nothing, rich()] {
        let facts = listener_facts(&cx);
        let reading = adapter.read_for_listener(LINE, &context, &facts.view());
        let (turns, analysis) = adapter.read_english(LINE, &context, &cx);
        assert_eq!(reading.turns, turns.checked(LINE));
        assert_eq!(reading.hints, compat::hints_of(&analysis));
        assert_eq!(compat::analysis_in(&reading), Some(&analysis));
    }
}

#[test]
fn a_place_given_wins_over_the_place_of_the_context_and_none_leaves_it_to_the_context() {
    let here = |place: u32| Context {
        records: vec![Record::SelfRec { person: 1, trade: None, place, holds: Vec::new(), traits: [0; 5] }],
        ..Context::default()
    };
    let adapter = English::without_settings();
    let given = |place| LanguageContext { here: place, ..LanguageContext::everything() };
    // The place the context settles for a listener without one, and the one the view gives.
    assert_eq!(English::new(&given(None)).context(&here(9)).here, Some(9));
    assert_eq!(English::new(&given(Some(4))).context(&here(9)).here, Some(4));
    for (view_place, settled) in [(Some(4), 4), (None, 9)] {
        let facts = ListenerFacts { here: view_place, ..listener_facts(&LanguageContext::everything()) };
        let (listener, _) = context_of(&facts.view());
        assert_eq!(listener.here, view_place);
        let read = adapter.read_english("Is the baker here?", &here(9), &listener);
        let expected = crate::english::turns::read_turn("Is the baker here?", &given(Some(settled)));
        assert_eq!(read, expected, "the place of the listener is {settled}");
    }
}

/// Switches the one account per listener turn on for a test and off again after it.
struct Account;
impl Account {
    fn on() -> Account {
        crate::english::graph::set_turn_account(true);
        Account
    }
}
impl Drop for Account {
    fn drop(&mut self) {
        crate::english::graph::set_turn_account(false);
    }
}

#[test]
fn a_read_whose_turn_account_ran_out_keeps_no_turn_and_names_the_first_stop() {
    use crate::english::graph::{with_budget, SearchBudget};
    use crate::plan::{Gap, SearchStop, Standing};
    let line = "I want to buy bread.";
    let adapter = English::without_settings();
    let cx = LanguageContext::everything();
    let _on = Account::on();
    let cut = SearchBudget { insertions: 1, ..SearchBudget::DEFAULT };
    let (turns, _) = with_budget(cut, || adapter.read_english(line, &Context::default(), &cx));
    assert!(turns.turns.is_empty(), "no deed from a read that ran out: {turns:?}");
    assert_eq!(turns.gaps.first(), Some(&Gap::SearchLimit(0..line.len(), SearchStop::Insertions)), "{turns:?}");
    assert!(turns.truncated);
    assert_eq!(turns.standing(), Standing::Refused);
}
