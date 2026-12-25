//! What is worked out once for a frame and asked several times in it: where everything over heads stands, and the boxes
//! of the people. A view only, in no hash; an entry is used only while all it was made from is as it was.

use super::*;
use std::collections::HashMap;
use std::rc::Rc;

/// What the game keeps of this between two questions.
#[derive(Default)]
pub(crate) struct Cache {
    layout: Option<(Key, Rc<Layout>)>,
    boxes: Option<(Stamp, HashMap<PersonId, (Stood, Option<R>)>)>,
}

/// What every place on the frame depends on: the frame, the screen and where the watcher stands.
#[derive(PartialEq)]
struct Stamp {
    anim: u64,
    age: u64,
    world: R,
    fine: i32,
    zoom: i32,
    eye: setting::Spot,
    stage: usize,
}

impl Stamp {
    fn of(g: &Game) -> Stamp {
        let v = g.screen.world;
        let stage = g.stage.as_deref().map_or(0, |s| std::ptr::from_ref(s) as usize);
        Stamp { anim: g.anim, age: g.age, world: (v.x, v.y, v.w, v.h), fine: g.screen.fine, zoom: g.zoom, eye: g.spot(), stage }
    }
}

/// Where somebody stood when their box was found: their spot and the top of their head.
pub(crate) type Stood = (setting::Spot, Option<[u64; 3]>);

/// What the layout reads that can change between two questions of one frame.
#[derive(PartialEq)]
struct Key {
    stamp: Stamp,
    canvas: (i32, i32),
    organic: bool,
    covered: [Option<R>; 2],
    speech: Vec<(SpeechBubble, Option<setting::Spot>)>,
    talks: Vec<(Band, PersonId, u64, u64, u32, setting::Spot)>,
    dotted: Vec<(PersonId, Option<setting::Spot>)>,
}

impl Key {
    fn of(c: &Canvas, g: &Game) -> Key {
        let spot = |who: PersonId| (who == g.player || who.index() < g.sim.bodies().len()).then(|| if who == g.player { g.spot() } else { g.spot_of(who) });
        let organic = g.life.speech_mode() == SpeechMode::Organic;
        Key {
            stamp: Stamp::of(g),
            canvas: c.size(),
            organic,
            covered: [covered::open(g), crate::minimap::covers(g)],
            speech: g.hearing.speech.bubbles.iter().map(|b| (b.clone(), spot(b.who))).collect(),
            talks: g.visible_talks().map(|(band, t)| (band, t.speaker, t.born, t.until, t.mark, g.spot_of(t.speaker))).collect(),
            dotted: if organic { dotted(g).into_iter().map(|who| (who, spot(who))).collect() } else { Vec::new() },
        }
    }
}

impl Cache {
    /// A new picture: nothing found for the last one holds.
    pub(crate) fn clear(&mut self) {
        *self = Cache::default();
    }
}

/// The box of a person on the frame: found by `find` once, and handed out while they and the picture stay as they are.
pub(crate) fn person_box(g: &Game, who: PersonId, stood: Stood, find: impl FnOnce() -> Option<R>) -> Option<R> {
    let stamp = Stamp::of(g);
    if let Some((of, boxes)) = &g.bubble_cache.borrow().boxes {
        if let Some((_, found)) = boxes.get(&who).filter(|e| *of == stamp && e.0 == stood) {
            return *found;
        }
    }
    let found = find();
    let mut cache = g.bubble_cache.borrow_mut();
    let kept = match &mut cache.boxes {
        Some((of, boxes)) if *of == stamp => boxes,
        other => &mut other.insert((stamp, HashMap::new())).1,
    };
    kept.insert(who, (stood, found));
    found
}

/// The layout made anew, and kept for who asks next.
pub(super) fn made(c: &Canvas, g: &Game) -> Rc<Layout> {
    let key = Key::of(c, g);
    let made = Rc::new(layout(c, g));
    g.bubble_cache.borrow_mut().layout = Some((key, made.clone()));
    made
}

/// The layout as it was made last, if all it reads is as it was then; else made anew.
pub(super) fn kept(c: &Canvas, g: &Game) -> Rc<Layout> {
    let key = Key::of(c, g);
    let held = g.bubble_cache.borrow().layout.as_ref().filter(|(of, _)| *of == key).map(|(_, l)| l.clone());
    held.unwrap_or_else(|| made(c, g))
}
