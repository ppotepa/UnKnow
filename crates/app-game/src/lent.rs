//! For tests: a game that borrows the picture of its town. Making that picture is the most of the work of a test that
//! looks at the street, and all tests of one town need the same one, so a test gives it back for the next (epic 187).

use crate::game::Game;
use crate::view::Stage;
use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, PoisonError};
use world::{Map, Params};

/// A picture nobody uses, with the town it was made of.
struct Spare {
    params: Params,
    map: Map,
    stage: Box<Stage>,
}

static SPARE: Mutex<Vec<Spare>> = Mutex::new(Vec::new());
/// The most pictures that wait for a test.
const MOST: usize = 6;

/// A game with a borrowed picture; it goes back when the test ends well and the town still stands as it was made.
pub(crate) struct Lent {
    game: Game,
    map: Map,
}

impl Lent {
    pub(crate) fn new(mut game: Game) -> Lent {
        let map = game.sim.world().map.clone();
        let mut spare = SPARE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = spare.iter().position(|s| s.params == game.sim.world().params && s.map == map) {
            game.stage = Some(spare.swap_remove(at).stage);
        }
        Lent { game, map }
    }
}

impl Deref for Lent {
    type Target = Game;
    fn deref(&self) -> &Game {
        &self.game
    }
}

impl DerefMut for Lent {
    fn deref_mut(&mut self) -> &mut Game {
        &mut self.game
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        // A picture that has been told of another town, or was left in the middle of something, is not handed on.
        if std::thread::panicking() || self.game.sim.world().map != self.map {
            return;
        }
        let Some(stage) = self.game.stage.take() else { return };
        let mut spare = SPARE.lock().unwrap_or_else(PoisonError::into_inner);
        if spare.len() < MOST {
            let params = self.game.sim.world().params.clone();
            spare.push(Spare { params, map: self.map.clone(), stage });
        }
    }
}
