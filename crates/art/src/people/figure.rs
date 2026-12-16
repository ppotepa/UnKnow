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
    let rx = if person.action.lying() { 27 } else { sh.hw + 7 };
    Pen::new(&mut cell, GRID.0, GRID.1).ellipse(32, FOOT, rx, 3, super::SHADOW_MARK);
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
    if person.action.lying() {
        return lying(person, facing, step, seed, size);
    }
    let (w, h) = super::figure_size(size);
    let cv = Canvas { w, h, uw: GRID.0, uh: GRID.1 };
    let sh = shape(person, size);
    let view = view_of(facing);
    let side = view == View::Side;
    let t = tier(size);
    // The upper body sways a pixel down on a stride or a blow and rises a pixel when the person breathes in.
    let bob = pose::bob(person, step) - person.breath as i32;
    let stoop = if person.age == Age::Old { 2 } else { 0 };
    let g = Head { cx: 32 + if side { stoop } else { 0 }, cy: sh.head_cy + stoop + pose::nod(person, step), r: sh.head_r, view };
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
        head::expression(&mut cv.pen(&mut expression), person, &g, rp, pose::mouth_open(person, step));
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
    let grip = Grip { x: hand.0, y: hand.1, k: 100, tier: t };
    if person.carrying {
        // Both hands are full: the load is drawn in front of the chest, and nothing else is held.
        if view != View::Back {
            let at = if side { (32 + sh.hw * 85 / 100 + 3, (arms[1].hand.1 - 3).max(sh.head_cy + sh.head_r * 11 / 10 + 6)) } else { (32, (arms[1].hand.1 - 3).max(sh.head_cy + sh.head_r * 11 / 10 + 6)) };
            equip::pile(&mut cv.pen(&mut held), at.0, at.1, t);
        }
    } else {
        equip::draw(&mut cv.pen(&mut held), person.held, grip);
        if person.held == super::Held::Nothing {
            equip::tool(&mut cv.pen(&mut held), person.action, grip);
        }
    }

    if person.action == super::Action::Stunned {
        stars(&mut cv.pen(&mut held), sh.head_cy - sh.head_r * 11 / 10 - 3, step);
    }

    let mut parts = vec![
        (Layer::Skin, shifted(&skin, bob)),
        (Layer::Face, shifted(&face, bob)),
        (Layer::Expression, shifted(&expression, bob)),
        (Layer::Hair, shifted(&hair, bob)),
        (Layer::Clothing, clothing),
        (Layer::Armour, shifted(&armour, bob)),
        (Layer::Headwear, shifted(&headwear, bob)),
        (Layer::Accessory, shifted(&accessory, bob)),
        (Layer::Held, shifted(&held, bob)),
    ];
    // Nothing above the face passes over an eye, in any pose: a tool, a hand, a hood's shade or a load
    // leaves the pixels of the eyes out (the brows and the mouth are the expression's own).
    let eyes = eye_cells(person, &sh, view, step, w, h);
    let face = parts[1].1.clone();
    for (layer, cell) in parts.iter_mut().filter(|(l, _)| !matches!(l, Layer::Skin | Layer::Face)) {
        for &(x, y) in &eyes {
            // A brow may stand beside an eye but not over it; the rest are cut across the whole eye.
            if *layer != Layer::Expression || face.get(x, y) != crate::cell::CLEAR {
                cell.set(x, y, crate::cell::CLEAR);
            }
        }
    }
    parts
}

/// The pixels of the eyes of a figure in this frame: the rows of the eyes and the columns about each eye,
/// as `head::face` draws them with the head moved by the nod and the upper body by the sway. A face seen
/// from behind has none.
pub(super) fn eye_cells(person: &Person, sh: &Shape, view: View, step: u8, w: i32, h: i32) -> Vec<(i32, i32)> {
    if view == View::Back || person.action.lying() {
        return Vec::new();
    }
    let side = view == View::Side;
    let rp = sh.head_r * w / GRID.0;
    let stoop = if person.age == Age::Old { 2 } else { 0 };
    let cxp = (32 + if side { stoop } else { 0 }) * w / GRID.0;
    let cyp = (sh.head_cy + stoop + pose::nod(person, step)) * h / GRID.1;
    let eye_y = cyp + if person.age == Age::Child { rp / 4 + 1 } else { rp / 8 } + pose::bob(person, step) - person.breath as i32;
    let gap = (rp * 2 / 5).max(1);
    let half = if rp < 10 { 0 } else { (3 + (rp - 10) / 5) / 2 };
    let eyes = if side { vec![cxp + rp / 2] } else { vec![cxp - gap, cxp + gap] };
    let mut out = Vec::new();
    for y in eye_y - 1..=eye_y + 2 {
        for e in &eyes {
            for x in e - half - 1..=e + half + 1 {
                out.push((x, y));
            }
        }
    }
    out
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
    let (near, far) = match pose::gait(person, step) {
        1 => (1, -1),
        3 => (-1, 1),
        _ => (0, 0),
    };
    // A run strides wider and lifts the foot higher than a walk.
    let (reach, hop) = if person.action == super::Action::Run { (10, 5) } else { (7, 3) };
    let lw = (sh.hw * 6 / 11).max(4);
    if view == View::Side {
        leg(pen, 32 + far * reach, sh, lw, 0, trouser(person), p::DOOR);
        leg(pen, 32 + near * reach, sh, lw, 0, trouser(person), p::TRUNK);
    } else {
        for (s, lift) in [(-1, if near > 0 { hop } else { 0 }), (1, if near < 0 { hop } else { 0 })] {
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
    let swing = match (pose::gait(person, step), person.action) {
        (1, super::Action::Run) => 7,
        (3, super::Action::Run) => -7,
        (1, _) => 4,
        (3, _) => -4,
        _ => 0,
    };
    let aw = (sh.hw * 4 / 9).max(4);
    let reach = pose::reach(person, step, view == View::Side);
    // A raised hand stays below the chin: the hands never cover the face.
    let floor = sh.head_cy + sh.head_r * 11 / 10 + 3;
    if view == View::Side {
        let hy = sh.hip - 4;
        let side_hw = sh.hw * 85 / 100;
        let top = sh.shoulder + 3;
        let (fo, no) = (reach[0], reach[1]);
        let (fy, ny) = ((hy + fo.1).max(floor), (hy + no.1).max(floor));
        let far = Arm { top, x: 32, hand: (32 - 2 * swing + fo.0, fy), aw, sleeve_end: fy - 2, shade: true };
        let near = Arm { top, x: 32, hand: (32 + side_hw + 3 + swing / 2 + no.0, ny), aw, sleeve_end: ny - 2, shade: false };
        return vec![far, near];
    }
    let top = sh.shoulder + 2;
    let limb = |x: i32, drop: i32, (dx, dy): (i32, i32)| {
        let wrist = (sh.hip - 2 + drop / 2 + dy).max(floor);
        let sleeve_end = if matches!(person.clothing, Clothing::Robe | Clothing::Coat) { wrist } else { top + (wrist - top) * 6 / 10 };
        Arm { top, x: x + dx, hand: (x + dx, wrist), aw, sleeve_end, shade: x > 32 }
    };
    vec![limb(32 - sh.hw - 2, swing, reach[0]), limb(32 + sh.hw + 2, -swing, reach[1])]
}

/// How a pose moves the body, from the person's action and the frame (`step`, 0 to 3), in the
/// figure's units. Every function is pure: the same action and frame give the same pose.
mod pose {
    use super::super::{Action, Person};

    /// The step of the walk or the run; every other action stands on both feet.
    pub fn gait(person: &Person, step: u8) -> u8 {
        if person.action.strides() {
            step % 4
        } else {
            0
        }
    }

    /// How far the upper body drops, in pixels: a stride's sway, or the weight of a blow.
    pub fn bob(person: &Person, step: u8) -> i32 {
        let f = (step % 4) as usize;
        match person.action {
            Action::Walk | Action::Run => (step % 2) as i32,
            Action::Hammer | Action::Chop => [0, 0, 1, 0][f],
            Action::Dig => [0, 1, 1, 0][f],
            Action::Attack => [0, 0, 1, 1][f],
            Action::Hit => [1, 1, 0, 0][f],
            Action::Stunned | Action::Defend => [0, 1, 0, 1][f],
            _ => 0,
        }
    }

    /// How far the head drops, in units: a listener nods, a speaker's head moves with the words.
    pub fn nod(person: &Person, step: u8) -> i32 {
        let f = (step % 4) as usize;
        match person.action {
            Action::Listen => [0, 2, 0, 2][f],
            Action::Talk => [0, 0, 1, 0][f],
            Action::Hit => [-2, -2, -1, 0][f],
            Action::Stunned => [3, 4, 3, 4][f],
            _ => 0,
        }
    }

    /// The mouth is open in this frame: a speaker's, on every second frame.
    pub fn mouth_open(person: &Person, step: u8) -> bool {
        (person.action == Action::Talk && step % 2 == 1) || (person.action == Action::Hit && step < 2)
    }

    /// Where each hand goes from where an arm hangs, (dx, dy) in units: the far or left hand first,
    /// then the near or right hand, which holds the item. From the side a positive dx is forward.
    pub fn reach(person: &Person, step: u8, side: bool) -> [(i32, i32); 2] {
        let f = (step % 4) as usize;
        let inward = |d: i32| if side { d } else { d.abs() };
        if person.carrying {
            // Both hands up at the chest, in front of the pile.
            return if side { [(8, -14), (8, -14)] } else { [(7, -14), (-7, -14)] };
        }
        match person.action {
            Action::Talk => {
                let up = [0, -12, -5, -12][f];
                let fwd = [0, 3, 1, 3][f];
                [(0, 0), (if side { fwd } else { 0 }, up)]
            }
            Action::Hammer => {
                let up = [-26, -13, 6, -13][f];
                let fwd = [-1, 0, 6, 0][f];
                [(0, up / 2), (if side { fwd } else { 0 }, up)]
            }
            Action::Chop => {
                let up = [-28, -14, 6, -4][f];
                let fwd = [-2, 1, 7, 3][f];
                [(0, up / 2), (if side { fwd } else { 0 }, up)]
            }
            Action::Dig => {
                let low = [-6, 0, 8, 0][f];
                [(4, low), (if side { 5 } else { -4 }, low)]
            }
            Action::Tend => {
                let slide = [0, 3, 0, -3][f];
                [(inward(6) + slide, -12), (if side { 6 - slide } else { -6 - slide }, -12)]
            }
            Action::Run => [(0, -6), (0, -6)],
            Action::Attack => {
                // Drawn back, thrust out, held out, brought home; the free hand guards.
                let up = [-20, -10, -6, -2][f];
                let fwd = [-3, 2, 10, 4][f];
                [(inward(5), -10), (if side { fwd } else { 0 }, up)]
            }
            Action::Defend => {
                let lift = [0, -3, 0, -3][f];
                if side { [(8, -12 + lift), (9, -15 + lift)] } else { [(7, -14 + lift), (-7, -14 + lift)] }
            }
            Action::Hit => {
                let up = [-10, -8, -4, 0][f];
                if side { [(-3, up), (-4, up)] } else { [(-5, up), (5, up)] }
            }
            Action::Stunned => {
                let sway = [-2, 0, 2, 0][f];
                if side { [(sway, 2), (-sway, 2)] } else { [(sway - 1, 2), (sway + 1, 2)] }
            }
            _ => [(0, 0), (0, 0)],
        }
    }
}

/// Dazed stars going round above the head, at row `y`: two bright dots on opposite sides, a quarter turn per frame.
fn stars(pen: &mut Pen, y: i32, step: u8) {
    let f = (step % 4) as usize;
    let xs = [-9, -3, 9, 3];
    let ys = [0, -2, 0, -2];
    let (a, b) = (f, (f + 2) % 4);
    for k in [a, b] {
        pen.rect(32 + xs[k] - 1, y + ys[k] - 1, 32 + xs[k] + 2, y + ys[k] + 2, p::ACCENT);
    }
}

/// The figure lying on the ground (asleep or dead): the head at the left, the body along the ground to the
/// right (a facing to the right is the mirror), seen from above and aside, in the same layers as a standing figure. A
/// sleeper's chest rises and falls over the frames; the dead lie still with the arms flung out.
fn lying(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Vec<(Layer, Cell)> {
    if facing == Facing::Right {
        return lying(person, Facing::Down, step, seed, size).into_iter().map(|(l, c)| (l, c.mirrored())).collect();
    }
    let (w, h) = super::figure_size(size);
    let cv = Canvas { w, h, uw: GRID.0, uh: GRID.1 };
    let sh = shape(person, size);
    let back = facing == Facing::Up;
    let dead = person.action == super::Action::Death;
    // The eyes are shut and the face is still; nothing else of the mood shows.
    let who = Person { blink: true, mood: super::Mood::Neutral, ..*person };
    let r = sh.head_r;
    let ry = r * 11 / 10;
    let g = Head { cx: 6 + r, cy: FOOT - ry - 1, r, view: if back { View::Back } else { View::Front } };
    let rp = g.r * w / GRID.0;
    let breath = (!dead && step % 4 >= 2) as i32;
    let th = ((sh.hw * 4 / 3).max(11)) + breath;
    let body_x0 = g.cx + r - 2;
    let leg_x0 = 44;
    let lt = (th * 2 / 3).max(7);
    let mut d = Dice::new(seed, 41);

    let mut skin = cv.cell();
    {
        let mut pen = cv.pen(&mut skin);
        pen.rect(g.cx + r - 4, FOOT - 7, g.cx + r + 1, FOOT - 1, person.skin_shade());
        head::skin(&mut pen, &who, &g);
    }
    let mut face = cv.cell();
    let mut expression = cv.cell();
    if !back {
        head::face(&mut cv.pen(&mut face), &who, &g, rp, &mut d);
        head::expression(&mut cv.pen(&mut expression), &who, &g, rp, false);
        if who.beard {
            head::beard(&mut cv.pen(&mut face), &who, &g);
        }
    }
    let mut hair = cv.cell();
    if who.head != HeadWear::Hood {
        let mut behind_cell = cv.cell();
        head::hair_behind(&mut cv.pen(&mut behind_cell), &who, &g);
        behind(&mut hair, &behind_cell, &skin);
        head::hair_front(&mut cv.pen(&mut hair), &who, &g, rp, &mut d);
    }
    let mut clothing = cv.cell();
    {
        let mut pen = cv.pen(&mut clothing);
        let long = matches!(person.clothing, Clothing::Dress | Clothing::Robe);
        // The legs, with the boots at the far end, then the garment over the trunk.
        if long {
            pen.rect(leg_x0, FOOT - th + 2, 56, FOOT - 1, person.cloth_color());
        } else {
            pen.rect(leg_x0, FOOT - lt - 1, 58, FOOT - 1, trouser(person));
        }
        pen.rect(57, FOOT - lt, 62, FOOT - 1, p::DOOR);
        pen.rect(57, FOOT - 3, 63, FOOT - 1, p::INK);
        pen.rect(body_x0, FOOT - th, leg_x0 + 3, FOOT - 1, person.cloth_color());
        pen.rect(body_x0, FOOT - th, leg_x0 + 3, FOOT - th + 1, person.cloth_shade());
        pen.rect(leg_x0 - 1, FOOT - th + 1, leg_x0 + 2, FOOT - 1, person.cloth_shade());
    }
    let mut armour = cv.cell();
    match person.body {
        BodyWear::Nothing => {}
        BodyWear::Jerkin => cv.pen(&mut armour).rect(body_x0 + 2, FOOT - th, leg_x0 - 2, FOOT - 1, p::DOOR),
        BodyWear::Mail => cv.pen(&mut armour).rect(body_x0 + 2, FOOT - th, leg_x0 - 2, FOOT - 1, p::ROCK),
    }
    let mut headwear = cv.cell();
    if who.head == HeadWear::Hood {
        let mut back_cell = cv.cell();
        head::hood(&mut cv.pen(&mut back_cell), &who, &g, true);
        behind(&mut headwear, &back_cell, &skin);
    }
    {
        let mut pen = cv.pen(&mut headwear);
        match who.head {
            HeadWear::Bare => {}
            HeadWear::Hat => head::hat(&mut pen, &who, &g, rp),
            HeadWear::Helmet => head::helmet(&mut pen, &g, rp),
            HeadWear::Hood => head::hood(&mut pen, &who, &g, false),
        }
    }
    let mut accessory = cv.cell();
    if person.accessory == Accessory::Scarf {
        cv.pen(&mut accessory).rect(g.cx + r - 1, FOOT - th, g.cx + r + 3, FOOT - 1, p::ACCENT);
    }
    // The hands are the last thing drawn: folded on the chest, or flung out beside the head of the dead.
    let mut held = cv.cell();
    {
        let mut pen = cv.pen(&mut held);
        let col = person.skin_color();
        if dead {
            pen.ellipse(g.cx + r + 5, FOOT - th - 3, 3, 3, col);
            pen.ellipse(g.cx + r + 15, FOOT - 3, 3, 2, col);
            pen.rect(body_x0 + 6, FOOT - th + 3, body_x0 + 9, FOOT - th + 6, p::ACCENT);
        } else {
            pen.ellipse(body_x0 + 8, FOOT - th + 1, 4, 3, col);
            pen.ellipse(body_x0 + 14, FOOT - th + 2, 4, 3, col);
        }
    }
    let mut parts = vec![
        (Layer::Skin, skin),
        (Layer::Face, face),
        (Layer::Expression, expression),
        (Layer::Hair, hair),
        (Layer::Clothing, clothing),
        (Layer::Armour, armour),
        (Layer::Headwear, headwear),
        (Layer::Accessory, accessory),
        (Layer::Held, held),
    ];
    // Nothing hangs below the ground (long hair would).
    let ground = foot_row(h);
    for (_, cell) in parts.iter_mut() {
        for y in ground + 1..h {
            for x in 0..w {
                cell.set(x, y, crate::cell::CLEAR);
            }
        }
    }
    parts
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
    use super::super::{Action, Mood, Person};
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

    const MOODS: [Mood; 5] = [Mood::Neutral, Mood::Smile, Mood::Frown, Mood::Surprise, Mood::Wary];

    /// The person of a seed doing an action, in every frame what the action needs (an axe to chop).
    fn doing(seed: u64, action: Action, carrying: bool) -> Person {
        Person { action, carrying, mood: Mood::Neutral, held: if action == Action::Chop { super::super::Held::Axe } else { Person::from_seed(seed).held }, ..Person::from_seed(seed) }
    }

    /// Every action has its frames, and they differ from the idle figure in every facing; the frames of an
    /// action that moves are not all the same.
    #[test]
    fn every_action_differs_from_idle_in_every_facing_and_moves() {
        for size in [16, 32] {
            for seed in 1..=8u64 {
                for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
                    let idle = draw(&doing(seed, Action::Idle, false), facing, 0, seed, size);
                    for action in super::super::ACTIONS.into_iter().filter(|a| *a != Action::Idle) {
                        let frames: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, action, false), facing, f, seed, size)).collect();
                        assert!(frames.iter().any(|c| c.px != idle.px), "{action:?} {facing:?} seed {seed} size {size}: no frame differs from idle");
                        let mut distinct = frames.clone();
                        distinct.dedup();
                        assert!(action == Action::Death || frames.iter().any(|c| c.px != frames[0].px), "{action:?} {facing:?} seed {seed} size {size}: the frames do not move");
                    }
                    let load = draw(&doing(seed, Action::Walk, true), facing, 0, seed, size);
                    let bare = draw(&doing(seed, Action::Walk, false), facing, 0, seed, size);
                    assert!(facing == Facing::Up || load.px != bare.px || size < 0, "carrying shows in the figure");
                }
            }
        }
    }

    /// A frame is a function of the description, the facing, the frame number, the seed and the size: the
    /// same arguments draw the same cell.
    #[test]
    fn frames_are_deterministic_for_a_seed_and_a_frame() {
        for seed in [3u64, 11, 29] {
            for action in super::super::ACTIONS {
                for f in 0..4u8 {
                    let who = doing(seed, action, f == 2);
                    assert_eq!(draw(&who, Facing::Right, f, seed, 32), draw(&who, Facing::Right, f, seed, 32));
                    assert_eq!(draw(&who, Facing::Left, f, seed, 16), draw(&who, Facing::Right, f, seed, 16).mirrored());
                }
            }
        }
    }

    /// No layer above the face covers the eyes in any frame of any action, at the world's sizes, in every
    /// view that shows a face. The eye pixels are the face layer's own in the eye rows beside each eye's
    /// column (as `head::face` draws them, the head moved by the nod and the upper body by the sway).
    #[test]
    fn no_layer_covers_the_eyes_in_any_frame() {
        let mut checked = 0;
        for size in [16, 32, 48] {
            for seed in 1..=48u64 {
                for action in super::super::ACTIONS {
                    for carrying in [false, true] {
                        for facing in [Facing::Down, Facing::Right] {
                            for f in 0..4u8 {
                                let mood = MOODS[(seed as usize + f as usize) % 5];
                                let who = Person { blink: f == 3 && seed % 2 == 0, mood, breath: action == Action::Idle && f >= 2, ..doing(seed, action, carrying) };
                                let parts = layers(&who, facing, f, seed, size);
                                let face = &parts.iter().find(|(l, _)| *l == Layer::Face).unwrap().1;
                                let out = layers::compose(&parts, face.w, face.h);
                                let sh = shape(&who, size);
                                for (x, y) in eye_cells(&who, &sh, view_of(facing), f, face.w, face.h) {
                                    let v = face.get(x, y);
                                    if v != crate::cell::CLEAR {
                                        checked += 1;
                                        assert_eq!(out.get(x, y), v, "{action:?} carrying {carrying} {facing:?} frame {f} seed {seed} size {size}: a layer covers the eye at ({x},{y})");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(checked > 10_000, "the eyes were checked: {checked}");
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

#[cfg(test)]
mod combat_tests {
    use super::super::{Action, Mood, Person};
    use super::*;

    fn doing(seed: u64, action: Action) -> Person {
        Person { action, mood: Mood::Neutral, ..Person::from_seed(seed) }
    }

    /// The box of the drawn pixels of a cell: (left, top, right, bottom).
    fn extent(c: &Cell) -> (i32, i32, i32, i32) {
        let (mut x0, mut y0, mut x1, mut y1) = (c.w, c.h, -1, -1);
        for y in 0..c.h {
            for x in 0..c.w {
                if c.get(x, y) != crate::cell::CLEAR {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        (x0, y0, x1, y1)
    }

    /// A sleeper and a dead body lie: wider than they are tall, low in the cell, on the ground where the feet
    /// stand; the head is on the left, and a facing to the right is the mirror.
    #[test]
    fn the_sleeping_and_the_dead_lie_on_the_ground() {
        for size in [16, 32, 48] {
            for seed in 1..=12u64 {
                for action in [Action::Sleep, Action::Death] {
                    for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
                        let c = draw(&doing(seed, action), facing, 0, seed, size);
                        let (x0, y0, x1, y1) = extent(&c);
                        assert!((x1 - x0 + 1) * 3 >= (y1 - y0 + 1) * 4, "{action:?} {facing:?} seed {seed} size {size}: {x0},{y0},{x1},{y1}");
                        assert!(y0 >= c.h / 2 - 1, "{action:?}: lying low, from row {y0} of {}", c.h);
                        assert!(y1 <= foot_row(c.h) + 1, "{action:?} size {size}: on the ground, bottom {y1} feet {}", foot_row(c.h));
                    }
                    let left = draw(&doing(seed, action), Facing::Left, 1, seed, size);
                    assert_eq!(left, draw(&doing(seed, action), Facing::Right, 1, seed, size).mirrored());
                }
            }
        }
    }

    /// A sleeper breathes (the frames differ); the dead lie still (every frame the same) and differ from a sleeper.
    #[test]
    fn sleepers_breathe_and_the_dead_do_not() {
        for seed in 1..=8u64 {
            let sleep: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, Action::Sleep), Facing::Down, f, seed, 32)).collect();
            let dead: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, Action::Death), Facing::Down, f, seed, 32)).collect();
            assert_ne!(sleep[0].px, sleep[2].px, "seed {seed}: the chest moves");
            assert!(dead.iter().all(|c| c.px == dead[0].px), "seed {seed}: the dead are still");
            assert_ne!(sleep[0].px, dead[0].px, "seed {seed}: sleep and death differ");
        }
    }

    /// The fighting poses differ from standing and from each other in every facing, and each moves over its frames.
    #[test]
    fn attack_defend_hit_and_stunned_are_four_different_poses() {
        let fight = [Action::Attack, Action::Defend, Action::Hit, Action::Stunned];
        for seed in 1..=8u64 {
            for facing in [Facing::Down, Facing::Right, Facing::Up] {
                let idle = draw(&doing(seed, Action::Idle), facing, 0, seed, 32);
                for (i, a) in fight.into_iter().enumerate() {
                    let frames: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, a), facing, f, seed, 32)).collect();
                    assert!(frames.iter().all(|c| c.px != idle.px), "{a:?} {facing:?} seed {seed}: some frame is idle");
                    assert!(frames.iter().any(|c| c.px != frames[0].px), "{a:?} {facing:?} seed {seed}: it does not move");
                    for b in fight.into_iter().skip(i + 1) {
                        assert_ne!(frames[0].px, draw(&doing(seed, b), facing, 0, seed, 32).px, "{a:?} and {b:?} look alike");
                    }
                }
            }
        }
    }
}
