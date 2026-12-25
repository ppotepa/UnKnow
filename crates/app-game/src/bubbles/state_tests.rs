use super::speech_tests::{emission, heard};
use super::claim_tests::{noon, pair};
use super::*;
use crate::screen::test_frame;
use world::Pos;

const SURFACE_FULL: &str = "We have flour for two coins";
const SURFACE_BLURRED: &str = "We have ... for two ...";

/// The game at noon, its screen laid out as a session's, organic speech; `a` is a villager
/// with no bubble yet.
fn scene() -> (Game, PersonId) {
    let mut g = noon(1);
    g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
    g.life.set_speech_mode(SpeechMode::Organic);
    g.hearing.speech.show = true;
    let (a, _) = pair(&g);
    g.hearing.speech.bubbles.clear();
    (g, a)
}

/// Puts a bubble of `mark` over `who`, for `SHOW` frames from now.
fn bubble(g: &mut Game, who: PersonId, mark: Mark) {
    let id = SpeechId(1000 + g.hearing.speech.bubbles.len() as u64);
    g.hearing.speech.bubbles.push(SpeechBubble { id, who, mark, whisper: false, until: g.age + SHOW });
}

/// The mark the game makes of a line `said` by `who` that the player heard as `words` at
/// `clarity` (0 is nothing heard), with `who` seen or not.
fn perceive(g: &Game, who: PersonId, said: &str, words: &str, clarity: u16, seen: bool) -> Option<Mark> {
    let e = emission(1, who, said, Volume::Say);
    let h = (clarity > 0).then(|| heard(1, PerceivedSpeaker::Known(who), words, clarity, Volume::Say));
    project(g.player, &e, h.as_ref(), seen).bubble
}

/// Puts the player `dx` and `dy` tiles from `from`.
fn stand(g: &mut Game, from: PersonId, dx: i32, dy: i32) {
    let at = g.tile_of(from);
    let p = Pos::new(at.x + dx, at.y + dy);
    g.stand_on(p);
}

/// The boxes and text of what is drawn over heads now.
fn laid_out(g: &Game) -> Layout {
    let mut f = test_frame();
    let c = Canvas::new(&mut f);
    layout(&c, g)
}

/// The nearest place round `a` where `shown` holds of what is laid out.
fn spot(g: &mut Game, a: PersonId, shown: impl Fn(&Layout) -> bool) {
    let mut cands: Vec<(i32, i32)> = (-8..=8).flat_map(|dx| (-6..=6).map(move |dy| (dx, dy))).collect();
    cands.sort_by_key(|&(dx, dy)| (dx.abs() + dy.abs(), dx, dy));
    for (dx, dy) in cands {
        stand(g, a, dx, dy);
        crate::view::settle(g);
        if shown(&laid_out(g)) {
            return;
        }
    }
    panic!("no place where it is shown");
}

fn picture(g: &Game) -> platform::Frame {
    let mut f = test_frame();
    draw_talks(&mut Canvas::new(&mut f), g);
    f
}

fn lit(f: &platform::Frame) -> usize {
    f.pixels.iter().filter(|&&p| p != 0).count()
}

fn count(f: &platform::Frame, colour: u8) -> usize {
    f.pixels.iter().filter(|&&p| p == colour).count()
}

#[test]
fn out_of_range_draws_nothing() {
    let (mut g, a) = scene();
    bubble(&mut g, a, Mark::Words(SURFACE_FULL.to_string()));
    bubble(&mut g, a, Mark::Talking);
    stand(&mut g, a, 14, 0);
    let l = laid_out(&g);
    assert!(l.speech.is_empty() && l.marks.is_empty() && l.talks.is_empty());
    assert_eq!(lit(&picture(&g)), 0);
    assert_eq!(perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 0, false), None, "unseen and unheard: no mark");
}

#[test]
fn detected_draws_dimmed_dots() {
    let (mut g, a) = scene();
    assert_eq!(perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 0, true), Some(Mark::Talking));
    bubble(&mut g, a, Mark::Talking);
    spot(&mut g, a, |l| !l.marks.is_empty());
    let f = picture(&g);
    assert!(count(&f, pal::SHADE) > 0, "a dimmed bubble");
    assert_eq!(count(&f, pal::PAPER), 3 * 16, "three dots of four by four");
    assert!(laid_out(&g).speech.is_empty(), "no words are shown");
}

#[test]
fn the_dots_move() {
    let (mut g, a) = scene();
    bubble(&mut g, a, Mark::Talking);
    spot(&mut g, a, |l| !l.marks.is_empty());
    let first = picture(&g);
    g.age += 10;
    g.anim += 10;
    let second = picture(&g);
    assert_ne!(first.pixels, second.pixels, "one dot lifts in turn every ten frames");
    assert_eq!(count(&second, pal::PAPER), 3 * 16);
}

#[test]
fn partly_heard_blurs() {
    let (mut g, a) = scene();
    let mark = perceive(&g, a, SURFACE_FULL, SURFACE_BLURRED, 40_000, true).expect("heard in part");
    assert_eq!(mark, Mark::Words(SURFACE_BLURRED.to_string()));
    bubble(&mut g, a, mark);
    spot(&mut g, a, |l| !l.speech.is_empty());
    let l = laid_out(&g);
    let text = l.speech[0].1.lines.join(" ");
    assert_eq!(text, SURFACE_BLURRED, "the words the game blurred, and no others");
    assert!(lit(&picture(&g)) > 0);
}

#[test]
fn fully_heard_shows_the_line() {
    let (mut g, a) = scene();
    let mark = perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 65_535, true).expect("heard whole");
    assert_eq!(mark, Mark::Words(SURFACE_FULL.to_string()));
    bubble(&mut g, a, mark);
    spot(&mut g, a, |l| !l.speech.is_empty());
    assert_eq!(laid_out(&g).speech[0].1.lines.join(" "), SURFACE_FULL);
}

#[test]
fn an_ended_talk_fades() {
    let (mut g, a) = scene();
    bubble(&mut g, a, Mark::Words(SURFACE_FULL.to_string()));
    spot(&mut g, a, |l| !l.speech.is_empty());
    let until = g.hearing.speech.bubbles[0].until;
    // Frames left, from the whole bubble down to none: the lit pixels never grow, and go.
    let mut lit_by_left = Vec::new();
    for left in (0..=FADE + 2).rev() {
        g.age = until - left;
        lit_by_left.push(lit(&picture(&g)));
    }
    assert!(lit_by_left.windows(2).all(|w| w[1] <= w[0]), "{lit_by_left:?}");
    // Index i is `FADE + 2 - i` frames left; a quarter level (8 frames left) shows less than the whole.
    let at = |left: u64| lit_by_left[(FADE + 2 - left) as usize];
    assert!(at(FADE) > at(8) && at(8) > 0, "{lit_by_left:?}");
    assert_eq!(*lit_by_left.last().unwrap(), 0, "gone at its end");
}

#[test]
fn a_talk_ends_at_the_door_the_player_goes_through() {
    let (mut g, a) = scene();
    bubble(&mut g, a, Mark::Words(SURFACE_FULL.to_string()));
    spot(&mut g, a, |l| !l.speech.is_empty());
    g.say.to = Some(a);
    assert_eq!(crate::side::say::slash::addressee(&g, "Good day.", g.say.to), Some(a));
    let tavern = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).unwrap().id;
    g.enter(tavern);
    crate::view::settle(&mut g);
    assert!(g.indoors() && laid_out(&g).speech.is_empty(), "nobody of the street is heard in the room");
    assert_eq!(crate::side::say::slash::addressee(&g, "Good day.", g.say.to), None, "a line said now is for nobody outside");
}
