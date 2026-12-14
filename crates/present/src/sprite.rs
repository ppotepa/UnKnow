//! People drawn as rows of rectangles on a grid of about 10 by 22 units.

use crate::canvas::Canvas;
use crate::palette as pal;

/// The way a person faces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facing {
    /// Towards the viewer.
    Down,
    /// Away from the viewer.
    Up,
    /// To the left of the screen.
    Left,
    /// To the right of the screen.
    Right,
}

/// What a face shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Smiling, at ease.
    Content,
    /// Calm and flat.
    Neutral,
    /// Brows drawn up, mouth open.
    Worried,
    /// Brows slanted down, eyes narrowed.
    Angry,
    /// Wide eyes, one brow raised, mouth skewed.
    Wary,
}

/// How to draw one person.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Figure {
    /// Skin tone, 0..4, an offset into `palette::SKIN`.
    pub skin: u8,
    /// Hair colour, 0..8, an offset into `palette::HAIR`.
    pub hair: u8,
    /// 0 short, 1 long, 2 bald on top, 3 covered (a cap or scarf in the cloth colour).
    pub hair_style: u8,
    /// Cloth colour, 0..8, an offset into `palette::CLOTH` and `CLOTH_DARK`.
    pub cloth: u8,
    /// 0 slight, 1 medium, 2 broad.
    pub build: u8,
    /// The way the person faces.
    pub facing: Facing,
    /// The expression.
    pub face: Face,
    /// Walk animation phase: 0 standing, otherwise 1 to 4 round a step (any other number wraps).
    pub stride: u32,
    /// Standing: 1 draws the body a pixel lower, the lower half of a breath.
    pub dip: u8,
    /// True while the eyes are shut.
    pub blink: bool,
}

/// A rectangle on the figure grid: x, y, width, height.
type R = (i32, i32, i32, i32);

const CONTENT: &[R] = &[(3, 5, 1, 1), (6, 5, 1, 1), (3, 6, 1, 1), (6, 6, 1, 1), (4, 7, 2, 1)];
const NEUTRAL: &[R] = &[(2, 4, 2, 1), (6, 4, 2, 1), (3, 5, 1, 1), (6, 5, 1, 1), (4, 7, 2, 1)];
const WORRIED: &[R] = &[
    (2, 4, 1, 1),
    (3, 3, 1, 1),
    (7, 4, 1, 1),
    (6, 3, 1, 1),
    (3, 5, 1, 1),
    (6, 5, 1, 1),
    (4, 6, 2, 2),
];
const ANGRY: &[R] = &[
    (2, 3, 1, 1),
    (3, 4, 1, 1),
    (7, 3, 1, 1),
    (6, 4, 1, 1),
    (2, 5, 2, 1),
    (6, 5, 2, 1),
    (3, 7, 4, 1),
];
const WARY: &[R] = &[(2, 3, 2, 1), (6, 4, 2, 1), (3, 5, 1, 2), (6, 5, 1, 2), (3, 7, 3, 1)];

fn features(face: Face) -> &'static [R] {
    match face {
        Face::Content => CONTENT,
        Face::Neutral => NEUTRAL,
        Face::Worried => WORRIED,
        Face::Angry => ANGRY,
        Face::Wary => WARY,
    }
}

/// Maps figure grid coordinates to the screen.
struct Grid {
    left: i32,
    top: i32,
    u: i32,
}

impl Grid {
    fn r(&self, c: &mut Canvas, gx: i32, gy: i32, gw: i32, gh: i32, color: u8) {
        c.fill(
            self.left.saturating_add(gx.saturating_mul(self.u)),
            self.top.saturating_add(gy.saturating_mul(self.u)),
            gw.saturating_mul(self.u),
            gh.saturating_mul(self.u),
            color,
        );
    }

    /// Draws `rect` as is, or mirrored across the middle of the figure.
    fn rm(&self, c: &mut Canvas, rect: R, mirror: bool, color: u8) {
        let (x, y, w, h) = rect;
        let x = if mirror { 9 - (x + w - 1) } else { x };
        self.r(c, x, y, w, h, color);
    }
}

/// Draws a person with the middle of their feet at (x, y). `unit` is the tile size divided by 16.
pub fn person(c: &mut Canvas, x: i32, y: i32, unit: i32, f: &Figure) {
    let g = Grid { left: x.saturating_sub(unit.saturating_mul(5)), top: y.saturating_sub(unit.saturating_mul(22)), u: unit };
    let skin = pal::SKIN + f.skin % 4;
    let cloth = pal::CLOTH + f.cloth % 8;
    let dark = pal::CLOTH_DARK + f.cloth % 8;
    let style = f.hair_style % 4;
    let hair = if style == 3 { cloth } else { pal::HAIR + f.hair % 8 };
    let build = (f.build % 3) as usize;
    let side = matches!(f.facing, Facing::Left | Facing::Right);
    let mirror = f.facing == Facing::Right;
    // The step: 0..4 round a cycle; a foot lifts on 0 and 2, the body sinks on 1 and 3.
    let p = (f.stride.wrapping_sub(1) % 4) as i32;
    let walking = f.stride != 0;
    let lift_l = i32::from(walking && p == 0);
    let lift_r = i32::from(walking && p == 2);
    let dip = if walking { p % 2 } else { i32::from(f.dip.min(1)) };
    let legs = Grid { left: g.left, top: g.top, u: unit };
    let g = Grid { top: g.top.saturating_add(dip), ..g };

    legs.r(c, 1, 21, 8, 2, pal::SHADE);
    if side {
        // Legs together while a foot lifts or when standing, apart at the long stride.
        let (a, b) = if walking && p % 2 == 1 { (1, 7) } else { (3, 5) };
        let (a, b) = if mirror { (9 - (a + 1), 9 - (b + 1)) } else { (a, b) };
        legs.r(c, a, 17, 2, 5 - lift_l, dark);
        legs.r(c, b, 17, 2, 5 - lift_r, dark);
        legs.r(c, a, 21 - lift_l, 2, 1, pal::INK);
        legs.r(c, b, 21 - lift_r, 2, 1, pal::INK);
        let (bx, bw) = if build == 2 { (1, 8) } else { (2, 6) };
        g.r(c, bx, 8, bw, 9, cloth);
        g.r(c, bx, 15, bw, 1, dark);
        g.r(c, 4, 8, 2, 1, skin);
        let swing = if walking { [0, 1, 0, -1][p as usize] } else { 0 };
        let swing = if mirror { -swing } else { swing };
        g.r(c, 4 + swing, 9, 2, 4, dark);
        g.r(c, 4 + swing, 13, 2, 2, skin);
    } else {
        let (bx, bw) = [(2, 6), (1, 8), (0, 10)][build];
        let (la, lw, ra) = if build == 2 { (1, 3, 6) } else { (2, 2, 6) };
        legs.r(c, la, 17, lw, 5 - lift_l, dark);
        legs.r(c, ra, 17, lw, 5 - lift_r, dark);
        legs.r(c, la, 21 - lift_l, lw, 1, pal::INK);
        legs.r(c, ra, 21 - lift_r, lw, 1, pal::INK);
        g.r(c, bx, 8, bw, 9, cloth);
        g.r(c, bx, 15, bw, 1, dark);
        g.r(c, 4, 8, 2, 1, skin);
        let swing_l = if walking { [1, 1, -1, -1][p as usize] } else { 0 };
        g.r(c, bx - 1, 9 + swing_l, 1, 4, dark);
        g.r(c, bx - 1, 13 + swing_l, 1, 2, skin);
        g.r(c, bx + bw, 9 - swing_l, 1, 4, dark);
        g.r(c, bx + bw, 13 - swing_l, 1, 2, skin);
    }

    match f.facing {
        Facing::Up => back_of_head(c, &g, style, skin, hair),
        Facing::Down => {
            if style == 2 {
                g.r(c, 2, 1, 6, 7, skin);
            } else {
                g.r(c, 2, 2, 6, 6, skin);
            }
            hair_top(c, &g, style, hair, dark);
            match style {
                0 | 2 => {
                    let h = if style == 0 { 2 } else { 3 };
                    g.r(c, 1, 3, 1, h, hair);
                    g.r(c, 8, 3, 1, h, hair);
                }
                1 => {
                    g.r(c, 1, 3, 1, 9, hair);
                    g.r(c, 8, 3, 1, 9, hair);
                }
                _ => {
                    g.r(c, 1, 3, 1, 3, hair);
                    g.r(c, 8, 3, 1, 3, hair);
                }
            }
            for &rect in features(f.face) {
                g.r(c, rect.0, rect.1, rect.2, rect.3, pal::INK);
            }
            if f.blink {
                // Shut eyes: skin over the eyes, a lid line in their place.
                for x in [3, 6] {
                    g.r(c, x, 5, 1, 2, skin);
                    g.r(c, x, 6, 1, 1, pal::INK);
                }
            }
        }
        Facing::Left | Facing::Right => {
            if style == 2 {
                g.r(c, 2, 1, 6, 7, skin);
            } else {
                g.r(c, 2, 2, 6, 6, skin);
            }
            hair_top(c, &g, style, hair, dark);
            let back: R = match style {
                1 => (5, 3, 3, 9),
                2 => (6, 3, 2, 3),
                _ => (5, 3, 3, 3),
            };
            g.rm(c, back, mirror, hair);
            for &(x, y, w, h) in features(f.face) {
                // Only the near half of the face shows from the side.
                if x <= 4 {
                    let w = w.min(5 - x);
                    g.rm(c, (x, y, w, h), mirror, pal::INK);
                }
            }
            if f.blink {
                g.rm(c, (3, 5, 1, 2), mirror, skin);
                g.rm(c, (3, 6, 1, 1), mirror, pal::INK);
            }
        }
    }
}

/// The part of the hair that sits on top of the head, whichever way it faces.
fn hair_top(c: &mut Canvas, g: &Grid, style: u8, hair: u8, dark: u8) {
    if style == 2 {
        return;
    }
    g.r(c, 2, 0, 6, 1, hair);
    g.r(c, 1, 1, 8, 2, hair);
    if style == 3 {
        g.r(c, 2, 2, 6, 1, dark);
    }
}

fn back_of_head(c: &mut Canvas, g: &Grid, style: u8, skin: u8, hair: u8) {
    match style {
        0 => {
            g.r(c, 2, 0, 6, 1, hair);
            g.r(c, 1, 1, 8, 7, hair);
        }
        1 => {
            g.r(c, 2, 0, 6, 1, hair);
            g.r(c, 1, 1, 8, 11, hair);
        }
        2 => {
            g.r(c, 2, 1, 6, 2, skin);
            g.r(c, 1, 3, 8, 5, hair);
        }
        _ => {
            g.r(c, 2, 0, 6, 1, hair);
            g.r(c, 1, 1, 8, 7, hair);
            g.r(c, 1, 6, 8, 1, pal::CLOTH_DARK + (hair - pal::CLOTH) % 8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;

    fn base() -> Figure {
        Figure {
            skin: 1,
            hair: 1,
            hair_style: 0,
            cloth: 3,
            build: 1,
            facing: Facing::Down,
            face: Face::Neutral,
            stride: 0,
            dip: 0,
            blink: false,
        }
    }

    fn render(f: &Figure, unit: i32) -> Vec<u8> {
        let mut fr = Frame::new(640, 480);
        person(&mut Canvas::new(&mut fr), 100, 100, unit, f);
        fr.pixels
    }

    const FACES: [Face; 5] = [Face::Content, Face::Neutral, Face::Worried, Face::Angry, Face::Wary];

    #[test]
    fn five_faces_differ_at_both_units() {
        for unit in [1, 2] {
            let imgs: Vec<Vec<u8>> =
                FACES.iter().map(|&face| render(&Figure { face, ..base() }, unit)).collect();
            for i in 0..5 {
                for j in i + 1..5 {
                    assert!(imgs[i] != imgs[j], "faces {i} and {j} equal at unit {unit}");
                }
            }
        }
    }

    #[test]
    fn hair_styles_and_builds_differ() {
        for unit in [1, 2] {
            let imgs: Vec<Vec<u8>> =
                (0..4).map(|hair_style| render(&Figure { hair_style, ..base() }, unit)).collect();
            for i in 0..4 {
                for j in i + 1..4 {
                    assert!(imgs[i] != imgs[j]);
                }
            }
            let imgs: Vec<Vec<u8>> = (0..3).map(|build| render(&Figure { build, ..base() }, unit)).collect();
            for i in 0..3 {
                for j in i + 1..3 {
                    assert!(imgs[i] != imgs[j]);
                }
            }
        }
    }

    #[test]
    fn facings_and_strides_differ_and_values_wrap() {
        let facings = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];
        for i in 0..4 {
            for j in i + 1..4 {
                let a = render(&Figure { facing: facings[i], ..base() }, 2);
                let b = render(&Figure { facing: facings[j], ..base() }, 2);
                assert!(a != b);
            }
        }
        assert!(render(&base(), 2) != render(&Figure { stride: 1, ..base() }, 2));
        assert!(render(&Figure { stride: 1, ..base() }, 2) != render(&Figure { stride: 2, ..base() }, 2));
        let wrapped = Figure { skin: 5, hair: 9, hair_style: 6, cloth: 11, build: 4, ..base() };
        let plain = Figure { skin: 1, hair: 1, hair_style: 2, cloth: 3, build: 1, ..base() };
        assert!(render(&wrapped, 2) == render(&plain, 2));
    }

    #[test]
    fn every_step_frame_differs_in_every_facing() {
        for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
            let imgs: Vec<Vec<u8>> = (0..5).map(|stride| render(&Figure { facing, stride, ..base() }, 2)).collect();
            for i in 0..5 {
                for j in i + 1..5 {
                    assert!(imgs[i] != imgs[j], "{facing:?}: frames {i} and {j} equal");
                }
            }
            assert!(render(&Figure { facing, stride: 5, ..base() }, 2) == imgs[1], "the cycle wraps");
        }
    }

    /// The first and last rows that hold anything but the empty frame.
    fn extent(f: &Figure, unit: i32) -> (usize, usize) {
        let empty = Frame::new(640, 480).pixels;
        let img = render(f, unit);
        let rows: Vec<usize> = (0..img.len() / 640).filter(|&r| img[r * 640..(r + 1) * 640] != empty[r * 640..(r + 1) * 640]).collect();
        (rows[0], rows[rows.len() - 1])
    }

    #[test]
    fn the_breath_moves_the_figure_by_at_most_a_pixel_and_the_feet_stay() {
        for unit in [1, 2] {
            for facing in [Facing::Down, Facing::Left] {
                let (t0, b0) = extent(&Figure { facing, ..base() }, unit);
                let (t1, b1) = extent(&Figure { facing, dip: 1, ..base() }, unit);
                assert!(t1 >= t0 && t1 - t0 <= 1, "head moved {}", t1 - t0);
                assert_eq!(b0, b1);
                assert!(render(&Figure { facing, ..base() }, unit) != render(&Figure { facing, dip: 1, ..base() }, unit));
            }
        }
    }

    #[test]
    fn a_blink_changes_the_eyes_only() {
        for facing in [Facing::Down, Facing::Right] {
            assert!(render(&Figure { facing, ..base() }, 2) != render(&Figure { facing, blink: true, ..base() }, 2));
            assert_eq!(extent(&Figure { facing, ..base() }, 2), extent(&Figure { facing, blink: true, ..base() }, 2));
        }
    }

    /// Writes a sheet of steps, breaths and blinks to `target-A/shots/steps.ppm` to look at.
    #[test]
    #[ignore]
    fn write_the_strip_of_steps() {
        let mut fr = Frame::new(640, 480);
        crate::palette::apply(&crate::palette::PALETTES[0], &mut fr);
        let mut c = Canvas::new(&mut fr);
        c.clear(crate::palette::GRASS);
        for (row, facing) in [Facing::Down, Facing::Up, Facing::Left, Facing::Right].into_iter().enumerate() {
            for k in 0..8 {
                let f = Figure { facing, stride: if k < 5 { k as u32 } else { 0 }, dip: (k == 6) as u8, blink: k == 7, face: Face::Content, ..base() };
                person(&mut c, 40 + k * 64, 90 + row as i32 * 100, 4, &f);
            }
        }
        let mut out = b"P6\n640 480\n255\n".to_vec();
        for &p in fr.pixels.iter() {
            let rgb = fr.palette[p as usize];
            out.extend([rgb.r, rgb.g, rgb.b]);
        }
        std::fs::write("../../target-A/shots/steps.ppm", out).unwrap();
    }

    #[test]
    fn nothing_panics_anywhere() {
        let mut fr = Frame::new(640, 480);
        let mut c = Canvas::new(&mut fr);
        for &face in &FACES {
            for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
                for (x, y) in [(-50, -50), (0, 0), (639, 479), (10_000, 10_000), (i32::MAX, i32::MIN)] {
                    for unit in [0, 1, 2, 3, i32::MAX] {
                        person(&mut c, x, y, unit, &Figure { face, facing, stride: 3, ..base() });
                    }
                }
            }
        }
    }
}
