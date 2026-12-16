//! Tests of the vocabulary of packet 5L7: each concept added for the development corpus is read,
//! composed and read back.

use super::compose::Style;
use super::constructions::{say, Who};
use crate::english::adapt::reading_to_mcl;
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Ent, Message};

const ON: Style = Style { contract: true };

fn composed(text: &str) -> String {
    let msg = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let none = |_: &Ent| None;
    let sex = |_: &Ent| None;
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &none };
    say(&msg, &who, ON).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

fn read(text: &str) -> String {
    let analysis = Engine.analyze(text, &LanguageContext::everything());
    assert!(analysis.unknown.is_empty() && analysis.class_only.is_empty(), "{text}: unknown words {:?}", analysis.unknown);
    analysis.readings.first().map_or_else(|| "none".to_string(), |r| reading_to_mcl(r).0.spell())
}

const HEAD: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | ";
const HEAD_WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | ";

/// A message without the tenses the reader leaves out (the past is not carried by a reading).
fn plain(text: &str) -> String {
    text.replace(" t:now a:state", "").replace(" t:now", "").replace(" t:past", "")
}

/// A concept is composed from its message and read back to the same message.
fn round_trip(head: &str, body: &str, english: &str) {
    let message = format!("{head}{body}");
    assert_eq!(composed(&message), english, "composed");
    assert_eq!(plain(&read(english)), plain(&message), "read back: {english}");
}

#[test]
fn hungry_is_a_quality() {
    round_trip(HEAD, "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Hungry", "I'm hungry.");
    for line in ["I am starving.", "Are you hungry?", "The baker is hungry."] {
        assert!(read(line).contains("En D Hungry"), "{line}");
    }
}

#[test]
fn brother_is_a_person() {
    round_trip(HEAD_WH, "n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Brother given | n2 En asked", "Where is the brother?");
    assert!(read("This is my brother.").contains("En D Brother of:n3 given"));
}

#[test]
fn harvest_is_a_thing() {
    round_trip(HEAD, "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Harvest given | n2 En D Good", "The harvest is good.");
}

#[test]
fn mill_and_market_are_places() {
    round_trip(HEAD, "n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Mill given | n2 En D Town given", "The mill is in the town.");
    round_trip(HEAD, "n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Market given | n2 En D Square given", "The market is in the square.");
}

#[test]
fn start_is_an_event() {
    round_trip(HEAD, "n0 Ev Start agent:n1 t:past | n1 En D Harvest given", "The harvest started.");
    assert!(read("Did the harvest start?").contains("Ev Start"));
    assert!(read("Where does the river start?").contains("Ev Start"));
}

#[test]
fn leave_is_an_event() {
    // The legend's row 59 was there before; the reader now has the word. The reader asks for the place left, which the line does not say.
    assert_eq!(composed(&format!("{HEAD}n0 Ev Leave agent:n1 source:n2 t:past | n1 En D Baker given | n2 En unknown")), "The baker left.");
    assert!(read("They say the mayor is leaving.").contains("Ev Leave"));
}

#[test]
fn what_is_left_is_the_stock() {
    assert_eq!(read("Is there any bread left?"), read("Is there any bread?").replace("AskIf", "AskIf"));
}

#[test]
fn nice_and_lovely_are_good() {
    for line in ["The weather is nice.", "Lovely weather today, isn't it?", "The bread is lovely."] {
        read(line);
    }
    assert!(read("The bread is nice.").contains("En D Good"));
}


#[test]
fn earlier_and_last_are_times() {
    round_trip(HEAD, "n0 Ev Sleep agent:n1 time:n2 t:past | n1 En speaker | n2 En D Earlier", "I slept earlier.");
    assert!(read("Was there a fire last night?").contains("En D Yesterday"));
    assert!(read("I slept last week.").contains("En D Earlier") && read("I slept last year.").contains("En D Earlier"));
}

#[test]
fn year_long_and_next_are_words_of_the_reader() {
    assert!(read("It's been a long day.").contains("Ev Be"));
    assert!(read("I live in the next village.").contains("Ev Live"));
    assert!(read("Where is the nearest well?").contains("Ev Be"));
    round_trip(HEAD, "n0 Ev Be theme:n1 quality:n2 | n1 En D Road given | n2 En D Long", "The road is long.");
    assert_eq!(composed(&format!("{HEAD}n0 Ev Be theme:n1 quality:n2 | n1 En D Year given | n2 En D Long")), "The year is long.");
}
