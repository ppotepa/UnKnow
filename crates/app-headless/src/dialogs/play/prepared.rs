//! The town of a scenario as it stands at the hour of its first line, built once on a thread and copied for every
//! session (decision 485). What is kept is the town after "built, lived unseen, advanced to the hour": nothing a
//! session does before its first line (the walk to a place, the lab flag, mood and needs) is in it, so the key is
//! only what that part reads. A copy and a town built anew are the same to the byte (decision 486).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use kernel::GameTime;
use lingua::bridge::Switches;

use super::apply_trait_edits;
use crate::dialogs::scenario::Scenario;
use crate::{Tally, Town};

/// The most towns a thread keeps: the talks of the project have ten scenes.
const MOST: usize = 24;

/// A town at the hour and the switches of the language it left on its thread.
struct Held {
    town: Town,
    switches: Switches,
}

thread_local! {
    static HELD: RefCell<BTreeMap<String, Held>> = const { RefCell::new(BTreeMap::new()) };
    static FRESH: Cell<bool> = const { Cell::new(false) };
}

/// From now on this thread builds every town anew (`chat --batch --fresh`), or takes copies again.
pub(crate) fn set_fresh(on: bool) {
    FRESH.with(|f| f.set(on));
}

/// The whole input of the town at the hour: what is built (profile, seed, size, days lived, the trait edits and whom
/// they apply to), how far it is advanced (the time of day) and the switches the thread had that the build does not
/// set itself.
fn key(sc: &Scenario, profile: &str) -> String {
    let edited = (!sc.edits.traits.is_empty()).then_some((&sc.sel, &sc.edits.traits));
    let s = lingua::tongues::english().switches();
    format!("{:?}", (profile, sc.seed, sc.small, sc.lived, sc.time, edited, (s.frame_only, s.implied)))
}

/// The scenario's town built and advanced to the hour of the first line.
pub(super) fn at_hour(sc: &Scenario, profile: &str) -> Result<Town, String> {
    if FRESH.with(Cell::get) {
        return build(sc, profile);
    }
    let key = key(sc, profile);
    let copy = HELD.with_borrow(|held| held.get(&key).and_then(|h| h.town.fork().ok().map(|town| (town, h.switches))));
    if let Some((town, switches)) = copy {
        // What building it left switched on this thread.
        town.life.chat().tongue().apply(&switches);
        return Ok(town);
    }
    let town = build(sc, profile)?;
    if let Ok(spare) = town.fork() {
        // The composer is one switch of the process, not of the thread: the town turns it on once and it stays.
        let switches = Switches { composer: None, ..town.life.chat().tongue().switches() };
        HELD.with_borrow_mut(|held| {
            if held.len() >= MOST {
                held.clear();
            }
            held.insert(key, Held { town: spare, switches });
        });
    }
    Ok(town)
}

fn build(sc: &Scenario, profile: &str) -> Result<Town, String> {
    let sel = sc.sel.clone();
    let edits = sc.edits.clone();
    let edit = move |w: &mut world::World| apply_trait_edits(w, &sel, &edits);
    let mut town = crate::dialogs::build_town(profile, sc.seed, sc.small, sc.lived, Some(&edit))?;
    let mut tally = Tally::default();
    if sc.lived > 0 { town.live_unseen(sc.lived, &mut tally).map_err(|e| e.to_string())?; }
    let day0 = town.sim.now().0 / GameTime::DAY * GameTime::DAY;
    let first = day0 + sc.time;
    while town.sim.now().0 < first {
        let left = first - town.sim.now().0;
        town.advance(left.min(60) as u32, &mut tally).map_err(|e| e.to_string())?;
    }
    Ok(town)
}
