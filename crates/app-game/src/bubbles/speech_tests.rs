use super::*;
use crate::lines::{Source as Src, Thread};
use crate::{feed, session, Options};
use kernel::GameTime;
use town::organic::{PerceivedAddress, SpeechPlace, SpeechTarget};
use world::Pos;

const ME: PersonId = PersonId(9);
const A: PersonId = PersonId(3);

pub(super) fn emission(id: u64, speaker: PersonId, surface: &str, volume: Volume) -> SpeechEmission {
    SpeechEmission {
        id: SpeechId(id),
        speaker,
        target: SpeechTarget::Open,
        at: GameTime(0),
        place: SpeechPlace { tile: Pos::new(0, 0), room: None, level: 0 },
        surface: surface.to_string(),
        volume,
        duration: 1,
        motive: None,
    }
}

pub(super) fn heard(id: u64, who: PerceivedSpeaker, surface: &str, clarity: u16, tone: Volume) -> HeardSpeech {
    HeardSpeech {
        speech: SpeechId(id),
        listener: ME,
        at: GameTime(0),
        perceived_speaker: who,
        perceived_address: PerceivedAddress::Open,
        perceived_surface: surface.to_string(),
        clarity: Unit(clarity),
        tone,
    }
}

#[test]
fn the_own_line_is_shown_as_sent() {
    let e = emission(1, ME, "How much is flour?", Volume::Say);
    let s = project(ME, &e, None, true);
    assert_eq!(s.line, Some(Said { speaker: Some(ME), text: "How much is flour?".into() }));
    assert_eq!(s.bubble, Some(Mark::Words("How much is flour?".into())));
    assert!(!s.whisper);
    assert!(project(ME, &emission(2, ME, "psst", Volume::Whisper), None, true).whisper);
}

#[test]
fn another_line_is_shown_as_heard_with_its_gaps() {
    let e = emission(1, A, "We have flour for two coins", Volume::Say);
    let h = heard(1, PerceivedSpeaker::Known(A), "We have ... for two ...", 40_000, Volume::Say);
    let s = project(ME, &e, Some(&h), true);
    assert_eq!(s.line, Some(Said { speaker: Some(A), text: "We have ... for two ...".into() }));
    assert_eq!(s.bubble, Some(Mark::Words("We have ... for two ...".into())));
    // The true words appear nowhere.
    assert!(!format!("{s:?}").contains("flour"));
}

#[test]
fn an_unseen_speaker_is_never_named_and_has_no_bubble() {
    let e = emission(1, A, "Mind the step", Volume::Call);
    let h = heard(1, PerceivedSpeaker::Unseen, "Mind the ...", 20_000, Volume::Call);
    let s = project(ME, &e, Some(&h), false);
    assert_eq!(s.line.unwrap(), Said { speaker: None, text: "Someone (unseen): Mind the ...".into() });
    assert_eq!(s.bubble, None);
    // Even when the speaker happens to stand in view, an unseen perception shows no bubble.
    assert_eq!(project(ME, &e, Some(&h), true).bubble, None);
    // A speaker seen and not known is worded by the stream from what the character has seen of
    // them (`known`), so the line carries the speaker and only the words.
    let d = heard(1, PerceivedSpeaker::Seen("a tall woman".into()), "Mind ...", 20_000, Volume::Call);
    assert_eq!(project(ME, &e, Some(&d), false).line.unwrap(), Said { speaker: Some(A), text: "Mind ...".into() });
}

#[test]
fn seen_but_not_heard_is_a_marker_without_text_or_line() {
    let e = emission(1, A, "secret", Volume::Whisper);
    let s = project(ME, &e, None, true);
    assert_eq!((s.line, s.bubble), (None, Some(Mark::Talking)));
    // Clarity nothing counts as not heard; out of view there is nothing at all.
    let h = heard(1, PerceivedSpeaker::Known(A), "", 0, Volume::Whisper);
    assert_eq!(project(ME, &e, Some(&h), true).bubble, Some(Mark::Talking));
    let s = project(ME, &e, None, false);
    assert_eq!((s.line, s.bubble), (None, None));
}

fn options(warp: u32) -> Options {
    Options {
        seed: 1, scale: 2,  frames: 0, palette: 0, shot: None, size: 44, people: 16, warp, mute: true, dev: false,
        keys: String::new(), board: crate::board::DEFAULT_SIZE, at: "tavern".to_string(), record: None, log: None, no_log: false, demo: None,
        group_conversations: false, scenario: None, no_trial: false, living: Some(true), road: false,
    }
}

/// An organic game in the tavern, the player having said a greeting and the town let run.
fn organic_talk(show: bool) -> Game {
    let mut g = session(&options(120), false);
    g.hints_on = false;
    g.life.set_speech_mode(SpeechMode::Organic);
    g.hearing.speech.show = show;
    feed(&mut g, "W:40");
    feed(&mut g, "T|type:Hello there|Z");
    for _ in 0..60 + crate::bubbles::HOLD_MAX {
        g.step();
    }
    g
}

#[test]
fn one_speech_gives_one_line_and_at_most_one_bubble() {
    let g = organic_talk(true);
    let ems = g.life.chat().emissions();
    assert!(!ems.is_empty());
    assert!(g.life.chat().heard_log().iter().any(|h| h.listener == g.player), "the player is a listener");
    let here: Vec<_> = g.lines.in_thread(Thread::Here).filter(|l| matches!(l.source, Src::Said | Src::Heard)).collect();
    let said: Vec<_> = here.iter().filter(|l| l.source == Src::Said).collect();
    assert_eq!(said.len(), 1, "{here:?}");
    assert_eq!(said[0].text, "Hello there");
    assert!(here.len() <= ems.len(), "more lines than emissions: {here:?}");
    let b = &g.hearing.speech.bubbles;
    let mut ids: Vec<_> = b.iter().map(|b| b.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), b.len(), "an id has two bubbles");
    let mut who: Vec<_> = b.iter().map(|b| b.who).collect();
    who.sort();
    who.dedup();
    assert_eq!(who.len(), b.len(), "a head has two bubbles");
    assert!(b.len() <= MOST);
    // Drawing them, the player's own among them, reads the game and breaks nothing.
    let mut frame = crate::screen::test_frame();
    crate::view::game(&mut Canvas::new(&mut frame), &g);
}

#[test]
fn the_bubbles_on_or_off_change_no_domain_hash() {
    let on = organic_talk(true);
    let off = organic_talk(false);
    let hash = |g: &Game| town::domain_hash(&g.sim, &g.soc, &g.life, &g.board);
    assert_eq!(hash(&on), hash(&off));
    assert_eq!(on.life.chat().emissions().len(), off.life.chat().emissions().len());
    assert!(off.hearing.speech.bubbles.is_empty());
    assert!(!on.hearing.speech.bubbles.is_empty() || on.age > 0);
    // The transcript is kept either way.
    assert_eq!(on.lines.today().len(), off.lines.today().len());
}

#[test]
fn a_bubble_stays_by_the_length_of_its_line_up_to_a_limit() {
    assert_eq!(stay("Hello."), SHOW);
    assert_eq!(stay(&"a".repeat(40)), SHOW);
    let mid = stay(&"a".repeat(100));
    assert!(mid > SHOW && mid < 3 * SHOW, "{mid}");
    assert!(stay(&"a".repeat(200)) > mid);
    assert_eq!(stay(&"a".repeat(2000)), 3 * SHOW, "the limit");
}

#[test]
fn a_bubble_is_capped_in_height_and_shows_that_it_was_cut() {
    let long = "the grain is late and the cart has not come since the snow began to fall over the valley ".repeat(6);
    let lines = bubble_lines(&long);
    assert_eq!(lines.len(), MAX_LINES);
    assert!(lines.last().unwrap().ends_with(".."), "{lines:?}");
    assert_eq!(bubble_lines("Good day."), ["Good day."]);
}

#[test]
fn a_bubble_keeps_clear_of_the_boxes_given_and_stays_in_the_world() {
    let mut frame = crate::screen::test_frame();
    let c = Canvas::new(&mut frame);
    let v = pane::Rect::new(0, 0, 400, 300);
    // a person of forty pixels under the point, as tall as sixty
    let at = |x: i32, y: i32| Speaker { head: (x, y), body: Some((x - 20, y + 3, 40, 60)), rows: Vec::new() };
    let first = place(&c, v, &at(200, 150), bubble_lines("Good day to you, friend."), &[], &[]);
    let second = place(&c, v, &at(210, 150), bubble_lines("And to you, a fine morning."), &[first.rect], &[]);
    assert!(!near(first.rect, second.rect), "{:?} {:?}", first.rect, second.rect);
    for r in [first.rect, second.rect] {
        assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= 400 && r.1 + r.3 <= 300, "{r:?}");
    }
    // Near the edges it goes beside the speaker or under them, never over them; at the edge itself it hangs on the point.
    for (x, y) in [(200, 6), (8, 6), (392, 6), (4, 150), (396, 290)] {
        let who = at(x, y);
        let pop = place(&c, v, &who, bubble_lines("Hello, a fine morning to you and to yours."), &[], &[]);
        let (r, b) = (pop.rect, who.body.unwrap());
        assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= 400 && r.1 + r.3 <= 300, "{r:?}");
        assert!(r.0 >= b.0 + b.2 || b.0 >= r.0 + r.2 || r.1 >= b.1 + b.3 || b.1 >= r.1 + r.3, "{r:?} is over the speaker {b:?}");
    }
    let edge = place(&c, v, &Speaker { head: (10, 2), body: None, rows: Vec::new() }, bubble_lines("Hello"), &[], &[]);
    assert!(edge.rect.0 >= 0 && edge.rect.1 >= 0);
}

#[test]
fn names_are_found_by_capitalised_first_names_and_an_opening_word_needs_a_comma() {
    let g = crate::session(&crate::parse_options(&[]), false);
    let w = g.sim.world();
    let p = PersonId(2);
    let n = w.person(p).name.split(' ').next().unwrap().to_string();
    assert!(names_in(w, 16, &format!("Ask {n} about it.")).contains(&p));
    assert!(names_in(w, 16, &format!("{n}, come in.")).contains(&p));
    assert!(!names_in(w, 16, &format!("{n} is late.")).contains(&p), "an opening word needs a comma");
    assert!(!names_in(w, 16, &format!("ask {} about it.", n.to_lowercase())).contains(&p));
    assert!(names_in(w, 16, "The well is low.").is_empty());
}
