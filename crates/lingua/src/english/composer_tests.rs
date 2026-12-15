//! The composer against the old realizer, line by line (packet 4L11, second half).
use super::*;

/// The lines the town said, one for each text (names left out); see `composer_matches_the_old_lines`.
const LINES: &str = include_str!("composer_lines.txt");

#[test]
#[ignore = "a probe: prints each line the old realizer says that the composer says otherwise"]
fn composer_probe() {
    let cx = LanguageContext::everything();
    let mut n = 0;
    for line in LINES.lines().filter(|l| !l.is_empty()) {
        let a = Engine.analyze(line, &cx);
        let Some(r) = a.readings.first() else { println!("NOREAD\t{line}"); continue };
        let plan = SpeechPlan { utt: r.utt.clone(), certainty: r.certainty, register: Register::Plain, emoji: false };
        let msg = adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty }).0.spell();
        let old = Engine.realize(&plan, &cx).text;
        match realize::composed(&plan, &cx, Variation::default()) {
            Ok(t) if t == old => {}
            Ok(t) => { n += 1; println!("DIFF\t{line}\told={old}\tnew={t}\n\t{msg}"); }
            Err(g) => { n += 1; println!("GAP\t{line}\told={old}\t{g:?}\n\t{msg}"); }
        }
    }
    println!("{n} differ");
}
