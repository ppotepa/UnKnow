//! Prices: what a thing is worth (`coins:` in its entry or its kind's), how much of it there is, how
//! far it comes and the season (SPEC 12). In the game's coins, whole numbers only. A thing no entry
//! gives a worth is judged by how many makings it is away from raw stuff.

use crate::data::{Graph, NodeId};

/// How much of a thing there is when nothing is going on, of 100. At this a thing costs its worth.
pub const USUAL: i32 = 60;

/// A price and what made it, each part in percent of the base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price { pub base: i32, pub chain: i32, pub supply: i32, pub dist: i32, pub season: i32, pub price: i32 }

impl Graph {
    pub fn chain_len(&self, n: NodeId, d: u8) -> i32 {
        if d > 3 { return 0; }
        let mut m = 0;
        for &(f, _) in &self.node(n).eff {
            if self.feats[f as usize].dim != "made" { continue; }
            if let Some(x) = self.look(&self.feats[f as usize].val) { if x != n && self.node(x).dom != "creature" { m = m.max(1 + self.chain_len(x, d + 1)); } }
        }
        m.min(3)
    }

    /// The price of a thing before anyone haggles. `supply`: how much of it there is, of 100
    /// ([`USUAL`] when nothing is going on). The town keeps that count; the graph does not.
    pub fn price(&self, n: NodeId, supply: i32, winter: bool) -> Price {
        let nd = self.node(n);
        let (base, chain) = match self.number(n, "coins") {
            Some(c) => (c.min(1_000_000) as i32, 0),
            None => (if nd.dom == "food" { 2 } else { 5 }, self.chain_len(n, 0)),
        };
        let supply = supply.clamp(5, 100);
        let dist = if nd.reality == crate::Reality::Canon || self.w(n, "from:far") > 0 { 50 } else { 0 };
        let season = if winter && (self.under(n, "produce") || self.under(n, "dairy")) { 20 } else { 0 };
        let pct = 100 + chain * 25 + (USUAL - supply) + dist + season;
        let price = ((base * pct * 2 + 100) / 200).max(1); // base * pct / 100, rounded
        Price { base, chain, supply, dist, season, price }
    }
}
