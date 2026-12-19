//! Lists what is worth a look in the files and stops no build: a feature a concept has from its kind
//! already, an activity whose entry fills no role, a thing with no price, a line of the wording files
//! for a feature that nothing has, and what the game's code has no name for.
//!   cargo run -p worldgraph --example lint

use worldgraph::data::rows;
use worldgraph::SOURCES;

fn main() {
    let src = worldgraph::source::Source::read(worldgraph::FILES, None).expect("the files were checked when the crate was built");
    let g = worldgraph::load(None).expect("the files were checked when the crate was built");
    let mut notes: Vec<String> = src.notes().iter().map(|n| n.to_string()).collect();

    for &n in &g.leaves {
        let nd = g.node(n);
        if ["item", "food", "material"].contains(&nd.dom.as_str()) && g.number(n, "coins").is_none() {
            // a node's number is its place in the files
            let at = src.concepts[n as usize].at;
            notes.push(format!("{}:{}: `{}` has no `coins:`, and neither has its kind; its price is a guess", src.files[at.file as usize], at.line, nd.id));
        }
    }
    // `adj` and `clause` may also word a whole dimension
    let nothing_has = |key: &str| !g.leaves.iter().any(|&n| g.node(n).eff.iter().any(|&(f, _)| g.key(f) == key || g.feats[f as usize].dim == key));
    for r in rows(SOURCES.lex_feats) {
        if nothing_has(r[0]) { notes.push(format!("lex/en/feats.tsv words `{}`, which nothing has", r[0])); }
    }
    for r in rows(SOURCES.lex_syn) {
        for k in r[1].split(',') {
            let gone = match k.strip_prefix("is:") { Some(kind) => g.look(kind).is_none(), None => nothing_has(k) };
            if gone { notes.push(format!("lex/en/syn.tsv: `{}` stands for `{k}`, which nothing has", r[0])); }
        }
    }
    for r in rows(SOURCES.lex_heads).chain(rows(SOURCES.lex_prep)) {
        if g.look(r[0]).is_none() { notes.push(format!("lex/en: there is no concept `{}`", r[0])); }
    }
    for n in &notes { println!("world/{n}"); }

    // no mistake: the code has no rule for these, only words
    let unnamed: Vec<&str> = g.leaves.iter().filter(|&&n| g.known_as("legend", n).is_none()).map(|&n| g.node(n).id.as_str()).collect();
    println!("\nnot known to the game's code under any name ({}): {}", unnamed.len(), unnamed.join(" "));
    println!("{} concepts, {} words, {} frames, {} notes", src.concepts.len(), src.words.len(), src.frames.len(), notes.len());
}
