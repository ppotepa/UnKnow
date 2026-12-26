//! The street through the watcher's own eyes, while they talk with somebody face to face (`Setting::meet`).
//!
//! The pieces of the street are drawn from above and serve no eye at a person's height. So what lies before the eyes, `AHEAD` metres
//! far, is built once more as one world and drawn from the eyes, on a thread of its own; the street from above
//! is shown until that picture is there. The people are drawn into it frame by frame, as into a room.

use super::piece::Key;
use super::{build, reach, Street, OURS};
use crate::frame::Frame;
use crate::{Eye, Pick};
use solid::{Show, View, World, V3};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// How far before the eyes the street is built and how far round them, in metres; and how much wider than the picture,
/// in degrees to each side.
const AHEAD: f64 = 30.0;
const NEAR: f64 = 6.0;
const WIDER: f64 = 15.0;
/// So far before the eyes somebody has colours of their own in the palette of the picture, in metres: farther away a
/// person is a few points.
const KNOWN: f64 = 12.0;

/// The ground a talk is seen on, turned so that the eyes look toward its far side, and what of it they see in a picture
/// of this size.
pub(crate) fn before(eye: &Eye, [w, h]: [usize; 2]) -> (reach::Ground, reach::Wedge) {
    let way = solid::math::ry(-(eye.at[0] - eye.from[0]).atan2(eye.at[2] - eye.from[2]));
    let [x, _, z] = solid::math::app(&way, eye.from);
    let half = ((eye.fov / 2.0).to_radians().tan() * w as f64 / h.max(1) as f64).atan() + WIDER.to_radians();
    let wide = half.min(1.4).tan();
    let side = (AHEAD * wide).max(NEAR);
    (reach::Ground { rect: [x - side, z - NEAR, x + side, z + AHEAD], way }, reach::Wedge { at: [x, z], wide, near: NEAR })
}

/// The colours of the people before the eyes, as a world of their materials alone: the palette of the picture is made
/// with them (`View::draw`), or their clothes and skin would take the colours of walls and ground. The watcher, who
/// stands where the eyes are, is not among them, nor is what the street itself moves.
pub(crate) fn seen_before(folk: &World, ground: &reach::Ground, seen: &reach::Wedge) -> World {
    folk.colours(|l| {
        let [x, _, z] = solid::math::app(&ground.way, [(l.lo[0] + l.hi[0]) / 2.0, 0.0, (l.lo[2] + l.hi[2]) / 2.0]);
        let (beside, ahead) = ((x - seen.at[0]).abs(), z - seen.at[1]);
        (0..OURS).contains(&l.thing) && ahead > 0.3 && ahead <= KNOWN && beside <= ahead * seen.wide
    })
}

/// The picture that is wanted: through which eyes, in which light, of which size.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Ask {
    eye: Eye,
    key: Key,
    size: [usize; 2],
    /// Whether it was known who is on the street: a picture made before that is made again with their colours.
    folk: bool,
}

/// The pictures of a talk on the street.
#[derive(Default)]
pub(super) struct Meeting {
    /// The eyes of the watcher, while they talk.
    pub eye: Option<Eye>,
    /// Who was on the street in the last picture, as the game gave them.
    pub folk: Option<Arc<World>>,
    made: Option<(Ask, View)>,
    making: Option<(Ask, Receiver<View>)>,
    /// What could not be made: it is not asked for again.
    failed: Option<Ask>,
    /// The last picture was drawn through the eyes.
    shown: bool,
}

/// A large view is let go on a thread of its own: to give its room back takes time.
fn let_go(view: Option<(Ask, View)>) {
    if let Some(view) = view {
        drop(std::thread::Builder::new().name("meeting-gone".into()).spawn(move || drop(view)));
    }
}

impl Meeting {
    /// The view to draw through the eyes that are wanted now; in an older light until the newer one is made.
    fn view(&mut self) -> Option<&mut View> {
        let eye = self.eye?;
        self.made.as_mut().filter(|m| m.0.eye == eye).map(|m| &mut m.1)
    }
    /// The picture that was drawn last, when it was drawn through the eyes.
    fn last(&self) -> Option<Frame<'_>> {
        self.made.as_ref().filter(|_| self.shown).map(|m| Frame::of(&m.1))
    }
    /// The talk is over: nothing is kept.
    pub fn end(&mut self) {
        let_go(self.made.take());
        (self.eye, self.folk, self.making, self.failed, self.shown) = (None, None, None, None, false);
    }
}

fn person(pick: &Pick, thing: i32, moving: bool) -> bool {
    matches!(pick, Pick::Person(id) if moving && u32::try_from(thing) == Ok(*id))
}

impl Street {
    /// Whether the next picture is drawn through the watcher's eyes.
    pub(super) fn meets(&self) -> bool {
        self.plan.present && self.meeting.eye.is_some_and(|eye| self.meeting.made.as_ref().is_some_and(|m| m.0.eye == eye))
    }
    /// The picture through the eyes that is wanted now.
    fn eyes_wanted(&self) -> Option<Ask> {
        let folk = self.meeting.folk.is_some();
        self.meeting.eye.filter(|_| self.plan.present).zip(self.plan.key).zip(self.measure).map(|((eye, key), m)| Ask { eye, key, size: [m.w, m.h], folk })
    }
    /// Whether the picture through the eyes that is wanted now is still to come: the picture of a talk is not whole
    /// without it, as in a room.
    pub(super) fn awaits(&self) -> bool {
        self.eyes_wanted().is_some_and(|want| self.meeting.failed != Some(want) && self.meeting.made.as_ref().is_none_or(|m| m.0 != want))
    }
    /// Takes over the picture that was made and has the one made that is wanted now; in a frame, far less than a
    /// millisecond.
    pub(super) fn tend(&mut self) {
        let (folk, want) = (self.meeting.folk.clone(), self.eyes_wanted());
        if let Some((ask, made)) = &self.meeting.making {
            match made.try_recv() {
                Ok(view) => {
                    let new = (*ask, view);
                    self.meeting.making = None;
                    // one that nobody wants any more is not shown
                    if want.is_some_and(|w| w.eye == new.0.eye && w.size == new.0.size) {
                        let_go(self.meeting.made.replace(new));
                    } else {
                        let_go(Some(new));
                    }
                }
                Err(TryRecvError::Disconnected) => (self.meeting.failed, self.meeting.making) = (Some(*ask), None),
                Err(TryRecvError::Empty) => {}
            }
        }
        let Some(want) = want else {
            if self.meeting.made.is_some() || self.meeting.shown {
                let_go(self.meeting.made.take());
                (self.meeting.shown, self.kept) = (false, None);
            }
            return;
        };
        if self.meeting.made.as_ref().is_some_and(|m| m.0.eye != want.eye || m.0.size != want.size) {
            let_go(self.meeting.made.take());
        }
        let have = self.meeting.made.as_ref().is_some_and(|m| m.0 == want);
        if have || self.meeting.making.is_some() || self.meeting.failed == Some(want) {
            return;
        }
        let (town, things, moved, styles) = (self.town.clone(), self.things.clone(), self.moved.clone(), self.styles.clone());
        let (detail, threads) = (self.detail, crate::shared(self.threads)[0]);
        let (send, made) = channel();
        let work = move || {
            let Ask { eye, key, size: [w, h], .. } = want;
            let (ground, seen) = before(&eye, [w, h]);
            let who = folk.map(|folk| Arc::new(seen_before(&folk, &ground, &seen)));
            let light = solid::Light::of(&key.light());
            let mut reach = reach::Reach::of(ground, true, &[light.dir], light.night > 0.02).before(seen);
            let ask = build::Ask { town: &town, things: &things, moved: &moved, season: key.season, detail, hour: key.hour(), ground: true, threads };
            let world = build::build(&ask, &mut build::Cache::default(), &mut reach).world;
            let mut view = View::new(w, h);
            view.threads(threads).styled(&styles, false).set_world(world, &key.light(), &Show::default());
            view.sight.close = crate::MET;
            view.look(&eye.camera()).draw(who);
            // nobody listens any more when the talk is over
            let _ = send.send(view);
        };
        match std::thread::Builder::new().name("meeting".into()).spawn(work) {
            Ok(_) => self.meeting.making = Some((want, made)),
            Err(_) => self.meeting.failed = Some(want),
        }
    }
    /// Draws the picture through the eyes with those who move; false when there is none, and the street from above is
    /// to be drawn.
    pub(super) fn draw_met(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) -> bool {
        let (present, width) = (self.plan.present, self.measure.map_or(0, |m| m.w));
        let Some(view) = self.meeting.view().filter(|_| present && width > 0) else {
            if std::mem::take(&mut self.meeting.shown) {
                // the picture from above is composed anew
                self.kept = None;
            }
            return false;
        };
        view.marks.who.clear();
        view.threads(threads).draw_live(folk, clock);
        view.compose_words(&mut self.frame, width);
        (self.meeting.shown, self.kept) = (true, None);
        true
    }
    /// The picture through the eyes, when it was the last one drawn: for the questions about it.
    pub(super) fn met(&self) -> Option<Frame<'_>> {
        self.meeting.last()
    }
}

/// What a point of the picture through the eyes shows: somebody, or nothing that can be chosen.
pub(super) fn pick(frame: &Frame, x: f64, y: f64) -> Option<Pick> {
    let hit = frame.at(x, y)?;
    (hit.moving && hit.thing < OURS).then(|| u32::try_from(hit.thing).ok().map(Pick::Person)).flatten()
}
/// The runs of points that show somebody of `picks`.
pub(super) fn runs(frame: &Frame, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
    frame.runs(|thing, _, moving| picks.iter().any(|pick| person(pick, thing, moving)))
}
/// The box round somebody in the picture.
pub(super) fn extent(frame: &Frame, pick: &Pick) -> Option<[V3; 2]> {
    frame.extent(|thing, _, moving| person(pick, thing, moving))
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid::math::app;

    #[test]
    fn the_palette_of_a_talk_knows_who_stands_before_the_eyes() {
        let body = |colour: &str| {
            let mut k = solid::Kit::new();
            let cloth = k.mat(colour, solid::Stuff::Cloth, None);
            k.block("body", cloth, [0.0, 0.9, 0.0], [0.4, 1.8, 0.3], Default::default());
            k.mesh
        };
        let take = |w: &mut World, colour: &str, at: [f64; 3], thing: i32| {
            w.take(&body(colour), &solid::Take { at, thing, ..solid::Take::default() });
        };
        for (dx, dz) in [(0.0, 1.0), (1.0, 0.0), (-0.6, -0.8)] {
            // the watcher looks along (dx, dz) from (10, 5)
            let to = |ahead: f64, beside: f64| [10.0 + dx * ahead - dz * beside, 0.0, 5.0 + dz * ahead + dx * beside];
            let eye = Eye { from: [10.0, 1.6, 5.0], at: [10.0 + dx, 1.5, 5.0 + dz], fov: 40.0, beside: 0.1 };
            let (ground, seen) = before(&eye, [1152, 885]);
            let mut folk = World::new();
            take(&mut folk, "#101010", to(0.0, 0.0), 1); // the watcher
            take(&mut folk, "#c02020", to(1.0, 0.1), 2); // the other
            take(&mut folk, "#20c020", to(8.0, -3.0), 3); // somebody farther off, in the picture
            take(&mut folk, "#2020c0", to(-2.0, 0.0), 4); // behind the watcher
            take(&mut folk, "#c0c020", to(20.0, 0.0), 5); // too far for colours of their own
            take(&mut folk, "#c020c0", to(4.0, 9.0), 6); // beside the picture
            take(&mut folk, "#20c0c0", to(2.0, 0.0), OURS); // a flame of the street
            let who = seen_before(&folk, &ground, &seen);
            let has = |c: [f64; 3]| who.mats.iter().any(|m| m.c == c);
            assert!(has([192.0, 32.0, 32.0]) && has([32.0, 192.0, 32.0]), "{dx} {dz}");
            let none = [[16.0; 3], [32.0, 32.0, 192.0], [192.0, 192.0, 32.0], [192.0, 32.0, 192.0], [32.0, 192.0, 192.0]];
            assert!(none.iter().all(|&c| !has(c)) && who.nt() == 0, "{dx} {dz}");
        }
    }

    #[test]
    fn the_ground_of_a_talk_lies_before_the_eyes_whichever_way_they_look() {
        for (dx, dz) in [(3.0, 4.0), (-4.0, 3.0), (0.0, -5.0), (5.0, 0.0)] {
            let eye = Eye { from: [10.0, 1.6, 5.0], at: [10.0 + dx, 1.5, 5.0 + dz], fov: 40.0, beside: 0.1 };
            let (ground, seen) = before(&eye, [1152, 885]);
            let (from, at) = (app(&ground.way, eye.from), app(&ground.way, eye.at));
            // the other stands five metres toward the far side, and not beside
            assert!((at[0] - from[0]).abs() < 1e-9 && (at[2] - from[2] - 5.0).abs() < 1e-9, "{dx} {dz}: {from:?} {at:?}");
            assert_eq!(seen.at, [from[0], from[2]]);
            let [x0, z0, x1, z1] = ground.rect;
            assert!((z0 - (from[2] - NEAR)).abs() < 1e-9 && (z1 - (from[2] + AHEAD)).abs() < 1e-9 && (x1 - x0 - 2.0 * AHEAD * seen.wide).abs() < 1e-9);
            // 40 degrees up and down are 50.6 across on such a picture; 15 more on each side
            assert!((seen.wide.atan().to_degrees() - 40.3).abs() < 0.1, "{}", seen.wide.atan().to_degrees());
        }
    }
}
