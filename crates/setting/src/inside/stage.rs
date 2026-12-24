//! The finished pictures of a level in one light: one view with its maps of the light, and the layers of its cameras.

use super::level::{Level, States};
use solid::view::Picture;
use solid::{Camera, Moment, Show, Styles, View, World};
use std::sync::Arc;
use std::time::Instant;

/// So many rows are worked out at a time.
const ROWS: usize = 12;

/// The picture of one camera, or as much of it as is drawn.
struct Shown {
    shot: usize,
    /// Its layers, while the view shows another one.
    layers: Picture,
    /// What is left to do.
    work: Option<solid::view::Work>,
    done: f64,
    /// When it was last asked for.
    used: u64,
}

/// A level in one light and with its chests open or shut.
pub(crate) struct Stage {
    pub level: Arc<Level>,
    /// The light it is made for.
    pub moment: Moment,
    /// What stands still in it as a word: another word is another stage.
    pub still: String,
    pub view: View,
    /// The first one is the one the view shows.
    pics: Vec<Shown>,
}
impl Stage {
    /// Builds the world of a level and works out its light.
    pub fn new(level: Arc<Level>, states: &States, moment: Moment, (w, h): (usize, usize)) -> Stage {
        let mut view = View::new(w, h);
        view.set_world(Arc::new(level.still(states)), &moment, &Show { inside: true, ..Show::default() });
        Stage { still: level.still_key(states), level, moment, view, pics: Vec::new() }
    }
    /// How much of the picture of a shot is drawn.
    pub fn done(&self, shot: usize) -> f64 {
        self.pics.iter().find(|p| p.shot == shot).map_or(0.0, |p| p.done)
    }
    pub fn len(&self) -> usize {
        self.pics.len()
    }
    /// The shot asked for the longest ago, with the time.
    pub fn oldest(&self, but: Option<usize>) -> Option<(u64, usize)> {
        self.pics.iter().filter(|p| Some(p.shot) != but).map(|p| (p.used, p.shot)).min()
    }
    /// When one of its pictures was last asked for.
    pub fn last(&self) -> u64 {
        self.pics.iter().map(|p| p.used).max().unwrap_or(0)
    }
    pub fn drop_shot(&mut self, shot: usize) {
        if let Some(i) = self.pics.iter().position(|p| p.shot == shot) {
            if i == 0 && self.pics.len() > 1 {
                let other = self.pics[1].shot;
                self.turn(other, 0);
            }
            self.pics.retain(|p| p.shot != shot);
        }
    }
    /// Puts the picture of a shot that has one into the view; `rest` drops the map of the one before.
    fn turn(&mut self, shot: usize, rest: usize) {
        let Some(i) = self.pics.iter().position(|p| p.shot == shot).filter(|i| *i > 0) else { return };
        let mut layers = std::mem::take(&mut self.pics[i].layers);
        self.view.change(&mut layers);
        if rest > 0 {
            layers.rest();
        }
        self.pics[0].layers = layers;
        self.pics.swap(0, i);
    }
    /// Shows the picture of a shot in the view; a new one is begun.
    pub fn show(&mut self, shot: usize, camera: &Camera, styles: &Styles, clock: u64) {
        if self.pics.iter().all(|p| p.shot != shot) {
            let mut layers = Picture::default();
            if let Some(first) = self.pics.first_mut() {
                self.view.change(&mut layers);
                layers.rest();
                first.layers = std::mem::take(&mut layers);
            }
            self.view.styled(styles, false).look(camera);
            let work = Some(self.view.start(ROWS, None));
            self.pics.insert(0, Shown { shot, layers, work, done: 0.0, used: clock });
        }
        self.turn(shot, 1);
        self.pics[0].used = clock;
    }
    /// Draws on at the picture in the view until the time is over; gives how much is done.
    pub fn work(&mut self, until: Instant) -> f64 {
        let Some(p) = self.pics.first_mut() else { return 0.0 };
        while let Some(work) = &mut p.work {
            match self.view.advance(work) {
                Some(done) if done < 1.0 => p.done = done,
                _ => (p.done, p.work) = (1.0, None),
            }
            if Instant::now() >= until {
                break;
            }
        }
        p.done
    }
    /// The picture in the view with what moves in it.
    pub fn draw(&mut self, movers: World, clock: f64) -> Vec<u8> {
        self.view.draw_live(Some(Arc::new(movers)), clock);
        self.view.compose()
    }
}
