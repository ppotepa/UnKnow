//! The figure lying on the ground: asleep or dead, seen from above and aside, in the layers of a standing figure.

use super::*;

/// The figure lying on the ground (asleep or dead): the head at the left, the body along the ground to the
/// right (a facing to the right is the mirror), seen from above and aside, in the same layers as a standing figure. A
/// sleeper's chest rises and falls over the frames; the dead lie still with the arms flung out.
pub(super) fn lying(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Vec<(Layer, Cell)> {
    if facing == Facing::Right {
        return lying(person, Facing::Down, step, seed, size).into_iter().map(|(l, c)| (l, c.mirrored())).collect();
    }
    let (w, h) = super::super::figure_size(size);
    let cv = Canvas { w, h, uw: GRID.0, uh: GRID.1 };
    let sh = shape(person, size);
    let back = facing == Facing::Up;
    let dead = person.action == super::super::Action::Death;
    // The eyes are shut and the face is still; nothing else of the mood shows.
    let who = Person { blink: true, mood: super::super::Mood::Neutral, ..*person };
    let r = sh.head_r;
    let ry = r * 11 / 10;
    let g = Head { cx: 6 + r, cy: FOOT - ry - 1, r, view: if back { View::Back } else { View::Front }, size: w };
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
