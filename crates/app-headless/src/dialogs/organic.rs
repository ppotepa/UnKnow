//! The organic-speech measure: plays a generated run (`gen.rs`), judges every answer with the oracle of its intent
//! (`oracle.rs`) and writes the table intent x metric, the thread table, the memory table, the 30 worst exchanges
//! and a blind sample for the owner.
//!
//! Metrics per intent (all over the lines the intent's oracle judges: opening, follow-up, topic change, asked twice):
//! - pass: the oracle held (the answer holds the fact the world says);
//! - dead: no answer, "I don't know.", "Come again?", "No thanks." with no reason;
//! - rep: the resident said the same wording (after hiding their own facts) to the same intent again; lower is better;
//! - var: how many different wordings the six residents together give, per resident (different characters, different words);
//! - init: the answer asks back or adds a second sentence;
//! - score: 100 * (0.5 pass + 0.2 (1 - dead) + 0.1 (1 - rep) + 0.1 var + 0.1 init).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::io::{Error, Result};
use std::path::PathBuf;

use super::gen::{self, Generated, VARIANTS};
use super::judge;
use super::oracle::{self, Probe, Verdict};
use super::play::{Kind, Played};
use super::scenario::{Step, Suite};
use super::{report, sample, write};

#[derive(Clone, Debug)]
pub struct Ex {
    pub scenario: String,
    pub turn: usize,
    pub variant: usize,
    pub intent: usize,
    pub kind: &'static str,
    /// The fact told in a memory thread (name, trade, origin), else empty.
    pub fact: String,
    pub line: String,
    pub answer: String,
    pub verdict: Verdict,
    pub dead: bool,
    #[allow(dead_code)] // kept for the lab output
    pub silent: bool,
    pub init: bool,
    pub skeleton: String,
    pub asleep: bool,
    /// The group of the wrap the line was made with, none for a bare line.
    pub group: Option<&'static str>,
    /// The bare line the wrap was put round.
    pub base: String,
}

fn night(at: u64) -> bool {
    let h = (at % 86_400) / 3_600;
    h >= 22 || h < 5
}

fn initiative(a: &str) -> bool {
    a.contains('?') || a.matches(['.', '!']).count() >= 2
}

/// Judges every line said in the plays; `plays` follow `gen.scenarios` one for one.
pub fn evaluate(gen: &Generated, plays: &[Played]) -> Vec<Ex> {
    let mut out = Vec::new();
    for (gs, p) in gen.scenarios.iter().zip(plays) {
        let mut said: Vec<usize> = Vec::new();
        for (i, t) in p.turns.iter().enumerate() {
            if t.kind == Kind::Say {
                said.push(i);
            }
        }
        let mut answers: Vec<String> = Vec::new();
        for (k, ti) in said.iter().enumerate() {
            let Some(m) = gs.metas.get(k) else { break };
            let t = &p.turns[*ti];
            let answer = t.answers.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" ");
            let before = m.prev.and_then(|j| answers.get(j)).map(String::as_str).filter(|s| !s.is_empty());
            let before_line = m.prev.and_then(|j| said.get(j)).map(|ti| p.turns[*ti].line.as_str());
            let verdict = oracle::check(m.oracle, &Probe { facts: &p.facts, slots: &m.slots, at: t.at, answer: &answer, before, before_line });
            let silent = answer.is_empty();
            let kinds: Vec<_> = t.answers.iter().map(|a| a.kind).collect();
            let asleep = silent && t.reach == "Ignored" && night(t.at);
            out.push(Ex {
                scenario: p.scenario.name.clone(),
                turn: t.n,
                variant: gs.variant,
                intent: m.intent,
                kind: m.kind,
                fact: m.slots.get("fact").cloned().unwrap_or_default(),
                line: t.line.clone(),
                dead: silent || oracle::dead_reply(t.read.as_ref().map(|r| r.act), &kinds, &answer),
                silent,
                init: initiative(&answer),
                skeleton: oracle::skeleton(&p.facts, &answer),
                verdict,
                answer: answer.clone(),
                asleep,
                group: m.group,
                base: m.base.clone(),
            });
            answers.push(answer);
        }
    }
    out
}

#[derive(Default, Clone, Debug)]
struct Row {
    n: usize,
    pass: usize,
    dead: usize,
    init: usize,
    /// Per variant: the skeletons said.
    by_variant: BTreeMap<usize, Vec<String>>,
}

impl Row {
    fn add(&mut self, e: &Ex) {
        self.n += 1;
        self.pass += usize::from(e.verdict.pass());
        self.dead += usize::from(e.dead);
        self.init += usize::from(e.init);
        self.by_variant.entry(e.variant).or_default().push(e.skeleton.clone());
    }
    fn rate(&self, x: usize) -> f64 {
        if self.n == 0 { 0.0 } else { x as f64 / self.n as f64 }
    }
    /// Share of answers that repeat an earlier wording of the same resident.
    fn rep(&self) -> f64 {
        let (mut all, mut distinct) = (0, 0);
        for v in self.by_variant.values() {
            all += v.len();
            distinct += v.iter().collect::<BTreeSet<_>>().len();
        }
        if all == 0 { 0.0 } else { (all - distinct) as f64 / all as f64 }
    }
    /// How many of the six residents say it in a wording of their own: distinct commonest wordings over residents with answers.
    fn var(&self) -> f64 {
        let mut top: BTreeSet<&String> = BTreeSet::new();
        for v in self.by_variant.values() {
            let mut c: BTreeMap<&String, usize> = BTreeMap::new();
            for s in v {
                *c.entry(s).or_default() += 1;
            }
            if let Some((s, _)) = c.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))) {
                top.insert(s);
            }
        }
        if self.by_variant.is_empty() { 0.0 } else { top.len() as f64 / self.by_variant.len() as f64 }
    }
    fn score(&self) -> f64 {
        100.0 * (0.5 * self.rate(self.pass) + 0.2 * (1.0 - self.rate(self.dead)) + 0.1 * (1.0 - self.rep()) + 0.1 * self.var() + 0.1 * self.rate(self.init))
    }
}

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

/// The report, in Markdown.
pub fn markdown(gen: &Generated, exs: &[Ex], profile: &str, seed: u64, n: usize) -> String {
    let mut o = String::new();
    let live: Vec<&Ex> = exs.iter().filter(|e| !e.asleep).collect();
    let asleep = exs.len() - live.len();
    let _ = writeln!(o, "### Profile `{profile}` (seed {seed}, n {n}): {} lines said, {asleep} skipped (the resident asleep)\n", live.len());
    // Per intent: the lines its own oracle judges.
    let judged = |e: &&&Ex| matches!(e.kind, "open" | "follow" | "change" | "twice");
    let mut rows: BTreeMap<usize, Row> = BTreeMap::new();
    for e in live.iter().filter(judged) {
        rows.entry(e.intent).or_default().add(e);
    }
    let _ = writeln!(o, "| intent | group | oracle | n | pass | dead | rep | var | init | score |\n|---|---|---|---|---|---|---|---|---|---|");
    let mut scores: Vec<(usize, f64)> = Vec::new();
    let mut total = Row::default();
    let mut groups: BTreeMap<&str, (f64, usize)> = BTreeMap::new();
    for (i, it) in gen.intents.iter().enumerate() {
        let r = rows.get(&i).cloned().unwrap_or_default();
        let s = r.score();
        scores.push((i, s));
        let g = groups.entry(it.group.as_str()).or_default();
        g.0 += s;
        g.1 += 1;
        let _ = writeln!(o, "| {} | {} | {:?} | {} | {} | {} | {} | {:.2} | {} | {:.0} |", it.id, it.group, it.oracle, r.n, pct(r.rate(r.pass)), pct(r.rate(r.dead)), pct(r.rep()), r.var(), pct(r.rate(r.init)), s);
        total.n += r.n;
        total.pass += r.pass;
        total.dead += r.dead;
        total.init += r.init;
    }
    let mean = scores.iter().map(|s| s.1).sum::<f64>() / scores.len().max(1) as f64;
    let _ = writeln!(o, "\n**Total score {mean:.1} of 100** (mean of {} intents). All lines: pass {}, dead {}, init {} of {}.\n", scores.len(), pct(total.rate(total.pass)), pct(total.rate(total.dead)), pct(total.rate(total.init)), total.n);
    let _ = writeln!(o, "| group | intents | mean score |\n|---|---|---|");
    for (g, (s, k)) in &groups {
        let _ = writeln!(o, "| {g} | {k} | {:.1} |", s / *k as f64);
    }
    // Thread shapes.
    let _ = writeln!(o, "\n| thread shape | n | pass | dead | note |\n|---|---|---|---|---|");
    for kind in ["open", "follow", "ellipsis", "change", "twice"] {
        let mut r = Row::default();
        for e in live.iter().filter(|e| e.kind == kind) {
            r.add(e);
        }
        let note = if kind == "twice" {
            let (mut same, mut all) = (0, 0);
            let mut by: BTreeMap<&str, Vec<&Ex>> = BTreeMap::new();
            for e in live.iter().filter(|e| matches!(e.kind, "open" | "twice")) {
                by.entry(e.scenario.as_str()).or_default().push(e);
            }
            for v in by.values() {
                for w in v.windows(2) {
                    if w[1].kind == "twice" && w[0].line == w[1].line {
                        all += 1;
                        same += usize::from(w[0].answer == w[1].answer);
                    }
                }
            }
            format!("the same text again to the same question: {} of {all}", same)
        } else {
            String::new()
        };
        let _ = writeln!(o, "| {kind} | {} | {} | {} | {note} |", r.n, pct(r.rate(r.pass)), pct(r.rate(r.dead)));
    }
    // By wrap: the judged lines said bare, and in each group of wraps.
    let _ = writeln!(o, "\n| wrap | n | pass | dead |\n|---|---|---|---|");
    for g in std::iter::once("bare").chain(gen::GROUPS) {
        let mut r = Row::default();
        for e in live.iter().filter(judged).filter(|e| e.group.unwrap_or("bare") == g) {
            r.add(e);
        }
        let _ = writeln!(o, "| {g} | {} | {} | {} |", r.n, pct(r.rate(r.pass)), pct(r.rate(r.dead)));
    }
    // Memory.
    let _ = writeln!(o, "\n| memory: the player tells, then asks | n per cell | in the same talk | after 1 hour | the next day |\n|---|---|---|---|---|");
    for fact in ["name", "trade", "origin"] {
        let cell = |kind: &str| {
            let mut r = Row::default();
            for e in live.iter().filter(|e| e.kind == kind && e.fact == fact) {
                r.add(e);
            }
            (r.n, pct(r.rate(r.pass)))
        };
        let (a, b, c) = (cell("memory-same"), cell("memory-1h"), cell("memory-day"));
        let _ = writeln!(o, "| {fact} | {} | {} | {} | {} |", a.0, a.1, b.1, c.1);
    }
    // By resident.
    let _ = writeln!(o, "\n| resident | n | pass | dead |\n|---|---|---|---|");
    for (vi, v) in VARIANTS.iter().enumerate() {
        let mut r = Row::default();
        for e in live.iter().filter(judged).filter(|e| e.variant == vi) {
            r.add(e);
        }
        let _ = writeln!(o, "| {} | {} | {} | {} |", v.label, r.n, pct(r.rate(r.pass)), pct(r.rate(r.dead)));
    }
    // Worst intents and worst exchanges.
    scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let _ = writeln!(o, "\nWorst intents: {}.", scores.iter().take(5).map(|(i, s)| format!("{} ({s:.0})", gen.intents[*i].id)).collect::<Vec<_>>().join(", "));
    let rank: BTreeMap<usize, usize> = scores.iter().enumerate().map(|(r, (i, _))| (*i, r)).collect();
    let mut bad: Vec<&Ex> = live.iter().copied().filter(|e| !e.verdict.pass()).collect();
    let severity = |e: &Ex| usize::from(!e.dead) + usize::from(e.kind == "memory-same" || e.kind == "memory-1h" || e.kind == "memory-day") * 2;
    let mix = |e: &Ex| e.scenario.bytes().fold(e.turn as u64 + 1469598103934665603, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211));
    bad.sort_by_key(|e| (rank.get(&e.intent).copied().unwrap_or(usize::MAX), severity(e), mix(e)));
    let _ = writeln!(o, "\n#### The 30 worst exchanges (worst intents first, at most 2 each)\n\n| # | intent | resident | you | answer | why |\n|---|---|---|---|---|---|");
    let mut per: BTreeMap<usize, usize> = BTreeMap::new();
    let mut shown = 0;
    for e in bad {
        let c = per.entry(e.intent).or_default();
        if *c >= 2 {
            continue;
        }
        *c += 1;
        shown += 1;
        let why = if let Verdict::Fail(w) = &e.verdict { w.clone() } else { String::new() };
        let name = gen.intents.get(e.intent).map_or(e.kind.to_string(), |i| i.id.clone());
        let _ = writeln!(o, "| {shown} | {name} | {} | {} | {} | {} |", VARIANTS[e.variant].label, e.line.replace('|', "/"), if e.answer.is_empty() { "(silence)".into() } else { e.answer.replace('|', "/") }, why.replace('|', "/"));
        if shown == 30 {
            break;
        }
    }
    o
}

/// One line per exchange, for reading and diffing.
pub fn tsv(gen: &Generated, exs: &[Ex]) -> String {
    let mut o = String::from("scenario\tturn\tresident\tintent\tkind\tpass\tdead\tline\tanswer\twhy\twrap\tbase\n");
    for e in exs {
        let name = gen.intents.get(e.intent).map_or("memory".to_string(), |i| i.id.clone());
        let why = if let Verdict::Fail(w) = &e.verdict { w.as_str() } else { "" };
        let wrap = e.group.unwrap_or("-");
        let _ = writeln!(o, "{}\t{}\t{}\t{name}\t{}\t{}\t{}\t{}\t{}\t{why}\t{wrap}\t{}", e.scenario, e.turn, e.variant, e.kind, e.verdict.pass(), e.dead, e.line, e.answer, e.base);
    }
    o
}

pub fn suite_of(gen: &Generated) -> Suite {
    Suite { name: "organic".into(), scenarios: gen.scenarios.iter().map(|g| g.scenario.clone()).collect() }
}

/// Plays every scenario on a profile, on all the cores: each scenario has a town of its own, so the order of playing changes nothing.
fn play_all(suite: &Suite, profile: &str) -> std::result::Result<Vec<Played>, String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(suite.scenarios.len().max(1));
    let mut done: Vec<(usize, std::result::Result<Played, String>)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Some(sc) = suite.scenarios.get(i) else { break };
                        mine.push((i, super::play::play(sc, profile).map(|mut p| {
                            judge::judge(&mut p);
                            p
                        })));
                    }
                    mine
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("a scenario panicked")).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

pub fn lines_said(gen: &Generated) -> usize {
    gen.scenarios.iter().map(|g| g.scenario.steps.iter().filter(|s| matches!(s, Step::Say(..))).count()).sum()
}

/// The invariance measure (`dialogs --invariance --intents FILE --seed S --n N [--profile P] [--out DIR]`). For a sample of
/// base lines the bare line and each of its wraps are said, each in a talk of its own with the same resident, seed and hour;
/// the answers are compared (`oracle::invariant`). Writes `invariance.tsv` and the table `invariance.report.md`.
pub fn invariance(mut args: Vec<String>) -> Result<()> {
    let take = crate::run_options::take_word;
    let out_dir = PathBuf::from(take(&mut args, "--out")?.unwrap_or_else(|| "dialogs-out".into()));
    let intents_path = take(&mut args, "--intents")?.ok_or_else(|| Error::other("--invariance needs --intents FILE"))?;
    let seed: u64 = take(&mut args, "--seed")?.map_or(Ok(1), |s| s.parse()).map_err(|_| Error::other("--seed needs a number"))?;
    let n: usize = take(&mut args, "--n")?.map_or(Ok(40), |s| s.parse()).map_err(|_| Error::other("--n needs a count"))?;
    let profile = take(&mut args, "--profile")?.unwrap_or_else(|| "dev-talk".into());
    let text = std::fs::read_to_string(&intents_path)?;
    let intents = gen::parse_intents(&text).map_err(|e| Error::other(format!("{intents_path}: {e}")))?;
    let facts = VARIANTS.iter().map(|v| gen::facts_of(v, &profile)).collect::<std::result::Result<Vec<_>, String>>().map_err(Error::other)?;
    let samples = gen::invariance_sample(&intents, &facts, seed, n);
    let (scenarios, who) = gen::invariance_scenarios(&samples);
    let plays = play_all(&Suite { name: "invariance".into(), scenarios }, &profile).map_err(Error::other)?;
    // The answer of each talk, and the verdict of the oracle of its base line's intent.
    let judged: Vec<(String, Verdict)> = plays
        .iter()
        .zip(&who)
        .map(|(p, (b, _))| {
            let s = &samples[*b];
            let said = p.turns.iter().find(|t| t.kind == Kind::Say);
            let answer = said.map_or(String::new(), |t| t.answers.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" "));
            let probe = Probe { facts: &p.facts, slots: &s.slots, at: said.map_or(0, |t| t.at), answer: &answer, before: None, before_line: None };
            let verdict = oracle::check(intents[s.intent].oracle, &probe);
            (answer, verdict)
        })
        .collect();
    let mut base_row = vec![0; samples.len()];
    for (k, (b, g)) in who.iter().enumerate() {
        if *g == "base" {
            base_row[*b] = k;
        }
    }
    let mut rows: Vec<(&str, bool)> = Vec::new();
    let mut tsv = String::from("group\tbase\twrap\tbase answer\twrap answer\tbase pass\twrap pass\tagree\n");
    for (k, (b, g)) in who.iter().enumerate() {
        if *g == "base" {
            continue;
        }
        let s = &samples[*b];
        let (ba, bv) = &judged[base_row[*b]];
        let (va, vv) = &judged[k];
        let ok = oracle::invariant(g, ba, va, bv, vv);
        let line = s.wraps.iter().find(|w| w.0 == *g).map_or("", |w| w.1.as_str());
        let _ = writeln!(tsv, "{g}\t{}\t{line}\t{ba}\t{va}\t{}\t{}\t{ok}", s.text, bv.pass(), vv.pass());
        rows.push((*g, ok));
    }
    let table = report::invariance(&rows);
    write(&out_dir, "invariance.tsv", &tsv)?;
    write(&out_dir, "invariance.report.md", &table)?;
    print!("{table}");
    eprintln!("{} wraps of {n} base lines (seed {seed}, {profile}); written to {}", rows.len(), out_dir.display());
    Ok(())
}

pub fn main(mut args: Vec<String>) -> Result<()> {
    let take = crate::run_options::take_word;
    let out_dir = PathBuf::from(take(&mut args, "--out")?.unwrap_or_else(|| "dialogs-out".into()));
    let intents_path = take(&mut args, "--intents")?.ok_or_else(|| Error::other("--generate needs --intents FILE"))?;
    let seed: u64 = take(&mut args, "--seed")?.map_or(Ok(1), |s| s.parse()).map_err(|_| Error::other("--seed needs a number"))?;
    let n: usize = take(&mut args, "--n")?.map_or(Ok(2000), |s| s.parse()).map_err(|_| Error::other("--n needs a count"))?;
    let sample_n: usize = take(&mut args, "--sample")?.map_or(Ok(0), |s| s.parse()).map_err(|_| Error::other("--sample needs a count"))?;
    let profiles: Vec<String> = take(&mut args, "--profile")?.map_or(vec!["dev-talk".to_string()], |p| p.split(',').map(str::to_string).collect());
    let verify = args.iter().any(|a| a == "--verify");
    let text = std::fs::read_to_string(&intents_path)?;
    let intents = gen::parse_intents(&text).map_err(|e| Error::other(format!("{intents_path}: {e}")))?;
    let generated = gen::generate(intents, seed, n, "dev-talk").map_err(Error::other)?;
    let suite = suite_of(&generated);
    eprintln!("generated {} scenarios, {} lines for {n} intent lines", suite.scenarios.len(), lines_said(&generated));
    let mut parsed: Vec<(String, report::Parsed)> = Vec::new();
    let mut md = String::new();
    for prof in &profiles {
        let mut plays = play_all(&suite, prof).map_err(Error::other)?;
        for p in &mut plays {
            judge::judge(p);
        }
        let transcript = report::transcript("organic", prof, &plays);
        if verify {
            let mut again = play_all(&suite, prof).map_err(Error::other)?;
            for p in &mut again {
                judge::judge(p);
            }
            if report::transcript("organic", prof, &again) != transcript {
                return Err(Error::other(format!("not deterministic: two runs on {prof} differ")));
            }
            eprintln!("organic on {prof}: the second run is the same text");
        }
        let exs = evaluate(&generated, &plays);
        let t = write(&out_dir, &format!("organic.{prof}.transcript.txt"), &transcript)?;
        write(&out_dir, &format!("organic.{prof}.lines.tsv"), &tsv(&generated, &exs))?;
        md.push_str(&markdown(&generated, &exs, prof, seed, n));
        md.push('\n');
        parsed.push((t.to_string_lossy().to_string(), report::parse(&transcript)));
    }
    write(&out_dir, "organic.report.md", &md)?;
    print!("{md}");
    if sample_n > 0 {
        let (show, key) = sample(&parsed, sample_n, seed);
        write(&out_dir, "organic.sample.txt", &show)?;
        write(&out_dir, "organic.sample.key.txt", &key)?;
        eprintln!("sample of {sample_n} written to {}", out_dir.join("organic.sample.txt").display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const THREE: &str = "intent job group=identity oracle=trade\nt What is your job?\nt What do you do?\nf And how long?\n\
intent name group=identity oracle=name\nt What is your name?\nt Who are you?\n\
intent price group=commerce oracle=price\nt How much is {good}?\nt What does {good} cost?\n";


    mod slow {
        use super::*;

        #[test]
        fn three_intents_generate_and_play_the_same_twice() {
            let run = || {
                let g = gen::generate(gen::parse_intents(THREE).unwrap(), 5, 18, "dev-talk").unwrap();
                let mut plays = play_all(&suite_of(&g), "dev-talk").unwrap();
                for p in &mut plays {
                    judge::judge(p);
                }
                // Every line the scenario has the player say is a turn the lab played through `Life::say`, the route a typed line
                // takes in the game; setup steps (waits) are other turns and are not counted as speech.
                let said: usize = plays.iter().map(|p| p.turns.iter().filter(|t| t.kind == Kind::Say).count()).sum();
                assert!(lines_said(&g) > 0 && said >= lines_said(&g), "{said} player turns for {} generated lines", lines_said(&g));
                let t = report::transcript("organic", "dev-talk", &plays);
                let exs = evaluate(&g, &plays);
                (g.scenarios.iter().map(|s| format!("{:?}", s.scenario.steps)).collect::<Vec<_>>(), t, markdown(&g, &exs, "dev-talk", 5, 18))
            };
            let mut both = golden::par(vec![(), ()], |()| run());
            let b = both.pop().unwrap();
            let a = both.pop().unwrap();
            assert_eq!(a.0, b.0, "the generator is deterministic");
            assert_eq!(a.1, b.1, "the played text is the same");
            assert_eq!(a.2, b.2, "the report is the same");
            assert!(a.2.contains("| job |") && a.2.contains("Total score"), "{}", a.2);
            assert!(a.0.len() > VARIANTS.len(), "memory scenarios are there as well");
        }
    }
}
