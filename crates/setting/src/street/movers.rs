//! Those who move in the street: the people the game gives, with the flames and the doors that have been moved.

use super::glass::Glass;
use super::stand::What;
use super::view::Ids;
use super::{OURS, SWING};
use crate::Part;
use solid::{Take, World};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What is said of those who move, and what the last picture showed of them.
#[derive(Default)]
pub struct Movers {
    /// The doors that stand open: how far, and whether they burn.
    pub parts: BTreeMap<Part, (f64, bool)>,
    /// Who shall not be lost from sight, the watcher first.
    pub marked: Vec<u32>,
    /// What the things of the street that moved in the last picture are.
    ours: Vec<What>,
}
impl Movers {
    /// The people with what moves in the street among the pieces of `view`.
    pub fn gather(&mut self, glass: &Glass, view: Ids, folk: Option<Arc<World>>, clock: f64) -> Arc<World> {
        let mut world = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        self.ours.clear();
        let mut number = |what: What| {
            // what stands on two pieces is told by both
            let new = !self.ours.contains(&what);
            new.then(|| {
                self.ours.push(what);
                OURS + self.ours.len() as i32 - 1
            })
        };
        for f in glass.among(view).flat_map(|p| &p.flames) {
            let Some(thing) = number(f.item.what) else { continue };
            // each burns in its own time
            let step = ((clock * scenery::scene::FLICKER).floor() + (f.item.at[0] * 3.0 + f.item.at[2] * 7.0).floor()).rem_euclid(scenery::scene::FLICKER);
            if let Some(k) = f.steps.get(step as usize) {
                world.take(k, &Take { at: f.item.at, turn: f.item.turn, scale: f.item.scale, thing, useful: true, quiet: true, ..Take::default() });
            }
        }
        for leaf in glass.among(view).flat_map(|p| &p.leaves) {
            let Some(thing) = number(leaf.what) else { continue };
            let open = self.parts.get(&leaf.part).map_or(0.0, |p| (p.0 * SWING).round() / SWING);
            for (k, set) in leaf.solids(open, thing) {
                world.take(&k, &Take { useful: true, ..set });
            }
        }
        Arc::new(world)
    }
    /// The thing of the street that a number among those who move means.
    pub fn our(&self, thing: i32) -> Option<What> {
        self.ours.get(usize::try_from(thing - OURS).ok()?).copied()
    }
}
