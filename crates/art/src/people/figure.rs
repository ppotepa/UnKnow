//! The figure of a person in the world: legs, garment, arms, head and what is held, seen from
//! four sides, with a four-frame walk. Left is drawn as a mirror of right. The figure is built in
//! the layers of `layers`, painted in their order; the walk moves the legs, the arms and the upper
//! body (a one-pixel sway; a standing figure breathes: its upper body rises a pixel while `breath`),
//! and the item held moves with the hand. The face has its expression over it (`Layer::Expression`).

use super::layers::{self, behind, shifted, Canvas, Layer};
use super::equip::{self, Grip};
use super::head::{self, Head, View};
use super::{torso, Accessory, Age, BodyWear, Build, Clothing, Facing, HeadWear, Person};
use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// The body's measures in pen units on a 64 by 96 grid; the feet are at 90.
pub(super) struct Shape {
    head_r: i32,
    head_cy: i32,
    shoulder: i32,
    hip: i32,
    hem: i32,
    hw: i32,
}

const FOOT: i32 = 90;

/// The pixel row of the feet in a cell `h` pixels high.
pub(super) fn foot_row(h: i32) -> i32 {
    (FOOT * h).div_euclid(GRID.1)
}

/// The pen grid of a figure, in units.
const GRID: (i32, i32) = (64, 96);

pub(super) fn shape(person: &Person, size: i32) -> Shape {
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

fn view_of(facing: Facing) -> View {
    match facing {
        Facing::Down => View::Front,
        Facing::Up => View::Back,
        _ => View::Side,
    }
}

/// Draws a figure: `step` is 0 to 3 in the walk (0 and 2 stand, 1 and 3 stride). The figure has
/// no shadow of its own: the shadow is `shadow`, which the drawing puts on the ground beneath.
pub fn draw(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Cell {
    if facing == Facing::Left {
        return draw(person, Facing::Right, step, seed, size).mirrored();
    }
    let mut out = body(person, facing, step, seed, size);
    out.outline(p::INK);
    out
}

/// The shadow of a figure of this size: a flat ellipse under the feet, marked `SHADOW_MARK` in
/// its cell (the figure's size, the feet at `foot_row`). Its pixels are not the figure's, so the
/// drawing darkens the ground there and then draws the figure over it.
pub fn shadow(person: &Person, size: i32) -> Cell {
    let (w, h) = super::figure_size(size);
    let sh = shape(person, size);
    let mut cell = Cell::new(w, h);
    Pen::new(&mut cell, GRID.0, GRID.1).ellipse(32, FOOT, sh.hw + 7, 3, super::SHADOW_MARK);
    cell
}

/// The figure before its outline and shadow: every layer painted in order.
pub fn body(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Cell {
    let (w, h) = super::figure_size(size);
    layers::compose(&layers(person, facing, step, seed, size), w, h)
}

/// The layers of a figure, bottom first, in `layers::ORDER`. Each is a cell of the figure's size;
/// the upper body's layers are moved by the walk's sway, the legs are not.
pub fn layers(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Vec<(Layer, Cell)> {
    if facing == Facing::Left {
        return layers(person, Facing::Right, step, seed, size).into_iter().map(|(l, c)| (l, c.mirrored())).collect();
    }
    let (w, h) = super::figure_size(size);
    let cv = Canvas { w, h, uw: GRID.0, uh: GRID.1 };
    let sh = shape(person, size);
    let view = view_of(facing);
    let side = view == View::Side;
    let t = tier(size);
    // The upper body sways a pixel down on a stride and rises a pixel when the person breathes in.
    let bob = (step % 2) as i32 - person.breath as i32;
    let stoop = if person.age == Age::Old { 2 } else { 0 };
    let g = Head { cx: 32 + if side { stoop } else { 0 }, cy: sh.head_cy + stoop, r: sh.head_r, view };
    let rp = g.r * w / GRID.0;
    let arms = arms(person, &sh, view, step);
    let hand = held_hand(&arms, side);
    let mut d = Dice::new(seed, 41);
    let hw = if side { sh.hw * 85 / 100 } else { sh.hw };
    let region = torso::Region { cx: 32, y0: sh.shoulder, y1: sh.hem, hw, flare: if matches!(person.clothing, Clothing::Dress | Clothing::Robe) { 0 } else { 1 } };

    // Skin: the neck, the bare arms and hands, the head.
    let mut skin = cv.cell();
    {
        let mut pen = cv.pen(&mut skin);
        pen.rect(32 - sh.head_r / 3, sh.head_cy + sh.head_r - 3, 32 + sh.head_r / 3 + 1, sh.shoulder + 3, person.skin_shade());
        for a in &arms {
            arm_skin(&mut pen, person, a, side);
        }
        head::skin(&mut pen, person, &g);
    }

    // Face: the beard, then the features (none from behind).
    let mut face = cv.cell();
    {
        let mut pen = cv.pen(&mut face);
        if person.beard && view != View::Back {
            head::beard(&mut pen, person, &g);
        }
        if view != View::Back {
            head::face(&mut pen, person, &g, rp, &mut d);
        }
    }

    // The expression over the face: its brows and mouth (none from behind).
    let mut expression = cv.cell();
    if view != View::Back {
        head::expression(&mut cv.pen(&mut expression), person, &g, rp);
    }

    // Hair: the part behind the head stops at the skin, then the hair on the head. A hood hides it.
    let mut hair = cv.cell();
    if person.head != HeadWear::Hood {
        let mut back = cv.cell();
        head::hair_behind(&mut cv.pen(&mut back), person, &g);
        behind(&mut hair, &back, &skin);
        head::hair_front(&mut cv.pen(&mut hair), person, &g, rp, &mut d);
    }

    // Clothing: the legs (not swayed), then the garment and the sleeves (swayed). From the side the
    // far sleeve is behind the body and the near one in front of it.
    let mut clothing = cv.cell();
    {
        let mut legs_cell = cv.cell();
        legs(&mut cv.pen(&mut legs_cell), person, &sh, view, step);
        clothing.blit(&legs_cell, 0, 0);
        let mut upper = cv.cell();
        {
            let mut pen = cv.pen(&mut upper);
            if side {
                sleeve(&mut pen, person, &arms[0], side);
            }
            torso::garment(&mut pen, person, &region, view);
            let in_front = if side { &arms[1..] } else { &arms[..] };
            for a in in_front {
                sleeve(&mut pen, person, a, side);
            }
        }
        clothing.blit(&shifted(&upper, bob), 0, 0);
    }

    // Armour: a jerkin or a mail shirt over the garment, and mail on the arms.
    let mut armour = cv.cell();
    {
        let mut pen = cv.pen(&mut armour);
        torso::armour(&mut pen, person, &region, view);
        if person.body == BodyWear::Mail && !side {
            for a in &arms {
                mail_sleeve(&mut pen, a);
            }
        }
    }

    // Headwear: a hood's back stops at the skin, then the hat, helmet or the hood's front.
    let mut headwear = cv.cell();
    if person.head == HeadWear::Hood {
        let mut back = cv.cell();
        head::hood(&mut cv.pen(&mut back), person, &g, true);
        behind(&mut headwear, &back, &skin);
    }
    {
        let mut pen = cv.pen(&mut headwear);
        match person.head {
            HeadWear::Bare => {}
            HeadWear::Hat => head::hat(&mut pen, person, &g, rp),
            HeadWear::Helmet => head::helmet(&mut pen, &g, rp),
            HeadWear::Hood => head::hood(&mut pen, person, &g, false),
        }
    }

    // Accessories, then the item in the hand, which is always the last thing drawn.
    let mut accessory = cv.cell();
    accessory_draw(&mut cv.pen(&mut accessory), person, &sh, side);
    let mut held = cv.cell();
    equip::draw(&mut cv.pen(&mut held), person.held, Grip { x: hand.0, y: hand.1, k: 100, tier: t });

    vec![
        (Layer::Skin, shifted(&skin, bob)),
        (Layer::Face, shifted(&face, bob)),
        (Layer::Expression, shifted(&expression, bob)),
        (Layer::Hair, shifted(&hair, bob)),
        (Layer::Clothing, clothing),
        (Layer::Armour, shifted(&armour, bob)),
        (Layer::Headwear, shifted(&headwear, bob)),
        (Layer::Accessory, shifted(&accessory, bob)),
        (Layer::Held, shifted(&held, bob)),
    ]
}

/// The box of the head in units (left, top, right, bottom): a hat or helmet sits inside it.
pub fn head_box(person: &Person, size: i32) -> (i32, i32, i32, i32) {
    let sh = shape(person, size);
    (32 - 2 * sh.head_r, 0, 32 + 2 * sh.head_r, sh.head_cy + sh.head_r)
}

/// Where the item in the hand is held, in units: the near hand.
pub fn hand(person: &Person, facing: Facing, step: u8, size: i32) -> (i32, i32) {
    let sh = shape(person, size);
    let view = view_of(if facing == Facing::Left { Facing::Right } else { facing });
    let at = held_hand(&arms(person, &sh, view, step), view == View::Side);
    if facing == Facing::Left {
        (GRID.0 - at.0, at.1)
    } else {
        at
    }
}

/// The legs: from the front and back they step up and down; from the side they swing.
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

/// The colour of trousers: a dark cloth that differs from the garment.
fn trouser(person: &Person) -> u8 {
    p::CLOTH_DARK + (person.cloth + 4) % 8
}

/// One leg: from the hip to the boot, `x` is the foot's centre.
fn leg(pen: &mut Pen, x: i32, sh: &Shape, lw: i32, lift: i32, cloth: u8, boot: u8) {
    let foot = FOOT - lift;
    let hipx = 32 + (x - 32) / 3;
    pen.line(hipx, sh.hip - 4, x, foot - 8, lw, cloth);
    pen.rect(x - lw / 2 - 1, foot - 8, x + lw / 2 + 2, foot, boot);
    pen.rect(x - lw / 2 - 1, foot - 2, x + lw / 2 + 3, foot, p::INK);
}

/// One arm as it is seen in this frame, in units. From the front it hangs straight from `x`; from
/// the side it runs from the shoulder to the hand.
#[derive(Clone, Copy)]
struct Arm {
    top: i32,
    x: i32,
    hand: (i32, i32),
    aw: i32,
    sleeve_end: i32,
    shade: bool,
}

/// The arms of this frame: the left and the right from the front or back; the far and the near
/// from the side. The walk swings them.
fn arms(person: &Person, sh: &Shape, view: View, step: u8) -> Vec<Arm> {
    let swing = match step % 4 {
        1 => 4,
        3 => -4,
        _ => 0,
    };
    let aw = (sh.hw * 4 / 9).max(4);
    if view == View::Side {
        let hy = sh.hip - 4;
        let side_hw = sh.hw * 85 / 100;
        let top = sh.shoulder + 3;
        let far = Arm { top, x: 32, hand: (32 - 2 * swing, hy), aw, sleeve_end: hy - 2, shade: true };
        let near = Arm { top, x: 32, hand: (32 + side_hw + 3 + swing / 2, hy), aw, sleeve_end: hy - 2, shade: false };
        return vec![far, near];
    }
    let top = sh.shoulder + 2;
    let limb = |x: i32, drop: i32| {
        let wrist = sh.hip - 2 + drop / 2;
        let sleeve_end = if matches!(person.clothing, Clothing::Robe | Clothing::Coat) { wrist } else { top + (wrist - top) * 6 / 10 };
        Arm { top, x, hand: (x, wrist), aw, sleeve_end, shade: x > 32 }
    };
    vec![limb(32 - sh.hw - 2, swing), limb(32 + sh.hw + 2, -swing)]
}

/// The point of the item in the hand: the near (right) hand, from the front or the side.
fn held_hand(arms: &[Arm], side: bool) -> (i32, i32) {
    let near = arms[arms.len() - 1].hand;
    if side {
        (near.0 + 2, near.1)
    } else {
        near
    }
}

/// The bare parts of an arm: from the front, the forearm below the sleeve; always the hand.
fn arm_skin(pen: &mut Pen, person: &Person, a: &Arm, side: bool) {
    if !side {
        pen.rect(a.x - a.aw / 2, a.top, a.x + a.aw / 2 + 1, a.hand.1, person.skin_color());
    }
    pen.ellipse(a.hand.0, a.hand.1 + 1, a.aw / 2 + 1, 3, person.skin_color());
}

/// The sleeve of an arm: a block from the front, a line from the shoulder to the wrist from the side.
fn sleeve(pen: &mut Pen, person: &Person, a: &Arm, side: bool) {
    let col = if a.shade { person.cloth_shade() } else { person.cloth_color() };
    if side {
        pen.line(32, a.top, a.hand.0, a.sleeve_end, a.aw, col);
    } else {
        pen.rect(a.x - a.aw / 2, a.top, a.x + a.aw / 2 + 1, a.sleeve_end, col);
    }
}

/// The mail on the upper half of an arm seen from the front.
fn mail_sleeve(pen: &mut Pen, a: &Arm) {
    let wrist = a.hand.1;
    pen.rect(a.x - a.aw / 2, a.top, a.x + a.aw / 2 + 1, a.top + (wrist - a.top) / 2, if a.shade { p::ROCK_DARK } else { p::ROCK });
}

/// The accessories: a belt pouch on the near hip, a scarf about the neck.
fn accessory_draw(pen: &mut Pen, person: &Person, sh: &Shape, side: bool) {
    match person.accessory {
        Accessory::Nothing => {}
        Accessory::Scarf => scarf(pen, sh.shoulder - 1, sh.head_r / 2 + 2),
        Accessory::Pouch => {
            let x = if side { 32 + sh.hw / 2 } else { 32 + sh.hw - 3 };
            pen.rect(x, sh.hip + 1, x + 4, sh.hip + 6, p::DOOR);
            pen.rect(x, sh.hip + 1, x + 4, sh.hip + 2, p::TRUNK);
        }
    }
}

/// A band of cloth about the neck at row `y`, `hw` units to each side of the middle.
pub(super) fn scarf(pen: &mut Pen, y: i32, hw: i32) {
    pen.rect(32 - hw, y, 32 + hw + 1, y + 3, p::ACCENT);
}

#[cfg(test)]
mod tests {
    use super::super::layers::shifted;
    use super::super::{Mood, Person};
    use super::*;

    /// A standing person breathes in: the upper body (the skin, the face, the garment) rises a pixel
    /// and the legs stay where they are.
    #[test]
    fn a_breath_lifts_the_upper_body_one_pixel_and_not_the_legs() {
        for seed in 1..=32u64 {
            let who = Person::from_seed(seed);
            let (size, breathing) = (64, Person { breath: true, ..who });
            let out = layers(&who, Facing::Down, 0, seed, size);
            let rose = layers(&breathing, Facing::Down, 0, seed, size);
            assert_eq!(rose[0].1, shifted(&out[0].1, -1), "seed {seed}: the skin rises a pixel");
            let (clothing, risen) = (&out[4].1, &rose[4].1);
            let feet = foot_row(super::super::figure_size(size).1) - 2;
            assert_eq!(clothing.h, risen.h);
            for y in feet.max(0)..clothing.h {
                for x in 0..clothing.w {
                    assert_eq!(clothing.get(x, y), risen.get(x, y), "seed {seed}: the legs moved at ({x},{y})");
                }
            }
            assert_ne!(clothing.px, risen.px, "seed {seed}: the garment rises");
        }
    }

    /// The expression is a layer of its own, over the face and under the hair.
    #[test]
    fn the_expression_is_drawn_over_the_face_and_is_its_own_layer() {
        let who = Person { mood: Mood::Smile, ..Person::from_seed(3) };
        let parts = layers(&who, Facing::Down, 0, 3, 48);
        let order: Vec<Layer> = parts.iter().map(|(l, _)| *l).collect();
        assert_eq!(order.iter().position(|l| *l == Layer::Expression), Some(2), "over the face (index 1), under the hair");
    }
}
