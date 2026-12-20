//! Records what the graph says now, for tests/golden.rs, after a wanted change of the files:
//!   cargo run -p worldgraph --example golden_dump -- tests/golden
//! Writes describe.tsv and roundtrip.tsv (each also as `-2.tsv`: the line limit), understand.tsv, frames.tsv and prices.tsv. The claims
//! (check.tsv) came from the mockup and are not recorded here.

use std::fmt::Write as _;

use worldgraph::data::rows;
use worldgraph::sample::World;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "tests/golden".into());
    let g = worldgraph::load(Some(&["core"])).expect("the files were checked when the crate was built");
    let w = World::load(&g);
    let id = |n: u16| g.node(n).id.as_str();
    let save = |name: &str, text: String| std::fs::write(format!("{dir}/{name}"), text).unwrap_or_else(|e| panic!("{dir}/{name}: {e}"));
    // A table of more than 600 lines is written in two files (the line limit): the first `first` lines, then the rest, in
    // `<name>-2.tsv`. `tests/golden.rs` reads them one after the other.
    let save_two = |name: &str, text: String, first: usize| {
        let cut = text.match_indices('\n').nth(first - 1).map_or(text.len(), |(at, _)| at + 1);
        let (a, b) = text.split_at(cut);
        assert!(b.lines().count() <= 600, "{name}: the second file is over 600 lines; split in three and read all in tests/golden.rs");
        save(name, a.to_string());
        save(&name.replace(".tsv", "-2.tsv"), b.to_string());
    };

    let mut d = String::from("# describe() on three levels, the similes and the three concepts most like each leaf.\nid\tlevel2\tlevel1\tlevel0\tsimiles\tsimilar_top3_permille\n");
    let (mut rt, mut ok, mut all) = (String::new(), 0, 0);
    for &n in &g.leaves {
        let sim: Vec<String> = g.similar(n, 3).iter().map(|&(x, v)| format!("{}:{v}", id(x))).collect();
        let said = g.describe(n, 2, &[]);
        writeln!(d, "{}\t{said}\t{}\t{}\t{}\t{}", id(n), g.describe(n, 1, &[]), g.describe(n, 0, &[]), g.similes(n).join("; "), sim.join(" ")).unwrap();
        // an activity, an event, a state, an idea and a time are described by their meaning, which
        // is also what they are understood by: leading back would prove nothing
        if !worldgraph::describe::THINGS.contains(&g.node(n).dom.as_str()) { continue; }
        let top = g.understand(&said).res.first().map(|h| id(h.id)).unwrap_or_default();
        all += 1;
        ok += u32::from(top == id(n));
        writeln!(rt, "{}\t{said}\t{top}\t{}", id(n), u8::from(top == id(n))).unwrap();
    }
    save_two("describe.tsv", d, 500);
    save_two("roundtrip.tsv", format!("# Each thing described from its features, and what the description is understood as: {ok} of {all} lead back.\nid\tdescription\tunderstood_as\tok\n{rt}"), 330);

    let old = std::fs::read_to_string(format!("{dir}/understand.tsv")).expect("understand.tsv holds the lines to try");
    let mut u = String::from("# Typed descriptions, the three best guesses and the words the graph does not know.\ninput\ttop3_percent\tunknown_words\n");
    for r in rows(&old) {
        let x = g.understand(r[0]);
        let top: Vec<String> = x.res.iter().take(3).map(|h| format!("{}:{}", id(h.id), h.pct())).collect();
        writeln!(u, "{}\t{}\t{}", r[0], top.join(" "), x.unknown.join(" ")).unwrap();
    }
    save("understand.tsv", u);

    let mut f = String::from("# Each activity with its frame, the fillers of its roles and the questions the frame answers.\nactivity\tframe\tgroup_default\troles\tqa\n");
    for a in g.activities() {
        let r = g.resolve(a);
        let roles: Vec<String> = r.roles.iter().map(|z| format!("{}={}", z.role, match z.fixed { Some(x) => id(x).to_string(), None => z.cand.iter().take(3).map(|&c| id(c)).collect::<Vec<_>>().join("/") })).collect();
        let qa: Vec<String> = g.frame_qa(&w, &r).into_iter().map(|(q, a)| format!("{q} => {a}")).collect();
        writeln!(f, "{}\t{}\t{}\t{}\t{}", id(a), r.frame, u8::from(r.group_default), roles.join(" "), qa.join(" | ")).unwrap();
    }
    save("frames.tsv", f);

    let old = std::fs::read_to_string(format!("{dir}/prices.tsv")).expect("prices.tsv holds the goods and the events to try");
    let mut p = String::from("# Prices in coins, and what made them, while events go on (world/sample/economy.tsv).\ngood\tevents\tbase\tchain\tsupply\tdistance\tseason\tprice\n");
    for r in rows(&old) {
        let evs: Vec<&str> = if r[1] == "-" { vec![] } else { r[1].split('+').collect() };
        let n = g.look(r[0]).expect("a good of prices.tsv");
        let x = g.price(n, w.supply(&g, n, &evs).0, evs.contains(&"winter"));
        writeln!(p, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", r[0], r[1], x.base, x.chain, x.supply, x.dist, x.season, x.price).unwrap();
    }
    save("prices.tsv", p);
    println!("recorded in {dir}; {ok} of {all} things lead back from their description");
}
