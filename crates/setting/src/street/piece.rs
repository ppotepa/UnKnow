//! A finished piece of the street's still picture.

use super::build::{Built, Flame, Leaf};
use super::reach::{shown_on, Bounds};
use super::stand::What;
use super::view::Id;
use crate::Season;
use solid::{Cutting, Weather};
use std::collections::HashMap;
use std::sync::Arc;

/// The light that a piece is drawn for: a quarter of an hour, the weather and the season.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub quarter: i64,
    pub weather: Weather,
    pub season: Season,
}
impl Key {
    /// The hour it stands for.
    pub fn hour(&self) -> f64 {
        self.quarter as f64 / 4.0
    }
    /// What the renderer takes of it.
    pub fn light(&self) -> solid::Moment {
        solid::Moment { hour: self.hour(), weather: self.weather, haze: 1.0 }
    }
}

/// What a point of a piece shows: the thing, and whether it is walked over.
pub type Shown = (What, bool);

/// A finished piece.
pub struct Piece {
    pub id: Id,
    pub key: Key,
    /// How much of what changed in the street it knows of.
    pub version: u64,
    pub cut: Arc<Cutting>,
    /// What stands in it, and for each point a number in this list; past its end for the bare ground.
    pub shown: Vec<Shown>,
    pub at: Vec<u16>,
    /// What stands still in it, seen or hidden, with the box round its solids in metres.
    pub stands: Vec<(What, Bounds)>,
    /// What is missing in it, since it is drawn with the people: flames, and the doors that have been moved.
    pub flames: Vec<Arc<Flame>>,
    pub leaves: Vec<Arc<Leaf>>,
    /// It shows leaves, which may hide the watcher.
    pub leafy: bool,
}
impl Piece {
    /// A piece cut out of the picture of a world, with the number of the lump that each point shows; `ground`: the ground
    /// it shows.
    pub fn of(id: Id, key: Key, version: u64, (cut, lumps): (Cutting, Vec<i32>), ground: [f64; 4], built: &Built) -> Piece {
        let (mut shown, mut at) = (Vec::new(), Vec::with_capacity(lumps.len()));
        let mut known: HashMap<i32, u16> = HashMap::new();
        for lump in lumps {
            at.push(*known.entry(lump).or_insert_with(|| {
                let lump = usize::try_from(lump).ok().map(|n| &built.world.lumps[n]);
                let what = lump.and_then(|l| Some((*built.whats.get(usize::try_from(l.thing).ok()?)?, l.ground)));
                what.map_or(u16::MAX, |w| {
                    shown.push(w);
                    (shown.len() - 1) as u16
                })
            }));
        }
        let flames = built.flames.iter().filter(|(_, b)| shown_on(&ground, b)).map(|(f, _)| f.clone()).collect();
        let leaves = built.leaves.iter().filter(|(_, b)| shown_on(&ground, b)).map(|(l, _)| l.clone()).collect();
        let stands = built.whats.iter().zip(&built.boxes).filter(|(w, b)| !matches!(w, What::House(_)) && b.lo[0] <= b.hi[0] && shown_on(&ground, b)).map(|(w, b)| (*w, *b)).collect();
        let leafy = (0..at.len()).any(|i| cut.leaf(i));
        Piece { id, key, version, cut: Arc::new(cut), shown, at, stands, flames, leaves, leafy }
    }
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        self.cut.bytes() + self.at.len() * 2 + self.stands.len() * std::mem::size_of::<(What, Bounds)>()
    }
}
