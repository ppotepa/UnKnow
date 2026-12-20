use super::*;
use crate::lines::{Source, Thread};

/// Runs the seeded town two days and counts the resident lines the player could see, each
/// with whether the speech channel of the town emitted it.
fn two_days(mode: town::organic::SpeechMode) -> (u32, u32, u64) {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.life.set_speech_mode(mode);
    g.pace = 30;
    let end = g.sim.now().plus(2 * GameTime::DAY);
    let (mut shown, mut unemitted) = (0, 0);
    while g.sim.now() < end {
        g.step();
        shown += g.bubbles.len() as u32;
        let said: Vec<String> = g.life.chat().emissions().iter().map(|e| e.surface.clone()).collect();
        for line in g.lines.today() {
            if line.source == Source::Heard && line.thread == Thread::Here && line.speaker.is_some() {
                shown += 1;
                unemitted += u32::from(!said.contains(&line.text));
            }
        }
    }
    (shown, unemitted, g.hash())
}

#[test]
fn organic_mode_has_no_line_outside_emissions() {
    let (shown, unemitted, _) = two_days(town::organic::SpeechMode::Organic);
    assert_eq!((shown, unemitted), (0, 0), "no template, chat or passing line may reach the player");
    // The old talk of the same town does speak, so the silence above is the mode's.
    let (old, _, _) = two_days(town::organic::SpeechMode::Old);
    assert!(old > 0, "the control town says something in two days");
}

#[test]
fn organic_runs_are_deterministic() {
    let a = two_days(town::organic::SpeechMode::Organic).2;
    assert_eq!(a, two_days(town::organic::SpeechMode::Organic).2);
}
