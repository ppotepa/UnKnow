//! The chart reader: English read by constructions that are data (`languages/en/`, docs/lingua.md 20.7).
//! The engine that compiles the description and runs the chart is the crate `grammar`; this module gives the words
//! of a line their token classes, reads a meaning off a parse and names what is wrong with a line.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use grammar::{Grammar, Lex, Outcome, Parse, Token};

use super::{Analysis, LanguageContext, Reading};
use crate::mcl::Message;
use crate::plan::{Standing, TurnReadings};
use classes::{classify, has, Word};
use verdict::{Kind, Slot, Trouble, Verdict};

pub use grammar::{Exhausted, SearchBudget, SearchWork};

pub mod classes;
pub mod verdict;

mod acts;
mod complete;
pub(in crate::english) mod defaults;
mod meaning;
mod priced;
mod pronoun;
mod relation;
mod noted;
mod search;
mod shape;
pub mod why;
pub(in crate::english) mod bind;
pub use bind::{native, set_native};
pub(crate) use bind::generic;

pub use complete::complete;
pub(super) use shape::read_first;
pub(super) use complete::near;
pub use search::{Alt, Note, Tie, Touch};
pub(super) use search::{tie_of, Watching};
#[cfg(test)]
pub(super) use search::with_budget;
#[allow(unused_imports)]
pub(crate) use search::{listener_turn, turn, turn_stop};
pub use search::{set_turn_account, turn_account};
use noted::{run, run_alternatives};
pub(in crate::english) use noted::{alternatives_noted, expectation_noted, parse_noted};
use search::{budget, note, spend, watched};

#[cfg(test)]
mod grammar_text_tests;
#[cfg(test)]
mod inventory;
#[cfg(test)]
mod shape_check_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod turn_tests;

/// The grammar of English, as the text the build writes (`grammar.txt` of the package, `OUT_DIR/en/`).
const GRAMMAR: &str = include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt"));

/// The most words (not counting the end of the line) a line may have to be given to the chart.
pub(super) const MAX_WORDS: usize = 24;

/// The grammar compiled from [`GRAMMAR`], once for the process.
static COMPILED: OnceLock<Option<Grammar>> = OnceLock::new();

thread_local! {
    /// Whether this thread reads with the chart reader.
    static ON: Cell<bool> = const { Cell::new(true) };
    /// The grammar this thread reads with, when [`load`] gave one.
    static LOADED: RefCell<Option<Grammar>> = const { RefCell::new(None) };
    /// How many times this thread changed its grammar: what is kept of a grammar is stale when the number moved.
    static CHANGED: Cell<u64> = const { Cell::new(0) };
}

/// What the grammar makes of a line, for looking at it (the chat lab).
pub struct View {
    pub verdict: verdict::Verdict,
    /// The construction of the parse used.
    pub construction: Option<String>,
    /// Its message as the reader hears it (`speech::heard`), spelled as MCL.
    pub message: Option<String>,
    /// The classes that could come next where the chart stopped.
    pub expected: Vec<String>,
    /// Each word with its classes.
    pub classes: Vec<(String, Vec<String>)>,
}

/// The switch of this thread: with it off the chart reader reads nothing.
pub fn set_enabled(on: bool) {
    ON.with(|e| e.set(on));
}

/// Whether the chart reader is on (it is, by default).
pub fn enabled() -> bool {
    ON.with(|e| e.get())
}

/// From now on this thread reads with this grammar text; the number of its constructions.
pub fn load(src: &str) -> Result<usize, String> {
    let g = prepare(src)?;
    let n = g.constructions().len();
    install(Some(g));
    Ok(n)
}

/// A grammar text compiled and checked, ready for [`install`]; nothing changes on the thread.
pub(super) fn prepare(src: &str) -> Result<Grammar, String> {
    let g = Grammar::compile(src)?;
    bind::check(&g)?;
    Ok(g)
}

/// Makes the grammar the one this thread reads with; none gives back the compiled-in one.
pub(super) fn install(g: Option<Grammar>) {
    LOADED.with(|l| *l.borrow_mut() = g);
    CHANGED.with(|c| c.set(c.get() + 1));
}

/// Whether this thread reads with a grammar [`load`] gave and not with the compiled-in one.
pub(super) fn is_loaded() -> bool {
    LOADED.with(|l| l.borrow().is_some())
}

/// The number of the grammar this thread reads with: another number is another grammar.
pub(super) fn generation() -> u64 {
    CHANGED.with(|c| c.get())
}

/// Runs `f` on the grammar of this thread (the one [`load`] gave, else the English one); none when the grammar
/// does not compile.
pub(super) fn with_grammar<R>(f: impl FnOnce(&Grammar) -> R) -> Option<R> {
    if LOADED.with(|l| l.borrow().is_some()) {
        return LOADED.with(|l| l.borrow().as_ref().map(f));
    }
    // A recipe of the bundled grammar that its compiler refuses is a fault of the data: debug builds and tests stop on
    // it, a release build reads on without that recipe (docs/lingua.md 22.22).
    COMPILED
        .get_or_init(|| {
            let g = Grammar::compile(GRAMMAR).ok();
            if let Some(g) = &g {
                debug_assert!(bind::check(g).is_ok(), "{:?}", bind::check(g));
            }
            g
        })
        .as_ref()
        .map(f)
}

/// Whether the chart grammar is written with the word.
pub(super) fn grammar_has_word(word: &str) -> bool {
    with_grammar(|g| g.has_literal(word)).unwrap_or(false)
}

/// The indices of the classes of a word that the chart gives the grammar, in order. A word of the table of function
/// words is no name, though the lexicon takes it for one at the start of a line ("Where is the inn?"), so its name
/// class is left out.
pub(super) fn given(w: &Word) -> Vec<usize> {
    let table = classes::rows().iter().any(|r| r.word == w.text);
    w.cls.iter().enumerate().filter(|(_, c)| !(table && c.class == "NAME")).map(|(i, _)| i).collect()
}

/// The classes of a word that the grammar knows, each with its index in the word and its id in the grammar.
pub(super) fn known(g: &Grammar, w: &Word) -> Vec<(usize, u16)> {
    given(w).into_iter().filter_map(|i| g.class(w.cls[i].class).map(|id| (i, id))).collect()
}

/// The tokens of the words for the chart: one reading for each class the grammar knows, tagged with the index of
/// the class in the word.
pub(super) fn tokens(g: &Grammar, words: &[Word]) -> Vec<Token> {
    words
        .iter()
        .map(|w| Token {
            text: w.text.clone(),
            lex: known(g, w)
                .into_iter()
                .map(|(i, class)| {
                    let c = &w.cls[i];
                    let feats = c.feats.iter().filter_map(|f| g.feat(f)).fold(0, |a, b| a | b);
                    Lex { class, feats, penalty: c.penalty, tag: i as u32 }
                })
                .collect(),
        })
        .collect()
}

pub(super) use meaning::fill_line;

/// The words of a line that are not its end.
fn content_words(words: &[Word]) -> usize {
    words.iter().filter(|w| !has(w, "END")).count()
}

/// The byte span of the words past the limit, when a line has more than [`MAX_WORDS`] content words: it starts at
/// the first byte of content word number `MAX_WORDS + 1` and ends at the end of the text. The words are counted as
/// the guards count them ([`content_words`]), so the public entry and the guards agree on what is too long.
pub(crate) fn over_limit(text: &str) -> Option<(usize, usize)> {
    // The content words of `classify` are exactly the word and number tokens (its end words come from the marks, which
    // are not counted), so the tokens are counted without the lexical classes and the names of several words. A
    // contraction is several tokens with one span, as it is several words for the guards.
    use super::token::{tokenize, TK};
    let past = tokenize(text).into_iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).nth(MAX_WORDS)?;
    Some((past.s, text.len()))
}

/// The words as written, without the end of the line.
fn said_of(words: &[Word]) -> Vec<String> {
    words.iter().filter(|w| !has(w, "END")).map(|w| w.orig.clone()).collect()
}

/// The analysis of one reading of the chart: as `recall::analysis_in` gives one.
/// The reading of a line by the chart, when a construction completes and means something.
pub fn read(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    read_with_gaps(text, cx, &[])
}


/// The bytes of the words a parse covers (the whole text when its tree does not say).
fn span_of(p: &Parse, words: &[Word], text: &str) -> (usize, usize) {
    let root = p.tree.nodes.first();
    let from = root.and_then(|n| words.get(n.from)).map(|w| w.span.0);
    let to = root.and_then(|n| words.get(n.to.checked_sub(1)?)).map(|w| w.span.1);
    match (from, to) {
        (Some(a), Some(b)) if a <= b => (a, b),
        _ => (0, text.len()),
    }
}

/// The readings of the parses at the best rank, with the construction, cost and span of each, merged only where the
/// messages are equal. `rewrite` says a parse at that rank is a rewrite, which stays with the compatibility reader.
/// With `unsaid` a reading that carries a phrase the table gives no role is left out, as `read_with_gaps` leaves it out.
fn collect(g: &Grammar, parses: &[Parse], words: &[Word], text: &str, cx: &LanguageContext, unsaid: bool) -> (Vec<Alt>, bool) {
    let mut rank = None;
    let mut rewrite = false;
    let mut alts: Vec<Alt> = Vec::new();
    for parse in parses {
        if rank.is_some_and(|rank| rank != parse.penalty) {
            break;
        }
        let mut more = Vec::new();
        match meaning::of_with_alternatives(g, parse, words, text, cx, Some(&mut more)) {
            Ok(meaning::Meaning::Reading(reading, message)) => {
                if unsaid && super::attach::declared_unsaid(&message, text, 0).is_some() {
                    continue;
                }
                rank = Some(parse.penalty);
                for (reading, message) in std::iter::once((reading, message)).chain(more) {
                    if !alts.iter().any(|known| known.message == message) {
                        let construction = g.constructions()[parse.construction].name.clone();
                        alts.push(Alt { construction, cost: parse.penalty, span: span_of(parse, words, text), reading, message });
                    }
                }
            }
            Ok(meaning::Meaning::Line(_)) => {
                rewrite = true;
                rank = Some(parse.penalty);
            }
            Ok(meaning::Meaning::Nothing) | Err(_) => {}
        }
    }
    (alts, rewrite)
}

/// What the readings of a composed child are, and whether the search that gave them was complete.
#[derive(Default)]
pub(super) struct Children {
    pub readings: Vec<Alt>,
    /// Why the search was cut short, with the work it did; none when it finished.
    pub incomplete: Option<(Exhausted, SearchWork)>,
    /// A rewrite stood at the best rank.
    pub rewrite: bool,
}

/// The readings at the best rank of a composed child, with the cause when the search was cut short. Equal messages are
/// merged and nothing else is: the construction, cost and span of each reading stay.
pub(super) fn child_search(text: &str, cx: &LanguageContext) -> Children {
    if !enabled() || !super::frame::enabled() {
        return Children::default();
    }
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return Children::default();
    }
    with_grammar(|g| {
        let out = run_alternatives(g, text, &words);
        if out.incomplete {
            return Children { incomplete: out.cause.map(|c| (c, out.work)), ..Children::default() };
        }
        let (readings, rewrite) = collect(g, &out.parses, &words, text, cx, false);
        Children { readings, incomplete: None, rewrite }
    })
    .unwrap_or_default()
}

/// Keep meanings at the best successful sentence rank for a composed child.
/// A rewrite stays with the compatibility reader. None when the search was cut short.
pub(super) fn child_readings(text: &str, cx: &LanguageContext) -> Option<Vec<super::Reading>> {
    let mut found = child_search(text, cx);
    if found.incomplete.is_some() || (found.rewrite && !found.readings.is_empty()) {
        return None;
    }
    // a shape that is read first is what the line alone is read by ("Where can I find the smith?"), so its reading stands alone
    let first = with_grammar(|g| {
        let named = |name: &str| (0..g.constructions().len()).any(|c| shape::is_first(g, c) && g.constructions()[c].name == name);
        found.readings.iter().position(|alt| named(&alt.construction))
    })
    .flatten();
    if let Some(at) = first {
        found.readings = vec![found.readings.swap_remove(at)];
    }
    Some(found.readings.into_iter().map(|alt| alt.reading).collect())
}

/// Notes the other readings the chart gives at the cost of the reading `read_with_gaps` takes, and the cause when it
/// cannot list them all. The reading taken stays the same: only what stood beside it is no longer lost.
fn note_ties(g: &Grammar, text: &str, words: &[Word], cx: &LanguageContext, winner: &Parse, reading: &Reading, message: &Message) {
    // a diagnostic: it spends none of the turn's account, so the reading taken is the same with or without a watch
    search::diagnostic(|| note_ties_in(g, text, words, cx, winner, reading, message));
}

fn note_ties_in(g: &Grammar, text: &str, words: &[Word], cx: &LanguageContext, winner: &Parse, reading: &Reading, message: &Message) {
    let out = run_alternatives(g, text, words);
    let (mut alts, _) = collect(g, &out.parses, words, text, cx, true);
    alts.retain(|alt| alt.cost == winner.penalty);
    if !alts.iter().any(|alt| alt.message == *message) {
        let construction = g.constructions()[winner.construction].name.clone();
        let first = Alt { construction, cost: winner.penalty, span: span_of(winner, words, text), reading: reading.clone(), message: message.clone() };
        alts.insert(0, first);
    }
    if let Some(tie) = tie_of(text, alts) {
        note(Note::Tie(tie));
    }
}

/// The port's standing on a whole line. The rule is [`TurnReadings::standing`] in `plan`; this name stays for the
/// callers that read it from the chart reader, and does not keep a copy of it.
pub fn standing(reading: &TurnReadings) -> Standing {
    reading.standing()
}

/// The work of the chart on a line, first-only and then with its alternatives, under this thread's budget: what the
/// budgets are measured against (B03D). None for a line over the word limit, which the chart is never asked about.
pub fn measure(text: &str) -> Option<(SearchWork, SearchWork)> {
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return None;
    }
    with_grammar(|g| {
        let t = tokens(g, &words);
        let first = g.parse_searched(&t, &budget());
        spend(first.work, first.cause);
        let all = g.parse_alternatives_within(&t, &budget());
        spend(all.work, all.cause);
        (first.work, all.work)
    })
}

/// The spans of the line's words a parse reads as words the construction itself is written with ("runs" of "Who runs the mill?").
fn written(p: &grammar::Parse, words: &[Word]) -> Vec<(usize, usize)> {
    p.tree.nodes.iter().filter_map(|n| n.leaf.as_ref()).filter(|l| l.lex.is_none() && !l.unknown).map(|l| words[l.token].span).collect()
}

/// The reading of the line by a construction that covers it whole. A word nobody knows (`unknown`) is no gap where the construction
/// is itself written with it. A relational noun has no stand-alone concept: its lexical entry is evidence only when the chart
/// supplies the required event and roles.
pub(super) fn read_with_gaps(text: &str, cx: &LanguageContext, unknown: &[(usize, usize)]) -> Option<Analysis> {
    // The chart builds its clauses with the frame reader: with that reader off (the older parsers alone), so is this one.
    if !enabled() || !super::frame::enabled() {
        return None;
    }
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return None;
    }
    with_grammar(|g| {
        let out = run(g, text, &words).outcome;
        for p in &out.parses {
            let own = written(p, &words);
            let gaps: Vec<_> = unknown.iter().filter(|span| !own.contains(span)).collect();
            let required = match gaps.as_slice() {
                [] => None,
                [&(start, end)] => match text.get(start..end).and_then(|w| classes::relation_noun(&w.to_ascii_lowercase())) {
                    Some(rel) => Some(rel),
                    None => continue,
                },
                _ => continue,
            };
            match meaning::of(g, p, &words, text, cx) {
                Ok(meaning::Meaning::Reading(r, m)) => {
                    // The chart reads prepositions with no table: a phrase the table gives a role the deed's view cannot
                    // carry is not read as a place here, as the older parser does not read it (docs/lingua.md section 21).
                    if super::attach::declared_unsaid(&m, text, 0).is_some() { continue; }
                    if let Some(rel) = required {
                        let Some(crate::mcl::Node::Ev { concept, roles, .. }) = m.nodes.first() else { continue };
                        if !crate::mcl::legend::name_of(*concept).eq_ignore_ascii_case(rel.event)
                            || !roles.iter().any(|r| r.0 == rel.head_role)
                            || !roles.iter().any(|r| r.0 == rel.complement_role) { continue; }
                    } else {
                        // The reading taken is the first the chart gives; the others at its cost are noted, not erased.
                        if watched() {
                            note_ties(g, text, &words, cx, p, &r, &m);
                        }
                    }
                    let mut r = r;
                    priced::fill(&mut r, cx);
                    let mut a = Analysis::from_reading(r);
                    a.marks.extend(bind::degree_marks(&words));
                    return Some(a);
                }
                Ok(meaning::Meaning::Line(line)) => {
                    if required.is_some() { continue; }
                    if let Some(a) = super::read::analyze_canonical(text, &line, cx) {
                        return Some(a);
                    }
                }
                Ok(meaning::Meaning::Nothing) | Err(_) => {}
            }
        }
        None
    })
    .flatten()
}

/// What is wrong with a line, given how it was heard. A line that its best reading (of confidence 50 or more) gives
/// as a formula (no content), or a line the formula table lists ("Nice to meet you.": the reader gives it a meeting,
/// and the chart has no frame for it), is not wrong; a line a parse reads is not wrong; otherwise the chart names the
/// open slot or the word that stops it. The meanings are made with the whole vocabulary, as the reader knows it.
pub fn trouble(text: &str, heard: &Analysis) -> Option<Trouble> {
    if heard.readings.first().is_some_and(|r| r.confidence >= 50 && (r.utt.content.is_none() || super::formula::formula(text).is_some())) {
        return None;
    }
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return None;
    }
    let cx = LanguageContext::everything();
    with_grammar(|g| {
        let found = run(g, text, &words);
        // A search that was cut short says nothing about the line: it is not blamed for it.
        if found.cause.is_some() {
            return None;
        }
        let out = found.outcome;
        if out.parses.is_empty() {
            return unfinished(&words, &out);
        }
        let mut unknown = None;
        let mut needs = None;
        for p in &out.parses {
            match meaning::of(g, p, &words, text, &cx) {
                // a shape read first vouches for a line only by reading it: where its recipe does not fit the words it says nothing
                Ok(meaning::Meaning::Nothing) if shape::is_first(g, p.construction) => {}
                Ok(_) => return None,
                Err(meaning::Fail::Unknown { token, class }) => {
                    unknown.get_or_insert((token, class));
                }
                // Only a verb that is not said without an object, with nothing after it, is a line cut short: other roles
                // left unsaid are how people talk ("Can I borrow an axe?", "I ate.").
                Err(meaning::Fail::Needs { verb, need, bare, obj }) => {
                    if obj && bare != meaning::Bare::No {
                        needs.get_or_insert((verb, need, bare == meaning::Bare::Nothing));
                    }
                }
                Err(meaning::Fail::NoMeaning) => {}
                // Readings that differ in meaning are a tie for the caller, not trouble of the line.
                Err(meaning::Fail::Conflict(_)) => {}
            }
        }
        // A word is asked about only when the reader does not know it either and it is the only one: the chart's own
        // table is smaller than the vocabulary ("or", "much"), and a line of noise is not one word to explain.
        if let Some((token, class)) = unknown {
            let span = words[token].span;
            // Two letters are a particle or a slip of the hand ("Hurry up"), not a word to explain.
            let only = heard.unknown.len() == 1 && heard.unknown[0] == span && span.1 - span.0 > 2;
            return only.then_some(Trouble { kind: Kind::Unknown { span, class }, certain: false });
        }
        let (verb, need, certain) = needs?;
        Some(Trouble {
            kind: Kind::Open { slot: Slot::Complement, said: said_of(&words), verb: Some(verb.to_string()), need: Some(need.to_string()) },
            certain,
        })
    })
    .flatten()
}

/// The trouble of a line that no parse completes: a word the parse does not expect (not certain), or a line that
/// stops at an open slot after at least two words, one of them a verb or an operator (certain).
fn unfinished(words: &[Word], out: &Outcome) -> Option<Trouble> {
    let k = out.furthest;
    let at_end = k >= words.len() || has(&words[k], "END");
    if !at_end {
        return Some(Trouble { kind: Kind::Unexpected { span: words[k].span, expected: out.expected.clone() }, certain: false });
    }
    let said: Vec<&Word> = words[..k.min(words.len())].iter().filter(|w| !has(w, "END")).collect();
    let operator = said.iter().any(|w| ["COP", "DO", "MOD", "HAVE", "V"].iter().any(|c| has(w, c)));
    if said.len() < 2 || !operator {
        return None;
    }
    let last = said.last()?;
    // In an order a preposition is most often the verb's particle ("Go on", "Let me in"), and the line is whole.
    let particle = said.first().is_some_and(|w| has(w, "V")) && !matches!(last.text.as_str(), "to" | "from");
    // "Some", "this" and "that" stand alone ("Can I buy some?"); an article or "my" waits for its noun.
    let determiner = matches!(last.text.as_str(), "the" | "a" | "an" | "every") || has(last, "POSS");
    let slot = if has(last, "PREP") {
        if particle { Slot::Other } else { Slot::AfterPrep }
    } else if determiner && out.expected.iter().any(|e| e == "N") {
        Slot::Noun
    } else {
        let labelled = |l: &str| out.open.iter().any(|o| o.label.as_deref() == Some(l));
        if labelled("S") {
            Slot::Subject
        } else if labelled("P") {
            Slot::Predicate
        } else if labelled("L") {
            Slot::Verb
        } else {
            Slot::Other
        }
    };
    if slot == Slot::Other {
        return None;
    }
    Some(Trouble {
        kind: Kind::Open { slot, said: said.iter().map(|w| w.orig.clone()).collect(), verb: None, need: None },
        certain: true,
    })
}

/// Everything the grammar says of a line.
pub fn view(text: &str, cx: &LanguageContext) -> View {
    let words = classify(text);
    let classes = words
        .iter()
        .filter(|w| !(w.text.is_empty() && has(w, "END")))
        .map(|w| (w.orig.clone(), w.cls.iter().map(|c| c.class.to_string()).collect()))
        .collect();
    if content_words(&words) > MAX_WORDS {
        return View { verdict: Verdict::Unread, construction: None, message: None, expected: Vec::new(), classes };
    }
    let (hit, expected) = with_grammar(|g| {
        let mut out = run(g, text, &words).outcome;
        // a row read before the older readers is the one that reads the line
        out.parses.sort_by_key(|p| !shape::is_first(g, p.construction));
        // A shape with "means none" can vouch for syntax without a message.
        // Keep looking for a reading, just as read() does.
        let mut bare = None;
        let hit = out.parses.iter().find_map(|p| {
            let name = &g.constructions()[p.construction].name;
            let (r, slips) = match meaning::of(g, p, &words, text, cx).ok()? {
                meaning::Meaning::Reading(r, m) => (r, meaning::slips(g, p, &words, &m)),
                meaning::Meaning::Line(line) => {
                    let a = super::read::analyze_canonical(text, &line, cx)?;
                    (a.readings.into_iter().next()?, Vec::new())
                }
                meaning::Meaning::Nothing => {
                    bare.get_or_insert(name);
                    return None;
                }
            };
            let verdict = if slips.is_empty() { Verdict::Correct } else { Verdict::Slip(slips) };
            Some((verdict, name.clone(), Some(speech_message(&r))))
        });
        let hit = hit.or_else(|| bare.map(|name| (Verdict::Correct, name.clone(), None)));
        (hit, out.expected)
    })
    .unwrap_or_default();
    match hit {
        Some((verdict, construction, message)) => View { verdict, construction: Some(construction), message, expected, classes },
        None => {
            let heard = super::read::analyze(text, cx);
            let verdict = match trouble(text, &heard) {
                Some(t) => Verdict::Broken(t),
                None => Verdict::Unread,
            };
            View { verdict, construction: None, message: None, expected, classes }
        }
    }
}

/// The message of a reading as the rest of the engine hears it, spelled as MCL.
fn speech_message(r: &Reading) -> String {
    super::speech::heard(r).0.spell()
}

/// The classes that may follow the words of a prefix: the outcome's expected classes when the prefix is read to its
/// last word, else none.
pub fn expect(prefix: &str) -> Vec<String> {
    let words: Vec<Word> = classify(prefix).into_iter().filter(|w| !(w.text.is_empty() && has(w, "END"))).collect();
    // One limit for every entry: a prefix over it is not given to the chart either.
    if content_words(&words) > MAX_WORDS {
        return Vec::new();
    }
    with_grammar(|g| {
        let found = run(g, prefix, &words);
        let out = found.outcome;
        if found.cause.is_none() && out.furthest == words.len() {
            out.expected
        } else {
            Vec::new()
        }
    })
    .unwrap_or_default()
}
