//! The portrait as a picture of the figure's own head: the person stands still before a wall, the camera of the world
//! looks at the head under a soft light, the picture is brought down to the game's palette, and the person is set on
//! a plain card with an outline round them.

use crate::folk::{Crowd, Known, Shown};
use crate::{retro, Shot, Stance};
use art::people::{Action, Person};
use solid::looks::start;
use solid::{Camera, Kit, Moment, Show, Styles, Take, View, ViewKind, World};
use std::cell::RefCell;
use std::sync::Arc;

/// The lines of the look the figure is drawn in: a picture is drawn with at least about so many, so that the features
/// of a face are not lost between its points.
const LINES: usize = 240;
/// The largest number of points drawn, across and down, for one of the picture.
const FINEST: usize = 4;
/// How far before the person the eye stands, in metres.
const EYE: f64 = 2.5;
/// How far the person is turned from the eye, in degrees.
const TURN: f64 = 10.0;
/// What stands behind the head in the world, for the light to fall on.
const WALL: &str = "#3a4352";
/// What the card shows behind the person.
const CARD: [u8; 3] = [98, 108, 128];
/// The outline between the person and the card.
const INK: [u8; 3] = [24, 20, 28];

/// What one thread keeps between two heads: the view, with its wall and its light, and the poses built. Another size of
/// picture only sizes the view anew.
struct Studio {
    size: [usize; 2],
    view: View,
    crowd: Crowd,
}

impl Studio {
    fn new() -> Studio {
        let mut kit = Kit::new();
        let slate = kit.mat(WALL, solid::Stuff::Plaster, None);
        kit.block("wall", slate, [0.0, 0.0, -0.6], [4.0, 3.0, 0.1], Default::default());
        let mut wall = World::new();
        wall.take(&kit.mesh, &Take::default());
        let mut view = View::new(1, 1);
        view.styled(&styles(), false);
        // neither another size nor another look takes this away
        view.sight.close = solid::Close { wrap: 0.45, fore: Some(solid::Fore { strength: 0.3, keep: 0.85, side: 0.5, up: 0.5 }), ..Default::default() };
        view.set_world(Arc::new(wall), &Moment { hour: 13.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
        Studio { size: [1, 1], view, crowd: Crowd::new() }
    }

    fn sized(&mut self, size: [usize; 2]) {
        if self.size != size {
            self.size = size;
            self.view.resize(size[0], size[1]).styled(&styles(), false);
        }
    }

    /// The picture of a head, `fine` times as fine as what is asked for: RGBA with every point opaque. With it, for
    /// every point of what is asked for, row by row, whether the person is seen in its middle.
    fn shoot(&mut self, who: &Known, shot: Shot, fine: usize) -> (Vec<u8>, Vec<bool>) {
        let shown = Shown {
            id: 0,
            who,
            stance: Stance::at(0, Action::Idle),
            at: [0.0; 3],
            turn: TURN,
            passed: 0.0,
            clock: 0.0,
            hauls: false,
            with: None,
            on: None,
        };
        let folk = self.crowd.folk(&[shown], usize::MAX);
        let head = folk.anchors[0].head;
        // how much is seen from top to bottom, and how far under the middle of the head its middle lies, in metres
        let (tall, under) = match shot {
            Shot::Bust => (0.36, 0.01),
            Shot::Face => (0.34, 0.0),
        };
        let at = [head[0], head[1] - under, head[2]];
        let eye = [at[0], at[1], at[2] + EYE];
        let fov = 2.0 * (tall / 2.0 / EYE).atan().to_degrees();
        self.view.look(&Camera { at, eye: Some(eye), fov, ..Camera::default() });
        let mut work = self.view.start(usize::MAX, Some(Arc::clone(&folk.world)));
        while self.view.advance(&mut work).is_some() {}
        self.view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
        let [w, h] = self.size.map(|n| n / fine);
        let middle = |n: usize| (n * fine) as f64 + fine as f64 / 2.0;
        let seen = |i: usize| self.view.at(middle(i % w), middle(i / w)).is_some_and(|spot| spot.moving);
        let person = (0..w * h).map(seen).collect();
        (self.view.compose(), person)
    }
}

/// The styles of a room, with the wall painted as the person is: the finely drawn background of a room costs several
/// times as much and there is nothing but a wall to draw.
fn styles() -> Styles {
    let mut styles = Styles::of(&mut start(), ViewKind::Room);
    styles.still = styles.live.clone();
    styles
}

thread_local! {
    static STUDIO: RefCell<Option<Studio>> = const { RefCell::new(None) };
}

/// The head of a person's figure as palette indexes, `w` by `h`, row by row; every pixel is drawn. A small picture is
/// drawn several times as large and each of its pixels takes the mean light of its block.
pub fn head_shot(who: &Person, seed: u64, shot: Shot, w: i32, h: i32) -> Vec<u8> {
    portrait(who, seed, shot, w.max(1) as usize, h.max(1) as usize).0
}

/// The picture of `head_shot`, and for each of its points whether it shows the person.
fn portrait(who: &Person, seed: u64, shot: Shot, w: usize, h: usize) -> (Vec<u8>, Vec<bool>) {
    let fine = LINES.div_ceil(h).min(FINEST);
    let size = [w * fine, h * fine];
    let known = Known::still(who, seed);
    let (rgba, person) = STUDIO.with(|kept| {
        let mut kept = kept.borrow_mut();
        let studio = kept.get_or_insert_with(Studio::new);
        studio.sized(size);
        studio.shoot(&known, shot, fine)
    });
    let mut px = retro::plain(&averaged(&rgba, w, h, fine));
    carded(&mut px, &person, w);
    (px, person)
}

/// Every block of `fine` by `fine` points of an opaque picture as the mean of its light: RGBA, `w` by `h`, opaque.
fn averaged(rgba: &[u8], w: usize, h: usize, fine: usize) -> Vec<u8> {
    let light: [f64; 256] = std::array::from_fn(|n| (n as f64 / 255.0).powf(2.2));
    let count = (fine * fine) as f64;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0; 3];
            for row in y * fine..(y + 1) * fine {
                for point in rgba[(row * w + x) * fine * 4..][..fine * 4].chunks_exact(4) {
                    for (sum, &c) in sum.iter_mut().zip(point) {
                        *sum += light[usize::from(c)];
                    }
                }
            }
            out.extend(sum.map(|s| ((s / count).powf(1.0 / 2.2) * 255.0).round() as u8));
            out.push(255);
        }
    }
    out
}

/// Puts the card behind the person and the outline round them: a point that is not the person is the card, or ink where
/// the person is above, below, left or right of it.
fn carded(px: &mut [u8], person: &[bool], w: usize) {
    let [card, ink] = [CARD, INK].map(|[r, g, b]| retro::plain(&[r, g, b, 255])[0]);
    for (i, point) in px.iter_mut().enumerate() {
        if !person[i] {
            *point = if touches(person, w, i) { ink } else { card };
        }
    }
}

/// Whether the person is beside the point `i` of a picture `w` points across: above, below, left or right of it.
fn touches(person: &[bool], w: usize, i: usize) -> bool {
    let (x, at) = (i % w, |i: usize| person.get(i) == Some(&true));
    i >= w && at(i - w) || at(i + w) || x > 0 && at(i - 1) || x + 1 < w && at(i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_shot_has_the_size_asked_for_and_no_clear_pixel() {
        for (shot, w, h) in [(Shot::Bust, 42, 60), (Shot::Face, 24, 24)] {
            let px = head_shot(&Person::from_seed(3), 3, shot, w, h);
            assert_eq!(px.len(), (w * h) as usize);
            assert!(px.iter().all(|&c| c != art::CLEAR));
        }
    }

    #[test]
    fn two_people_give_two_head_shots() {
        let of = |seed| head_shot(&Person::from_seed(seed), seed, Shot::Bust, 42, 60);
        assert_ne!(of(3), of(4));
    }

    #[test]
    fn the_same_person_gives_the_same_head_shot_twice() {
        let of = |seed| head_shot(&Person::from_seed(seed), seed, Shot::Bust, 42, 60);
        let first = of(3);
        // somebody else between them, and another size
        of(4);
        head_shot(&Person::from_seed(4), 4, Shot::Face, 24, 24);
        assert!(first == of(3), "the picture of a head does not stay");
    }

    #[test]
    fn the_head_fills_the_card() {
        let mut open_above = 0;
        for seed in [2, 3, 4, 5, 8, 9] {
            let (_, person) = portrait(&Person::from_seed(seed), seed, Shot::Bust, 42, 60);
            let share = person.iter().filter(|&&p| p).count() as f64 / person.len() as f64;
            println!("seed {seed}: {:.1} %, top row open: {}", share * 100.0, person[..42].iter().filter(|&&p| !p).count());
            assert!((0.45..=0.90).contains(&share), "seed {seed}: the person covers {share} of the card");
            open_above += usize::from(person[..42].iter().any(|&p| !p));
        }
        assert!(open_above >= 4, "only {open_above} of six have the card over their head");
    }

    #[test]
    fn a_card_has_an_outline_between_person_and_card() {
        let [card, ink] = [CARD, INK].map(|[r, g, b]| retro::plain(&[r, g, b, 255])[0]);
        assert_ne!(card, ink);
        for seed in [2, 3, 4] {
            let (px, person) = portrait(&Person::from_seed(seed), seed, Shot::Bust, 42, 60);
            let mut inked = 0;
            for (i, &point) in px.iter().enumerate() {
                if person[i] {
                    continue;
                }
                let (x, y) = (i % 42, i / 42);
                let beside = (0..px.len()).any(|j| person[j] && (j % 42).abs_diff(x) + (j / 42).abs_diff(y) == 1);
                assert_eq!(point, if beside { ink } else { card }, "seed {seed} at {x} {y}");
                inked += usize::from(beside);
            }
            assert!(inked > 0, "seed {seed}: no outline");
        }
    }
}
