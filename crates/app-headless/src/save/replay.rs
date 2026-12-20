//! Resuming a save: the replay and the checks that it reaches the saved state.

use super::codec::Save;
use super::{parts, Session, ENGINE};

/// Rebuilds the run from a save, applies its inputs, stops at the saved time and checks that it
/// reaches the same state; otherwise says why the save is rejected.
pub fn resume(save: &Save, echo: bool) -> Result<Session, String> {
    let previous = save.engine == "headless-2";
    if save.engine != ENGINE && !previous {
        return Err(format!("incompatible engine version: the save is from {}, this build is {ENGINE}", save.engine));
    }
    // A save without the key is older than it and is read as before.
    if let Some(saved) = save.data {
        let ours = parts::data_id();
        if saved != ours {
            return Err(format!("incompatible world data: the save has data id {saved:016x}, this build has {ours:016x}; a pack was added, moved or changed"));
        }
    }
    let minds = save.opts.minds_version().map_err(|e| format!("options not understood: {e}"))?;
    if minds != save.minds {
        return Err(format!("incompatible minds configuration: the save has {}, this build makes {minds}", save.minds));
    }
    let rebuilt = match save.fixture.as_deref() {
        Some(f) => Session::new_fixture(&save.params, &save.opts, f, echo),
        None => Session::new_without(&save.params, &save.opts, &save.without, echo),
    };
    let mut s = rebuilt.map_err(|e| format!("cannot rebuild the town: {e}"))?;
    let world = s.world;
    if world != save.world {
        return Err(format!("world mismatch: the save has {:016x}, this build generates {world:016x}", save.world));
    }
    if !save.inputs.is_empty() && s.stage.is_none() {
        return Err("the save holds inputs but no visitor".to_string());
    }
    for cmd in &save.inputs {
        s.input(cmd.clone());
    }
    if s.now() > save.at {
        return Err(format!("inputs run past the saved time: replay is at {} and the save was at {}", s.now(), save.at));
    }
    s.advance_to(save.at);
    let now = save.clone();
    let got = s.save();
    if got.events != now.events {
        return Err(format!("printed events differ: replay gives {} (digest {:016x}), the save says {} (digest {:016x}); inputs changed, removed or reordered", got.events.0, got.events.1, now.events.0, now.events.1));
    }
    let town = &s.town;
    // A headless-2 save may hold either older layout: before the Steal entry, or after it and before S07.
    let older = previous
        && [town::headless_2_domain_hash, town::headless_2_steal_domain_hash]
            .iter()
            .any(|digest| digest(&town.sim, &town.soc, &town.life, &town.board) == now.state);
    if got.state != now.state && !older {
        return Err(format!("state hash mismatch: replay reached {:016x}, the save says {:016x}; inputs changed, removed or reordered, or the engine differs", got.state, now.state));
    }
    if got.ledger != now.ledger {
        return Err(format!("ledger digest mismatch: replay {:016x}, save {:016x}", got.ledger, now.ledger));
    }
    if got.terrain != now.terrain {
        return Err(format!("terrain digest mismatch: replay {:016x}, save {:016x}", got.terrain, now.terrain));
    }
    Ok(s)
}
