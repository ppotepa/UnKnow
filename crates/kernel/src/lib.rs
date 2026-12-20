//! Deterministic building blocks for the simulation: fixed point, time, ids, hashed randomness.
#![forbid(unsafe_code)]

pub mod city;
pub mod fx;
pub mod hash;
pub mod id;
pub mod rng;
pub mod time;

pub use city::CityId;
pub use fx::{decay_toward, logistic, Fx, Unit};
pub use hash::Hash64;
pub use id::{AccountId, ClaimId, CommitmentId, EventId, GroupId, PersonId, PlaceId, SourceId};
pub use rng::{chance, draw, draw_below, draw_unit, stream};
pub use time::{GameTime, Season};
