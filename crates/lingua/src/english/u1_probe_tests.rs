//! Words that add no content do not stop a line (packet U1): what the reader makes of each line, with the layer of the
//! words of talk on (the town's profile).
use super::*;

/// The first reading of a line as a message, the words of talk taken off.
fn read(line: &str) -> Option<String> {
    set_peel(true);
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.readings.first().map(|r| speech::heard(r).0.spell())
}

/// A line with a word that adds nothing is read as the line without it.
const SAME: &[(&str, &str)] = &[
    ("I am a bit cold.", "I am cold."),
    ("I am a little tired.", "I am tired."),
    ("I am rather cold.", "I am cold."),
    ("I am honestly tired.", "I am tired."),
    ("I was a baker once.", "I was a baker."),
    ("I am tired these days.", "I am tired."),
    ("What do deer eat around here?", "What do deer eat?"),
    ("What do you eat lately?", "What do you eat?"),
];

#[test]
fn a_word_that_adds_no_content_does_not_stop_the_line() {
    for (typed, bare) in SAME {
        // a time that came off leaves the aspect of the bare line unsaid
        let (a, b) = (read(typed).map(|m| m.replace(" a:state", "")), read(bare).map(|m| m.replace(" a:state", "")));
        assert!(b.is_some(), "{bare}");
        assert_eq!(a, b, "{typed}");
    }
}

/// Lines where such a word carries meaning today read exactly as before (the readings of the wave's branch).
const AS_BEFORE: &[(&str, &str)] = &[
    ("I am quite happy.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Happy"),
    ("I am too tired.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("I am so tired.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("I am tired, right?", "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("I am still hungry.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Hungry"),
    ("I am just a farmer.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Farmer"),
    ("I live here now.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Live agent:n1 place:n2 t:now | n1 En speaker | n2 En unknown"),
    ("Maybe I am tired.", "mcl1 Assert sp:speaker ad:addressee c:Guess s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("Anyway, I am hungry.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Hungry"),
    ("I guess I am tired.", "mcl1 Assert sp:speaker ad:addressee c:Guess s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("Of course I am tired.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired"),
    ("Where is the nearest inn?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 quality:n3 t:now a:state | n1 En D Inn given | n2 En asked | n3 En D Nearest"),
];

#[test]
fn a_word_of_these_kinds_that_a_row_names_keeps_its_row() {
    for (line, message) in AS_BEFORE {
        assert_eq!(read(line).as_deref(), Some(*message), "{line}");
    }
}

/// The graded forms of five qualities (regular, doubled consonant, -y, silent e, one irregular); "more" and "most" stay words of their own are analysed to the
/// quality with its degree, and said.
#[test]
fn the_comparative_and_superlative_of_a_quality_are_analysed_and_said_by_rule() {
    use crate::english::morph::{adj_form, analyse, AForm, Cat, Features};
    for (lemma, comparative, superlative) in [("old", "older", "oldest"), ("big", "bigger", "biggest"), ("happy", "happier", "happiest"), ("safe", "safer", "safest"), ("good", "better", "best")] {
        assert_eq!(adj_form(lemma, AForm::Comparative).as_deref(), Some(comparative), "{lemma}");
        assert_eq!(adj_form(lemma, AForm::Superlative).as_deref(), Some(superlative), "{lemma}");
        let found = |word: &str, f: AForm| analyse(word).iter().any(|a| a.lemma == lemma && a.cat == Cat::Adj && a.features == Features::Adj(f));
        assert!(found(comparative, AForm::Comparative) && found(superlative, AForm::Superlative), "{lemma}");
    }
}
