//! The questions of the news, of the talk of the town, of the notice board and of a name given
//! (packet 5L3c, docs/lingua.md 15.9 note 10): lines the older parser cannot read because the concept
//! is one of [`Concept::MORE`] (a listener's vocabulary does not hold it) or because the shape is a
//! relative clause or "called".
//!
//! Each shape is a whole line: every word of it is read, and a line with one word more is not read
//! here, so nothing said is dropped. The concepts are the reader's own, as in [`super::read`]: the
//! ones outside [`Concept::ALL`] are understood always.
//!
//! * News: "What news is there?", "Is there any news?", "What happened?", "What is happening?", "Has
//!   anything happened lately?" (a time, when said, is "now": today, yesterday and a day are not read, for the
//!   answer tells the newest thing held and not the thing of that day).
//! * The talk of the town: "What are people talking about these days?".
//! * The board: "What is on the notice board?" (and "at").
//! * Who needs help: "Do you know anyone who needs a hand?", "Is there anyone who needs help?".
//! * A name given: "What is this place called?", "What are you called?": `Name` with the owner and the
//!   thing asked, as "What is your name?" is read. "the man called Bran" is Bran, as the name says who it is.

use super::lexicon as lex;
use super::token::{tokenize, TK};
use super::*;

/// The line as lower-case words, which of them were written with a capital after the first, and its end mark.
struct Line {
    w: Vec<String>,
    cap: Vec<bool>,
    mark: Option<char>,
}

fn line_of(text: &str) -> Option<Line> {
    let mut l = Line { w: Vec::new(), cap: Vec::new(), mark: None };
    for t in tokenize(text) {
        if l.mark.is_some() && matches!(t.k, TK::Word | TK::Num(_)) {
            return None;
        }
        match t.k {
            TK::Word => {
                l.cap.push(t.cap && !l.w.is_empty());
                l.w.push(t.t);
            }
            TK::Punct(p @ ('.' | '!' | '?')) => l.mark = Some(p),
            _ => return None,
        }
    }
    (!l.w.is_empty()).then_some(l)
}

fn thing(concept: Concept, det: Det) -> Arg {
    Arg::Thing { concept, det, referent: None }
}

fn time_of(w: &[&str]) -> Option<Time> {
    match w {
        [] => Some(Time::None),
        [t] => lex::time_unit(t),
        _ => None,
    }
}

/// A noun group of a determiner and a noun the lexicon spells: "this place", "the inn".
fn noun_group(w: &[&str]) -> Option<Arg> {
    let (det, noun) = match w {
        [d, n] => (match *d {
            "the" => Det::The,
            "this" => Det::This,
            "that" => Det::That,
            "a" | "an" => Det::A,
            _ => return None,
        }, *n),
        _ => return None,
    };
    let (c, plural) = lex::lookup(noun).noun?;
    (!plural && !c.is_verb()).then(|| thing(c, det))
}

fn content(pred: Concept) -> Content {
    Content::new(pred)
}

fn say(act: Act, c: Content) -> Reading {
    Reading { utt: Utterance { act, content: Some(c), cue: None }, confidence: 80, certainty: Certainty::Sure }
}

/// "What happened?", "What is happening?": the thing asked is what happens.
fn happening(time: Time) -> Reading {
    let mut k = content(Concept::Happen);
    k.thing = Arg::Asked;
    k.time = time;
    say(Act::AskWh(Wh::What), k)
}

/// The reading of a line of the shapes above, or none.
fn shape(l: &Line) -> Option<Reading> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let ask = l.mark == Some('?');
    if !ask {
        return None;
    }
    let news = || thing(Concept::News, Det::The);
    let help = || thing(Concept::Help, Det::Bare);
    Some(match w.as_slice() {
        // news
        ["what", "news", "is", "there"] | ["what", "is", "the", "news"] => {
            let mut k = content(Concept::Be);
            k.agent = news();
            k.thing = Arg::Asked;
            say(Act::AskWh(Wh::What), k)
        }
        ["is", "there", "news"] | ["is", "there", "any", "news"] => {
            let mut k = content(Concept::Be);
            k.agent = thing(Concept::News, Det::Bare);
            say(Act::AskIf, k)
        }
        ["what", "happened", rest @ ..] | ["what", "has", "happened", rest @ ..] => happening(time_of(rest)?),
        ["what", "is", "happening", rest @ ..] => {
            let mut r = happening(time_of(rest)?);
            r.utt.content.as_mut()?.ongoing = true;
            r
        }
        ["has" | "did", "anything", "happened" | "happen", rest @ ..] => {
            let mut k = content(Concept::Happen);
            k.thing = Arg::Unknown;
            k.time = time_of(rest)?;
            say(Act::AskIf, k)
        }
        // the talk of the town
        ["what", "are", "people", "talking", "about", rest @ ..] => {
            let mut k = content(Concept::Talk);
            k.agent = thing(Concept::Person, Det::Bare);
            k.thing = Arg::Asked;
            k.time = time_of(rest)?;
            k.ongoing = true;
            say(Act::AskWh(Wh::What), k)
        }
        // the board
        ["what", "is", "on" | "at", "the", "notice board"] => {
            let mut k = content(Concept::Be);
            k.agent = Arg::Asked;
            k.place = thing(Concept::NoticeBoard, Det::The);
            say(Act::AskWh(Wh::What), k)
        }
        // who needs help
        ["do", "you", "know", "anyone" | "someone", "who", "needs", "a", "hand"] | ["do", "you", "know", "anyone" | "someone", "who", "needs", "help"] => {
            let mut k = content(Concept::Need);
            k.agent = Arg::Asked;
            k.thing = help();
            say(Act::AskWh(Wh::Who), k)
        }
        ["is", "there", "anyone" | "someone", "who", "needs", "a", "hand"] | ["is", "there", "anyone" | "someone", "who", "needs", "help"] => {
            let mut k = content(Concept::Need);
            k.agent = thing(Concept::Person, Det::Some);
            k.thing = help();
            say(Act::AskIf, k)
        }
        // a name given
        ["what", "are", "you", "called"] => {
            let mut k = content(Concept::Name);
            k.owner = Arg::Addressee;
            k.thing = Arg::Asked;
            say(Act::AskWh(Wh::What), k)
        }
        ["what", "is", rest @ .., "called"] if !rest.is_empty() => {
            let mut k = content(Concept::Name);
            k.owner = noun_group(rest)?;
            k.thing = Arg::Asked;
            say(Act::AskWh(Wh::What), k)
        }
        _ => return None,
    })
}

/// "the man called Bran" is "Bran": the line with each such noun group replaced by the name, or none
/// when the line has no "called" after a determiner and a noun.
fn without_naming(text: &str) -> Option<String> {
    let toks = tokenize(text);
    let mut out = String::new();
    let mut last = 0;
    let mut i = 0;
    let mut changed = false;
    while i + 3 < toks.len() {
        let is_group = toks[i].k == TK::Word
            && matches!(toks[i].t.as_str(), "the" | "a" | "an")
            && toks[i + 1].k == TK::Word
            && lex::lookup(&toks[i + 1].t).noun.is_some_and(|(c, _)| lex::is_person(c))
            && toks[i + 2].t == "called"
            && toks[i + 3].k == TK::Word
            && toks[i + 3].cap;
        if !is_group {
            i += 1;
            continue;
        }
        let mut j = i + 3;
        while j + 1 < toks.len() && toks[j + 1].k == TK::Word && toks[j + 1].cap {
            j += 1;
        }
        out.push_str(&text[last..toks[i].s]);
        out.push_str(&text[toks[i + 3].s..toks[j].e]);
        last = toks[j].e;
        i = j + 1;
        changed = true;
    }
    out.push_str(&text[last..]);
    changed.then_some(out)
}

/// The reading of a line of the shapes of this file, when it is one of them.
pub fn read(text: &str, cx: &LanguageContext) -> Option<Reading> {
    if let Some(r) = line_of(text).as_ref().and_then(shape) {
        return Some(r);
    }
    // "Where is the man called Bran?": read as "Where is Bran?", when that reads whole
    let plain = without_naming(text)?;
    let a = super::analyze::analyze(&plain, cx);
    if a.unknown.is_empty() && a.unsupported.is_none() && a.class_only.is_empty() && !a.ambiguous_ref {
        a.readings.into_iter().next()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::lexicon::{LEX, TIME_UNITS, UNITS};

    fn cx() -> LanguageContext {
        LanguageContext::everything()
    }

    fn read_of(line: &str) -> Reading {
        Engine.analyze(line, &cx()).readings.into_iter().next().unwrap_or_else(|| panic!("no reading of {line:?}"))
    }

    /// What a speaker who has every concept says of the reading.
    fn said(r: &Reading) -> String {
        let mut all = cx();
        all.says = Concept::every();
        all.says.sort();
        Engine.realize(&SpeechPlan { utt: r.utt.clone(), certainty: r.certainty, register: Register::Plain, emoji: false }, &all).text
    }

    /// One table: the units the tokenizer joins are the entries of `LEX` that hold a space and the times of `TIME_UNITS`.
    #[test]
    fn the_units_are_the_tables_spelled_with_a_space() {
        let mut from_tables: Vec<&str> = Vec::new();
        for l in LEX {
            for s in l.w.iter().chain(l.alt.iter()).chain(l.alt_pl.iter()) {
                if s.contains(' ') {
                    from_tables.push(s);
                }
            }
        }
        from_tables.extend(TIME_UNITS.iter().map(|(w, _)| *w));
        from_tables.sort_unstable();
        let mut units: Vec<&str> = UNITS.to_vec();
        units.sort_unstable();
        assert_eq!(units, from_tables);
    }

    #[test]
    fn a_unit_is_read_before_its_words() {
        let toks: Vec<String> = tokenize("What is on the notice board?").into_iter().map(|t| t.t).collect();
        assert_eq!(toks, ["what", "is", "on", "the", "notice board", "?"]);
        let t = tokenize("Two notice boards.");
        assert_eq!((t[1].t.as_str(), t[1].s, t[1].e), ("notice boards", 4, 17));
        // "board" alone is the notice board, "notice" alone is not joined
        let r = read_of("Where is the board?");
        assert!(format!("{:?}", r.utt.content).contains("NoticeBoard"));
        assert_eq!(tokenize("I notice it.").len(), 4);
        // the composer writes the unit from the same entry, and it is read back as the same thing
        let r = read_of("What is on the notice board?");
        assert_eq!(said(&r), "What is at the notice board?");
        assert_eq!(read_of(&said(&r)).utt, r.utt);
        assert_eq!(lex::noun_word(Concept::NoticeBoard, false), "notice board");
        assert_eq!(lex::noun_word(Concept::NoticeBoard, true), "notice boards");
        assert_eq!(lex::lookup("notice boards").noun, Some((Concept::NoticeBoard, true)));
    }

    #[test]
    fn the_questions_of_the_news_are_read() {
        let is = |line: &str, act: Act, pred: Concept| {
            let r = read_of(line);
            assert_eq!(r.utt.act, act, "{line}");
            assert_eq!(r.utt.content.as_ref().map(|c| c.pred), Some(pred), "{line}");
            assert!(r.confidence >= 50, "{line}");
            r
        };
        is("What news is there?", Act::AskWh(Wh::What), Concept::Be);
        is("Is there any news?", Act::AskIf, Concept::Be);
        is("What happened?", Act::AskWh(Wh::What), Concept::Happen);
        is("What happened lately?", Act::AskWh(Wh::What), Concept::Happen);
        is("What is happening?", Act::AskWh(Wh::What), Concept::Happen);
        is("Has anything happened lately?", Act::AskIf, Concept::Happen);
        let r = is("What are people talking about these days?", Act::AskWh(Wh::What), Concept::Talk);
        assert_eq!(r.utt.content.as_ref().map(|c| (c.time.clone(), c.thing.clone())), Some((Time::Now, Arg::Asked)));
        is("What is on the notice board?", Act::AskWh(Wh::What), Concept::Be);
        is("Do you know anyone who needs a hand?", Act::AskWh(Wh::Who), Concept::Need);
        is("Is there anyone who needs help?", Act::AskIf, Concept::Need);
    }

    #[test]
    fn a_name_given_is_read_as_the_name() {
        for (line, owner) in [
            ("What is this place called?", Arg::Thing { concept: Concept::Place, det: Det::This, referent: None }),
            ("What is the inn called?", Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None }),
            ("What are you called?", Arg::Addressee),
        ] {
            let r = read_of(line);
            let c = r.utt.content.as_ref().unwrap();
            assert_eq!((r.utt.act, c.pred, &c.owner, &c.thing), (Act::AskWh(Wh::What), Concept::Name, &owner, &Arg::Asked), "{line}");
        }
        // "the man called Bran" is Bran
        let r = read_of("Where is the man called Bran?");
        assert_eq!(r.utt.content.as_ref().map(|c| c.agent.clone()), Some(Arg::Name("Bran".into())));
        // "nearby" is the quality near
        let r = read_of("Is there an inn nearby?");
        let c = r.utt.content.as_ref().unwrap();
        assert_eq!((c.quality, &c.agent), (Some(Quality::Near), &Arg::Thing { concept: Concept::Inn, det: Det::A, referent: None }));
    }

    #[test]
    fn a_line_with_a_word_more_is_not_taken_whole() {
        for line in ["What happened to the bread?", "What are people talking about with Bran?", "What news is there from the farm?", "What is the news today?"] {
            let a = Engine.analyze(line, &cx());
            let named = a.readings.first().is_some_and(|r| r.confidence >= 50 && a.unknown.is_empty() && a.unsupported.is_none());
            assert!(!named || shape(&line_of(line).unwrap()).is_none(), "{line}: {a:?}");
        }
    }

    /// Each reading of this file's survives the legend and back: nothing is lost on the way to MCL.
    #[test]
    fn the_readings_go_to_mcl_and_back() {
        for line in [
            "What news is there?",
            "What happened?",
            "Has anything happened lately?",
            "What are people talking about these days?",
            "Do you know anyone who needs a hand?",
        ] {
            let r = read_of(line);
            let (m, lost) = adapt::reading_to_mcl(&r);
            assert!(lost.0.is_empty(), "{line}: {lost:?} {m:?}");
            let (plan, lost) = adapt::mcl_to_plan(&m);
            assert!(lost.0.is_empty(), "{line}: back {lost:?}");
            let back = plan.unwrap_or_else(|| panic!("{line}: no plan"));
            assert_eq!(back.utt.act, r.utt.act, "{line}");
            // MCL has no bare plural: "people" comes back with an article; and the tense of a construction's verb, which its
            // content leaves to the frame, comes back as the time
            let bare = |c: Option<Content>| {
                c.map(|mut c| {
                    c.time = if c.time == Time::Now { Time::None } else { c.time };
                    if let Arg::Thing { det, .. } = &mut c.agent {
                        *det = Det::Bare;
                    }
                    c
                })
            };
            assert_eq!(bare(back.utt.content), bare(r.utt.content), "{line}");
        }
    }
}
