//! The one place the town's tests name the language: the instance every test reads and words with, and a wrapper that
//! lets a test port (a `LanguagePort` of its own) stand where the town wants a `Tongue`.

use lingua::bridge::{Lines, Plans, PortSettings, Reader, Switches, Tongue, Words};
use lingua::mcl::answer::Manner;
use lingua::mcl::{Context, Message, Node};
use lingua::plan::{Clarification, ClarificationStyle, ClarificationWords, LanguagePort, Link, ListenerReading, ListenerView, Readings, Said, TurnPart, TurnReadings, Wording};
use lingua::asked::Form;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::mentions::{BackReference, RepairRequest};
use lingua::response::Response;
use lingua::say::Say;
use lingua::verdict::Trouble;
use lingua::voice::{Gap, NounForm, Style, Variation, VerbForm, Vocative, Who};
use lingua::plan::ListenerFacts;
use lingua::speech_plan::{Analysis, LanguageContext, Lost, OpenOffer, Reading, Realization, Repair, SpeechPlan};

// The lane traits of B16-B18 (lingua::bridge::{Speaking, Hearing, Answering}): each lane's `Over` impl in its own file.
mod for_answers;
mod for_hearing;
mod for_speaking;

/// English, with no settings of its own.
pub(crate) fn tongue() -> &'static dyn Tongue {
    // the switch the game sets once at its start, so that a test alone in its process speaks as the game does
    crate::answer::old_composer();
    crate::speech::default_tongue()
}

/// The first turn the tongue reads in `text` (what `composition::parse` gave).
pub(crate) fn parse_turn(text: &str) -> Option<lingua::turn_parts::Turn> {
    tongue().turns(text).into_iter().next()
}

/// The context that knows and says every concept.
#[allow(dead_code)]
pub(crate) fn everything() -> LanguageContext {
    LanguageContext::everything()
}

/// How often a test port was asked: a `Cell<usize>` that may cross threads, as every tongue may.
#[derive(Default, Debug)]
pub(crate) struct Count(std::sync::atomic::AtomicUsize);

impl Count {
    pub(crate) fn get(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
    pub(crate) fn set(&self, n: usize) {
        self.0.store(n, std::sync::atomic::Ordering::SeqCst)
    }
}

/// A test port with English for everything but the `LanguagePort` calls.
pub(crate) struct Over<P> {
    /// Shared by a copy: a test port counts its calls, and a copy of the tongue is the same port.
    port: std::sync::Arc<P>,
    english: Box<dyn Tongue>,
}

/// `port` as a `Tongue`.
pub(crate) fn over<P: LanguagePort + Send + Sync + 'static>(port: P) -> Box<dyn Tongue> {
    Box::new(Over { port: std::sync::Arc::new(port), english: lingua::tongues::english_owned() })
}

impl<P: LanguagePort> LanguagePort for Over<P> {
    fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading {
        self.port.read_for_listener(text, context, listener)
    }
    fn read(&self, text: &str, context: &Context) -> Readings {
        self.port.read(text, context)
    }
    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.port.word(message, context, manner)
    }
    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.port.word_in_turn(message, context, manner)
    }
    fn word_turn(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Wording>> {
        self.port.word_turn(parts, context, manner)
    }
    fn word_turn_said(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Said>> {
        self.port.word_turn_said(parts, context, manner)
    }
    fn led(&self, text: &str, link: Link, names: &[String]) -> String {
        self.port.led(text, link, names)
    }
    fn read_direct(&self, text: &str, context: &Context) -> Readings {
        self.port.read_direct(text, context)
    }
    fn read_turn(&self, text: &str, context: &Context) -> TurnReadings {
        self.port.read_turn(text, context)
    }
    fn clarify(&self, line: &str, request: Clarification<'_>, style: ClarificationStyle) -> Option<ClarificationWords> {
        self.port.clarify(line, request, style)
    }
    fn unmodelled_goods(&self, line: &str, request: Clarification<'_>) -> bool {
        self.port.unmodelled_goods(line, request)
    }
}

impl<P: LanguagePort> Plans for Over<P> {
    fn heard(&self, r: &Reading) -> (Message, Lost) { self.english.heard(r) }
    fn said(&self, p: &SpeechPlan) -> (Message, Lost) { self.english.said(p) }
    fn plan_of(&self, m: &Message, reg: Register) -> Option<SpeechPlan> { self.english.plan_of(m, reg) }
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis { self.english.analyze(text, cx) }
    fn realize(&self, p: &SpeechPlan, cx: &LanguageContext) -> Realization { self.english.realize(p, cx) }
    fn realize_varied(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation) -> Realization { self.english.realize_varied(p, cx, v) }
    fn realize_many(&self, ps: &[SpeechPlan], cx: &LanguageContext, v: Variation) -> Realization { self.english.realize_many(ps, cx, v) }
    fn realize_message(&self, m: &Message, reg: Register, cx: &LanguageContext, v: Variation, phrase: u32) -> Option<Realization> { self.english.realize_message(m, reg, cx, v, phrase) }
    fn asserted_together(&self, ps: &[SpeechPlan]) -> Option<Message> { self.english.asserted_together(ps) }
    fn joined_values(&self, ms: &[Message]) -> Option<Message> { self.english.joined_values(ms) }
    fn said_back(&self, m: &Message) -> Option<String> { self.english.said_back(m) }
    fn preserves_plan(&self, m: &Message, p: &SpeechPlan) -> bool { self.english.preserves_plan(m, p) }
    fn age_plan(&self, years: u8, brief: bool, reg: Register) -> SpeechPlan { self.english.age_plan(years, brief, reg) }
    fn age_plan_for_meaning(&self, m: &Message, brief: bool, reg: Register) -> Option<SpeechPlan> { self.english.age_plan_for_meaning(m, brief, reg) }
    fn age_wording_brevity(&self, p: &SpeechPlan) -> Option<u8> { self.english.age_wording_brevity(p) }
    fn age_wording_request(&self, p: &SpeechPlan) -> Option<(Message, u8)> { self.english.age_wording_request(p) }
    fn repair(&self, a: &Analysis, offers: &[OpenOffer]) -> Option<Repair> { self.english.repair(a, offers) }
    fn clarification<'r>(&self, r: Option<&'r Repair>) -> Clarification<'r> { self.english.clarification(r) }
}

impl<P: LanguagePort> Reader for Over<P> {
    fn form_of(&self, text: &str) -> Option<Form> { self.english.form_of(text) }
    fn back_reference(&self, text: &str, cx: &LanguageContext) -> Option<BackReference> { self.english.back_reference(text, cx) }
    fn repair_request(&self, text: &str, cx: &LanguageContext) -> Option<RepairRequest> { self.english.repair_request(text, cx) }
    fn asked_word(&self, text: &str) -> Option<String> { self.english.asked_word(text) }
    fn asked_noun(&self, text: &str) -> Option<String> { self.english.asked_noun(text) }
    fn named_alone(&self, text: &str) -> Option<String> { self.english.named_alone(text) }
    fn family_question(&self, text: &str) -> Option<Analysis> { self.english.family_question(text) }
    fn truth_question(&self, t: &TurnReadings, text: &str) -> Option<Analysis> { self.english.truth_question(t, text) }
    fn vocatives(&self, text: &str) -> Vec<Vocative> { self.english.vocatives(text) }
    fn match_extra(&self, line: &str, rules: &[(String, String)]) -> Option<String> { self.english.match_extra(line, rules) }
    fn listener_facts(&self, cx: &LanguageContext) -> ListenerFacts { self.english.listener_facts(cx) }
    fn analysis_for(&self, r: &ListenerReading, text: &str, cx: &LanguageContext) -> Analysis { self.english.analysis_for(r, text, cx) }
    fn complete(&self, original: &str, t: &Trouble, text: &str, cx: &LanguageContext) -> Option<(String, Analysis)> { self.english.complete(original, t, text, cx) }
    fn trouble(&self, text: &str, a: &Analysis) -> Option<Trouble> { self.english.trouble(text, a) }
    fn immediate_transaction(&self, event: &Node) -> bool { self.english.immediate_transaction(event) }
}

impl<P: LanguagePort> Lines for Over<P> {
    fn stock_words(&self, r: &Response) -> String { self.english.stock_words(r) }
    fn stock_plan(&self, r: &Response, reg: Register) -> SpeechPlan { self.english.stock_plan(r, reg) }
    fn short_named(&self) -> &'static [&'static str] { self.english.short_named() }
    fn report_plan(&self, answer: &Message) -> Option<SpeechPlan> { self.english.report_plan(answer) }
    fn reported_answer(&self, words: &str) -> String { self.english.reported_answer(words) }
    fn say_manner(&self, m: &Message, who: &Who, style: Style, manner: Manner) -> Result<String, Gap> { self.english.say_manner(m, who, style, manner) }
    fn say_in(&self, m: &Message, who: &Who, style: Style, reg: Register) -> Result<String, Gap> { self.english.say_in(m, who, style, reg) }
    fn say_plan(&self, s: &Say) -> SpeechPlan { self.english.say_plan(s) }
    fn say_message(&self, s: &Say) -> Message { self.english.say_message(s) }
    fn say_lossless(&self, s: &Say) -> bool { self.english.say_lossless(s) }
    fn short_answer(&self, p: &SpeechPlan, q: &Message, cx: &LanguageContext, v: Variation) -> Option<String> { self.english.short_answer(p, q, cx, v) }
}

impl<P: LanguagePort> Words for Over<P> {
    fn article(&self, next: &str) -> &'static str { self.english.article(next) }
    fn is_article(&self, w: &str) -> bool { self.english.is_article(w) }
    fn number(&self, n: u32) -> String { self.english.number(n) }
    fn noun(&self, lemma: &str, f: NounForm) -> String { self.english.noun(lemma, f) }
    fn verb(&self, lemma: &str, f: VerbForm) -> String { self.english.verb(lemma, f) }
    fn noun_of(&self, c: Concept) -> Option<&'static str> { self.english.noun_of(c) }
    fn item_varies(&self, c: Concept) -> bool { self.english.item_varies(c) }
}

impl<P: LanguagePort + Send + Sync> Tongue for Over<P> {
    fn boxed(&self) -> Box<dyn Tongue>
    where
        Self: 'static,
    {
        Box::new(Over { port: std::sync::Arc::clone(&self.port), english: self.english.boxed() })
    }
    fn apply(&self, s: &Switches) {
        self.english.apply(s)
    }
    fn switches(&self) -> Switches {
        self.english.switches()
    }
    fn with<'a>(&'a self, s: PortSettings<'a>) -> Box<dyn Tongue + 'a> {
        self.english.with(s)
    }
}
