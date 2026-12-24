use super::claim_tests::{noon, pair};
use super::*;
use crate::screen::test_frame;
use world::Pos;

const SENTENCE: &str = "The grain is late and the cart has not come since the snow began to fall.";

/// A talk from `a` to `b` begun now, to be shown for `SHOW` frames.
fn talk_of(g: &Game, a: PersonId, b: PersonId, sentence: &str) -> Talk {
    let claim = crate::claims::asks_about(a, b);
    Talk { speaker: a, other: b, claim, sentence: sentence.to_string(), born: g.age, until: g.age + SHOW, began: g.sim.now(), mark: 7, event: None, caught: Band::Out }
}

/// The game with only this talk in hearing.
fn with_talk(seed: u64, sentence: &str) -> (Game, PersonId) {
    let mut g = noon(seed);
    g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
    let (a, b) = pair(&g);
    g.hearing.talks = vec![talk_of(&g, a, b, sentence)];
    (g, a)
}

/// Puts the player `dx` and `dy` tiles from `from`.
fn stand(g: &mut Game, from: PersonId, dx: i32, dy: i32) {
    let at = g.tile_of(from);
    let p = Pos::new(at.x + dx, at.y + dy);
    g.stand_on(p);
}

/// The nearest place round `a` where the talk is drawn in `band`.
fn spot(g: &mut Game, a: PersonId, band: Band) {
    let mut cands: Vec<(i32, i32)> = (-14..=14).flat_map(|dx| (-8..=8).map(move |dy| (dx, dy))).collect();
    cands.sort_by_key(|&(dx, dy)| (dx.abs() + dy.abs(), dx, dy));
    for (dx, dy) in cands {
        stand(g, a, dx, dy);
        if !g.visible_talks().any(|(b, _)| b == band) {
            continue;
        }
        crate::view::settle(g);
        if placed(g).iter().any(|p| p.band == band) {
            return;
        }
    }
    panic!("no place in {band:?}");
}

/// The frame as the bubbles draw it over an empty world.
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

/// The talks as placed on the frame now.
fn placed(g: &Game) -> Vec<Placed> {
    let mut f = test_frame();
    let c = Canvas::new(&mut f);
    layout(&c, g).talks
}

#[test]
fn out_of_range_draws_nothing() {
    let (mut g, a) = with_talk(1, SENTENCE);
    // Fourteen tiles east is past the view's edge: the talk is not seen at all.
    stand(&mut g, a, 14, 0);
    assert!(g.visible_talks().next().is_none());
    assert_eq!(lit(&picture(&g)), 0);
}

#[test]
fn detected_draws_dimmed_dots() {
    let (mut g, a) = with_talk(1, SENTENCE);
    spot(&mut g, a, Band::Far);
    let f = picture(&g);
    assert!(count(&f, pal::SHADE) > 0, "the grey bubble");
    assert_eq!(count(&f, pal::PAPER), 3 * 16, "three dots of four by four");
    assert!(g.shown(&g.hearing.talks[0], Band::Far).is_empty(), "nothing is heard");
}

#[test]
fn the_dots_move() {
    let (mut g, a) = with_talk(1, SENTENCE);
    spot(&mut g, a, Band::Far);
    let first = picture(&g);
    g.age += 10;
    g.anim += 10;
    let second = picture(&g);
    assert_ne!(first.pixels, second.pixels, "one dot lifts in turn every ten frames");
    assert_eq!(count(&second, pal::PAPER), 3 * 16);
}

#[test]
fn partly_heard_blurs() {
    let (mut g, a) = with_talk(1, SENTENCE);
    spot(&mut g, a, Band::Middle);
    let words = g.shown(&g.hearing.talks[0], Band::Middle);
    assert!(words.contains("..."), "{words}");
    assert_ne!(words, SENTENCE);
    let on_frame = placed(&g);
    assert_eq!(on_frame.len(), 1);
    assert_eq!((on_frame[0].band, on_frame[0].text.as_str()), (Band::Middle, words.as_str()));
    assert!(lit(&picture(&g)) > 0);
}

#[test]
fn fully_heard_shows_the_line() {
    let (mut g, a) = with_talk(1, SENTENCE);
    spot(&mut g, a, Band::Near);
    assert_eq!(g.shown(&g.hearing.talks[0], Band::Near), SENTENCE);
    let on_frame = placed(&g);
    assert_eq!((on_frame[0].band, on_frame[0].text.as_str()), (Band::Near, SENTENCE));
}

#[test]
fn an_ended_talk_fades() {
    let (mut g, a) = with_talk(1, SENTENCE);
    spot(&mut g, a, Band::Near);
    let until = g.hearing.talks[0].until;
    // Frames left, from the whole talk down to none: the lit pixels never grow, and go.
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
    assert_eq!(g.talk_fade(&g.hearing.talks[0]), None);
}
