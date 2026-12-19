//! Every row of `dict.rs` held to the files of the world (`world/`), by the names of `game.txt`
//! (`CONCEPTS/docs/WIRING.md`, step C2). The dictionary and the graph say the same facts or the
//! row is listed below as meant only in the code. Nothing here changes either of them.

use super::dict::{relations, Rel};
use super::legend::name_of;
use super::table::CONCEPTS;
use super::Concept;
use worldgraph::{graph, Graph, Named, NodeId};

/// Rows of the dictionary that the files do not state and the code means: (relation, from, to), by the names of the
/// legend. A row stays here only with a reason. Started by reading the files (the rest is what a run of this test prints
/// under `rows the files do not state`):
const MEANT_ONLY_IN_CODE: &[(&str, &str, &str)] = &[
    // a basket is made of reed in the files; the code makes it of wood (and, in the town, of cloth)
    ("MadeFrom", "Basket", "Wood"),
    // a dish is made by a cook in the files, not from a kind of meat; the code's Meal is the dish of the day
    ("MadeFrom", "Meal", "Meat"),
];

/// The node and its kinds, nearest first.
fn chain(g: &Graph, n: NodeId) -> Vec<NodeId> {
    let mut out = vec![n];
    while let Some(p) = g.node(*out.last().unwrap()).parent {
        out.push(p);
    }
    out
}

/// Two concepts of one family: one is the other or a kind of it. A file that states a fact of a wider (or a narrower)
/// kind than the row's states it for the row too.
fn near(g: &Graph, a: NodeId, b: NodeId) -> bool {
    g.is_under(a, b) || g.is_under(b, a)
}

/// Whether `from`, or a kind of it, has one of the links `rels` to something near `to`.
fn reaches(g: &Graph, rels: &[&str], from: NodeId, to: NodeId) -> bool {
    let kin = chain(g, from);
    g.rels.iter().any(|r| kin.contains(&r.a) && rels.contains(&r.r.as_str()) && near(g, r.b, to))
}

/// Whether the files state the fact of the row between two entries.
fn stated(g: &Graph, rel: Rel, a: NodeId, b: NodeId) -> bool {
    match rel {
        Rel::KindOf => g.is_under(a, b),
        Rel::UnitOf => g.is_under(a, b) || reaches(g, &["made_of", "comes_from"], a, b),
        Rel::MadeFrom => reaches(g, &["made_of", "comes_from"], a, b),
        // sold by a trade: the trade sells it, or makes it (a smith sells the axes the smith makes)
        Rel::SoldBy => g.rels.iter().any(|r| ["sells", "makes"].contains(&r.r.as_str()) && g.is_under(r.a, b) && near(g, r.b, a)),
        // made at a place: found there, or made by one who works there
        Rel::MadeAt => {
            reaches(g, &["found_at"], a, b)
                || g.rels.iter().any(|m| m.r == "makes" && near(g, m.b, a) && g.rels.iter().any(|w| w.r == "works_at" && w.a == m.a && near(g, w.b, b)))
        }
        // where a thing, a person or a beast is found, lives or works
        Rel::FoundAt => reaches(g, &["found_at", "lives_in", "grows_in", "haunts", "works_at"], a, b),
        Rel::UsedFor => reaches(g, &["used_for"], a, b),
        // what eases a need: what the need wants, or what is used for it
        Rel::Eases => reaches(g, &["used_for"], a, b) || g.rels.iter().any(|r| r.r == "wants" && r.a == b && near(g, r.b, a)),
        Rel::Opposite => g.rels.iter().any(|r| r.r == "opposite" && ((r.a == a && r.b == b) || (r.a == b && r.b == a))),
    }
}

/// The disagreeing rows, the rows with a name that is only the code's, and the rows held.
struct Held {
    disagree: Vec<(String, String, String, &'static str)>,
    in_code: Vec<String>,
    held: usize,
}

fn hold() -> Held {
    let g = graph();
    let mut h = Held { disagree: Vec::new(), in_code: Vec::new(), held: 0 };
    for i in 0..CONCEPTS.len() {
        let from = name_of(Concept(i as u16));
        for &(rel, to) in relations(Concept(i as u16)) {
            let to = name_of(to);
            let row = format!("{rel:?} {from} -> {to}");
            let (a, b) = (g.named("legend", from), g.named("legend", to));
            let why = match (a, b) {
                (None, _) | (_, None) => Some("a name with no line in game.txt"),
                (Some(Named::InCode), _) | (_, Some(Named::InCode)) => {
                    h.in_code.push(row);
                    continue;
                }
                (Some(Named::Feature(x)), Some(Named::Feature(y))) if rel == Rel::Opposite => {
                    // two values of one scale or choice
                    let (fx, fy) = (&g.feats[x as usize], &g.feats[y as usize]);
                    (!(fx.dim == fy.dim && fx.val != fy.val)).then_some("two qualities that are not values of one dimension")
                }
                (Some(Named::Feature(_)), _) | (_, Some(Named::Feature(_))) => {
                    // a quality is no concept: "man" is like:man; the files say it of the entries that have it
                    h.in_code.push(row);
                    continue;
                }
                (Some(Named::Concept(x)), Some(Named::Concept(y))) => (!stated(g, rel, x, y)).then_some("the files do not state it"),
            };
            h.held += 1;
            if let Some(why) = why {
                h.disagree.push((format!("{rel:?}"), from.to_string(), to.to_string(), why));
            }
        }
    }
    h
}

#[test]
fn the_dictionary_says_what_the_files_say() {
    let h = hold();
    let meant = |(r, a, b, _): &(String, String, String, &str)| MEANT_ONLY_IN_CODE.iter().any(|m| m.0 == r && m.1 == a && m.2 == b);
    let rows = |v: Vec<&(String, String, String, &str)>| v.iter().map(|(r, a, b, why)| format!("  {r} {a} -> {b}: {why}")).collect::<Vec<_>>().join("\n");
    let unlisted: Vec<_> = h.disagree.iter().filter(|d| !meant(d)).collect();
    let listed: Vec<_> = h.disagree.iter().filter(|d| meant(d)).collect();
    // a listed row that the files now state is no longer meant: it is taken off the list
    let stale: Vec<_> = MEANT_ONLY_IN_CODE.iter().filter(|m| !h.disagree.iter().any(|d| d.0 == m.0 && d.1 == m.1 && d.2 == m.2)).collect();
    // The files state 260 of the 631 rows of the dictionary: the rest (mostly where a trade is found, what it eases and
    // what it is used for) is the code's alone, so the dictionary cannot yet be made from the files. The number is
    // pinned: a row added to the code or to the files moves it, and then this line is changed on purpose.
    const NOT_STATED: usize = 371;
    assert!(
        h.disagree.len() == NOT_STATED && stale.is_empty() && (unlisted.len() + listed.len()) == NOT_STATED,
        "{} rows held, {} the files do not state ({} listed as meant; {} pinned), {} with a name only the code has or a quality.\n\
         rows the files do not state (add to the files, or to MEANT_ONLY_IN_CODE with a reason):\n{}\n\
         listed in MEANT_ONLY_IN_CODE and now stated by the files, or not a row any more:\n{:?}\n\
         rows with a name only the code has (not held):\n  {}",
        h.held,
        h.disagree.len(),
        listed.len(),
        NOT_STATED,
        h.in_code.len(),
        rows(unlisted),
        stale,
        h.in_code.join("\n  "),
    );
}
