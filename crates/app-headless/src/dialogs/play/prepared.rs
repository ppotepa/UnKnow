//! The town of a scenario as it stands at the hour of its first line, built once in a process and copied for every
//! session, whatever thread it runs on (decisions 497 and 504). What is kept is the town after "built, lived unseen, advanced to the hour": nothing a
//! session does before its first line (the walk to a place, the lab flag, mood and needs) is in it, so the key is
//! only what that part reads. A copy and a town built anew are the same to the byte (decision 498).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use kernel::GameTime;
use lingua::bridge::Switches;

use super::apply_trait_edits;
use super::fork::Refused;
use crate::dialogs::scenario::Scenario;
use crate::{Tally, Town};

/// The most towns that are kept: the talks of the project have ten scenes.
const MOST: usize = 24;

/// A town at the hour and the switches of the language its building left on its thread.
struct Held {
    town: Town,
    switches: Switches,
}

/// The place of one town: whoever comes first builds it, and who comes meanwhile waits for it.
type Slot = Arc<Mutex<Option<Held>>>;

static HELD: Mutex<BTreeMap<String, Slot>> = Mutex::new(BTreeMap::new());

thread_local! {
    static FRESH: Cell<bool> = const { Cell::new(false) };
    /// Whether this thread has loaded grammar texts over the compiled-in ones (`/lang`).
    static LOADED: Cell<bool> = const { Cell::new(false) };
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { built: 0, copied: 0, refused: None }) };
}

/// What this thread did to have its towns at their hour: how many it built, how many copies it took of a kept one (also
/// of one it built itself), and why the last town that could not be copied was refused. For the tests of the copy.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Counts {
    pub built: u32,
    pub copied: u32,
    pub refused: Option<Refused>,
}

#[cfg(test)]
pub(crate) fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

fn count(change: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut counts = c.get();
        change(&mut counts);
        c.set(counts);
    });
}

/// This thread has loaded texts over the ones it read with (`/lang`). A town is built under what is loaded, and the
/// texts are no part of a key: from now on this thread builds every town anew and keeps none (decision 498: a key is
/// the whole input, and a digest of the texts is not the texts). The kept towns stay for the threads that loaded nothing.
pub(crate) fn note_load() {
    LOADED.with(|l| l.set(true));
}

/// Whether this thread reads with other texts than the compiled-in ones, so that it is not a new thread's equal.
pub(crate) fn language_loaded() -> bool {
    LOADED.with(Cell::get)
}

/// From now on this thread builds every town anew (`chat --batch --fresh`), or takes copies again.
pub(crate) fn set_fresh(on: bool) {
    FRESH.with(|f| f.set(on));
}

/// The whole input of the town at the hour: what is built (profile, seed, size, days lived, the trait edits and whom
/// they apply to), how far it is advanced (the time of day) and the switches it had that the build does not set itself.
/// The grammar texts are the compiled-in ones: a thread that loaded others keeps no town ([`note_load`]).
fn key(sc: &Scenario, profile: &str) -> String {
    let edited = (!sc.edits.traits.is_empty()).then_some((&sc.sel, &sc.edits.traits));
    let s = lingua::tongues::english().switches();
    format!("{:?}", (profile, sc.seed, sc.small, sc.lived, sc.time, edited, (s.frame_only, s.implied)))
}

/// The scenario's town built and advanced to the hour of the first line.
pub(super) fn at_hour(sc: &Scenario, profile: &str) -> Result<Town, String> {
    if FRESH.with(Cell::get) || LOADED.with(Cell::get) {
        return build(sc, profile);
    }
    let slot = {
        let key = key(sc, profile);
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        if held.len() >= MOST && !held.contains_key(&key) {
            held.clear();
        }
        Arc::clone(held.entry(key).or_default())
    };
    // A building that panicked has left nothing in the slot: the next one builds.
    let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let held = match slot.take() {
        Some(held) => held,
        None => {
            let town = build(sc, profile)?;
            // The composer is one switch of the process, not of the thread: the town turns it on once and it stays.
            let switches = Switches { composer: None, ..town.life.chat().tongue().switches() };
            Held { town, switches }
        }
    };
    match held.town.fork() {
        Ok(town) => {
            count(|c| c.copied += 1);
            // What building it left switched on the thread that built it.
            town.life.chat().tongue().apply(&held.switches);
            *slot = Some(held);
            Ok(town)
        }
        Err(why) => {
            count(|c| c.refused = Some(why));
            Ok(held.town)
        }
    }
}

fn build(sc: &Scenario, profile: &str) -> Result<Town, String> {
    count(|c| c.built += 1);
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
