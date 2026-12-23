//! Portraits: a person of the game drawn by the character engine as a vector portrait and brought down to the
//! game's palette in a retro look (few colours, an ordered dither, an ink outline).
//!
//! The picture is only shown: nothing of the simulation reads it, so the engine's floating point stays here.

mod motion;
mod person;
mod retro;

pub use motion::{Motion, Mouth, HOLD};

use art::cell::{tier, Cell, Pen};
use art::people::{equip, Held, Mood, Person};
use present::palette::INK;
use procedural_characters::svg::{Options, Portrait, Style, View};
use std::cell::RefCell;

/// Drawings built for the last few people. A face that moves is only posed and painted again.
const BUILT: usize = 4;

thread_local! {
    static DRAWN: RefCell<Vec<(Person, u64, Portrait)>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` on the drawing of a person, whatever their face and hands do now.
fn drawing<R>(who: &Person, seed: u64, f: impl FnOnce(&mut Portrait) -> R) -> R {
    let still = Person { mood: Mood::Neutral, blink: false, held: Held::Nothing, ..*who };
    DRAWN.with(|kept| {
        let mut kept = kept.borrow_mut();
        let found = kept.iter().position(|(p, s, _)| (p, *s) == (&still, seed));
        let entry = match found {
            Some(at) => kept.remove(at),
            None => {
                let of = person::of(who, seed);
                let options = Options { hair: !of.bald, beard: Some(of.person.beard), ..Options::default() };
                let mut drawn = Portrait::new(&of.person, &options);
                drawn.set_style(&style(who));
                kept.truncate(BUILT - 1);
                (still, seed, drawn)
            }
        };
        kept.insert(0, entry);
        f(&mut kept[0].2)
    })
}

/// What of the person is in the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shot {
    /// Head and shoulders.
    Bust,
    /// The head alone, for the smallest pictures.
    Face,
}

/// The portrait of a person as palette indexes, `w` by `h`, row by row; every pixel is drawn. `motion` is what the
/// face does beside its mood; the default is a still face.
pub fn portrait(who: &Person, seed: u64, shot: Shot, w: i32, h: i32, motion: Motion) -> Vec<u8> {
    let size = [w.max(1) as usize, h.max(1) as usize];
    // The head stands between 60 and 340 across and 60 and 490 down; its middle is at (200, 300).
    let (span, middle) = match shot {
        Shot::Bust => (if h > w { 385.0 } else { 540.0 }, 312.0),
        Shot::Face => (300.0, 325.0),
    };
    let tall = span * size[1] as f64 / size[0] as f64;
    let y = middle - tall / 2.0;
    let pose = motion.apply(person::pose(who), span / size[0] as f64);
    let rgba = drawing(who, seed, |drawn| {
        drawn.draw(&pose);
        drawn.paint(&View { x: 200.0 - span / 2.0, y, width: span, size })
    });
    let mut px = retro::press(&rgba, size, seed);
    if shot == Shot::Bust {
        if let Some(item) = held(who.held, w) {
            // At the lower right, before the shoulder.
            for (i, &c) in item.px.iter().enumerate().filter(|(_, &c)| c != art::CLEAR) {
                let (x, y) = (i as i32 % w, i as i32 / w + h - w);
                if y >= 0 {
                    px[(y * w + x) as usize] = c;
                }
            }
        }
    }
    px
}

/// The thing in hand as the street figure carries it, in a square cell as wide as the picture. None for empty hands.
fn held(held: Held, w: i32) -> Option<Cell> {
    let (x, y, k) = match held {
        Held::Nothing => return None,
        Held::Axe => (55, 42, 100),
        Held::Spear => (57, 58, 100),
        Held::Bow => (55, 40, 100),
        Held::Knife => (56, 62, 190),
        Held::Basket => (50, 58, 140),
    };
    let mut cell = Cell::new(w, w);
    equip::draw(&mut Pen::new(&mut cell, 64, 64), held, equip::Grip { x, y, k, tier: tier(w) });
    cell.outline(INK);
    Some(cell)
}

/// The engine's natural style with the lines an old face needs to be read when it is small.
fn style(who: &Person) -> Style {
    Style {
        eyes: 1.14,
        mouth: 1.12,
        creases: f64::from(who.wrinkles) * 0.5,
        saturation: 1.0,
        contrast: 1.12,
        ..Style::NATURAL
    }
}

#[cfg(test)]
mod tests;
