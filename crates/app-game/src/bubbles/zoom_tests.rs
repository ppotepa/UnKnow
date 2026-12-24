//! Bubbles keep their size and never cover who speaks at every zoom and fineness of the world.

use super::*;

/// The player at a known place, saying a line, on a 960 by 540 screen with the world `fine` times
/// finer at zoom `z`: the box of the bubble and what is seen of the person as runs `(y, x0, x1)`,
/// both on the frame.
fn drawn(fine: i32, z: i32) -> (R, Vec<(i32, i32, i32)>, pane::Rect) {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    g.sim.advance(6 * 3600);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap().finer(fine);
    g.zoom = z;
    let until = g.age + 200;
    g.hearing.speech.bubbles.push(SpeechBubble { id: SpeechId(1), who: g.player, mark: Mark::Words("Hello there, friend.".into()), whisper: false, until });
    crate::view::settle(&mut g);
    let mut frame = platform::Frame::new(960, 540);
    let c = Canvas::new(&mut frame);
    let boxes = rects(&c, &g);
    assert_eq!(boxes.len(), 1, "one bubble expected at fine {fine}, zoom {z}: {boxes:?}");
    (boxes[0], project::runs(&g, crate::pointer::Goal::Person(g.player)), g.screen.world)
}

#[test]
fn a_bubble_is_above_the_person_inside_the_world_and_the_same_size_at_every_zoom_and_fineness() {
    let mut sizes = Vec::new();
    for fine in [1, 2] {
        for z in 1..=3 {
            let (b, p, w) = drawn(fine, z);
            assert!(!p.is_empty(), "the player is in the picture");
            let over = p.iter().find(|r| (b.1..b.1 + b.3).contains(&r.0) && r.1 < b.0 + b.2 && b.0 <= r.2);
            assert!(over.is_none(), "fine {fine}, zoom {z}: the bubble {b:?} is over the person at {over:?}");
            assert!(b.0 >= w.x && b.1 >= w.y && b.0 + b.2 <= w.x + w.w && b.1 + b.3 <= w.y + w.h, "fine {fine}, zoom {z}: {b:?} is outside {w:?}");
            sizes.push((b.2, b.3));
        }
    }
    assert!(sizes.iter().all(|&s| s == sizes[0]), "the bubble's size follows the world: {sizes:?}");
}
