//! Bubbles keep their size and stay above the head at every zoom (laid out on the real frame).

use super::*;

/// The player at a known place, saying a line, at zoom `z` on a 960 by 540 screen: the box of
/// the bubble and the box of the person, both on the frame.
fn at_zoom(z: i32) -> (R, R, pane::Rect) {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g.zoom = z;
    let until = g.age + 200;
    g.hearing.speech.bubbles.push(SpeechBubble { id: SpeechId(1), who: g.player, mark: Mark::Words("Hello there, friend.".into()), whisper: false, until });
    let mut frame = platform::Frame::new(960, 540);
    let c = Canvas::new(&mut frame);
    let cam = g.camera();
    let boxes = rects(&c, &g, cam);
    assert_eq!(boxes.len(), 1, "one bubble expected at zoom {z}: {boxes:?}");
    let (fx, fy) = on_frame(&g, g.x - cam.0, g.y - cam.1);
    let (hw, hh) = (g.tile / 3 * z, g.tile * 21 / 16 * z);
    (boxes[0], (fx - hw, fy - hh, 2 * hw, hh), g.screen.world)
}

#[test]
fn a_bubble_is_above_the_person_inside_the_world_and_the_same_size_at_every_zoom() {
    let widths: Vec<(i32, i32)> = (1..=3)
        .map(|z| {
            let (b, p, w) = at_zoom(z);
            assert!(b.1 + b.3 <= p.1, "zoom {z}: the bubble {b:?} is not above the person {p:?}");
            assert!(b.0 >= w.x && b.1 >= w.y && b.0 + b.2 <= w.x + w.w && b.1 + b.3 <= w.y + w.h, "zoom {z}: {b:?} is outside {w:?}");
            (b.2, b.3)
        })
        .collect();
    assert!(widths.iter().all(|&s| s == widths[0]), "the bubble's size follows the zoom: {widths:?}");
}
