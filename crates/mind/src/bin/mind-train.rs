//! The trainer tool of packet 7S4 (outside play): chronicles in, integer weights out.
//!
//! ```text
//! mind-train extract DATA CHRONICLE...        records from chronicles written with --log
//!                                             (run with --person-reward, and --state for the town's reward)
//! mind-train extract-log DATA LOG...          records from `--train-log` files (the real 138 vector)
//! mind-train train DATA WEIGHTS [--seed N] [--epochs N] [--rate RAW]
//! mind-train eval DATA WEIGHTS                score a weights file on the data (all of it)
//! mind-train hash WEIGHTS                     the checksum of a weights file
//! ```
//!
//! Integer only: no floating point anywhere. See `mind::train` for the rule and the formats.

use kernel::Fx;
use mind::train::{evaluate, train, Dataset, Record, Sequence, Settings, Weights};
use mind::{Profile, Topology};
use std::collections::BTreeMap;

/// Where the day's reward terms sit in the 138-long input vector (the needs and feelings summary).
const FEAT_AT: u16 = 104;
const KINDS: [&str; 8] = ["tell", "warn", "avoid", "ask", "post", "request", "offer", "nothing"];
/// The profile the net reads the 138-long vector with (5S2 `read_vector`).
fn profile() -> Profile {
    Profile { inputs: 138, ..Profile::P64 }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        Some("extract") if a.len() >= 3 => extract(&a[1], &a[2..]),
        Some("extract-log") if a.len() >= 3 => extract_log(&a[1], &a[2..]),
        Some("train") if a.len() >= 3 => run_train(&a[1], &a[2], &a[3..]),
        Some("eval") if a.len() == 3 => eval(&a[1], &a[2]),
        Some("hash") if a.len() == 2 => read_weights(&a[1]).map(|w| println!("{:016x}", w.hash())),
        _ => Err("usage: mind-train extract DATA CHRONICLE... | train DATA WEIGHTS [--seed N] [--epochs N] [--rate RAW] | eval DATA WEIGHTS | hash WEIGHTS".into()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(2);
    }
}

fn read_weights(p: &str) -> Result<Weights, String> {
    Weights::decode(&std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| format!("{p}: {}", e.0))
}

fn read_data(p: &str) -> Result<Dataset, String> {
    Dataset::decode(&std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| format!("{p}: {}", e.0))
}

/// One chronicle's numbers: PREWARD terms by (day, name), intents by (name, day), town total by day.
#[derive(Default)]
struct Run {
    prew: BTreeMap<(u32, String), [i32; 6]>,
    total: BTreeMap<(u32, String), i32>,
    intents: Vec<(String, u32, usize)>,
    town: BTreeMap<u32, i32>,
    order: Vec<String>,
}

fn field(w: &str, key: &str) -> Option<i32> {
    w.strip_prefix(key)?.strip_prefix(':')?.parse().ok()
}

fn parse(text: &str) -> Run {
    let mut run = Run::default();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if let Some(p) = w.iter().position(|t| *t == "PREWARD") {
            let (Some(day), Some(name)) = (w.get(p + 1).and_then(|t| field(t, "day")), w.get(p + 2)) else { continue };
            let mut v = [0i32; 6];
            let mut total = None;
            for t in &w[p + 3..] {
                for (i, k) in ["health", "safety", "needs", "goals", "relations", "cost"].iter().enumerate() {
                    if let Some(x) = field(t, k) {
                        v[i] = x;
                    }
                }
                if let Some(x) = field(t, "total") {
                    total = Some(x);
                }
            }
            if let Some(t) = total {
                let name = name.to_string();
                if !run.order.contains(&name) {
                    run.order.push(name.clone());
                }
                run.prew.insert((day as u32, name.clone()), v);
                run.total.insert((day as u32, name), t);
            }
        } else if let Some(p) = w.iter().position(|t| *t == "REWARD") {
            if let (Some(day), Some(t)) = (w.get(p + 1).and_then(|t| field(t, "day")), w.last().and_then(|t| field(t, "total"))) {
                run.town.insert(day as u32, t);
            }
        } else if let Some(p) = w.iter().position(|t| *t == "INTEND") {
            let day = w.iter().find_map(|t| t.strip_prefix('d')?.parse::<u32>().ok());
            let kind = w.get(p + 2).and_then(|k| KINDS.iter().position(|x| x == k));
            if let (Some(day), Some(kind), Some(name)) = (day, kind, w.get(p + 1)) {
                run.intents.push((name.to_string(), day, kind));
            }
        }
    }
    run
}

/// The reward of a day as one number in thousandths: the person's total blended 2 to 1 with the
/// town's total (0..100, times ten) when the chronicle has it.
fn blend(run: &Run, day: u32, name: &str) -> Option<i32> {
    let p = *run.total.get(&(day, name.to_string()))?;
    Some(run.town.get(&day).map_or(p, |t| (2 * p + t * 10) / 3))
}

fn extract(out: &str, files: &[String]) -> Result<(), String> {
    // (run index, person index, record, blended reward)
    let mut raw: Vec<(u32, Vec<(u16, Fx)>, usize, i32)> = Vec::new();
    for (ri, f) in files.iter().enumerate() {
        let run = parse(&std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?);
        for (name, day, kind) in &run.intents {
            let (Some(before), Some(after)) = (run.prew.get(&(*day, name.clone())), blend(&run, day + 1, name)) else { continue };
            let who = run.order.iter().position(|n| n == name).unwrap_or(0) as u32;
            let x: Vec<(u16, Fx)> = before.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, v)| (FEAT_AT + i as u16, Fx(v * 65536 / 100))).collect();
            raw.push((ri as u32 * 256 + who, x, *kind, after));
        }
    }
    if raw.is_empty() {
        return Err("no record: the chronicles need INTEND and PREWARD lines (--person-reward)".into());
    }
    let mean = raw.iter().map(|r| r.3 as i64).sum::<i64>() / raw.len() as i64;
    // Keep the order of the chronicles; one sequence for each person of each run, in first-seen order.
    let mut seqs: BTreeMap<u32, Vec<Record>> = BTreeMap::new();
    for (who, x, kind, c) in raw {
        let reward = Fx(((c as i64 - mean) * 65536 / 200).clamp(-65536, 65536) as i32);
        seqs.entry(who).or_default().push(Record { x, kind: kind as u16, reward });
    }
    let d = Dataset { sequences: seqs.into_iter().map(|(who, records)| Sequence { who, records }).collect() };
    std::fs::write(out, d.encode()).map_err(|e| format!("{out}: {e}"))?;
    println!("{} sequences, {} records, mean blended reward {mean}", d.sequences.len(), d.records());
    Ok(())
}

/// Records from the files `--train-log` wrote (the real 138-long vector and the day's reward):
/// `T p<person> d<day> k<kind> r<reward> <place>:<raw>...`. One sequence for each person of each
/// file, in the order written; rewards centred by their mean over all the files.
fn extract_log(out: &str, files: &[String]) -> Result<(), String> {
    let mut raw: Vec<(u32, Record, i32)> = Vec::new();
    for (ri, f) in files.iter().enumerate() {
        for l in std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?.lines() {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() < 5 || w[0] != "T" {
                continue;
            }
            let num = |t: &str, p: char| t.strip_prefix(p)?.parse::<i64>().ok();
            let (Some(who), Some(kind), Some(r)) = (num(w[1], 'p'), num(w[3], 'k'), num(w[4], 'r')) else { return Err(format!("{f}: bad line {l}")) };
            let mut x = Vec::new();
            for t in &w[5..] {
                let (i, v) = t.split_once(':').ok_or(format!("{f}: bad input {t}"))?;
                x.push((i.parse::<u16>().map_err(|e| e.to_string())?, Fx(v.parse::<i32>().map_err(|e| e.to_string())?)));
            }
            raw.push((ri as u32 * 1024 + who as u32, Record { x, kind: kind as u16, reward: Fx::ZERO }, r as i32));
        }
    }
    if raw.is_empty() {
        return Err("no record: the logs need `T` lines (--train-log)".into());
    }
    let mean = raw.iter().map(|r| r.2 as i64).sum::<i64>() / raw.len() as i64;
    let mut seqs: BTreeMap<u32, Vec<Record>> = BTreeMap::new();
    for (who, mut rec, c) in raw {
        rec.reward = Fx(((c as i64 - mean) * 65536 / 200).clamp(-65536, 65536) as i32);
        seqs.entry(who).or_default().push(rec);
    }
    let d = Dataset { sequences: seqs.into_iter().map(|(who, records)| Sequence { who, records }).collect() };
    std::fs::write(out, d.encode()).map_err(|e| format!("{out}: {e}"))?;
    println!("{} sequences, {} records, mean blended reward {mean}", d.sequences.len(), d.records());
    Ok(())
}

fn run_train(data: &str, out: &str, opts: &[String]) -> Result<(), String> {
    let (mut seed, mut epochs, mut rate) = (1u64, 20u32, 1i32 << 10);
    let mut it = opts.iter();
    while let Some(o) = it.next() {
        let v = it.next().and_then(|v| v.parse::<i64>().ok()).ok_or(format!("{o} wants an integer"))?;
        match o.as_str() {
            "--seed" => seed = v as u64,
            "--epochs" => epochs = v as u32,
            "--rate" => rate = v as i32,
            _ => return Err(format!("unknown option {o}")),
        }
    }
    let (tr, held) = read_data(data)?.split();
    let s = Settings { profile: profile(), seed, epochs, rate: Fx(rate) };
    let (w, curve) = train(&s, &tr);
    let t = Topology::build(s.profile, seed);
    let before = evaluate(&t, seed, &held, t.readout());
    let after = evaluate(&t, seed, &held, &w.prior);
    for (i, c) in curve.iter().enumerate() {
        println!("epoch {i}: train mse {} micro (zero predictor {})", c.mse_micro(), c.zero_micro());
    }
    println!("held out ({} records): mse {} micro before, {} micro after (zero predictor {})", after.records, before.mse_micro(), after.mse_micro(), after.zero_micro());
    std::fs::write(out, w.encode()).map_err(|e| format!("{out}: {e}"))?;
    println!("weights {out} hash {:016x}", w.hash());
    Ok(())
}

fn eval(data: &str, weights: &str) -> Result<(), String> {
    let (d, w) = (read_data(data)?, read_weights(weights)?);
    let t = Topology::with_weights(&w).map_err(|e| e.0)?;
    let s = evaluate(&t, w.seed, &d, t.readout());
    println!("{} records: mse {} micro (zero predictor {})", s.records, s.mse_micro(), s.zero_micro());
    Ok(())
}
