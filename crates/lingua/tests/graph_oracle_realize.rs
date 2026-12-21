//! Independent oracle of the wording (docs/lingua.md 22.22, lane H2 of the lingua-graph batch, round R2).
//!
//! Each case is an MCL graph written by hand in the text form of `mcl/text.rs` (the same spelling as
//! `graph_oracle.rs`), worded through the public port: `LanguagePort::word` of `english::port::English`, the call
//! Town's wording makes. The assertions are properties of the text, never its exact wording: the named participant
//! appears, the number appears, a negative word is present for a negated graph, a question ends with "?", a past
//! graph has a past form, a place noun appears. Written, not run: no test here was executed.

use lingua::english::port::English;
use lingua::english::LanguageContext;
use lingua::mcl::{Context, Manner, Message, Register};
use lingua::plan::LanguagePort;

/// The text a graph is worded as, through the public port.
fn worded(graph: &str) -> String {
    let m = Message::parse(graph).unwrap_or_else(|e| panic!("oracle {graph:?} does not parse: {e:?}"));
    let cx = LanguageContext::everything();
    let port = English::new(&cx);
    let manner = Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: false };
    port.word(&m, &Context::default(), manner).unwrap_or_else(|| panic!("no wording for {graph:?}")).text
}

/// The words of a text, lower case, without its punctuation (an apostrophe stays in a word).
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn has(text: &str, word: &str) -> bool {
    tokens(text).iter().any(|t| t == word)
}

fn has_one_of(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| has(text, w))
}

/// A negative word: "not", "no", "never" or a contraction ending in "n't".
fn negative(text: &str) -> bool {
    tokens(text).iter().any(|t| matches!(t.as_str(), "not" | "no" | "never") || t.ends_with("n't"))
}

fn question(text: &str) -> bool {
    text.trim_end().ends_with('?')
}

fn statement(text: &str) -> bool {
    text.trim_end().ends_with('.')
}

#[test]
fn a_statement_names_the_thing_and_ends_with_a_full_stop() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread");
    assert!(has(&text, "bread"), "{text}");
    assert!(statement(&text), "{text}");
    assert!(!question(&text) && !negative(&text), "{text}");
}

#[test]
fn a_statement_of_need_names_the_speaker_the_need_and_the_thing() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread");
    assert!(has(&text, "need") && has(&text, "bread"), "{text}");
    assert!(statement(&text), "{text}");
}

#[test]
fn a_statement_to_the_listener_names_the_addressee_by_its_pronoun() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Help");
    assert!(has(&text, "you") && has(&text, "help"), "{text}");
}

#[test]
fn a_named_actor_keeps_its_name_in_the_wording() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 t:past | n1 En name:0 | n2 En D Bread given | names Bran");
    assert!(text.contains("Bran"), "{text}");
    assert!(has(&text, "bread"), "{text}");
}

#[test]
fn a_negated_have_says_a_negative_word_and_keeps_the_thing() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state neg | n1 En speaker | n2 En D Bread");
    assert!(negative(&text), "a negated graph must be worded with a negative word: {text}");
    assert!(has(&text, "bread"), "{text}");
}

#[test]
fn a_positive_have_says_no_negative_word() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread");
    assert!(!negative(&text), "{text}");
}

#[test]
fn a_negated_past_buying_says_a_negative_word_and_the_verb() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 t:past neg | n1 En speaker | n2 En D Bread");
    assert!(negative(&text), "{text}");
    assert!(has(&text, "buy"), "{text}");
}

#[test]
fn a_yes_no_question_about_buying_ends_with_a_question_mark_and_names_the_good() {
    let text = worded("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Grain");
    assert!(question(&text), "{text}");
    assert!(has(&text, "grain") && has(&text, "you"), "{text}");
}

#[test]
fn a_yes_no_question_about_wanting_a_purchase_names_the_thing_bought() {
    let text = worded("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Want agent:n1 topic:n2 t:now | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 t:fut | n3 En speaker | n4 En D Bread");
    assert!(question(&text), "{text}");
    assert!(has(&text, "bread") && has(&text, "buy"), "{text}");
}

#[test]
fn a_wh_question_about_what_is_bought_ends_with_a_question_mark_and_asks_what() {
    let text = worded("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked");
    assert!(question(&text), "{text}");
    assert!(has(&text, "what"), "{text}");
}

#[test]
fn a_wh_question_about_who_paid_asks_for_the_agent_and_names_the_listener() {
    let text = worded("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En asked | n2 En addressee");
    assert!(question(&text), "{text}");
    assert!(has(&text, "who") && has(&text, "you"), "{text}");
}

#[test]
fn a_past_buying_is_worded_in_the_past_and_the_present_is_not() {
    let past = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Bread");
    assert!(has(&past, "bought"), "a past graph has a past form: {past}");
    let now = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread");
    assert!(has(&now, "buy") && !has(&now, "bought"), "{now}");
}

#[test]
fn a_past_yes_no_question_about_buying_is_a_question_with_did() {
    let text = worded("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread");
    assert!(question(&text), "{text}");
    assert!(has(&text, "did") && has(&text, "buy"), "{text}");
}

#[test]
fn a_count_of_two_coins_is_worded_with_its_number_and_the_noun() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 t:now a:state | n1 En speaker | n2 En D Coin | n3 Nu 2c");
    assert!(has_one_of(&text, &["two", "2"]), "{text}");
    assert!(has_one_of(&text, &["coin", "coins"]), "{text}");
}

#[test]
fn a_count_of_three_coins_is_worded_with_its_number_and_the_noun() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 t:now a:state | n1 En speaker | n2 En D Coin | n3 Nu 3c");
    assert!(has_one_of(&text, &["three", "3"]), "{text}");
    assert!(has_one_of(&text, &["coin", "coins"]), "{text}");
}

#[test]
fn a_place_of_the_talk_is_worded_as_here() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Bread given | n2 En #1");
    assert!(has(&text, "here") && has(&text, "bread"), "{text}");
}

#[test]
fn a_place_the_speaker_does_not_name_is_worded_as_there() {
    let text = worded("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Bread given | n2 En unknown");
    assert!(has(&text, "there") && !has(&text, "here"), "{text}");
}

#[test]
fn a_negated_past_question_asks_with_a_negative_word_and_the_verb() {
    let text = worded("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:past neg | n1 En addressee | n2 En D Bread");
    assert!(question(&text), "{text}");
    assert!(negative(&text) && has(&text, "buy"), "{text}");
}
