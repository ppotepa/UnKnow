//! Tests of the paraphrase classes (`data/intents.txt`).
use super::*;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

fn first(line: &str) -> Option<Utterance> {
    read::analyze(line, &cx()).readings.into_iter().next().map(|r| r.utt)
}

fn clean(line: &str) -> bool {
    let a = read::analyze(line, &cx());
    !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none()
}

fn kind(u: &Utterance) -> String {
    format!("{:?} {}", u.act, u.content.as_ref().map(|c| format!("{:?}", c.pred)).unwrap_or("-".into()))
}

/// A throwaway: `PROBE='line one|line two' cargo test -p lingua intent_probe -- --ignored --nocapture`.
#[test]
#[ignore]
fn intent_probe() {
    let v = std::env::var("PROBE").unwrap_or_default();
    for l in v.split('|') {
        let m = intents::canonical(l);
        println!("{l:<48} {:?} {:?}", m.as_ref().map(|m| m.name.clone()), m.as_ref().map(|m| m.line.clone()));
        println!("    {}", first(l).map(|u| format!("{} thing={:?}", kind(&u), u.content.map(|c| c.thing))).unwrap_or("none".into()));
    }
}

/// Every class says what its canonical line reads as, and lists at least two examples.
#[test]
fn every_class_has_examples_that_read_as_its_canonical_line() {
    let mut bad: Vec<String> = Vec::new();
    for name in intents::names() {
        let (reads, examples) = intents::spec(name).unwrap();
        if reads.is_empty() || examples.len() < 2 {
            bad.push(format!("class {name}: needs `reads:` and two examples"));
        }
        for e in examples {
            let Some(m) = intents::canonical(e) else {
                bad.push(format!("class {name}: example `{e}` matches no class"));
                continue;
            };
            if m.name != name {
                bad.push(format!("class {name}: example `{e}` went to class {}", m.name));
                continue;
            }
            let (Some(want), true) = (first(&m.line), clean(&m.line)) else {
                bad.push(format!("class {name}: `{}` (for `{e}`) does not read clean", m.line));
                continue;
            };
            if kind(&want) != reads {
                bad.push(format!("class {name}: `{}` reads as {}, not {reads}", m.line, kind(&want)));
            }
            if first(e).as_ref() != Some(&want) {
                bad.push(format!("class {name}: `{e}` does not read as `{}`", m.line));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// A line of no class, and with no spelling to write out, reads exactly as the older reader read it.
#[test]
fn a_line_of_no_class_reads_as_before() {
    let mut seen = 0;
    let extra = ["I like turtles.", "Can I stay here tonight?", "The baker said the bread is ready."];
    for l in super::b2c1::DEV.iter().map(|l| l.text).chain(extra) {
        if intents::canonical(l).is_some() || intents::respelled(l).is_some() {
            continue;
        }
        seen += 1;
        assert_eq!(read::analyze(l, &cx()), read::analyze_plain(l, &cx()), "{l}");
    }
    assert!(seen > 100, "only {seen} lines checked");
}
