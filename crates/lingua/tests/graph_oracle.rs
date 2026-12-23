//! Oracle tests of the graph reading (docs/lingua.md 22.22, lane H3 of the lingua-graph batch).
//!
//! Each line is read through the public engine: `Engine.analyze` with `LanguageContext::everything()`,
//! the best reading turned into MCL by `english::speech::heard`. The expected meaning is written
//! by hand, in the text form of `mcl/text.rs`, from the sentence, docs/mcl-legend.tsv and the
//! spelling of docs/mcl-examples.txt (a state, a count, a report, a name, a question's asked role).
//! Both sides are compared by `spell()` of the canonical form, so node numbers never matter.
//! A case the vocabulary cannot carry is `#[ignore]` with its reason.

use lingua::english::speech::heard;
use lingua::english::{Engine, LanguageContext, LanguageEngine};
use lingua::mcl::Message;

/// The message heard for a line: the best reading, canonical.
fn heard_message(line: &str) -> Message {
    // the oracle states the meaning with what the line implies (a time, an aspect, the certainty of a question)
    lingua::english::speech::set_implied(true);
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let Some(best) = analysis.readings.first() else { panic!("no reading for {line:?}") };
    heard(best).0.canonical()
}

/// Asserts that the line is heard as the meaning written in the text form.
fn heard_as(line: &str, meaning: &str) {
    let want = Message::parse(meaning).unwrap_or_else(|e| panic!("oracle {meaning:?} does not parse: {e:?}"));
    assert_eq!(heard_message(line).spell(), want.spell(), "line {line:?}");
}

/// Asserts that two lines are heard as different meanings.
fn differ(a: &str, b: &str) {
    assert_ne!(heard_message(a).spell(), heard_message(b).spell(), "{a:?} and {b:?} must mean different things");
}

#[test]
fn have_bread_is_the_speakers_stock() {
    heard_as(
        "I have bread.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread",
    );
}

#[test]
fn have_no_bread_keeps_the_holder_and_negates() {
    heard_as(
        "I have no bread.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state neg | n1 En speaker | n2 En D Bread",
    );
    differ("I have bread.", "I have no bread.");
}

#[test]
#[ignore = "unsupported: Have takes no place role (legend row Have: agent theme [amount time]; docs/mcl-examples.txt rejects a Have with place); the inn cannot be carried"]
fn there_is_no_bread_at_the_inn_is_a_negative_have_with_unknown_holder() {
    // The part that the notation can carry: a negative Have of bread with an unknown holder. The inn is the lost part.
    heard_as(
        "There is no bread at the inn.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state neg | n1 En unknown | n2 En D Bread",
    );
}

#[test]
#[ignore = "needs a construction: the existential with a place word is read as Be with an unknown place and the quality Near; no row gives Exist with the quality on the thing"]
fn there_are_wolves_nearby_is_no_stock_meaning() {
    // Wolves are plural as said (Plural); "nearby" is the quality Near. Existence, not possession.
    heard_as(
        "There are wolves nearby.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Exist agent:n1 t:now | n1 En D Wolf q:Plural q:Near",
    );
    assert!(!heard_message("There are wolves nearby.").spell().contains("Ev Have"), "existence is not a Have");
}

#[test]
fn do_you_buy_grain_asks_whether_the_addressee_buys_and_what_you_buy_asks_the_good() {
    heard_as(
        "Do you buy grain?",
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:now a:hab | n1 En addressee | n2 En D Grain",
    );
    heard_as(
        "What do you buy?",
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked",
    );
    differ("Do you buy grain?", "What do you buy?");
}

#[test]
fn do_you_want_me_to_buy_bread_has_the_speaker_as_buyer() {
    heard_as(
        "Do you want me to buy bread?",
        // a wish is the operator Wants of the holder and the wished event (the form the readers give and the composer says)
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 t:fut | n3 En speaker | n4 En D Bread",
    );
}

#[test]
fn did_you_buy_and_did_you_sell_bread_are_past_questions_with_reversed_roles() {
    heard_as(
        "Did you buy bread?",
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread",
    );
    heard_as(
        "Did you sell bread?",
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread",
    );
    differ("Did you buy bread?", "Did you sell bread?");
}

#[test]
#[ignore = "needs a construction: no reading for a noun group coordinated with a noun group that has a purpose infinitive"]
fn i_need_bread_and_a_place_to_sleep_are_two_needs_joined_by_and() {
    heard_as(
        "I need bread and a place to sleep.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n2 | n1 Ev Need agent:n3 theme:n4 t:now a:state | n2 Ev Need agent:n3 theme:n5 purpose:n6 t:now a:state | n3 En speaker | n4 En D Bread | n5 En D Place | n6 Ev Sleep agent:n3",
    );
}

#[test]
fn i_need_bread_but_i_have_no_coins_is_a_fact_against_a_fact() {
    heard_as(
        "I need bread, but I have no coins.",
        // "but" is `And`: the reader keeps what it adds and not the contrast (english/constructions/read/joined.rs)
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n2 | n1 Ev Need agent:n3 theme:n4 t:now a:state | n2 Ev Have agent:n3 theme:n5 t:now a:state neg | n3 En speaker | n4 En D Bread | n5 En D Coin q:Plural",
    );
}

#[test]
#[ignore = "unsupported: no event for raining in the legend (Rain is only a thing, row Rain); docs/mcl-examples.txt E04 keeps the condition as an unread part, Nx 6+14"]
fn if_it_rains_tomorrow_i_will_stay_here_is_an_open_condition() {
    heard_as(
        "If it rains tomorrow, I will stay here.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op If.open n1 n2 | n1 Nx 6+14 | n2 Ev Stay agent:n3 place:n4 time:n5 t:fut m:intend | n3 En speaker | n4 En #1 | n5 En D Tomorrow",
    );
}

#[test]
#[ignore = "needs a construction: no reading for the unlikely condition (past had, would)"]
fn if_i_had_more_coins_i_would_buy_bread_is_an_unlikely_condition() {
    heard_as(
        "If I had more coins, I would buy bread.",
        "mcl1 Assert sp:speaker ad:addressee c:Think s:None | n0 Op If.unlikely n1 n4 | n1 Ev Have agent:n2 theme:n3 t:now | n2 En speaker | n3 En D Coin q:Plural | n4 Ev Buy agent:n2 theme:n5 t:fut | n5 En D Bread",
    );
}

#[test]
fn i_work_because_i_need_coins_is_a_cause() {
    heard_as(
        "I work because I need coins.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Because n1 n2 | n1 Ev Labour agent:n3 t:now | n2 Ev Need agent:n3 theme:n4 t:now a:state | n3 En speaker | n4 En D Coin q:Plural",
    );
}

#[test]
fn i_will_eat_before_i_work_is_an_order_in_time() {
    heard_as(
        "I will eat before I work.",
        // "I will" with the speaker as agent is a promise (docs/mcl-examples.txt); what is eaten is not said
        "mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Op Before n1 n2 | n1 Ev Eat agent:n3 theme:n4 t:fut | n2 Ev Labour agent:n3 t:fut | n3 En speaker | n4 En unknown",
    );
}

#[test]
fn i_was_told_that_you_need_help_has_a_reported_source() {
    heard_as(
        "I was told that you need help.",
        "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(unknown) | n0 Op Says n1 n2 | n1 En unknown | n2 Ev Need agent:n3 theme:n4 t:now a:state | n3 En addressee | n4 En D Help",
    );
}

#[test]
#[ignore = "needs a construction: no reading for 'The shop is open.' (the open shop, BusinessOpen) or for 'I think' before it"]
fn i_think_the_shop_is_open_is_less_certain_than_the_shop_is_open() {
    heard_as(
        "I think the shop is open.",
        "mcl1 Assert sp:speaker ad:addressee c:Think s:None | n0 Ev BusinessOpen theme:n1 t:now a:state | n1 En D Shop given",
    );
    heard_as(
        "The shop is open.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev BusinessOpen theme:n1 t:now a:state | n1 En D Shop given",
    );
    differ("I think the shop is open.", "The shop is open.");
}

#[test]
#[ignore = "engine defect: the cleft's focus 'Bran' is read as the word bran (Grain), not as a name, and the past is lost"]
fn it_was_bran_who_took_the_bread_names_the_actor() {
    heard_as(
        "It was Bran who took the bread.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 t:past | n1 En name:0 | n2 En D Bread given | names Bran",
    );
}

#[test]
fn i_only_have_two_coins_carries_the_amount_and_drops_only() {
    heard_as(
        "I only have two coins.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 t:now a:state | n1 En speaker | n2 En D Coin | n3 Nu 2c",
    );
}

#[test]
#[ignore = "unsupported: Make has no place role (legend row Make: agent theme [source instrument]); the place 'here' cannot be carried"]
fn the_bread_was_made_here_is_a_making_without_a_place() {
    // The part the notation can carry: a making of bread with an unknown agent (the passive).
    heard_as(
        "The bread was made here.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Make agent:n1 theme:n2 t:past | n1 En unknown | n2 En D Bread given",
    );
}

#[test]
fn who_asked_you_who_paid_you_and_who_told_you_ask_for_the_agent() {
    heard_as(
        "Who asked you?",
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En asked | n2 En addressee | n3 En unknown",
    );
    heard_as(
        "Who paid you?",
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En asked | n2 En addressee",
    );
    heard_as(
        "Who told you?",
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En asked | n2 En addressee | n3 En unknown",
    );
    differ("Who asked you?", "Who paid you?");
    differ("Who paid you?", "Who told you?");
}

#[test]
fn the_bread_is_there_names_a_place_away_from_here() {
    // "there" is a place the speaker does not name: unknown, never the record of "here".
    heard_as(
        "The bread is there.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Bread given | n2 En unknown",
    );
}

#[test]
#[ignore = "needs a construction: 'here' is read as an unknown quality, not as the place record of the talk; Content has no argument for a record"]
fn the_bread_is_here_names_the_place_of_the_talk() {
    heard_as(
        "The bread is here.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Bread given | n2 En #1",
    );
    differ("The bread is there.", "The bread is here.");
}
