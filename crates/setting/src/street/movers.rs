//! Those who move in the street: the people the game gives, with the flames and the doors that have been moved.

use super::build::{Flame, Leaf};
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
    /// The last world of those who move, kept while what it was made of stays.
    pub made: Option<Made>,
    /// Counts the worlds that were made.
    pub count: u64,
}
/// A world of those who move and what it was made of.
pub struct Made {
    /// The people as the game gave them; held, so that no other world comes to their address.
    folk: Option<Arc<World>>,
    /// The pieces that lay there (`Glass::laying`) and those that were looked at.
    laying: u64,
    view: Ids,
    /// The step of each flame and the angle of each door's leaf.
    states: Vec<usize>,
    world: Arc<World>,
}
impl Movers {
    /// The people of the last picture from above, as the game gave them.
    pub fn folk(&self) -> Option<Arc<World>> {
        self.made.as_ref().and_then(|m| m.folk.clone())
    }
    /// The people with what moves in the street among the pieces of `view`: the world of the last call when the people,
    /// the pieces, the flames' steps and the doors' angles are the same.
    pub fn gather(&mut self, glass: &Glass, view: Ids, folk: Option<Arc<World>>, clock: f64) -> Arc<World> {
        // each flame burns in its own time
        let step = |f: &Flame| ((clock * scenery::scene::FLICKER).floor() + (f.item.at[0] * 3.0 + f.item.at[2] * 7.0).floor()).rem_euclid(scenery::scene::FLICKER) as usize;
        let angle = |parts: &BTreeMap<Part, (f64, bool)>, leaf: &Leaf| parts.get(&leaf.part).map_or(0.0, |p| (p.0 * SWING).round());
        let flames = glass.among(view).flat_map(|p| &p.flames).map(|f| step(f));
        let states: Vec<usize> = flames.chain(glass.among(view).flat_map(|p| &p.leaves).map(|l| angle(&self.parts, l) as usize)).collect();
        let same = |a: &Option<Arc<World>>| match (a, &folk) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if let Some(made) = self.made.as_ref().filter(|k| k.laying == glass.laying && k.view == view && k.states == states && same(&k.folk)) {
            return made.world.clone();
        }
        self.ours.clear();
        // with no flame and no door the people's own world serves
        let world = match &folk {
            Some(folk) if states.is_empty() => folk.clone(),
            _ => {
                let mut world = folk.as_deref().map_or_else(World::new, World::clone);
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
                    if let Some(k) = f.steps.get(step(f)) {
                        world.take(k, &Take { at: f.item.at, turn: f.item.turn, scale: f.item.scale, thing, useful: true, quiet: true, ..Take::default() });
                    }
                }
                for leaf in glass.among(view).flat_map(|p| &p.leaves) {
                    let Some(thing) = number(leaf.what) else { continue };
                    for (k, set) in leaf.solids(angle(&self.parts, leaf) / SWING, thing) {
                        world.take(&k, &Take { useful: true, ..set });
                    }
                }
                Arc::new(world)
            }
        };
        self.count += 1;
        self.made = Some(Made { folk, laying: glass.laying, view, states, world: world.clone() });
        world
    }
    /// The thing of the street that a number among those who move means.
    pub fn our(&self, thing: i32) -> Option<What> {
        self.ours.get(usize::try_from(thing - OURS).ok()?).copied()
    }
}
