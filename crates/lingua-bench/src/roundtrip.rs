//! The round trip: each composed example read back and labelled `same`, `content-same` or `differs:`.

use super::*;

/// Each composed example read back, with one label: `same` (both ways `covers`, the mcl compare);
/// `content-same` (the same once the head's `c:` and `s:` are set aside: the act, the nodes and the
/// attributes agree); or `differs:` with the first word where the two parts, measured with `c:` and
/// `s:` set aside, so that the line names the real loss. The content count includes the same lines.
pub(crate) fn round_trip_lines(examples: &[Example], cx: &LanguageContext) -> Vec<String> {
    let mut out = Vec::new();
    let (mut same, mut content, mut total) = (0, 0, 0);
    let said: Vec<(&Example, &String)> = examples.iter().filter_map(|ex| ex.composed.as_ref().ok().map(|t| (ex, t))).collect();
    let analyses = par::map(&said, |(_, text)| Engine.analyze(text, cx));
    for ((ex, text), analysis) in said.into_iter().zip(analyses) {
        total += 1;
        let original = ex.msg.canonical();
        let back = analysis.readings.first().map(|r| reading_to_mcl(r).0);
        let back_text = back.as_ref().map_or_else(|| "none".to_string(), Message::spell);
        let exact = back.as_ref().is_some_and(|b| original.covers(b) && b.covers(&original));
        let label = if exact {
            same += 1;
            content += 1;
            "same".to_string()
        } else {
            match &back {
                None => "differs: no reading of the text".to_string(),
                Some(b) => {
                    let (x, y) = (content_only(&original), content_only(b));
                    if x.covers(&y) && y.covers(&x) {
                        content += 1;
                        "content-same".to_string()
                    } else {
                        format!("differs: {}", first_difference(&x.spell(), &y.spell()))
                    }
                }
            }
        };
        out.push(format!("{} | {text} | {label} | back: {back_text}", ex.id));
    }
    out.push(format!("same {same} of {total} composed; same in content (same included) {content} of {total}"));
    out
}

/// The message with the head's `c:` and `s:` made the same on both sides, so that what remains
/// is its act, its nodes and their attributes.
fn content_only(m: &Message) -> Message {
    Message { certainty: Certainty::Sure, source: Source::None, ..m.clone() }
}

/// The first word where two spelled messages part, as `word N: wanted "X", read back "Y"`.
fn first_difference(wanted: &str, got: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (wanted.split_whitespace().collect(), got.split_whitespace().collect());
    for i in 0..a.len().max(b.len()) {
        if a.get(i) != b.get(i) {
            let x = a.get(i).map_or("(end)".to_string(), |w| format!("\"{w}\""));
            let y = b.get(i).map_or("(end)".to_string(), |w| format!("\"{w}\""));
            return format!("word {}: wanted {x}, read back {y}", i + 1);
        }
    }
    "the same words, but not the same meaning".to_string()
}
