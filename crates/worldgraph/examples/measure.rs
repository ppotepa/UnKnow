//! How well descriptions are understood.
//!   cargo run --release --example measure                 each concept by its own description
//!   cargo run --release --example measure -- FILE [-v]    a file of `id<TAB>description`, written by someone else
//! `right`: the first guess is the concept. `three`: it is among the first three. `said`: what talk
//! would make of it: understood and right, understood and wrong, asked back.

use std::collections::BTreeMap;
use worldgraph::understand::Verdict;

#[derive(Default)]
struct Row { all: u32, right: u32, three: u32, sure_right: u32, sure_wrong: u32 }

fn main() {
    let g = worldgraph::load(Some(&["core"])).expect("the files were checked when the crate was built");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v");
    let file = args.iter().find(|a| !a.starts_with('-')).map(|p| std::fs::read_to_string(p).expect("the file opens"));
    let asked: Vec<(u16, String)> = match &file {
        Some(t) => t.lines().skip(1).filter_map(|l| l.split_once('\t')).map(|(id, d)| (g.look(id).unwrap_or_else(|| panic!("no concept {id}")), d.to_string())).collect(),
        None => g.leaves.iter().map(|&n| (n, g.describe(n, 2, &[]))).collect(),
    };
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for (n, d) in &asked {
        let u = g.understand(d);
        let place = u.res.iter().position(|h| h.id == *n);
        let things = worldgraph::describe::THINGS.contains(&g.node(*n).dom.as_str());
        for k in [g.node(*n).dom.clone(), if things { "= things".into() } else { "= the rest".to_string() }, "= all".into()] {
            let r = rows.entry(k).or_default();
            r.all += 1;
            r.right += u32::from(place == Some(0));
            r.three += u32::from(place.is_some_and(|p| p < 3));
            if let Verdict::Understood(x) = g.verdict(&u) { if x == *n { r.sure_right += 1 } else { r.sure_wrong += 1 } }
        }
        if verbose && place != Some(0) {
            let res: Vec<String> = u.res.iter().take(3).map(|h| format!("{} {}", g.node(h.id).id, h.score)).collect();
            println!("{:18} {:70} -> {} | {}", g.node(*n).id, d, res.join(", "), u.unknown.join(" "));
        }
    }
    println!("{:12} {:>5} {:>6} {:>6}   understood: right, wrong, asked back", "", "all", "right", "three");
    for (k, r) in rows {
        println!("{k:12} {:5} {:5}% {:5}%   {:4} {:4} {:4}", r.all, r.right * 100 / r.all, r.three * 100 / r.all, r.sure_right, r.sure_wrong, r.all - r.sure_right - r.sure_wrong);
    }
}
