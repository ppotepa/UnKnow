//! The graph of the world's concepts (v5): kinds, features, links, frames of activity, English words.
//!
//! The world is written by hand in `world/` (see `world/FORMAT.md`): one entry per concept in
//! `packs/*/concepts`, the words with their part of speech in `packs/*/en/words.txt`, what may be
//! said at all in `schema.txt`. The build script finds those files, checks them and compiles them
//! in; a mistake stops the build with its file and line. What the game's code calls the concepts is
//! in `packs/*/game.txt` (see [`game`]).
//!
//! The graph does not change once it is built: what a single thing has of its own is kept beside it.
//! What it has to be told of the people and the things of a running town it asks through [`Town`].
//!
//! The rules of the core: no floating point, no clock, no hash map, no file read at run time.
//! The order of a node's features is the order they were written in; it breaks ties (SPEC 3).

macro_rules! world {
    ($p:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../world/", $p))
    };
}

pub mod forms;
pub mod source;
pub mod lexicon;
pub mod data;
pub mod game;
pub mod town;
pub mod links;
pub mod describe;
pub mod understand;
pub mod sim;
pub mod sample;
pub mod check;
pub mod frames;
pub mod price;

pub use data::{Graph, Node, NodeId, FeatId, Reality, Rel};
pub use game::Named;
pub use town::{Single, SingleId, Teller, Town, Who};

use std::sync::OnceLock;

/// The wording of features (world/lex/en), compiled in.
pub struct Sources {
    pub lex_feats: &'static str,
    pub lex_heads: &'static str,
    pub lex_syn: &'static str,
    pub lex_cues: &'static str,
    pub lex_stop: &'static str,
    pub lex_same: &'static str,
    pub lex_prep: &'static str,
    pub lex_redundant: &'static str,
    pub lex_sing: &'static str,
}

pub const SOURCES: Sources = Sources {
    lex_feats: world!("lex/en/feats.tsv"),
    lex_heads: world!("lex/en/heads.tsv"),
    lex_syn: world!("lex/en/syn.tsv"),
    lex_cues: world!("lex/en/cues.tsv"),
    lex_stop: world!("lex/en/stop.txt"),
    lex_same: world!("lex/en/same.txt"),
    lex_prep: world!("lex/en/prep.tsv"),
    lex_redundant: world!("lex/en/redundant.tsv"),
    lex_sing: world!("lex/en/singular_parts.txt"),
};

// `FILES`: every file of the world that is written by hand, found and checked by build.rs.
include!(concat!(env!("OUT_DIR"), "/world_files.rs"));

static GRAPH: OnceLock<Graph> = OnceLock::new();

/// The graph of every pack, built once, at first use. The build script has checked the files, so
/// they are not checked again.
pub fn graph() -> &'static Graph {
    GRAPH.get_or_init(|| Graph::from_source(&source::Source::parse(FILES, None).0, &SOURCES).expect("worldgraph: the files were checked when the crate was built"))
}

/// The graph of the named packs, or of every pack, checked: a pack left out may be one another needs.
pub fn load(packs: Option<&[&str]>) -> Result<Graph, String> {
    let src = source::Source::read(FILES, packs).map_err(|e| e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n"))?;
    Graph::from_source(&src, &SOURCES)
}

/// FNV-1a, 32 bits, over the characters of a text.
pub fn fnv(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for c in s.chars() {
        h ^= c as u32 & 0xFFFF;
        h = h.wrapping_mul(16777619);
    }
    h
}
