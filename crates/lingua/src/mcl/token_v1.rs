//! The legacy reader of the frame's token (docs/lingua.md 13.9, step 4L1a).
//!
//! A token of version 1 is the hex of a frame's spelling (`attack(agent:P1 ...)`), written by every
//! recording made before 4L1a. This is the one place that still reads that shape, and it returns
//! a message: nothing may take it for a type to build from. It is called by the readers of the
//! `Episodes` store, the `TOWN-CHOICE` rows and the `P` line, and by nothing else; 4L1h rewrites
//! it without `Frame` (a private record of its own) when the frame is deleted.
use super::frame_conv::from_frame;
use super::Message;
use crate::Frame;

/// The message a version 1 token holds, or none when it is not a canonical token.
pub fn decode(token: &str) -> Option<Message> {
    Frame::decode(token).map(|f| from_frame(&f))
}

/// The version 1 token of a message that a frame holds exactly; for the readers' own checks of a
/// legacy line (`P1|`), which must write back the bytes they read.
pub fn encode(m: &Message) -> Option<String> {
    super::frame_conv::to_frame(m).ok().map(|f| f.encode())
}
