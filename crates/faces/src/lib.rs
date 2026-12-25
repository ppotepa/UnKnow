//! People drawn by the character engine: the whole figure in the world (`figure`) and the portraits.
//!
//! Portraits: a person of the game made by the character engine, as a flat drawing or as a solid head, and brought
//! down to the game's palette in a retro mode (few colours, an ordered dither, an ink outline). Both ways take the same
//! person, face and motion and fill the same frame: what is added to one is added to the other.
//!
//! The picture is only shown: nothing of the simulation reads it, so the engine's floating point stays here.

mod figure;
/// The people of a moment as solids, for the world.
pub mod folk;
mod head;
mod motion;
mod person;
mod retro;

pub use figure::{builds, figure, room, After, Drawn, Moment, Pace, Stance};
pub use head::head_shot;
pub use motion::{Motion, Mouth, HOLD};

use art::cell::{tier, Cell, Pen};
use art::people::{equip, Held, Mood, Person};
use present::palette::INK;
use procedural_characters::character::Pose;
use procedural_characters::materials::Lighting;
use procedural_characters::renderer::View as Camera;
use procedural_characters::sculpt::{contact_target, SculptOptions, Sculpture};
use procedural_characters::svg::{Options, Portrait, Style, View};
use std::cell::RefCell;

/// The two ways a portrait is made.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    /// The vector portrait, seen from the front.
    Flat,
    /// The mesh, lit and turned a little to one side.
    #[default]
    Solid,
}

impl Mode {
    pub fn other(self) -> Mode {
        match self {
            Mode::Flat => Mode::Solid,
            Mode::Solid => Mode::Flat,
        }
    }
}

/// A person built for one mode.
enum Model {
    Flat(Box<Portrait>),
    Solid(Box<Sculpture>, Camera),
}

impl Model {
    fn new(who: &Person, seed: u64, mode: Mode) -> Model {
        let of = person::of(who, seed);
        match mode {
            Mode::Flat => {
                let options = Options { beard: Some(of.beard), ..Options::default() };
                let mut drawn = Portrait::new(&of, &options);
                drawn.set_style(&style());
                Model::Flat(Box::new(drawn))
            }
            Mode::Solid => {
                let options = SculptOptions { beard: Some(of.beard), detail: DETAIL, ..SculptOptions::default() };
                let mut solid = Sculpture::new(&of, &options);
                // Three quarters, to the side that shows the parting and a tail; the shoulders half as far.
                let yaw = -TURN * of.part_side as f32;
                let lighting = Lighting { creases: (f32::from(who.wrinkles) * 0.5).min(1.0), ..Lighting::default() };
                let camera = Camera { yaw, body: yaw * 0.5, crop: 1.0, shadows: true, lighting, ..Camera::default() };
                solid.set_camera(camera);
                Model::Solid(Box::new(solid), camera)
            }
        }
    }

    fn paint(&mut self, pose: &Pose, window: &View) -> Vec<u8> {
        match self {
            Model::Flat(drawn) => {
                drawn.draw(pose);
                drawn.paint(window)
            }
            Model::Solid(solid, camera) => {
                let mut pose = *pose;
                // The head goes some way with the eyes.
                pose.follow_yaw = pose.gaze * 0.12;
                pose.target = Some(contact_target(camera, &pose));
                solid.draw(&pose);
                solid.paint(window)
            }
        }
    }
}

/// The steps of the mesh, of the whole: a third is enough for pictures up to 100 pixels wide.
const DETAIL: f64 = 0.35;
/// How far a solid head is turned, in degrees.
const TURN: f32 = 18.0;

/// Models built for the last few people. A face that moves is only posed and painted again.
const BUILT: usize = 4;

thread_local! {
    static DRAWN: RefCell<Vec<(Person, u64, Mode, Model)>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` on the model of a person, whatever their face and hands do now.
fn model<R>(who: &Person, seed: u64, mode: Mode, f: impl FnOnce(&mut Model) -> R) -> R {
    let still = Person { mood: Mood::Neutral, held: Held::Nothing, ..*who };
    DRAWN.with(|kept| {
        let mut kept = kept.borrow_mut();
        let found = kept.iter().position(|(p, s, l, _)| (p, *s, *l) == (&still, seed, mode));
        let entry = match found {
            Some(at) => kept.remove(at),
            None => {
                kept.truncate(BUILT - 1);
                (still, seed, mode, Model::new(who, seed, mode))
            }
        };
        kept.insert(0, entry);
        f(&mut kept[0].3)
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
pub fn portrait(mode: Mode, who: &Person, seed: u64, shot: Shot, w: i32, h: i32, motion: Motion) -> Vec<u8> {
    let size = [w.max(1) as usize, h.max(1) as usize];
    // The head stands between 60 and 340 across and 60 and 490 down; its middle is at (200, 300). The breast ends at
    // 690: a bust goes nearly so far, since the clothes tell the trade.
    let (span, middle) = match shot {
        Shot::Bust => (if h > w { 440.0 } else { 600.0 }, 355.0),
        Shot::Face => (300.0, 325.0),
    };
    let tall = span * size[1] as f64 / size[0] as f64;
    let y = middle - tall / 2.0;
    let pose = motion.apply(person::pose(who), span / size[0] as f64);
    let window = View { x: 200.0 - span / 2.0, y, width: span, size };
    let rgba = model(who, seed, mode, |model| model.paint(&pose, &window));
    let mut px = retro::press(&rgba, size, seed);
    if shot == Shot::Bust {
        if let Some(item) = held(who.held, w) {
            // At the lower right, before the shoulder.
            for (i, &c) in item.px.iter().enumerate().filter(|(_, &c)| c != art::CLEAR) {
                let (x, y) = (i as i32 % w, i as i32 / w + h - w);
                if y >= 0 {
                    px[(y * w + x) as usize] = retro::dimming(c);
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
        Held::Spear => (57, 58, 100),
        Held::Bow => (55, 40, 100),
        Held::Knife => (56, 62, 190),
    };
    let mut cell = Cell::new(w, w);
    equip::draw(&mut Pen::new(&mut cell, 64, 64), held, equip::Grip { x, y, k, tier: tier(w) });
    cell.outline(INK);
    Some(cell)
}

/// The engine's natural style with what a small face needs to be read.
fn style() -> Style {
    Style {
        eyes: 1.14,
        mouth: 1.12,
        saturation: 1.0,
        contrast: 1.12,
        ..Style::NATURAL
    }
}

#[cfg(test)]
mod tests;
