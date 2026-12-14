//! The figure of a person in the world: legs, garment, arms, head and what is held, seen from
//! four sides, with a four-frame walk. Left is drawn as a mirror of right.

use super::equip::{self, Grip};
use super::head::{self, Head, View};
use super::{torso, Age, Build, Clothing, Facing, Person};
use crate::cell::{tier, Cell, Pen};
use present::palette as p;

/// The body's measures in pen units on a 64 by 96 grid; the feet are at 90.
struct Shape {
    head_r: i32,
    head_cy: i32,
    shoulder: i32,
    hip: i32,
    hem: i32,
    hw: i32,
}

const FOOT: i32 = 90;

fn shape(person: &Person, size: i32) -> Shape {
    let chibi = (48 - size).max(0) / 8;
    let child = person.age == Age::Child;
    let head_r = 9 + chibi + child as i32;
    let ry = head_r * 11 / 10;
    let head_cy = 10 + ry + if child { 22 } else if person.age == Age::Old { 2 } else { 0 };
    let hip = match person.age {
        Age::Child => 72,
        Age::Old => 63,
        Age::Adult => 62,
    };
    let hw = match (person.age, person.build) {
        (Age::Child, _) => 8,
        (_, Build::Slight) => 9,
        (_, Build::Average) => 11,
        (_, Build::Stocky) => 14,
    };
    let hem = match person.clothing {
        Clothing::Tunic => hip + 5,
        Clothing::Coat => hip + 14,
        Clothing::Dress => FOOT - 14,
        Clothing::Robe => FOOT - 7,
    };
    Shape { head_r, head_cy, shoulder: head_cy + ry - 1, hip, hem, hw }
}

/// Draws a figure: `step` is 0 to 3 in the walk (0 and 2 stand, 1 and 3 stride).
pub fn draw(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Cell {
    let (w, h) = super::figure_size(size);
    if facing == Facing::Left {
        return draw(person, Facing::Right, step, seed, size).mirrored();
    }
    let sh = shape(person, size);
    let view = match facing {
        Facing::Down => View::Front,
        Facing::Up => View::Back,
        _ => View::Side,
    };
    let (mut legs_cell, mut upper) = (Cell::new(w, h), Cell::new(w, h));
    legs(&mut Pen::new(&mut legs_cell, 64, 96), person, &sh, view, step);
    upper_body(&mut Pen::new(&mut upper, 64, 96), person, &sh, view, step, seed, tier(size));
    let mut out = Cell::new(w, h);
    out.blit(&legs_cell, 0, 0);
    out.blit(&upper, 0, (step % 2) as i32);
    out.outline(p::INK);
    let mut shadow = Cell::new(w, h);
    Pen::new(&mut shadow, 64, 96).ellipse(32, FOOT, sh.hw + 7, 3, p::LEAF_ALT);
    shadow.blit(&out, 0, 0);
    shadow
}

/// The colour of trousers: a dark cloth that differs from the garment.
fn trouser(person: &Person) -> u8 {
    p::CLOTH_DARK + (person.cloth + 4) % 8
}

/// Two legs with boots. From the front and back they step up and down; from the side they swing.
fn legs(pen: &mut Pen, person: &Person, sh: &Shape, view: View, step: u8) {
    let (near, far) = match step % 4 {
        1 => (1, -1),
        3 => (-1, 1),
        _ => (0, 0),
    };
    let lw = (sh.hw * 6 / 11).max(4);
    if view == View::Side {
        leg(pen, 32 + far * 7, sh, lw, 0, trouser(person), p::DOOR);
        leg(pen, 32 + near * 7, sh, lw, 0, trouser(person), p::TRUNK);
    } else {
        for (s, lift) in [(-1, if near > 0 { 3 } else { 0 }), (1, if near < 0 { 3 } else { 0 })] {
            let x = 32 + s * (sh.hw * 5 / 11 + 1);
            leg(pen, x, sh, lw, lift, trouser(person), p::TRUNK);
        }
    }
}

/// One leg: from the hip to the boot, `x` is the foot's centre.
fn leg(pen: &mut Pen, x: i32, sh: &Shape, lw: i32, lift: i32, cloth: u8, boot: u8) {
    let foot = FOOT - lift;
    let hipx = 32 + (x - 32) / 3;
    pen.line(hipx, sh.hip - 4, x, foot - 8, lw, cloth);
    pen.rect(x - lw / 2 - 1, foot - 8, x + lw / 2 + 2, foot, boot);
    pen.rect(x - lw / 2 - 1, foot - 2, x + lw / 2 + 3, foot, p::INK);
}

/// Where the near hand is, in pen units.
struct Hand {
    x: i32,
    y: i32,
}

/// Garment, arms, neck, head and the item held.
fn upper_body(pen: &mut Pen, person: &Person, sh: &Shape, view: View, step: u8, seed: u64, t: u8) {
    let swing = match step % 4 {
        1 => 4,
        3 => -4,
        _ => 0,
    };
    let side = view == View::Side;
    let hw = if side { sh.hw * 85 / 100 } else { sh.hw };
    if side {
        arm(pen, person, sh, 32 - swing, hw, true);
    }
    let region = torso::Region { cx: 32, y0: sh.shoulder, y1: sh.hem, hw, flare: if matches!(person.clothing, Clothing::Dress | Clothing::Robe) { 0 } else { 1 } };
    torso::draw(pen, person, &region, view);
    let hand = if side {
        arm(pen, person, sh, 32 + swing, hw, false)
    } else {
        arm_pair(pen, person, sh, swing)
    };
    let stoop = if person.age == Age::Old { 2 } else { 0 };
    pen.rect(32 - sh.head_r / 3, sh.head_cy + sh.head_r - 3, 32 + sh.head_r / 3 + 1, sh.shoulder + 3, person.skin_shade());
    let g = Head { cx: 32 + if side { stoop } else { 0 }, cy: sh.head_cy + stoop, r: sh.head_r, view };
    head::draw(pen, person, &g, seed);
    let grip = Grip { x: hand.x, y: hand.y, k: 100, tier: t };
    equip::draw(pen, person.held, grip);
}

/// The arms seen from the front or the back; returns the hand on the screen's right.
fn arm_pair(pen: &mut Pen, person: &Person, sh: &Shape, swing: i32) -> Hand {
    let left = limb(pen, person, sh, 32 - sh.hw - 2, swing);
    let _ = left;
    let right = limb(pen, person, sh, 32 + sh.hw + 2, -swing);
    Hand { x: right.0, y: right.1 }
}

/// One hanging arm centred at `x`, ending in a hand `drop` units lower than usual (or higher if negative).
fn limb(pen: &mut Pen, person: &Person, sh: &Shape, x: i32, drop: i32) -> (i32, i32) {
    let top = sh.shoulder + 2;
    let wrist = sh.hip - 2 + drop / 2;
    let aw = (sh.hw * 4 / 9).max(4);
    let sleeve_end = if matches!(person.clothing, Clothing::Robe | Clothing::Coat) { wrist } else { top + (wrist - top) * 6 / 10 };
    let sleeve = if x > 32 { person.cloth_shade() } else { person.cloth_color() };
    pen.rect(x - aw / 2, top, x + aw / 2 + 1, wrist, person.skin_color());
    pen.rect(x - aw / 2, top, x + aw / 2 + 1, sleeve_end, sleeve);
    if person.body == super::BodyWear::Mail {
        pen.rect(x - aw / 2, top, x + aw / 2 + 1, top + (wrist - top) / 2, if x > 32 { p::ROCK_DARK } else { p::ROCK });
    }
    pen.ellipse(x, wrist + 1, aw / 2 + 1, 3, person.skin_color());
    (x, wrist)
}

/// One arm seen from the side, swinging forward or back by `swing`; returns its hand.
fn arm(pen: &mut Pen, person: &Person, sh: &Shape, shoulder_x: i32, hw: i32, far: bool) -> Hand {
    let _ = hw;
    let swing = shoulder_x - 32;
    let top = sh.shoulder + 3;
    let (hx, hy) = (32 + swing * 2, sh.hip - 4);
    let aw = (sh.hw * 4 / 9).max(4);
    let sleeve = if far { person.cloth_shade() } else { person.cloth_color() };
    pen.line(32, top, hx, hy, aw, sleeve);
    pen.line((32 + hx) / 2, (top + hy) / 2, hx, hy, aw - 1, person.skin_color());
    if matches!(person.clothing, Clothing::Robe | Clothing::Coat) {
        pen.line(32, top, hx, hy - 2, aw, sleeve);
    }
    pen.ellipse(hx, hy + 1, aw / 2 + 1, 3, person.skin_color());
    Hand { x: hx + 2, y: hy }
}
