//! What the library draws on its materials (a face, a weave, strands of hair), as textures of the world.
//!
//! The library's drawings cannot go from one thread to another, and a texture of the world must. So a texture holds
//! what says the pose, and each thread that paints keeps the drawings of the poses it has seen, building them again
//! on a coarse mesh when it has none. The painter's helpers are new at every picture, so this must cost little.

use super::pose::Spec;
use procedural_characters::figure::scene::{Drawing, Hit, Scene};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// The drawings of the last poses a thread keeps.
const KEPT: usize = 700;

type Drawings = Rc<Vec<Option<Drawing>>>;

#[derive(Default)]
struct Store {
    of: HashMap<u64, (Drawings, u64)>,
    last: Option<(u64, Drawings)>,
    tick: u64,
}

impl Store {
    fn keep(&mut self, serial: u64, drawings: Drawings) {
        self.tick += 1;
        if self.of.len() >= KEPT {
            if let Some(&old) = self.of.iter().min_by_key(|(_, (_, used))| *used).map(|(serial, _)| serial) {
                self.of.remove(&old);
            }
        }
        self.of.insert(serial, (drawings, self.tick));
    }
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

fn drawings(scene: Scene) -> Drawings {
    Rc::new(scene.materials.into_iter().map(|m| m.drawing).collect())
}

/// Keeps the drawings of a pose that has just been built.
pub(super) fn keep(serial: u64, scene: Scene) {
    STORE.with(|store| store.borrow_mut().keep(serial, drawings(scene)));
}

/// The texture of material `m` of a pose.
pub(super) fn tex(serial: u64, spec: Arc<Spec>, m: usize) -> solid::Tex {
    solid::mesh::tex(move |u, v, hit: &mut solid::Hit| {
        let all = STORE.with(|store| {
            let mut store = store.borrow_mut();
            if let Some((_, all)) = store.last.as_ref().filter(|(s, _)| *s == serial) {
                return Rc::clone(all);
            }
            store.tick += 1;
            let tick = store.tick;
            let found = store.of.get_mut(&serial).map(|(all, used)| {
                *used = tick;
                Rc::clone(all)
            });
            let all = found.unwrap_or_else(|| {
                let all = drawings(spec.drawn());
                store.keep(serial, Rc::clone(&all));
                all
            });
            store.last = Some((serial, Rc::clone(&all)));
            all
        });
        if let Some(Some(draw)) = all.get(m) {
            let mut drawn = Hit { mat: hit.m, light: hit.l };
            draw(u, v, &mut drawn);
            (hit.m, hit.l) = (drawn.mat, drawn.light);
        }
    })
}
