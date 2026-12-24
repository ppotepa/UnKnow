//! What the graph says, pinned. `check.tsv` still holds what the browser mockup gave; the others are
//! recorded from this crate with
//!   cargo run -p worldgraph --example golden_dump
//! and change when the files of the world do. Read the difference before recording it.

use worldgraph::check::{Claim, Subj};
use worldgraph::data::rows;
use worldgraph::sample::{World, PLAYER};
use worldgraph::{Graph, Teller, Town};

macro_rules! golden { ($f:literal) => { include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/", $f)) }; }

/// `describe.tsv` and `roundtrip.tsv` are kept in two files each (the line limit of 600): the rows are those of the first
/// file and then the second, and the header line is the first file's. `golden_dump` writes them the same way.
fn describe() -> String { [golden!("describe.tsv"), golden!("describe-2.tsv")].concat() }
fn roundtrip() -> String { [golden!("roundtrip.tsv"), golden!("roundtrip-2.tsv")].concat() }

fn setup() -> (Graph, World) { let g = worldgraph::load(Some(&["core"])).unwrap(); let w = World::load(&g); (g, w) }

#[test]
fn counts() {
    let (g, _) = setup();
    assert_eq!(g.nodes.len(), 1134);
    assert_eq!(g.frames.len(), 40);
    assert_eq!(g.acts.len(), 141, "every activity has its own roles");
    assert!(g.leaves.iter().all(|&n| g.meanings[n as usize].is_some()), "every leaf has a meaning: {:?}", g.leaves.iter().filter(|&&n| g.meanings[n as usize].is_none()).map(|&n| g.node(n).id.clone()).collect::<Vec<_>>());
}

#[test]
fn descriptions() {
    let (g, _) = setup();
    let mut bad = vec![];
    for r in rows(&describe()) {
        let n = g.look(r[0]).unwrap();
        for (lvl, want) in [(2u8, r[1]), (1, r[2]), (0, r[3])] {
            let got = g.describe(n, lvl, &[]);
            if got != want { bad.push(format!("{} L{}: '{}' != '{}'", r[0], lvl, got, want)); }
        }
        let sims = g.similes(n).join("; ");
        if sims != r[4] { bad.push(format!("{} similes: '{}' != '{}'", r[0], sims, r[4])); }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn likeness() {
    let (g, _) = setup();
    let mut bad = vec![];
    for r in rows(&describe()) {
        let n = g.look(r[0]).unwrap();
        for part in r[5].split(' ').filter(|s| !s.is_empty()) {
            let (id, v) = part.rsplit_once(':').unwrap();
            let v: i32 = v.parse().unwrap();
            let got = g.sim(n, g.look(id).unwrap()) as i32;
            if (got - v).abs() > 2 { bad.push(format!("{} ~ {}: {} vs {}", r[0], id, got, v)); }
        }
        let top = r[5].split(' ').next().unwrap_or("").rsplit_once(':').map(|x| x.0).unwrap_or("");
        if !top.is_empty() {
            let mine = g.similar(n, 1);
            if mine.first().map(|x| g.node(x.0).id.as_str()) != Some(top) {
                let gv = g.sim(n, g.look(top).unwrap()); let mv = mine.first().map(|x| x.1).unwrap_or(0);
                if gv.abs_diff(mv) > 1 { bad.push(format!("{} top: {:?} vs {}", r[0], mine.first().map(|x| g.node(x.0).id.clone()), top)); }
            }
        }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn understanding() {
    let (g, _) = setup();
    for r in rows(golden!("understand.tsv")) {
        let u = g.understand(r[0]);
        let got: Vec<String> = u.res.iter().take(3).map(|h| format!("{}:{}", g.node(h.id).id, h.pct())).collect();
        assert_eq!(got.join(" "), r[1], "typed: {}", r[0]);
        assert_eq!(u.unknown.join(" "), *r.get(2).unwrap_or(&""), "unknown in: {}", r[0]);
    }
}

#[test]
fn a_description_leads_back() {
    let (g, _) = setup();
    let mut bad = vec![];
    for r in rows(&roundtrip()) {
        let n = g.look(r[0]).unwrap();
        let d = g.describe(n, 2, &[]);
        let top = g.understand(&d).res.first().map(|h| g.node(h.id).id.clone()).unwrap_or_default();
        if top != *r.get(2).unwrap_or(&"") { bad.push(format!("{}: {} vs {}", r[0], top, r.get(2).unwrap_or(&""))); }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

/// Descriptions another writer made without seeing the files, on which the matching was tuned: what
/// it has learnt must not be lost. How well it does on descriptions it was not tuned on is measured
/// with the example `measure` and written in README.md.
#[test]
fn a_strangers_description_is_understood() {
    let (g, _) = setup();
    let (mut all, mut first, mut three) = (0, 0, 0);
    for r in rows(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/strangers.tsv"))) {
        let n = g.look(r[0]).unwrap_or_else(|| panic!("no concept {}", r[0]));
        let place = g.understand(r[1]).res.iter().position(|h| h.id == n);
        all += 1;
        first += u32::from(place == Some(0));
        three += u32::from(place.is_some_and(|p| p < 3));
    }
    assert!(first * 100 >= all * 80 && three * 100 >= all * 90, "{first} and {three} of {all}");
}

/// What a thing is not says as much as what it is.
#[test]
fn what_is_denied_is_understood() {
    let (g, _) = setup();
    for (line, want) in [
        ("not sharp", "blunt"),
        ("the direction opposite to north", "south"),
        ("a time without war", "peace"),
        ("not married", "single"),
        ("the day after monday", "tuesday"),
        ("the season before winter", "autumn"),
        ("feeling unwell", "sick"),
    ] {
        let u = g.understand(line);
        assert_eq!(u.res.first().map(|h| g.node(h.id).id.as_str()), Some(want), "{line}");
    }
    let (sharp, blunt) = (g.look("sharp").unwrap(), g.look("blunt").unwrap());
    let says = |a, b| g.rels.iter().any(|r| r.a == a && r.r == "opposite" && r.b == b);
    assert!(says(sharp, blunt) && says(blunt, sharp), "a mutual link is written once and holds both ways");
}

fn claims(g: &Graph, w: &World) -> Vec<(Teller, Claim)> {
    let k = |s: &str| g.look(s).unwrap();
    let by = |s: &str| Teller::Person(w.who(s));
    let player = Teller::Person(PLAYER);
    let (boar, hens) = (Subj::One(w.one("fenn_boar")), Subj::One(w.one("ida_hens")));
    vec![
        (by("bran"), Claim::Feat { subj: boar.clone(), key: "size:house".into() }),
        (by("fenn"), Claim::Feat { subj: boar.clone(), key: "size:huge".into() }),
        (Teller::Legend, Claim::Exists { kind: k("dragon"), pol: true }),
        (by("tom"), Claim::Exists { kind: k("dragon"), pol: false }),
        (player, Claim::Feat { subj: hens, key: "moves:flies".into() }),
        (player, Claim::Rel { a: k("king"), r: "lives_in".into(), b: k("capital") }),
        (by("bran"), Claim::Rel { a: k("wolf"), r: "lives_in".into(), b: k("mill") }),
        (player, Claim::Did { target: boar.clone(), instr: None }),
        (player, Claim::Did { target: boar, instr: Some(k("crossbow")) }),
    ]
}

#[test]
fn claims_are_judged() {
    let (g, w) = setup();
    let cs = claims(&g, &w);
    let mut bad = vec![];
    for r in rows(golden!("check.tsv")) {
        let (i, ev, lid): (usize, bool, &str) = (r[0].parse().unwrap(), r[2] == "1", r[3]);
        let (teller, c) = &cs[i];
        let who = w.who(lid);
        let v = g.check(&w, who, *teller, c, ev);
        if v.score.to_string() != r[4] || v.kind.code() != r[5] || v.surprise.s.to_string() != r[6] { bad.push(format!("{} {} ev={}: {} {} {} vs {} {} {}", i, lid, ev, v.score, v.kind.code(), v.surprise.s, r[4], r[5], r[6])); }
        // only the texts with no draw in them: refusals that compare no size
        let size_pick = matches!(c, Claim::Feat { key, .. } if key.starts_with("size:"));
        if v.kind.code() == "rej" && !size_pick {
            let t = g.reply(&w, who, *teller, c, &v, 0);
            if t != r[7] { bad.push(format!("reply {} {}: '{}' vs '{}'", i, lid, t, r[7])); }
        }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn frames() {
    let (g, w) = setup();
    let mut bad = vec![];
    for r in rows(golden!("frames.tsv")) {
        let a = g.look(r[0]).unwrap();
        let rs = g.resolve(a);
        let roles: Vec<String> = rs.roles.iter().map(|z| format!("{}={}", z.role, match z.fixed { Some(f) => g.node(f).id.clone(), None => z.cand.iter().take(3).map(|&c| g.node(c).id.clone()).collect::<Vec<_>>().join("/") })).collect();
        let qa: Vec<String> = g.frame_qa(&w, &rs).into_iter().map(|(q, a)| format!("{q} => {a}")).collect();
        if rs.frame != r[1] || roles.join(" ") != r[3] || qa.join(" | ") != *r.get(4).unwrap_or(&"") { bad.push(format!("{}:\n  {} | {}\n  {} | {}", r[0], roles.join(" "), qa.join(" | "), r[3], r.get(4).unwrap_or(&""))); }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    let hunt = g.resolve(g.look("hunt").unwrap());
    let (notice, reward) = g.quest(&hunt, w.quarry(&hunt).unwrap(), w.name(w.who("fenn"))).unwrap();
    assert_eq!((notice.as_str(), reward), ("WANTED: someone to hunt the fierce boar with a broken tusk, seen in the fields. Bring the tusk as proof. Reward: 58 coins. Ask Fenn.", 58));
}

#[test]
fn prices() {
    let (g, w) = setup();
    for r in rows(golden!("prices.tsv")) {
        let evs: Vec<&str> = if r[1] == "-" { vec![] } else { r[1].split('+').collect() };
        let n = g.look(r[0]).unwrap();
        let p = g.price(n, w.supply(&g, n, &evs).0, evs.contains(&"winter"));
        assert_eq!([p.base, p.chain, p.supply, p.dist, p.season, p.price].map(|x| x.to_string()).join(" "), r[2..8].join(" "), "{} {}", r[0], r[1]);
    }
}

#[test]
fn learning() {
    let (g, _) = setup();
    use worldgraph::understand::Learned;
    assert!(matches!(g.learn("wyrm", "a huge winged lizard that breathes fire"), Learned::Synonym(_, n) if g.node(n).id == "dragon"));
    assert!(matches!(g.learn("snarg", "a big blue dog that eats rocks"), Learned::Proto(..)));
    assert!(matches!(g.learn("boar", "a small pink pig"), Learned::Contradicts(..)));
}

#[test]
fn deterministic_digest() {
    let (a, _) = setup(); let (b, _) = setup();
    assert_eq!(a.digest(), b.digest());
}
