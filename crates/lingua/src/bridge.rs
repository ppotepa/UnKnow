//! How the town reaches a language without naming one: `Tongue`, the object the town holds. A language module
//! implements it by delegating to what it has; nothing here words or reads a line itself.
//!
//! Left out until the types they need are neutral (decision D2 of C-B15, B18): the readers of `composition::Turn`
//! (`turns`), `Formula` (`formula`), `BareQuantity` (`bare_quantity`) and `LocalName` (`describe`), and the fixed
//! lines of `lead` (`Lines::line`, which needs a `Stock` enum).

use crate::asked::Form;
use crate::concepts::Concept;
use crate::marks::Register;
use crate::mcl::answer::Manner;
use crate::mcl::{Message, Node};
use crate::mentions::{BackReference, RepairRequest};
use crate::plan::{Clarification, LanguagePort, ListenerFacts, ListenerReading, TurnReadings};
use crate::response::Response;
use crate::say::Say;
use crate::speech_plan::{Analysis, LanguageContext, Lost, OpenOffer, Reading, Realization, Repair, SpeechPlan};
use crate::verdict::Trouble;
use crate::voice::{Gap, NounForm, Style, Variation, VerbForm, Vocative, Who};

// The calls the town's lanes still need (B16-B18): one trait per lane, each in its own file, so the lanes merge apart.
mod for_answers;
mod for_hearing;
mod for_speaking;
pub use for_answers::Answering;
pub use for_hearing::Hearing;
pub use for_speaking::Speaking;

/// The per-call settings of a language object: the listener's context, the cultural variation, the days since telling.
pub struct PortSettings<'a> {
    pub cx: &'a LanguageContext,
    pub var: Variation,
    pub told_days: u16,
}

/// The thread switches of the language. `None` leaves a switch as it is.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Switches {
    pub peel: Option<bool>,
    pub worldgraph: Option<bool>,
    pub composer: Option<bool>,
    pub frame_only: Option<bool>,
    pub implied: Option<bool>,
    /// The constructions read a line before the older readers.
    pub constructions: Option<bool>,
}

/// One object for the town.
pub trait Tongue: LanguagePort + Plans + Reader + Lines + Words + Speaking + Hearing + Answering + Send + Sync {
    /// Sets the thread switches named in `s`. Same scope as the setters: the thread.
    fn apply(&self, s: &Switches);
    /// The switches as they are now (all `Some`).
    fn switches(&self) -> Switches;
    /// The same language with the settings of one call.
    fn with<'a>(&'a self, s: PortSettings<'a>) -> Box<dyn Tongue + 'a>;
    /// A copy of this tongue behind the port, for the copy of a town. It is the tongue a chat owns, which holds no
    /// settings of one call (those are borrowed, so no `'static` tongue has them).
    fn boxed(&self) -> Box<dyn Tongue>
    where
        Self: 'static;
}

impl Clone for Box<dyn Tongue> {
    fn clone(&self) -> Self {
        self.boxed()
    }
}

/// The plan layer: readings, plans and messages, in both directions.
pub trait Plans {
    fn heard(&self, r: &Reading) -> (Message, Lost);
    fn said(&self, p: &SpeechPlan) -> (Message, Lost);
    fn plan_of(&self, m: &Message, reg: Register) -> Option<SpeechPlan>;
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis;
    fn realize(&self, p: &SpeechPlan, cx: &LanguageContext) -> Realization;
    fn realize_varied(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation) -> Realization;
    fn realize_many(&self, ps: &[SpeechPlan], cx: &LanguageContext, v: Variation) -> Realization;
    fn realize_message(&self, m: &Message, reg: Register, cx: &LanguageContext, v: Variation, phrase: u32) -> Option<Realization>;
    fn asserted_together(&self, ps: &[SpeechPlan]) -> Option<Message>;
    /// Two or three assertions of one event that differ in the filler of one role, as the one statement that is worded with the
    /// fillers joined ("Wolves hunt sheep and deer."); none when they differ in more.
    fn joined_values(&self, ms: &[Message]) -> Option<Message>;
    fn said_back(&self, m: &Message) -> Option<String>;
    fn preserves_plan(&self, m: &Message, p: &SpeechPlan) -> bool;
    fn age_plan(&self, years: u8, brief: bool, reg: Register) -> SpeechPlan;
    fn age_plan_for_meaning(&self, m: &Message, brief: bool, reg: Register) -> Option<SpeechPlan>;
    fn age_wording_brevity(&self, p: &SpeechPlan) -> Option<u8>;
    fn age_wording_request(&self, p: &SpeechPlan) -> Option<(Message, u8)>;
    fn repair(&self, a: &Analysis, offers: &[OpenOffer]) -> Option<Repair>;
    fn clarification<'r>(&self, r: Option<&'r Repair>) -> Clarification<'r>;
}

/// What the language reads of a line, in neutral result types.
pub trait Reader {
    fn form_of(&self, text: &str) -> Option<Form>;
    fn back_reference(&self, text: &str, cx: &LanguageContext) -> Option<BackReference>;
    fn repair_request(&self, text: &str, cx: &LanguageContext) -> Option<RepairRequest>;
    fn asked_word(&self, text: &str) -> Option<String>;
    fn asked_noun(&self, text: &str) -> Option<String>;
    /// The name a line consists of, when it is one name and nothing else.
    fn named_alone(&self, text: &str) -> Option<String>;
    fn family_question(&self, text: &str) -> Option<Analysis>;
    fn truth_question(&self, t: &TurnReadings, text: &str) -> Option<Analysis>;
    fn vocatives(&self, text: &str) -> Vec<Vocative>;
    fn match_extra(&self, line: &str, rules: &[(String, String)]) -> Option<String>;
    fn listener_facts(&self, cx: &LanguageContext) -> ListenerFacts;
    fn analysis_for(&self, r: &ListenerReading, text: &str, cx: &LanguageContext) -> Analysis;
    fn complete(&self, original: &str, t: &Trouble, text: &str, cx: &LanguageContext) -> Option<(String, Analysis)>;
    fn trouble(&self, text: &str, a: &Analysis) -> Option<Trouble>;
    fn immediate_transaction(&self, event: &Node) -> bool;
}

/// Fixed lines and say-from-message.
pub trait Lines {
    fn stock_words(&self, r: &Response) -> String;
    fn stock_plan(&self, r: &Response, reg: Register) -> SpeechPlan;
    /// The five short lines of a named clarification, in the order the draw reads them.
    fn short_named(&self) -> &'static [&'static str];
    fn report_plan(&self, answer: &Message) -> Option<SpeechPlan>;
    fn reported_answer(&self, words: &str) -> String;
    fn say_manner(&self, m: &Message, who: &Who, style: Style, manner: Manner) -> Result<String, Gap>;
    fn say_in(&self, m: &Message, who: &Who, style: Style, reg: Register) -> Result<String, Gap>;
    /// The older plan of a described line (`Say::plan`), with its message in it.
    fn say_plan(&self, s: &Say) -> SpeechPlan;
    /// The message of a described line (`Say::message`).
    fn say_message(&self, s: &Say) -> Message;
    /// Whether that message says all the plan says (`Say::lossless`).
    fn say_lossless(&self, s: &Say) -> bool;
    /// `text` with the speaker's hesitation before its first sentence ("Er, I am a host."); the text as it is for a speaker
    /// with none, or in a language with none. The town draws whether a turn has one, never the language.
    fn hesitated(&self, idiom: &crate::voice::Idiom, text: &str) -> String {
        let _ = idiom;
        text.to_string()
    }
    /// The sure statement `p` said to one who asked `question`, by its asked part alone; none: the sentence is said.
    fn short_answer(&self, p: &SpeechPlan, question: &Message, cx: &crate::speech_plan::LanguageContext, v: crate::voice::Variation) -> Option<String> {
        let _ = (p, question, cx, v);
        None
    }
}

/// Word forms. Stateless.
pub trait Words {
    fn article(&self, next: &str) -> &'static str;
    fn is_article(&self, w: &str) -> bool;
    fn number(&self, n: u32) -> String;
    fn noun(&self, lemma: &str, f: NounForm) -> String;
    fn verb(&self, lemma: &str, f: VerbForm) -> String;
    /// The singular noun the language has for a concept, none when it has no noun for it.
    fn noun_of(&self, c: Concept) -> Option<&'static str>;
    fn item_varies(&self, c: Concept) -> bool;
}
