//! The portrait as a picture of the figure's own head: the person stands before a dark wall, the camera of the world
//! looks at the head, and the picture is brought down to the game's palette.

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
/// How far before the person the eye stands, in metres: far enough to see the head almost without perspective.
const EYE: f64 = 9.0;
/// What is behind the head.
const WALL: &str = "#3a4352";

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
        view.set_world(Arc::new(wall), &Moment { hour: 13.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
        Studio { size: [1, 1], view, crowd: Crowd::new() }
    }

    fn sized(&mut self, size: [usize; 2]) {
        if self.size != size {
            self.size = size;
            self.view.resize(size[0], size[1]).styled(&styles(), false);
        }
    }

    /// The picture of a head, RGBA with every point opaque.
    fn shoot(&mut self, who: &Known, shot: Shot) -> Vec<u8> {
        let shown = Shown {
            id: 0,
            who,
            stance: Stance::at(0, Action::Idle),
            at: [0.0; 3],
            turn: 0.0,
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
            Shot::Bust => (0.62, 0.08),
            Shot::Face => (0.34, 0.0),
        };
        let at = [head[0], head[1] - under, head[2]];
        let eye = [at[0], at[1], at[2] + EYE];
        let fov = 2.0 * (tall / 2.0 / EYE).atan().to_degrees();
        self.view.look(&Camera { at, eye: Some(eye), fov, ..Camera::default() });
        let mut work = self.view.start(usize::MAX, Some(Arc::clone(&folk.world)));
        while self.view.advance(&mut work).is_some() {}
        self.view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
        self.view.compose()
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
/// drawn several times as large and each of its pixels takes the colour most of its block have.
pub fn head_shot(who: &Person, seed: u64, shot: Shot, w: i32, h: i32) -> Vec<u8> {
    let (w, h) = (w.max(1) as usize, h.max(1) as usize);
    let fine = LINES.div_ceil(h).min(FINEST);
    let size = [w * fine, h * fine];
    let known = Known::new(who, seed);
    let rgba = STUDIO.with(|kept| {
        let mut kept = kept.borrow_mut();
        let studio = kept.get_or_insert_with(Studio::new);
        studio.sized(size);
        studio.shoot(&known, shot)
    });
    reduced(&retro::plain(&rgba), w, h, fine)
}

/// Every block of `fine` by `fine` pixels as its most frequent one, the first of them where two are as frequent.
fn reduced(px: &[u8], w: usize, h: usize, fine: usize) -> Vec<u8> {
    if fine == 1 {
        return px.to_vec();
    }
    let mut block = Vec::with_capacity(fine * fine);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            block.clear();
            for row in y * fine..(y + 1) * fine {
                block.extend_from_slice(&px[row * w * fine + x * fine..][..fine]);
            }
            let mut most = (0, block[0]);
            for &c in &block {
                let n = block.iter().filter(|&&d| d == c).count();
                if n > most.0 {
                    most = (n, c);
                }
            }
            out.push(most.1);
        }
    }
    out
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
}
