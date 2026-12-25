//! One order held through a talk (switch `orders`): the good, its measure and its count, from the first asking to the payment. The
//! short lines of a sale ("Make it two.", "Deal.", "Here are the coins.") bind to it. The orders of the leader are `orders.rs`.
use kernel::PersonId;
use lingua::concepts::Concept;

use crate::speech::Quote;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Asked,
    Quoted,
    Countered,
    Agreed,
    Paid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub me: PersonId,
    pub asker: PersonId,
    pub good: Concept,
    /// The measure it is asked by ("a cup of ale").
    pub unit: Option<Concept>,
    pub qty: u32,
    pub quote: Option<Quote>,
    pub stage: Stage,
}
