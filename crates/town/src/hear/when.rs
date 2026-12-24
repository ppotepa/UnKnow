//! When what is heard was done.

use kernel::GameTime;
use lingua::mcl::{legend, Ent, Node, Tense};

use super::Why;

/// The day of the claim, absolute: `None` is the unknown day. A past tense with no day is the
/// unknown day, never today; a future is refused unless `allow_future` is set (wide promises).
pub(super) fn when_with(
    tense: Option<(Tense, Option<i16>)>,
    time: Option<&Node>,
    now: GameTime,
    allow_future: bool,
) -> Result<Option<u32>, Why> {
    if !allow_future && matches!(tense, Some((Tense::Future, _))) {
        return Err(Why::Future);
    }
    let today = u32::try_from(now.day()).unwrap_or(u32::MAX);
    match time {
        Some(Node::Nu { n, coins: false }) => Ok(Some(*n)),
        Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, .. })) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Today" => Ok(Some(today)),
                "Yesterday" => today.checked_sub(1).map(Some).ok_or(Why::Time),
                "Tomorrow" if allow_future => today.checked_add(1).map(Some).ok_or(Why::Time),
                "Tomorrow" => Err(Why::Future),
                // "earlier": it is past, and which day is not said
                "Earlier" => Ok(None),
                _ => Err(Why::Time),
            }
        }
        Some(Node::En(Ent::Desc { concept, count: Some(days), .. })) if legend::name_of(*concept) == "Earlier" => today.checked_sub(u32::from(*days)).map(Some).ok_or(Why::Time),
        Some(_) => Err(Why::Time),
        None => Ok(match tense {
            Some((Tense::Now, _)) => Some(today),
            _ => None,
        }),
    }
}
