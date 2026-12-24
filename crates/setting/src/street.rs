//! The street: the map as ground and things, and the outsides of the buildings. Not begun: it shows nothing.

use crate::plan::Town;
use crate::{Lying, Moment, Part, Pick, Scene, Spot};
use solid::{Styling, World, V3};
use std::sync::Arc;

/// The scene of the street.
pub(crate) struct Street {
    #[allow(dead_code)]
    town: Arc<Town>,
    #[allow(dead_code)]
    styling: Styling,
    frame: Vec<u8>,
}
impl Street {
    pub fn new(town: Arc<Town>, styling: Styling) -> Street {
        Street { town, styling, frame: Vec::new() }
    }
}
impl Scene for Street {
    fn size(&mut self, w: usize, h: usize, _threads: usize) {
        self.frame = vec![0; w * h * 4];
    }
    fn lay(&mut self, _things: &[Lying]) {}
    fn part(&mut self, _part: Part, _open: f64, _burning: bool) {}
    fn watch(&mut self, _eye: Spot, _moment: &Moment) -> bool {
        false
    }
    fn leave(&mut self) {}
    fn prepare(&mut self, _eye: Spot, _moment: &Moment) {}
    fn ready(&self) -> f64 {
        0.0
    }
    fn work(&mut self, _budget_ms: f64) -> f64 {
        0.0
    }
    fn draw(&mut self, _folk: Option<Arc<World>>, _clock: f64) -> &[u8] {
        &self.frame
    }
    fn see(&self, _p: V3) -> Option<[f64; 2]> {
        None
    }
    fn pick(&self, _x: f64, _y: f64) -> Option<Pick> {
        None
    }
    fn runs(&self, _pick: &Pick) -> Vec<(u32, u32, u32)> {
        Vec::new()
    }
}
