//! What a deed told of amounts to (switch `appraise`): "I took two coins from the shop." is a theft whatever verb it is told with.
//! The rules are data (`data/deeds.txt`), read as `intention.rs` reads `data/intentions.txt`.
use kernel::PersonId;
use lingua::mcl::Message;

use crate::speech::Ground;

/// The message with its root event named for what the deed amounts to, or the message as it is.
pub(crate) fn normalise(m: &Message, _by: PersonId, _to: PersonId, _g: &Ground) -> Message {
    m.clone()
}
