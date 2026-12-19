//! Likeness of two concepts: weighted Jaccard with IDF, in fixed point (SPEC 7), in thousandths.

use crate::data::{Graph, NodeId};

const SKIP: [&str; 2] = ["animate", "edible"];

impl Graph {
    pub fn sim(&self, a: NodeId, b: NodeId) -> u32 {
        let (ea, eb) = (&self.node(a).eff, &self.node(b).eff);
        let (mut mn, mut mx): (i128, i128) = (0, 0);
        for &(f, wa) in ea {
            if SKIP.contains(&self.key(f)) { continue; }
            let i = self.idf_q16[f as usize] as i128;
            let wb = crate::data::wv(eb, f) as i128;
            mn += (wa as i128).min(wb) * i; mx += (wa as i128).max(wb) * i;
        }
        for &(f, wb) in eb {
            if SKIP.contains(&self.key(f)) || crate::data::wv(ea, f) > 0 { continue; }
            mx += wb as i128 * self.idf_q16[f as usize] as i128;
        }
        if mx == 0 { 0 } else { (mn * 1000 / mx) as u32 }
    }

    /// The `k` leaves most like this one, of those over 50 thousandths.
    pub fn similar(&self, n: NodeId, k: usize) -> Vec<(NodeId, u32)> {
        let mut v: Vec<(NodeId, u32)> = self.leaves.iter().copied().filter(|&x| x != n).map(|x| (x, self.sim(n, x))).filter(|x| x.1 > 50).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(k);
        v
    }

    /// "as strong as an ox"
    pub fn similes(&self, n: NodeId) -> Vec<String> {
        let nd = self.node(n);
        let mut out = vec![];
        for &(f, w) in &nd.eff {
            let key = self.key(f);
            let Some(adj) = self.lex.simile.get(key) else { continue };
            if w < 60 { continue; }
            // "as black as coal", but nothing is "as big as timber"
            let stuff = !matches!(crate::data::dim_of(key), "size" | "speed" | "age" | "strength");
            let mut l: Vec<NodeId> = self.fidx[f as usize].iter().copied()
                .filter(|&x| x != n && self.node(x).parent != nd.parent && self.node(x).reality == crate::Reality::Sim && crate::describe::THINGS.contains(&self.node(x).dom.as_str())
                    && (stuff || !matches!(self.node(x).dom.as_str(), "material" | "food"))).collect();
            l.sort_by(|&a, &b| crate::data::wv(&self.node(b).eff, f).cmp(&crate::data::wv(&self.node(a).eff, f)));
            if let Some(&x) = l.first() { out.push(format!("as {adj} as {}", self.one(x))); }
            if out.len() == 4 { break; }
        }
        out
    }
}
