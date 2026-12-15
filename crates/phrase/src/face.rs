//! The one place a claim is read in the five roles of the older composer (docs/lingua.md 13.3,
//! step 3S3e; 13.9, step 4L1h1). The older composer is written on a reading of the claim:
//! its verb, its mode and the five roles. `Reading` is private to this crate and goes with
//! `sentence.rs` at 4L11; nothing may take it for a type to build from.
use know::claim::Claim;
use std::ops::Deref;
use world::Frame;

/// What the older composer reads of a claim.
#[derive(Clone, Copy)]
pub(crate) struct Reading(Frame);

impl Deref for Reading {
    type Target = Frame;
    fn deref(&self) -> &Frame {
        &self.0
    }
}

pub(crate) fn face(c: &Claim) -> Reading {
    Reading(*c.view())
}
