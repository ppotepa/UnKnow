//! What the comparison with the mock-up does not reach: parts, taking away what moved, and the order of the finish.
use super::*;
use crate::yard;
use std::sync::{Arc, Mutex};

fn a_view(inside: bool) -> View {
    let mut v = View::new(80, 50);
    v.styled(&Styles { stand_out: 0.5, ..Styles::default() }, false);
    v.set_world(Arc::new(yard::world()), &Moment { hour: 21.0, ..Moment::default() }, &Show { inside, ..Show::default() });
    v.look(&Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() });
    v
}
fn walker(x: f64) -> Arc<World> {
    let mut k = crate::Kit::new();
    yard::walker(&mut k);
    let mut w = World::new();
    w.take(&k.mesh, &crate::Take { at: [x, 0.0, 1.1], thing: 5, ..crate::Take::default() });
    Arc::new(w)
}

#[test]
fn a_picture_in_parts_is_the_same_picture() {
    let (mut whole, mut slow) = (a_view(true), a_view(true));
    whole.draw(None);
    let steps: Vec<f64> = slow.parts(7, None).collect();
    assert_eq!((steps[0], steps[steps.len() - 1]), (0.0, 1.0));
    assert!(steps.len() > 10 && steps.windows(2).all(|s| s[0] <= s[1]), "{steps:?}");
    assert_eq!(whole.compose(), slow.compose());
    assert!(whole.live.boxes.len() == 1 && whole.still.raw == slow.still.raw);
}

#[test]
fn what_moved_is_taken_away_again() {
    let mut v = a_view(true);
    let empty = v.draw(None).compose();
    let here = v.draw_live(Some(walker(-0.4)), 0.0).compose();
    assert_ne!(here, empty);
    let spot = v.live.bodies[0];
    let (x, y) = ((spot[0] + spot[2]) as f64 / 2.0, (spot[1] + spot[3]) as f64 / 2.0);
    assert!(v.at(x, y).is_some_and(|s| s.moving && s.thing == 5));
    v.draw_live(Some(walker(1.4)), 0.1);
    assert_eq!(v.draw_live(None, 0.2).compose(), empty);
    assert!(v.live.key == v.live.key0 && v.live.ids == v.live.ids0 && v.sight.lamps.iter().all(|l| l.live.is_empty()));
    assert_eq!(v.draw_live(Some(walker(-0.4)), 0.3).compose(), here);
}

/// Notes what it is asked for; its finish lets light spill, its palette makes every point one colour.
struct Notes(Arc<Mutex<Vec<String>>>);
struct Spilling(Vec<f32>);
impl PointFinish for Spilling {
    fn at(&self, _: &[f32], c: &mut V3, _: usize, _: usize) {
        *c = c.map(|v| v * 0.5);
    }
    fn glow(&self) -> Option<&[f32]> {
        Some(&self.0)
    }
}
struct One(u8);
impl PointPalette for One {
    fn map(&mut self, c: &mut V3, _: usize, _: usize, _: bool) {
        *c = [f64::from(self.0); 3];
    }
    fn copy(&self) -> Box<dyn PointPalette> {
        Box::new(One(self.0))
    }
}
impl Finishing for Notes {
    fn finish(&self, _: &Style, col: &[f32], cols: usize, rows: usize, glow: Option<Glow>, weight: f64) -> Option<Box<dyn PointFinish>> {
        assert_eq!(col.len(), cols * rows * 4);
        self.0.lock().unwrap().push(format!("finish {weight} {:?}", glow.map(|g| g.map[0])));
        Some(Box::new(Spilling(vec![100.0; cols * rows * 3])))
    }
    fn palette(&self, setting: &Val, seen: Option<&Pictures>) -> Option<Box<dyn PointPalette>> {
        self.0.lock().unwrap().push(format!("palette {} {}", setting.s("use"), seen.map_or(0, |s| s.pictures.len())));
        Some(Box::new(One(setting.n("count") as u8)))
    }
}

#[test]
fn the_finish_and_the_palettes_are_asked_for_in_order() {
    let notes = Arc::new(Mutex::new(Vec::new()));
    let mut v = a_view(false);
    v.finishing = Some(Box::new(Notes(Arc::clone(&notes))));
    let mut set = Styles { stand_out: 0.5, palettes: [r#"{"use":"scene","count":9}"#, r#"{"use":"town16","count":7}"#].map(|t| Val::parse(t).unwrap()), ..Styles::default() };
    v.styled(&set, false).draw(Some(walker(0.0)));
    assert_eq!(notes.lock().unwrap().drain(..).collect::<Vec<_>>(), ["finish 1 None", "finish 0.5 Some(22.5)", "palette scene 2", "palette town16 0"]);
    assert_eq!((v.still.base[0], v.live.base.contains(&7)), (9, true));
    // one palette for both is made from both, and who will walk there
    set.one_palette = true;
    v.styled(&set, false).develop(Some(&walker(0.0)));
    assert_eq!(notes.lock().unwrap().last().map(String::as_str), Some("palette scene 3"));
    assert!(v.live.base.contains(&9) && !v.live.base.contains(&7));
}
