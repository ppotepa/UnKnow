//! No internal name on screen (moved whole from `qa_tests.rs`).

use super::*;
use super::keys::new_game;

// ---------------------------------------------------------------------------------------
// 6. No internal name on screen (packet 4G5, catalogue row 26)
// ---------------------------------------------------------------------------------------

/// Words that name the game's inside: the model's scores and states, and the three names the
/// catalogue found on screen. A word of the screen is matched whole, in lower case.
const INTERNAL_WORDS: [&str; 15] = [
    "standing", "office", "mood", "strain", "warmth", "tension", "levers", "specificity", "liking",
    "familiarity", "temperament", "neuroticism", "anxiety", "irritability", "irritab",
];

/// Why a text of the screen names the inside of the game, if it does: an internal word, a
/// CamelCase name of a type or variant, an id such as `person12`, a `key:12` or `a/b` score, or a
/// percentage. Ordinary words, times, days and coin counts pass.
fn internal_name(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for word in lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()) {
        if INTERNAL_WORDS.contains(&word) {
            return Some(format!("the word '{word}'"));
        }
        let digits = word.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        if digits.len() < word.len() && !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()) {
            return Some(format!("the id '{word}'"));
        }
    }
    let b = text.as_bytes();
    if b.windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase()) {
        return Some("a CamelCase name".to_string());
    }
    if b.windows(3).any(|w| w[0].is_ascii_alphabetic() && matches!(w[1], b':' | b'=' | b'/') && w[2].is_ascii_digit()) {
        return Some("a key:value or a score".to_string());
    }
    if b.windows(2).any(|w| w[0].is_ascii_digit() && w[1] == b'%') {
        return Some("a percentage".to_string());
    }
    None
}

/// The texts `Font::draw` draws for the side of a game, as the screen shows it now.
fn drawn_texts(g: &Game) -> Vec<String> {
    let mut frame = platform::Frame::new(g.screen.frame.w as usize, g.screen.frame.h as usize);
    pane::record_texts(true);
    crate::side::draw(&mut frame, g);
    let texts = pane::take_texts();
    pane::record_texts(false);
    texts
}

/// The scripted screens of the check: the street, a villager's card, every page of the book,
/// the board and a talk, each in a fresh game on seed 1 at 960x540.
fn scripted_screens() -> Vec<(String, Game)> {
    let mut out = vec![("the street".to_string(), new_game((960, 540)))];
    {
        let mut g = new_game((960, 540));
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        out.push(("a villager's card".to_string(), g));
    }
    for tab in 0..7 {
        let mut g = new_game((960, 540));
        crate::side::book::open_tab(&mut g, tab);
        out.push((format!("the book, tab {tab}"), g));
    }
    {
        let mut g = new_game((960, 540));
        g.reading = Some(0);
        out.push(("the board".to_string(), g));
    }
    {
        let mut g = new_game((960, 540));
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        g.begin_talk(who);
        out.push(("a talk".to_string(), g));
    }
    {
        // The talk's menu in the old speech: the groups of acts, from Ask to Leave.
        let mut g = new_game((960, 540));
        g.life.set_speech_mode(town::organic::SpeechMode::Old);
        let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        g.begin_talk(who);
        out.push(("a talk's menu".to_string(), g));
    }
    out
}

#[test]
fn no_internal_name_on_screen() {
    let mut found = Vec::new();
    for (screen, g) in scripted_screens() {
        let texts = drawn_texts(&g);
        assert!(texts.len() > 3, "{screen}: too few texts drawn: {texts:?}");
        if screen == "the book, tab 0" {
            // The Self page keeps six things apart, each under its own heading on its own line.
            for head in ["Condition:", "Trade:", "Needs:", "Feeling:", "Relations:", "Reputation:", "Position:"] {
                assert!(texts.iter().any(|t| t.starts_with(head)), "the Self page has no {head} line: {texts:?}");
            }
        }
        for t in &texts {
            if let Some(why) = internal_name(t) {
                found.push(format!("{screen}: {t:?} has {why}"));
            }
        }
    }
    assert_eq!(found, Vec::<String>::new(), "internal names on screen");
}

#[test]
fn the_internal_name_check_catches_what_it_is_for_and_passes_plain_words() {
    for bad in ["Standing", "Office", "Town mood", "The town's mood", "strain rising", "Warmth", "person12", "PersonId", "mood:12/30/4", "trust=3", "40%"] {
        assert!(internal_name(bad).is_some(), "{bad:?} should be caught");
    }
    for plain in ["40 coins", "day 61", "12:00", "Dunmere", "Condition: you are well.", "Feeling: your nerves are calm.", "Skill: your reading is good."] {
        assert!(internal_name(plain).is_none(), "{plain:?} should pass: {:?}", internal_name(plain));
    }
}
