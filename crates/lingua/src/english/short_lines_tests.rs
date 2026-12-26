//! The rows of `constructions/chart-2c.ron` (docs/lingua.md 22.25): short everyday English, each with other words than the
//! ones it was written from.

use crate::english::LanguageContext;

/// The message the line is read as by the row `name`; none when another row takes it or none does.
fn read(name: &str, line: &str) -> Option<String> {
    let v = crate::english::graph::view(line, &LanguageContext::everything());
    v.construction.filter(|c| *c == name).and(v.message)
}

fn each(name: &str, part: &str, lines: &[&str]) {
    let wrong: Vec<String> = lines.iter().filter_map(|line| match read(name, line) {
        None => {
            let v = crate::english::graph::view(line, &LanguageContext::everything());
            Some(format!("{name} does not read {line}: {:?} {:?}", v.construction, v.message))
        }
        Some(message) => (!message.contains(part)).then(|| format!("{line}: no `{part}` in {message}")),
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn whom_to_stay_off_is_asked() {
    each("who-to-stay-off", "Ev Avoid", &["Who must I stay away from?", "Who must I steer clear of?", "Who should he stay clear of?"]);
}

#[test]
fn a_place_to_do_a_thing_is_asked_for() {
    each("is-there-anywhere-to", "place:n2", &["Is there somewhere quiet to sit?", "Is there a place to drink?", "Is there anywhere warm to wash?"]);
}

#[test]
fn one_who_is_not_to_be_borne_is_asked_for() {
    each("is-there-anyone-you-can-not-stand", "Op Not", &["Is there somebody you cannot stand?", "Is there anyone they can't stand?", "Is there anyone he can't stand?"]);
}

#[test]
fn where_a_thing_is_done_for_one_is_asked() {
    each("where-to-get-a-thing-done", "place:", &["Where can we get the axe mended?", "Where could I get my coat mended?", "Where can she get the roof mended?"]);
}

#[test]
fn what_has_happened_is_asked() {
    each("what-has-happened", "Ev Happen", &["What has happened at the mill?", "What has happened in town?", "What has happened here?"]);
}

#[test]
fn one_that_is_about_is_near() {
    each("there-is-one-about", "Ev Be", &["There is a wolf about.", "There's a stranger about.", "There are thieves about."]);
    each("is-there-one-about", "AskIf", &["Is there a wolf about?", "Are there thieves about?", "Is there a stranger about?"]);
}

#[test]
fn how_life_treats_one_asks_how_one_is() {
    each("how-is-life-treating", "Ev Be theme", &["How is the world treating you?", "How has life been treating you?", "How is life treating your brother?"]);
}

#[test]
fn when_it_gets_a_quality_is_asked() {
    each("when-does-it-get", "Ev Become", &["When does it get cold?", "When does it get light?", "When did it get hot?"]);
}
