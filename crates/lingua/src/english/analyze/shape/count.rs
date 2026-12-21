//! The count itself: `SHAPE_LINES=<file of lines> SHAPE_OUT=<tsv> cargo test -p lingua --lib shape_count -- --ignored`
//! reads every line with every route switch off (the older readers) and again with them on (the newer route), and writes, for each
//! shape that gave a reading on the old side: `module shape hits same-as-new other-reading-only-old`.

use super::take;
use crate::english::composition::{graph_children, set_graph_children};
use crate::english::dialogue::{message_on, set_message};
use crate::english::graph::{native, set_native};
use crate::english::port::English;
use crate::english::read::{graph_first, set_graph_first};
use crate::english::{scope_pass, set_scope_pass, Engine, LanguageContext, LanguageEngine};
use crate::mcl::Context;
use crate::plan::{LanguagePort, Standing};
use std::collections::BTreeMap;

/// The best message of a line as text (`-` when nothing stands): the port's turn when it stands, else the analysis.
fn best(line: &str, cx: &LanguageContext) -> String {
    let a = Engine.analyze(line, cx);
    let mut out = a.readings.first().filter(|r| r.confidence >= 50).and_then(|r| {
        let (m, lost) = crate::english::speech::heard(r);
        (lost.0.is_empty() && m.validate().is_ok()).then(|| m.spell())
    });
    let turns = English::new(cx).read_turn(line, &Context::default());
    if turns.standing() == Standing::Read {
        let first = turns.turns.iter().flat_map(|t| &t.moves).map(|m| m.meaning.clone()).find(|m| m.validate().is_ok());
        out = first.map(|m| m.spell()).or(out);
    }
    out.unwrap_or_else(|| "-".to_string()).replace(['\t', '\n', '\r'], " ")
}

/// Runs `f` with the five route switches of the shadow tool all on or all off, and puts them back.
fn with_switches(on: bool, f: impl FnOnce() -> String) -> String {
    let was = (graph_first(), native(), graph_children(), message_on(), scope_pass());
    set_graph_first(on);
    set_native(on);
    set_graph_children(on);
    set_message(on);
    set_scope_pass(on);
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    set_graph_first(was.0);
    set_native(was.1);
    set_graph_children(was.2);
    set_message(was.3);
    set_scope_pass(was.4);
    got.unwrap_or_else(|_| "panic".to_string())
}

#[test]
#[ignore = "a measurement: needs SHAPE_LINES and SHAPE_OUT"]
fn shape_count() {
    let (Ok(lines), Ok(out)) = (std::env::var("SHAPE_LINES"), std::env::var("SHAPE_OUT")) else { return };
    let cx = LanguageContext::everything();
    let mut table: BTreeMap<&'static str, (u32, u32, u32)> = BTreeMap::new();
    let mut total = 0u32;
    let mut examples: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for line in std::fs::read_to_string(lines).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()) {
        total += 1;
        take();
        let old = with_switches(false, || best(line, &cx));
        let shapes = take();
        let new = with_switches(true, || best(line, &cx));
        take();
        for s in shapes {
            let row = table.entry(s).or_default();
            row.0 += 1;
            if old == new {
                row.1 += 1;
            } else {
                row.2 += 1;
                let e = examples.entry(s).or_default();
                if e.len() < 3 {
                    e.push(format!("{line} | old {old} | new {new}"));
                }
            }
        }
    }
    let mut text = String::from("module\tshape\thits\tsame-as-new\tother-reading-only-old\n");
    for (name, (hits, same, other)) in &table {
        let (module, shape) = name.split_once('/').unwrap_or(("", name));
        text.push_str(&format!("{module}\t{shape}\t{hits}\t{same}\t{other}\n"));
    }
    text.push_str(&format!("# lines read: {total}\n"));
    for (s, e) in examples {
        for x in e {
            text.push_str(&format!("# only-old {s}: {x}\n"));
        }
    }
    std::fs::write(out, text).unwrap();
}

#[test]
#[ignore = "a probe: PROBE lines split by |"]
fn turn_probe() {
    let cx = LanguageContext::everything();
    for l in std::env::var("PROBE").unwrap_or_default().split('|') {
        println!("TP {l:?} => {:?}", super::turn_message(l, &cx).map(|m| m.spell()));
    }
}
