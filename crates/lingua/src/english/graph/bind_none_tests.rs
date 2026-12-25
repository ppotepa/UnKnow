//! Tests of the recipes of the rows of `chart-1.ron` that had `means none`, `means as` or `means age` (round R2): with the
//! native switch on they are read by their recipe, and no sentence is rewritten through `analyze_canonical`; with it off,
//! or where the recipe does not match, the older route is as before. Written by reading the source; not compiled or run.

use super::super::{classify, meaning, run, with_grammar};
use super::*;
use crate::english::{read, speech, LanguageContext};
use meaning::Meaning;

#[derive(Debug, PartialEq)]
enum Got {
    Reading(Message),
    Line(String),
    Nothing,
    Other,
}

/// What `meaning::of` makes of the parse of the construction `name` of the English grammar.
fn read_by(line: &str, name: &str) -> Got {
    with_grammar(|g| {
        let words = classify(line);
        let out = run(g, line, &words).outcome.clone();
        let Some(p) = out.parses.iter().find(|p| g.constructions()[p.construction].name == name) else { return Got::Other };
        match meaning::of(g, p, &words, line, &LanguageContext::everything()) {
            Ok(Meaning::Reading(_, m)) => Got::Reading(m),
            Ok(Meaning::Line(l)) => Got::Line(l),
            Ok(Meaning::Nothing) => Got::Nothing,
            _ => Got::Other,
        }
    })
    .expect("the English grammar compiles")
}

struct Off;
impl Off {
    fn new() -> Off {
        set_native(false);
        Off
    }
}
impl Drop for Off {
    fn drop(&mut self) {
        set_native(true);
    }
}

fn parsed(text: &str) -> Message {
    Message::parse(text).expect("a message").canonical()
}

fn reading(line: &str, name: &str) -> Message {
    match read_by(line, name) {
        Got::Reading(m) => m,
        other => panic!("{line}: {other:?}"),
    }
}

fn role(m: &Message, r: Role) -> Option<Node> {
    let Node::Ev { roles, .. } = &m.nodes[0] else { panic!("{}", m.spell()) };
    roles.iter().find(|(have, _)| *have == r).map(|(_, id)| m.nodes[usize::from(id.0)].clone())
}

fn root_event(m: &Message) -> &'static str {
    let Node::Ev { concept, .. } = &m.nodes[0] else { panic!("{}", m.spell()) };
    legend::name_of(*concept)
}

/// The message the older route reads a line as: the first reading of the canonical line.
fn by_the_canonical_line(line: &str, canonical: &str) -> Option<Message> {
    let a = read::analyze_canonical(line, canonical, &LanguageContext::everything())?;
    Some(speech::heard(a.readings.first()?).0)
}

#[test]
fn how_much_is_the_bread_is_the_cost_question_with_the_amount_asked_and_the_older_route_says_nothing() {
    let want = parsed("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked");
    assert_eq!(read_by("How much is the bread?", "how-much-is"), Got::Reading(want));
    let _off = Off::new();
    assert_eq!(read_by("How much is the bread?", "how-much-is"), Got::Nothing);
}

#[test]
fn how_much_is_it_or_with_more_on_the_line_is_still_no_message() {
    assert_eq!(read_by("How much is it?", "how-much-is"), Got::Nothing, "a pronoun is no noun of the lexicon");
    assert_eq!(read_by("How much is the bread today?", "how-much-is"), Got::Nothing, "a word after the thing is not covered");
}

#[test]
fn how_much_bread_do_you_have_asks_the_amount_you_have() {
    let m = reading("How much bread do you have?", "how-many-do");
    assert_eq!(role(&m, Role::Agent), Some(Node::En(Ent::Addressee)));
    assert_eq!(role(&m, Role::Amount), Some(Node::En(Ent::Asked)));
    assert!(matches!(role(&m, Role::Theme), Some(Node::En(Ent::Desc { .. }))));
    let m = reading("How much do you want?", "how-many-do");
    assert_eq!((role(&m, Role::Theme), role(&m, Role::Amount)), (Some(Node::En(Ent::Unknown)), Some(Node::En(Ent::Asked))), "the thing is the one spoken of");
}

#[test]
fn is_there_bread_at_the_inn_asks_whether_an_unknown_holder_has_it_there() {
    let m = reading("Is there bread at the inn?", "is-there");
    assert_eq!((m.act, role(&m, Role::Agent)), (Act::AskIf, Some(Node::En(Ent::Unknown))));
    assert!(matches!(role(&m, Role::Place), Some(Node::En(Ent::Desc { given: true, .. }))));
    assert_eq!(read_by("Is there a room for the night?", "is-there"), Got::Nothing, "the preposition for is no place");
}

#[test]
fn who_runs_the_mill_is_the_ownership_question_without_a_rewrite_of_the_sentence() {
    let m = reading("Who runs the mill?", "keeper-question");
    assert_eq!(role(&m, Role::Agent), Some(Node::En(Ent::Asked)));
    assert!(matches!(role(&m, Role::Theme), Some(Node::En(Ent::Desc { given: true, .. }))), "{}", m.spell());
    // The older reader gives a question the certainty Sure and no tense; the recipe states the question as the composer
    // does (c:DontKnow, t:now, a:state), so what it says is what the composer says back as the rewritten line.
    assert!(crate::english::frame::worded_as(&m, "Who owns the mill?"), "the recipe says what the rewritten line says: {}", m.spell());
    assert_eq!(by_the_canonical_line("Who runs the mill?", "Who owns the mill?").map(|o| root_event(&o)), Some(root_event(&m)));
    let _off = Off::new();
    assert_eq!(read_by("Who runs the mill?", "keeper-question"), Got::Nothing, "the row has a meaning of its own and no older line");
}

#[test]
fn who_runs_it_is_no_message_because_a_pronoun_is_no_thing_of_the_lexicon() {
    assert_eq!(read_by("Who runs it?", "keeper-question"), Got::Nothing);
}

#[test]
fn bread_please_is_the_request_to_have_bread_without_a_rewrite_and_so_are_two_loaves() {
    let m = reading("Bread, please.", "please-fragment");
    assert_eq!((m.act, role(&m, Role::Agent)), (Act::Request, Some(Node::En(Ent::Speaker))));
    assert_eq!(by_the_canonical_line("Bread, please.", "Can I have bread?"), Some(m));
    let two = reading("Two loaves, please.", "please-fragment");
    assert!(matches!(role(&two, Role::Theme), Some(Node::En(Ent::Desc { count: Some(2), .. }))), "{}", two.spell());
    let _off = Off::new();
    assert_eq!(read_by("Bread, please.", "please-fragment"), Got::Nothing, "the row has a meaning of its own and no older line");
}

#[test]
fn one_loaf_how_much_and_bread_how_much_are_the_cost_question() {
    let m = reading("Bread, how much?", "how-much-fragment");
    assert_eq!((m.act, root_event(&m)), (Act::AskWh, "Cost"));
    assert_eq!(role(&m, Role::Amount), Some(Node::En(Ent::Asked)));
    assert!(matches!(role(&m, Role::Theme), Some(Node::En(Ent::Desc { given: false, .. }))), "no article: not given");
    let one = reading("One loaf, how much?", "how-much-fragment");
    assert!(matches!(role(&one, Role::Theme), Some(Node::En(Ent::Desc { count: Some(1), .. }))), "{}", one.spell());
}

#[test]
fn how_old_is_a_named_person_is_read_without_rewriting_the_sentence() {
    let m = reading("How old is Yora?", "how-old");
    assert_eq!((role(&m, Role::Agent), role(&m, Role::Amount)), (Some(Node::En(Ent::Name(0))), Some(Node::En(Ent::Asked))));
    assert_eq!(m.names, vec!["Yora".to_string()]);
    assert!(matches!(role(&m, Role::Theme), Some(Node::En(Ent::Desc { count: None, given: false, .. }))));
    let _off = Off::new();
    assert_eq!(read_by("How old is Yora?", "how-old"), Got::Line("How many years does Yora have?".to_string()));
}

#[test]
fn how_old_are_you_asks_the_years_of_the_addressee_as_the_older_age_reader_does() {
    let m = reading("How old are you?", "how-old");
    assert_eq!(role(&m, Role::Agent), Some(Node::En(Ent::Addressee)));
    let _off = Off::new();
    let Got::Reading(older) = read_by("How old are you?", "how-old") else { panic!("the age reader reads it") };
    assert_eq!(m, older, "the recipe and the age reader say the same");
}

#[test]
fn a_row_without_a_recipe_means_nothing_and_a_remark_on_something_unnamed_leaves_it_unknown() {
    assert_eq!(read_by("About the bread you asked.", "back-reference-about"), Got::Nothing);
    for (line, name) in [("I see.", "i-see"), ("Too expensive.", "too-much")] {
        let m = reading(line, name);
        assert_eq!((m.act, role(&m, Role::Theme)), (Act::Assert, Some(Node::En(Ent::Unknown))), "{line}");
    }
}
