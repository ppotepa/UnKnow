//! Loading the corpora: the development corpus out of its source file, and the baseline read sentence by sentence.

use super::*;

/// The lines of the development corpus in file order, as `(D001, text)`. Each line is a `l(` call
/// with eight string literals: set, function, construction, text, act, predicate, meaning, reply.
/// No literal holds an escaped quote, so a plain scan of the quotes reads them; a line that does
/// not hold exactly eight is an error, not skipped.
pub fn dev_corpus(source: &str) -> io::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for line in source.lines().filter(|l| l.starts_with("    l(")) {
        let mut strings: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut inside = false;
        for c in line.chars() {
            match (c, inside) {
                ('"', true) => {
                    strings.push(std::mem::take(&mut cur));
                    inside = false;
                }
                ('"', false) => inside = true,
                (c, true) => cur.push(c),
                _ => {}
            }
        }
        if strings.len() != 8 || inside {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("not a corpus line: {line}")));
        }
        let text = strings.swap_remove(3);
        out.push((format!("D{:03}", out.len() + 1), text));
    }
    Ok(out)
}

/// Each sentence of the baseline: id, the sentence, read or unread, its act, and the MCL of its
/// best reading (`lost:` after it when the conversion lost something, or alone when there is no reading).
pub(crate) fn read_corpus(tsv: &str, cx: &LanguageContext) -> Vec<String> {
    let mut out = Vec::new();
    let (mut read, mut total) = (0, 0);
    let sentences: Vec<&str> = tsv.lines().skip(1).map(|row| row.split('\t').nth(1).unwrap_or("")).collect();
    let analyses = par::map(&sentences, |s| Engine.analyze(s, cx));
    for (i, (sentence, analysis)) in sentences.iter().zip(analyses).enumerate() {
        total += 1;
        let (is_read, act, mcl) = match analysis.readings.first() {
            None => (false, "-".to_string(), "lost: no reading".to_string()),
            Some(r) => {
                let (m, lost) = reading_to_mcl(r);
                let mut text = m.spell();
                if !lost.0.is_empty() {
                    text = format!("{text} lost: {}", lost.0.join(", "));
                }
                (r.confidence >= READ_AT, format!("{:?}", r.utt.act), text)
            }
        };
        read += usize::from(is_read);
        let state = if is_read { "read" } else { "unread" };
        out.push(format!("S{:03} | {sentence} | {state} | {act} | {mcl}", i + 1));
    }
    out.push(format!("read {read} of {total}"));
    out
}
