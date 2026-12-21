use super::super::b2c1::{is_read, DEV};
use super::super::{Engine, LanguageContext, LanguageEngine};
use super::*;
use std::collections::BTreeMap;

const EXAMPLES: &str = include_str!("../../../../../docs/mcl-examples.txt");

/// Lowest count of corpus lines whose reading converts with nothing lost.
const LOSSLESS_FLOOR: usize = 110;
/// Lowest count of worked examples that give a plan.
const PLAN_FLOOR: usize = 50;

fn examples() -> Vec<Message> {
    let mut v = Vec::new();
    for line in EXAMPLES.lines() {
        if let Some(r) = line.strip_prefix("mcl: ") {
            v.push(r);
        } else if let Some((_, r)) = line.split_once(" msg: ") {
            v.push(r);
        }
    }
    v.into_iter().map(|t| Message::parse(t).unwrap()).collect()
}

fn table(title: &str, counts: &BTreeMap<&'static str, usize>) {
    println!("{title}");
    for (k, n) in counts {
        println!("  {k:<16}{n}");
    }
}

#[test]
fn every_corpus_reading_converts() {
    let cx = LanguageContext::everything();
    let (mut read, mut lossless, mut fallbacks) = (0, 0, 0);
    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut back_same = 0;
    for line in DEV {
        if !is_read(line) {
            continue;
        }
        let a = Engine.analyze(line.text, &cx);
        let r = a.readings.first().unwrap();
        let (m, lost) = reading_to_mcl(r);
        read += 1;
        assert_eq!(m.validate(), Ok(()), "{}\n{}", line.text, m.spell());
        assert_eq!(Message::parse(&m.spell()).unwrap(), m, "{}", line.text);
        if lost.0.contains(&"not convertible") {
            fallbacks += 1;
            println!("NOT CONVERTIBLE {:?} {:?}", line.text, r.utt);
        }
        if lost.0.is_empty() {
            lossless += 1;
            // Lossless: the plan that comes back has the same act and event.
            if let (Some(p), _) = mcl_to_plan(&m) {
                let same_pred = match (&p.utt.content, &r.utt.content) {
                    (Some(x), Some(y)) => x.pred == y.pred,
                    (None, None) => true,
                    _ => false,
                };
                back_same += usize::from(same_pred && p.utt.act == r.utt.act);
            }
        }
        for l in &lost.0 {
            *by_kind.entry(*l).or_default() += 1;
        }
    }
    table("LOSSES READING TO MCL (each time)", &by_kind);
    println!("read {read}, lossless {lossless}, not convertible {fallbacks}, back with the same act and predicate {back_same}");
    assert!(read >= 140, "{read}");
    assert!(lossless >= LOSSLESS_FLOOR, "{lossless} lines convert with nothing lost");
    assert!(fallbacks <= read / 10, "{fallbacks} readings gave no valid message");
}

#[test]
fn mcl_to_plan_on_the_examples() {
    let all = examples();
    let (mut plans, mut none) = (0, 0);
    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut why_none: BTreeMap<&'static str, usize> = BTreeMap::new();
    for m in &all {
        let (plan, lost) = mcl_to_plan(m);
        match plan {
            Some(_) => plans += 1,
            None => {
                none += 1;
                *why_none.entry(lost.0.first().copied().unwrap_or("?")).or_default() += 1;
            }
        }
        for l in &lost.0 {
            *by_kind.entry(*l).or_default() += 1;
        }
        assert!(plan.is_some() || !lost.0.is_empty(), "no plan and no reason: {}", m.spell());
    }
    table("LOSSES MCL TO PLAN (each time)", &by_kind);
    table("NO PLAN, FIRST REASON", &why_none);
    println!("examples {}, plans {plans}, none {none}", all.len());
    assert_eq!(all.len(), 92);
    assert!(plans >= PLAN_FLOOR, "{plans} plans");
}

#[test]
fn a_plan_comes_back_as_the_same_reading() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Do you have any bread?", &cx);
    let r = a.readings.first().unwrap();
    let (m, lost) = reading_to_mcl(r);
    assert!(m.validate().is_ok(), "{}", m.spell());
    let (plan, _) = mcl_to_plan(&m);
    let plan = plan.expect("a plan");
    assert_eq!(plan.utt.act, r.utt.act, "lost {lost:?}");
    assert_eq!(plan.utt.content.as_ref().map(|c| c.pred), r.utt.content.as_ref().map(|c| c.pred));
    // A greeting is an act with nothing to say.
    let a = Engine.analyze("Hello!", &cx);
    let (m, lost) = reading_to_mcl(a.readings.first().unwrap());
    assert_eq!(m.act, mcl::Act::Greet);
    assert!(lost.0.is_empty());
    // Praise is an act of the English side too: a plan, and nothing lost. An act it has no word for gives no plan.
    let praise = Message::parse("mcl1 Praise sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert_eq!(mcl_to_plan(&praise).0.map(|p| p.utt.act), Some(Act::Praise));
    let comfort = Message::parse("mcl1 Comfort sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert_eq!(mcl_to_plan(&comfort), (None, Lost(vec!["act"])));
}
