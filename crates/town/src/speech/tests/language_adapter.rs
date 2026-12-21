//! An alternate adapter through the real path of the town (R3, lane S3). `Scripted` is a test-only `LanguagePort` that
//! knows no English lexicon: it gives a hand-built, validated graph for a line, refuses it, or passes it on with a
//! `Gap::Conversion` alone. The town answers the graph with the policy it has for English lines, never reads a
//! refused line in English, and asks English once, no more, for a line that is passed on. The calls of the adapter are
//! counted apart (`primary` for the one read made for a listener, `fallback` for every other way of asking); the
//! compatibility reads of the town are counted by what the lab recorded (`legacy` and `family` readers, and the English
//! readings an analysis holds), since English itself gives no counter.

use crate::test_tongue::tongue;
use super::*;
use lingua::english::port::English;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{Context, Manner, Message};
use lingua::plan::{
    Candidate, Clarification, ClarificationStyle, ClarificationWords, Gap, LanguagePort, Link, ListenerReading, ListenerView, Readings,
    Standing, TurnPart, TurnReadings, Wording,
};
use std::cell::Cell;
use std::rc::Rc;

pub(super) const PRICE: &str =
    "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked";
/// The English line of the same meaning, and a line of another language that means it (the town knows no Polish; only
/// the adapter does).
pub(super) const ENGLISH_LINE: &str = "How much is the bread?";
const FOREIGN_LINE: &str = "Ile kosztuje chleb?";

/// What the adapter does with every line it is asked to read.
#[derive(Clone, Debug)]
pub(super) enum Script {
    /// English itself, the adapter the town uses.
    English,
    /// One turn: this graph, whatever the words.
    Graph(Message),
    /// An explicit refusal: a gap, no turn.
    Refuse,
    /// No turn and no gap but `Gap::Conversion`: the line is passed on.
    ConversionOnly,
}

#[derive(Default)]
pub(super) struct Calls {
    pub primary: Cell<usize>,
    pub fallback: Cell<usize>,
}

pub(super) struct Scripted {
    script: Script,
    inner: English<'static>,
    calls: Rc<Calls>,
}

impl Scripted {
    pub(super) fn new(script: Script) -> (Scripted, Rc<Calls>) {
        let calls = Rc::new(Calls::default());
        (Scripted { script, inner: English::without_settings(), calls: calls.clone() }, calls)
    }

    fn readings(&self, text: &str) -> Readings {
        match &self.script {
            Script::English => Readings::default(),
            Script::Graph(m) => Readings { candidates: vec![Candidate { source: 0..text.len(), meaning: m.clone(), confidence: 90 }], gaps: Vec::new() },
            Script::Refuse => Readings { candidates: Vec::new(), gaps: vec![Gap::Unsupported(0..text.len())] },
            Script::ConversionOnly => Readings { candidates: Vec::new(), gaps: vec![Gap::Conversion(0..text.len())] },
        }
    }

    fn english(&self) -> bool {
        matches!(self.script, Script::English)
    }
}

impl LanguagePort for Scripted {
    fn read(&self, text: &str, context: &Context) -> Readings {
        self.calls.fallback.set(self.calls.fallback.get() + 1);
        if self.english() { self.inner.read(text, context) } else { self.readings(text) }
    }

    fn read_direct(&self, text: &str, context: &Context) -> Readings {
        self.calls.fallback.set(self.calls.fallback.get() + 1);
        if self.english() { self.inner.read_direct(text, context) } else { self.readings(text) }
    }

    fn read_turn(&self, text: &str, context: &Context) -> TurnReadings {
        self.calls.fallback.set(self.calls.fallback.get() + 1);
        if self.english() { self.inner.read_turn(text, context) } else { TurnReadings::of(self.readings(text)) }
    }

    fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading {
        self.calls.primary.set(self.calls.primary.get() + 1);
        if self.english() {
            return self.inner.read_for_listener(text, context, listener);
        }
        ListenerReading { turns: TurnReadings::of(self.readings(text)), ..ListenerReading::default() }
    }

    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.inner.word(message, context, manner)
    }

    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.inner.word_in_turn(message, context, manner)
    }

    fn word_turn(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Wording>> {
        self.inner.word_turn(parts, context, manner)
    }

    fn led(&self, text: &str, link: Link, names: &[String]) -> String {
        self.inner.led(text, link, names)
    }

    fn clarify(&self, line: &str, request: Clarification<'_>, style: ClarificationStyle) -> Option<ClarificationWords> {
        self.inner.clarify(line, request, style)
    }

    fn unmodelled_goods(&self, line: &str, request: Clarification<'_>) -> bool {
        self.inner.unmodelled_goods(line, request)
    }
}

/// What one line said to the host at the counter came to.
pub(super) struct Run {
    pub primary: usize,
    #[allow(dead_code)] // kept for the lab output
    pub fallback: usize,
    /// The act and the predicate of each reply to the visitor.
    pub spoken: Vec<(Act, Option<Concept>)>,
    /// What the lab recorded for the host: the reader, the English readings of its analysis, the graph name.
    pub host: Vec<(&'static str, usize, Option<String>)>,
    pub traced: usize,
    pub deeds: usize,
    pub held_before: (u32, [u64; 3]),
    pub held_after: (u32, [u64; 3]),
}

pub(super) fn run(script: Script, line: &str) -> Run {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let (port, calls) = Scripted::new(script);
    f.life.chat.language = crate::test_tongue::over(port);
    let held_before = super::language_refusal::holdings(&mut f);
    let to = Some(f.host);
    f.say(line, Volume::Say, to);
    let reads = f.life.take_lab();
    // Counted with the lab, before the replies are heard in their turn: those are other lines, read by other listeners.
    let primary = calls.primary.get();
    let host: Vec<_> = reads.iter().filter(|r| r.listener == f.host)
        .map(|r| (r.reader, r.analysis.readings.len(), r.graph.clone())).collect();
    let visitor = f.visitor;
    let spoken = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor))
        .map(|s| (s.plan.utt.act, s.plan.utt.content.as_ref().map(|c| c.pred))).collect();
    let deeds = f.life.take_deed_trace().len();
    let held_after = super::language_refusal::holdings(&mut f);
    Run { primary, fallback: calls.fallback.get(), spoken, host, traced: reads.len(), deeds, held_before, held_after }
}

/// A line of another language, read by an adapter that gives a validated graph for it, is answered with the policy of
/// the English line of the same meaning: the same replies, no deed, and no English reader asked behind the graph.
#[test]
fn a_hand_built_graph_for_a_foreign_line_is_answered_as_its_english_twin() {
    let graph = Message::parse(PRICE).expect("the fixture graph parses");
    graph.validate().expect("the fixture graph is valid");
    let english = run(Script::English, ENGLISH_LINE);
    let foreign = run(Script::Graph(graph), FOREIGN_LINE);
    assert!(english.spoken.iter().any(|(act, pred)| *act == Act::Assert && *pred == Some(Concept::Cost)), "the host quotes a price: {:?}", english.spoken);
    assert_eq!(foreign.spoken, english.spoken, "the same policy answers the same meaning");
    assert_eq!(foreign.deeds, english.deeds);
    assert_eq!(foreign.held_before, foreign.held_after, "a question moves no bread and no coin");
    assert_eq!(foreign.primary, foreign.traced, "one primary read for each trace");
    assert!(foreign.host.iter().all(|(reader, _, _)| *reader != "legacy" && *reader != "family"),
        "no English reader behind a graph the adapter gave: {:?}", foreign.host);
}

/// A well-formed English line the adapter refuses stays refused: the town does not read it in English, answers nothing
/// about the price and does no deed, and the adapter was asked once for the listener.
#[test]
fn a_well_formed_english_line_the_adapter_refuses_is_neither_read_in_english_nor_acted_on() {
    let run = run(Script::Refuse, ENGLISH_LINE);
    assert!(run.primary >= 1 && run.primary == run.traced, "one primary read for each trace");
    assert!(!run.host.is_empty(), "the host took the line up");
    // A refused line has no reader: the trace calls an unnamed reader "legacy", so only the English readings count.
    assert!(run.host.iter().all(|(reader, readings, _)| *reader != "family" && *readings == 0),
        "no English reader behind a refusal: {:?}", run.host);
    assert!(!run.spoken.iter().any(|(_, pred)| *pred == Some(Concept::Cost)), "no price is quoted: {:?}", run.spoken);
    assert_eq!(run.deeds, 0);
    assert_eq!(run.held_before, run.held_after);
}

/// A line passed on with `Gap::Conversion` alone is no refusal: English reads it for the host, once, and the answer is
/// the one the English adapter gives. The adapter itself is asked once for each listener that took the line up.
#[test]
fn a_line_passed_on_with_only_a_conversion_gap_gets_exactly_one_english_fallback() {
    let (probe, _) = Scripted::new(Script::ConversionOnly);
    let everything = tongue().listener_facts(&lingua::speech_plan::LanguageContext::everything());
    let read = probe.read_for_listener(ENGLISH_LINE, &Context::default(), &everything.view());
    assert_eq!(read.standing(), Standing::PassedOn, "a conversion gap alone passes the line on");
    let english = run(Script::English, ENGLISH_LINE);
    let passed = run(Script::ConversionOnly, ENGLISH_LINE);
    assert_eq!(passed.primary, passed.traced, "one primary read for each trace");
    let host = |run: &Run| run.host.iter().map(|(_, readings, _)| *readings).collect::<Vec<_>>();
    assert_eq!(host(&passed).len(), host(&english).len(), "the host read the line once in both");
    assert!(host(&passed).iter().all(|n| *n > 0), "English read what the adapter passed on: {:?}", passed.host);
    assert_eq!(passed.spoken, english.spoken, "the fallback is the English reading and nothing else");
    assert_eq!(passed.deeds, english.deeds);
}
