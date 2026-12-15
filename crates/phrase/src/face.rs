//! The one place a claim is read as a frame (docs/lingua.md 13.3, step 3S3e). The older composer
//! is written on the frame; until 4L11 replaces it, a claim is said through its view.
use know::claim::Claim;
use world::Frame;

pub(crate) fn face(c: &Claim) -> &Frame {
    c.view()
}
