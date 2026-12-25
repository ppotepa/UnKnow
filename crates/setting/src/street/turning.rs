//! The view on its way to another side. The street goes on being shown as it was drawn last, until each piece of the
//! screen is there from the new side; then all change at once. While the watcher turns it the picture is drawn in larger
//! points, which takes a small part of the time, and once more in its own when they stop.

use super::glass::Glass;
use super::maker::Job;
use super::piece::Piece;
use super::view::{each, wider, Id, Ids, Measure};
use super::{land, Street};
use solid::{Style, Styles};
use std::collections::HashMap;
use std::sync::Arc;

/// So many times larger is a point of the picture while the view turns.
const LARGER: i64 = 2;
/// The watcher may walk so many points of the screen before the next picture is there.
const WALKS: i64 = 32;

/// How the street is seen: its measure, and the styles it is drawn in.
#[derive(Clone)]
pub struct Seen {
    pub measure: Measure,
    pub styles: Arc<Styles>,
}
/// The two ways to see the street, both to the north: in full, and while the view turns.
pub struct Ways {
    pub full: Seen,
    pub quick: Seen,
}
impl Ways {
    pub fn of(tile_m: f64, styles: &Arc<Styles>, w: usize, h: usize) -> Ways {
        let of = |styles: Arc<Styles>| Seen { measure: Measure::of(tile_m, &styles.still, w, h), styles };
        let full = of(styles.clone());
        let mut quick = Styles::clone(styles);
        // as many lines as make points of just that size
        let lines = h as f64 / (full.measure.point * LARGER) as f64;
        let plain = |s: &mut Style| (s.lines, s.samples) = (lines, 1.0);
        plain(&mut quick.still);
        plain(&mut quick.live);
        let mut quick = of(Arc::new(quick));
        // one map serves both: when the view stops, and when it turns again, none is made
        quick.measure.sun = full.measure.sun;
        Ways { full, quick }
    }
}
/// The way the watcher wants to look: degrees from the north, and whether they are still turning.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facing {
    pub turn: f64,
    pub going: bool,
}
/// The picture that is on its way.
pub struct Next {
    pub seen: Seen,
    pub pieces: HashMap<Id, Arc<Piece>>,
}

impl Street {
    /// How the street shall be seen now.
    fn wanted(&self) -> Option<Seen> {
        let ways = self.ways.as_ref()?;
        let Seen { measure, styles } = if self.facing.going { &ways.quick } else { &ways.full };
        Some(Seen { measure: measure.turned(self.facing.turn), styles: styles.clone() })
    }
    /// The watcher turns the view, or stops.
    pub fn face(&mut self, facing: Facing) {
        self.facing = facing;
        // nothing is shown that could be kept meanwhile
        if !self.plan.present || self.glass.as_ref().is_none_or(|g| g.laid.is_empty()) {
            self.begin();
        }
    }
    /// Sees the street as it is wanted now, with nothing drawn yet.
    pub(super) fn begin(&mut self) {
        let wanted = self.wanted();
        self.next = None;
        if wanted.as_ref().map(|s| s.measure) == self.measure {
            return;
        }
        // what was drawn for the measure before is not taken
        self.changes.anew();
        self.show(wanted, HashMap::new());
    }
    /// Sees the street this way from now on, with these pieces.
    fn show(&mut self, seen: Option<Seen>, pieces: HashMap<Id, Arc<Piece>>) {
        let shine = self.glass.take().and_then(|old| old.shine);
        // the last picture answers nothing more
        (self.kept, self.movers.made, self.drawn) = (None, None, None);
        self.measure = seen.as_ref().map(|s| s.measure);
        self.plan.anew(pieces);
        let Some(Seen { measure, styles }) = seen else { return };
        let mut glass = Glass::new(&measure, &styles);
        // the light lies on the world, whatever side it is seen from
        if let Some(shine) = shine {
            glass.light(shine);
        }
        (self.glass, self.worn) = (Some(Box::new(glass)), styles);
        self.plan.now = measure.centre(self.eye[0], self.eye[1]);
        self.plan.surround(&measure);
    }
    /// The pieces of the picture on its way that the screen will show.
    fn coming(&self, m: &Measure) -> Ids {
        m.pieces(wider(m.seen(m.centre(self.eye[0], self.eye[1])), WALKS / m.point))
    }
    /// What the picture on its way still needs, from the middle outward; `None` when none is on its way.
    pub(super) fn turning(&mut self) -> Option<(Seen, Vec<Job>)> {
        if self.next.is_none() {
            let wanted = self.wanted().filter(|s| Some(s.measure) != self.measure && self.plan.present)?;
            self.next = Some(Next { seen: wanted, pieces: HashMap::new() });
        }
        let next = self.next.as_ref()?;
        let ids = self.coming(&next.seen.measure);
        let far = |id: &Id| [0, 1].map(|n| i64::from(2 * id[n] - ids[n] - ids[n + 2]).pow(2)).iter().sum::<i64>();
        let mut open: Vec<Id> = each(ids).filter(|id| !next.pieces.contains_key(id)).collect();
        open.sort_by_key(far);
        Some((next.seen.clone(), open.into_iter().map(Job::Piece).collect()))
    }
    /// How much of the picture that is on its way is there, 0 to 1; `None` when the street is seen as it shall be.
    pub(super) fn on_its_way(&self) -> Option<f64> {
        let Some(next) = &self.next else {
            return (self.wanted().map(|s| s.measure) != self.measure).then_some(0.0);
        };
        let ids = self.coming(&next.seen.measure);
        Some(each(ids).filter(|id| next.pieces.contains_key(id)).count() as f64 / each(ids).count() as f64)
    }
    /// Shows the picture that was on its way, when the screen is full of it.
    pub(super) fn arrive(&mut self) {
        let whole = |next: &Next| each(self.coming(&next.seen.measure)).all(|id| next.pieces.contains_key(&id));
        if !self.next.as_ref().is_some_and(whole) {
            return;
        }
        let Some(Next { seen, pieces }) = self.next.take() else { return };
        // which pieces a change touched was said for the view before: those older than the last one are drawn again
        self.changes.turned();
        self.show(Some(seen), pieces);
    }
    /// How wide the ground is that the screen shows at any turn, from its middle, in metres.
    pub(super) fn round_of(m: &Measure) -> f64 {
        let half = [m.w as f64 / m.across, m.h as f64 / m.down].map(|v| v / 2.0);
        // whole pieces are drawn, and the watcher walks meanwhile
        let piece = (m.side * m.point + WALKS) as f64 / m.down;
        half[0].hypot(half[1]) + piece * std::f64::consts::SQRT_2 + 2.0
    }
    /// The size of the screen.
    pub(super) fn sized(&mut self, w: usize, h: usize) {
        self.ways = (w * h > 0).then(|| Ways::of(land::tile_m(&self.town), &self.styles, w, h));
    }
}

#[cfg(test)]
mod tests {
    use crate::{Floor, Moment, Season, Setting, Spot};
    use solid::{Styling, Val, Weather};
    use std::time::{Duration, Instant};
    use world::{Params, PlaceKind};

    const STYLE: &str = include_str!("../../../app-game/src/world-style.json");

    fn noon() -> Moment {
        Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 }
    }
    /// A town and the door of a home in it.
    fn there() -> (Setting, Spot) {
        let world = genesis::generate(&Params { seed: 1, size: 48, ..Params::default() });
        let mut setting = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
        setting.size(480, 320, 4);
        let p = world.places.iter().find(|p| p.kind == PlaceKind::Home).expect("a home").entry;
        (setting, Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 })
    }
    fn look(setting: &mut Setting, at: Spot) -> Vec<u8> {
        assert!(setting.wait_until_ready(at, &noon(), 60_000) >= 1.0, "the picture is not whole after a minute");
        setting.draw(None, 1.0).to_vec()
    }

    #[test]
    fn a_turned_street_answers_for_what_it_shows_and_turns_back_to_what_it_was() {
        let (mut s, at) = there();
        let north = look(&mut s, at);
        let beside = |x: i32, y: i32| Spot { x: at.x + x * 256, y: at.y + y * 256, ..at };
        for (turn, up) in [(90.0, [-1, 0]), (180.0, [0, 1]), (270.0, [1, 0]), (45.0, [-1, -1])] {
            s.face(turn, false);
            let turned = look(&mut s, at);
            assert!(turned != north, "at {turn}");
            let here = s.see(at, 0).expect("the watcher is in view");
            assert!((here[0] - 240.0).abs() <= 1.0 && (here[1] - 160.0).abs() <= 1.0, "at {turn}: the watcher at {here:?}");
            // what lies that way on the map is straight up the picture
            let q = s.see(beside(up[0], up[1]), 0).expect("in view");
            assert!((q[0] - here[0]).abs() < 0.01 && q[1] < here[1] - 30.0, "at {turn}: {q:?}");
            for (x, y) in [(2, 0), (0, 2), (-2, 1)] {
                let q = s.see(beside(x, y), 0).expect("in view");
                let (spot, _) = s.floor_at(q[0], q[1]).expect("ground");
                assert!((spot.x - beside(x, y).x).abs() <= 2 && (spot.y - beside(x, y).y).abs() <= 2, "at {turn}: {spot:?}");
            }
        }
        s.face(0.0, false);
        assert!(look(&mut s, at) == north, "the view to the north is another");
    }
    #[test]
    fn the_street_is_shown_from_the_side_before_until_it_is_whole_from_the_next() {
        let (mut s, at) = there();
        let whole = look(&mut s, at).chunks(4).filter(|p| p[..3] != [0; 3]).count();
        let (mut turn, mut shown, mut changes) = (0.0, 0.0, 0);
        let until = Instant::now() + Duration::from_secs(60);
        while changes < 3 {
            assert!(Instant::now() < until, "it has turned {changes} times in a minute");
            turn += 2.0;
            s.face(turn, true);
            s.watch(at, &noon());
            s.work(0.0);
            let now = s.street.measure.expect("a measure").turn;
            changes += usize::from(now != shown);
            shown = now;
            let seen = s.draw(None, 1.0).chunks(4).filter(|p| p[..3] != [0; 3]).count();
            assert!(seen * 100 >= whole * 98, "at {turn}: {seen} of {whole} points show something");
            std::thread::sleep(Duration::from_millis(8));
        }
        // the picture that follows is the one a street that is turned at once shows; both begin in the north, for the
        // colours of a light are taken from the first picture in it
        s.face(turn, false);
        let after = look(&mut s, at);
        let (mut other, _) = there();
        look(&mut other, at);
        other.face(turn, false);
        assert!(look(&mut other, at) == after, "another picture after the turning");
    }
}
