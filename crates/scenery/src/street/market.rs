//! The market stall: posts, a counter, a cloth roof, the wares of a trade and something set down beside it.
use super::cloth::{dye_of, roof_cloth, Roof, DYE, TRADES, VALANCE};
use super::parts::{kept, pick, wood, worn};
use super::thing;
use super::vessels::{basket_at, crate_box, sack_at, small_cask, Basket, Sack};
use super::wares::{wares, Stall};
use crate::goods::{on_top, plank};
use crate::kinds::{range, Choice, Kind};
use solid::math::{clamp, noise, round};
use solid::mesh;
use solid::{BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, Turn, Val};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn stall(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let trade = pick(r, d.s("trade"), &TRADES);
    // without a choice the colour goes by the seed
    let seed = if d.n("seed") != 0.0 { d.n("seed") } else { 1.0 };
    let colour = if d.s("colour") == "any" { DYE[((seed * 5.0 + 1.0) % 6.0) as usize].0 } else { d.s("colour") };
    let weave = pick(r, d.s("weave"), &["striped", "striped", "plain", "edged"]);
    let front = pick(r, d.s("front"), &["boards", "drape", "planks"]);
    let valance = *r.of(&VALANCE);
    let wide = d.n("wide") * r.within(0.93, 1.08);
    let (deep, high) = (0.9, 0.86);
    let tone = *r.of(&["oak", "pine", "weathered"]);
    let w = wood(k, tone, 0.3);
    let edge = worn(k, "pine", 0.3);
    let dk = wood(k, "dark", 0.3);
    let px = wide / 2.0 - 0.05;
    let (zf, zb) = (0.08, -0.58);
    let hb = r.within(2.36, 2.66);
    let hf = hb - r.within(0.18, 0.44);
    let along_z = BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() };
    for s in [-1.0, 1.0] {
        let lean = s * px + r.within(-0.025, 0.025);
        k.beam("post", dk, [s * px, 0.0, zf], [lean, hf, zf], 0.075, 0.075, along_z);
        let lean = s * px + r.within(-0.025, 0.025);
        k.beam("post", dk, [s * px, 0.0, zb], [lean, hb, zb], 0.075, 0.075, along_z);
        k.beam("side", dk, [s * px, hf - 0.04, zf], [s * px, hb - 0.04, zb], 0.05, 0.05, BeamOpt { over: 0.06, ..BeamOpt::default() });
        k.beam("brace", dk, [s * px, 0.2, 0.36], [s * px, high - 0.1, zb + 0.03], 0.03, 0.05, BeamOpt::default());
        k.beam("leg", dk, [s * px, 0.0, 0.4], [s * px, high - 0.06, 0.4], 0.07, 0.07, along_z);
    }
    let over = BeamOpt { over: 0.08, ..BeamOpt::default() };
    k.beam("front rail", dk, [-px, hf - 0.05, zf], [px, hf - 0.05, zf], 0.05, 0.05, over);
    k.beam("back rail", dk, [-px, hb - 0.05, zb], [px, hb - 0.05, zb], 0.05, 0.05, over);
    for i in 0..3 {
        let x = r.within(-0.015, 0.015);
        let long = wide + 0.08 + r.within(-0.05, 0.04);
        let shift = r.next() * 5.0;
        plank(k, w, edge, [x, high - 0.05, (f64::from(i) - 1.0) * deep / 3.0], [long, 0.05, deep / 3.0 - 0.008], 0.0, shift);
    }
    let zs = deep / 2.0 - 0.035;
    if front == "boards" {
        let n = round(wide / 0.22);
        for i in 0..n as usize {
            let bw = (wide - 0.19) / n;
            let col = *r.of(&["#86633f", "#6e5034", "#93714a"]);
            let mat = wood(k, col, 0.2);
            let y = r.within(0.05, 0.12);
            let z = zs + r.within(-0.004, 0.004);
            let tall = high - 0.11 - r.within(0.02, 0.09);
            let turn = r.within(-1.0, 1.0);
            k.block("skirt", mat, [(i as f64 - (n - 1.0) / 2.0) * bw, y, z], [bw - 0.014, tall, 0.02], BoxOpt { turn: Turn::Y(turn), ..BoxOpt::default() });
        }
    } else if front == "planks" {
        for i in 0..4 {
            let x = r.within(-0.02, 0.02);
            let turn = r.within(-0.4, 0.4);
            let shift = r.next() * 5.0;
            plank(k, w, edge, [x, 0.1 + f64::from(i) * 0.18, zs], [wide - 0.1, 0.15, 0.025], turn, shift);
        }
    } else {
        let others: Vec<&str> = DYE.iter().map(|c| c.0).filter(|&c| c != colour).collect();
        let name = *r.of(&others);
        // the hem's material is made after the drape that names it
        let hem = Arc::new(AtomicUsize::new(0));
        let named = hem.clone();
        let folds = mesh::tex(move |u, v, q| {
            q.l += (noise(u * 5.0, v * 2.0) - 0.5) * 0.2;
            if v > 0.5 && v < 0.56 {
                q.m = named.load(Ordering::Relaxed);
            }
        });
        let mat = kept(k, dye_of(name), Stuff::Cloth, folds, &format!("drape{name}"));
        hem.store(kept(k, "#d6c6a0", Stuff::Cloth, None, "hem"), Ordering::Relaxed);
        let drape = |t: f64, u: f64| [(u - 0.5) * (wide - 0.06), high - 0.04 - t * (0.62 + 0.03 * (u * 17.0).sin()), deep / 2.0 + 0.012 + (u * PI * 14.0).sin() * 0.028 * t];
        k.sheet("drape", mat, 5, 24, drape, SheetOpt::default());
    }
    k.block("shelf", w, [0.0, 0.3, -0.08], [wide - 0.18, 0.03, deep - 0.34], BoxOpt::default());
    let z1 = r.within(0.2, 0.32);
    let sag = 0.03 + 0.14 * d.n("sag") / 100.0 * r.within(0.6, 1.4);
    roof_cloth(k, r, Roof { cw: wide + 0.22, z0: zb - 0.1, z1, y0: hb + 0.09, y1: hf + 0.02, sag, col: colour, weave, valance, season });
    let cols = clamp(round(wide / 0.7), 3.0, 4.0) as usize;
    wares(trade, k, r, &Stall { y: high, px, w, edge, dk, hf, zb, zf, span: wide - 0.16, stock: d.n("stock"), cols });
    // what stands beside it, unless the description says `aside: no` where there is no room
    if d.is("aside", "no") {
        return;
    }
    let side = if r.is(0.5) { 1.0 } else { -1.0 };
    let what = *r.of(&["crate", "sack", "barrel", "basket", "crate", "sack"]);
    let z = r.within(-0.2, 0.25);
    let turn = r.within(-25.0, 25.0);
    k.at([side * (wide / 2.0 + 0.33), 0.0, z], turn, |k| match what {
        "sack" => {
            let tall = r.within(0.6, 0.75);
            let open = r.is(0.4);
            let col = *r.of(&["#b19870", "#a58a60", "#bca57e"]);
            sack_at(k, r, tall, 0.2, Sack { fill: 0.85, open, what: "#c7a557", col });
        }
        "barrel" => small_cask(k, r, 0.22, 0.66),
        "basket" => {
            basket_at(k, 0.24, 0.3, Basket { oval: 1.1, handle: "ears", col: "#96713f" });
            if season == "winter" {
                on_top(k, r, season, [0.0, 0.3, 0.0], 0.3, 0.3, None);
            }
        }
        _ => {
            crate_box(k, r, 0.46, 0.36, 0.3, false);
            if r.is(0.6) {
                let x = r.within(-0.04, 0.04);
                let turn = r.within(-20.0, 20.0);
                k.at([x, 0.3, 0.0], turn, |k| crate_box(k, r, 0.38, 0.3, 0.24, false));
            }
            on_top(k, r, season, [0.0, 0.56, 0.0], 0.3, 0.24, None);
        }
    });
}

/// Adds the kinds of this file, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    let colours: Vec<&'static str> = std::iter::once("any").chain(DYE.iter().map(|d| d.0)).collect();
    let trades: Vec<&'static str> = std::iter::once("any").chain(TRADES).collect();
    all.push(thing(
        "stall",
        "Market stall",
        vec![range("wide", "Width", 2.4, 1.6, 3.4, 0.1), range("sag", "Sag of the awning", 50.0, 0.0, 100.0, 1.0), range("stock", "Stock", 75.0, 20.0, 100.0, 1.0)],
        vec![c("trade", "Trade", &trades), c("colour", "Awning", &colours), c("weave", "Weave", &["any", "striped", "plain", "edged"]), c("front", "Counter front", &["any", "boards", "drape", "planks"])],
        stall,
        true,
    ));
}
