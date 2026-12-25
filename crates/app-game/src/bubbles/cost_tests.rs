//! What is done less often must give what was given before: the fading bubble drawn in a scratch of its own size, and the
//! layout of a frame handed from one asker to the next only while nothing it reads has changed.

use super::claim_tests::noon;
use super::*;
use crate::screen::test_frame;
use std::rc::Rc;

/// The fade as a whole frame of scratch gave it.
fn whole(c: &mut Canvas, level: u8, (x, y, w, h): R, pop: &Pop) {
    let (cw, ch) = c.size();
    let mut scratch = platform::Frame::new(cw as usize, ch as usize);
    draw_pop(&mut Canvas::new(&mut scratch), pop, false);
    for py in (y - TAIL - 2).max(0)..(y + h + TAIL + 2).min(ch) {
        for px in (x - TAIL - 2).max(0)..(x + w + TAIL + 2).min(cw) {
            let p = scratch.pixels[py as usize * scratch.w + px as usize];
            if p != 0 && DITHER[((py & 1) * 2 + (px & 1)) as usize] < level {
                c.pixel(px, py, p);
            }
        }
    }
}

#[test]
fn a_fading_bubble_looks_as_it_did_with_a_whole_frame_of_scratch() {
    let g = noon(1);
    let v = g.screen.world;
    let mut f = test_frame();
    let speaker_places = [(v.x + v.w / 2 + 1, v.y + v.h / 2), (v.x + 3, v.y + 3), (v.x + v.w - 3, v.y + v.h - 3)];
    for head in speaker_places {
        for people in [Vec::new(), vec![(v.x, v.y, v.w, head.1 - v.y)]] {
            let pop = {
                let c = Canvas::new(&mut f);
                let mut who = Speaker::of(&g, g.player);
                if let Some(who) = &mut who {
                    (who.head, who.body) = (head, None);
                }
                // without a picture there is no speaker: the bubble is placed by hand
                match who {
                    Some(who) => place(&c, v, &who, bubble_lines("We have flour for two coins"), &[], &people),
                    None => Pop { rect: ((head.0 - 40).max(0), (head.1 - 24).max(0), 80, 18), tail: pop::Tail::Down, at: head.0.max(8), lines: vec!["Flour".into()] },
                }
            };
            for level in 1..4 {
                let (mut a, mut b) = (test_frame(), test_frame());
                whole(&mut Canvas::new(&mut a), level, pop.rect, &pop);
                fade_paint(&mut Canvas::new(&mut b), level, pop.rect, |c, by| draw_pop(c, &pop.moved(by), false));
                assert!(a.pixels.iter().any(|&p| p != 0));
                assert_eq!(a.pixels, b.pixels, "{:?} at level {level}", pop.rect);
            }
        }
    }
}

#[test]
fn the_layout_of_a_frame_is_made_once_and_anew_when_what_it_reads_changes() {
    let mut g = noon(1);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.hearing.speech.bubbles.push(SpeechBubble { id: SpeechId(1), who: g.player, mark: Mark::Words("Hello there.".into()), whisper: false, until: g.age + SHOW });
    crate::view::settle(&mut g);
    let mut f = test_frame();
    let c = Canvas::new(&mut f);
    let first = cache::made(&c, &g);
    assert_eq!(first.speech.len(), 1);
    assert!(Rc::ptr_eq(&first, &cache::kept(&c, &g)), "asked again in the same frame");
    g.hearing.speech.bubbles[0].mark = Mark::Words("A much longer thing to say than before.".into());
    let next = cache::kept(&c, &g);
    assert!(!Rc::ptr_eq(&first, &next), "other words");
    assert_ne!(first.speech[0].1.rect, next.speech[0].1.rect);
}

#[test]
fn the_box_of_a_person_is_found_once_and_anew_when_they_or_the_picture_change() {
    let mut g = noon(1);
    crate::view::settle(&mut g);
    let found = project::person_box(&g, g.player);
    assert!(found.is_some());
    assert_eq!(person_box(&g, g.player, (g.spot(), None), || None), None, "another top of the head is another question");
    assert_eq!(project::person_box(&g, g.player), found);
    g.zoom = 2;
    assert_ne!(project::person_box(&g, g.player), found);
}
