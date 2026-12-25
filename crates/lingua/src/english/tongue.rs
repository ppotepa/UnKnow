//! `English` as a `Tongue`: each method is the function its comment in `bridge.rs` names.

use super::port::English;
use super::analyze;
use super::{clarify, compat, dialogue, entry, families, graph, intents, learn, lexicon, manner, morph, noungroup, read, reference};
use super::{speech, vocative, Engine, LanguageEngine, Register};
use crate::asked::Form;
use crate::bridge::{Lines, Plans, PortSettings, Reader, Switches, Tongue, Words};
use crate::concepts::Concept;
use crate::mcl::answer::Manner;
use crate::mcl::{Certainty, Message, Node};
use crate::mentions::{BackReference, RepairRequest};
use crate::plan::{Clarification, ListenerFacts, ListenerReading, TurnReadings};
use crate::response::Response;
use crate::say::Say;
use crate::speech_plan::{Analysis, LanguageContext, Lost, OpenOffer, Reading, Realization, Repair, SpeechPlan};
use crate::verdict::{Kind, Trouble};
use crate::voice::{Gap, NounForm, Style, Variation, VerbForm, Vocative, Who};

mod for_answers;
mod for_hearing;
mod for_speaking;

impl Plans for English<'_> {
    fn heard(&self, r: &Reading) -> (Message, Lost) {
        speech::heard(r)
    }
    fn said(&self, p: &SpeechPlan) -> (Message, Lost) {
        speech::said(p)
    }
    fn plan_of(&self, m: &Message, reg: Register) -> Option<SpeechPlan> {
        speech::plan_of_message(m, reg)
    }
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis {
        Engine.analyze(text, cx)
    }
    fn realize(&self, p: &SpeechPlan, cx: &LanguageContext) -> Realization {
        Engine.realize(p, cx)
    }
    fn realize_varied(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation) -> Realization {
        Engine.realize_varied(p, cx, v)
    }
    fn realize_many(&self, ps: &[SpeechPlan], cx: &LanguageContext, v: Variation) -> Realization {
        Engine.realize_many(ps, cx, v)
    }
    fn realize_message(&self, m: &Message, reg: Register, cx: &LanguageContext, v: Variation, phrase: u32) -> Option<Realization> {
        speech::realize_message(m, reg, cx, v, phrase)
    }
    fn asserted_together(&self, ps: &[SpeechPlan]) -> Option<Message> {
        speech::asserted_together(ps)
    }
    fn joined_values(&self, ms: &[Message]) -> Option<Message> {
        speech::joined_values(ms)
    }
    fn said_back(&self, m: &Message) -> Option<String> {
        speech::said_back(m)
    }
    fn preserves_plan(&self, m: &Message, p: &SpeechPlan) -> bool {
        English::preserves_plan(m, p)
    }
    fn age_plan(&self, years: u8, brief: bool, reg: Register) -> SpeechPlan {
        speech::age_plan(years, brief, reg)
    }
    fn age_plan_for_meaning(&self, m: &Message, brief: bool, reg: Register) -> Option<SpeechPlan> {
        speech::age_plan_for_meaning(m, brief, reg)
    }
    fn age_wording_brevity(&self, p: &SpeechPlan) -> Option<u8> {
        speech::age_wording_brevity(p)
    }
    fn age_wording_request(&self, p: &SpeechPlan) -> Option<(Message, u8)> {
        speech::age_wording_request(p)
    }
    fn repair(&self, a: &Analysis, offers: &[OpenOffer]) -> Option<Repair> {
        super::repair(a, offers)
    }
    fn clarification<'r>(&self, r: Option<&'r Repair>) -> Clarification<'r> {
        clarify::request(r)
    }
}

impl Reader for English<'_> {
    fn form_of(&self, text: &str) -> Option<Form> {
        dialogue::construction(text)
    }
    fn back_reference(&self, text: &str, cx: &LanguageContext) -> Option<BackReference> {
        reference::back_reference(text, cx)
    }
    fn repair_request(&self, text: &str, cx: &LanguageContext) -> Option<RepairRequest> {
        reference::repair_request(text, cx)
    }
    fn asked_word(&self, text: &str) -> Option<String> {
        learn::asked_word(text)
    }
    fn asked_noun(&self, text: &str) -> Option<String> {
        learn::asked_noun(text)
    }
    fn named_alone(&self, text: &str) -> Option<String> {
        super::graph::classes::named_alone(text)
    }
    fn family_question(&self, text: &str) -> Option<Analysis> {
        speech::family_question(text)
    }
    fn truth_question(&self, t: &TurnReadings, text: &str) -> Option<Analysis> {
        speech::truth_question(t, text)
    }
    fn vocatives(&self, text: &str) -> Vec<Vocative> {
        vocative::vocatives(text)
    }
    fn match_extra(&self, line: &str, rules: &[(String, String)]) -> Option<String> {
        intents::match_extra(line, rules)
    }
    fn listener_facts(&self, cx: &LanguageContext) -> ListenerFacts {
        super::listener_facts(cx)
    }
    fn analysis_for(&self, r: &ListenerReading, text: &str, cx: &LanguageContext) -> Analysis {
        compat::analysis_for(r, text, cx)
    }
    fn complete(&self, original: &str, t: &Trouble, text: &str, cx: &LanguageContext) -> Option<(String, Analysis)> {
        graph::complete(original, t, text, cx)
    }
    fn trouble(&self, text: &str, a: &Analysis) -> Option<Trouble> {
        // A line whose name was taken is not asked about for the rest it says.
        if a.readings.first().is_some_and(|r| analyze::says_own_name(&r.utt)) {
            return None;
        }
        // A line read as what one heard, thinks or guesses is whole: the chart, which does not take the words of the
        // report off, cannot call it cut off.
        // two clauses of one line that both read have no gap between them
        if a.sentences.len() > 1 && a.unsupported.is_none() && a.unknown.is_empty() && a.missing.is_empty() {
            return None;
        }
        let reported = a.readings.first().is_some_and(|r| r.confidence >= 80 && r.utt.content.is_some() && r.certainty != Certainty::Sure)
            && a.unknown.is_empty() && a.missing.is_empty() && a.unsupported.is_none();
        read::trouble_by_sentences(text).unwrap_or_else(|| graph::trouble(text, a)).filter(|t| !(reported && matches!(t.kind, Kind::Open { .. })))
    }
    fn immediate_transaction(&self, event: &Node) -> bool {
        families::families().immediate_transaction(event)
    }
}

impl Lines for English<'_> {
    fn stock_words(&self, r: &Response) -> String {
        r.clone().words()
    }
    fn stock_plan(&self, r: &Response, reg: Register) -> SpeechPlan {
        r.plan(reg)
    }
    fn short_named(&self) -> &'static [&'static str] {
        &clarify::SHORT_NAMED
    }
    fn report_plan(&self, answer: &Message) -> Option<SpeechPlan> {
        super::lead::report_plan(answer)
    }
    fn reported_answer(&self, words: &str) -> String {
        super::lead::reported_answer(words)
    }
    fn say_manner(&self, m: &Message, who: &Who, style: Style, manner: Manner) -> Result<String, Gap> {
        manner::say_manner(m, who, style, manner)
    }
    fn say_in(&self, m: &Message, who: &Who, style: Style, reg: Register) -> Result<String, Gap> {
        super::constructions::say_in(m, who, style, reg)
    }
    fn say_plan(&self, s: &Say) -> SpeechPlan {
        s.plan()
    }
    fn say_message(&self, s: &Say) -> Message {
        s.message()
    }
    fn say_lossless(&self, s: &Say) -> bool {
        s.lossless()
    }
    fn hesitated(&self, idiom: &crate::voice::Idiom, text: &str) -> String {
        super::realize::hesitated(idiom, text)
    }
    fn short_answer(&self, p: &SpeechPlan, question: &Message, cx: &crate::speech_plan::LanguageContext, v: crate::voice::Variation) -> Option<String> {
        super::realize::short_answer(p, question, cx, v)
    }
}

impl Words for English<'_> {
    fn article(&self, next: &str) -> &'static str {
        noungroup::article_a(next)
    }
    fn is_article(&self, w: &str) -> bool {
        manner::is_article(w)
    }
    fn number(&self, n: u32) -> String {
        lexicon::say_number(n)
    }
    fn noun(&self, lemma: &str, f: NounForm) -> String {
        morph::noun_form(lemma, f)
    }
    fn verb(&self, lemma: &str, f: VerbForm) -> String {
        morph::verb_form(lemma, f)
    }
    fn noun_of(&self, c: Concept) -> Option<&'static str> {
        let mcl = c.mcl();
        entry::ENTRIES.iter().find(|e| e.cat == morph::Cat::Noun && e.concept == Some(mcl)).map(|e| e.lemma)
    }
    fn item_varies(&self, c: Concept) -> bool {
        Variation::item_varies(c)
    }
}

impl Tongue for English<'_> {
    fn apply(&self, s: &Switches) {
        if let Some(on) = s.peel {
            super::set_peel(on);
        }
        if let Some(on) = s.worldgraph {
            super::set_worldgraph(on);
        }
        if let Some(on) = s.composer {
            super::set_composer(on);
        }
        if let Some(on) = s.frame_only {
            speech::set_frame_only(on);
        }
        if let Some(on) = s.implied {
            graph::defaults::set_implied(on);
        }
        if let Some(on) = s.constructions {
            super::read::set_graph_first(on);
        }
    }
    fn switches(&self) -> Switches {
        Switches {
            peel: Some(super::peel_enabled()),
            worldgraph: Some(super::worldgraph_enabled()),
            composer: Some(super::composer_on()),
            frame_only: Some(speech::frame_only()),
            implied: Some(graph::defaults::implied()),
            constructions: Some(super::read::graph_first()),
        }
    }
    fn with<'a>(&'a self, s: PortSettings<'a>) -> Box<dyn Tongue + 'a> {
        Box::new(English::new(s.cx).with_variation(s.var).with_told_days(s.told_days))
    }
    fn boxed(&self) -> Box<dyn Tongue>
    where
        Self: 'static,
    {
        // English owned by a chat is `without_settings`; its language settings are the thread's switches.
        Box::new(English::without_settings())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_heard_is_not_judged_cut_off() {
        let line = "I heard there is a dragon.";
        let a = super::super::read::analyze(line, &LanguageContext::everything());
        assert!(!matches!(English::without_settings().trouble(line, &a), Some(Trouble { kind: Kind::Open { .. }, .. })));
    }

    #[test]
    fn a_word_of_the_legend_is_no_unknown_word() {
        for line in ["Paul threatened me.", "The stranger threatened me at Sarner Goods earlier."] {
            let a = super::super::read::analyze(line, &LanguageContext::everything());
            let t = English::without_settings().trouble(line, &a);
            assert!(!matches!(t, Some(Trouble { kind: Kind::Unknown { .. }, .. })), "{line}: {t:?}");
        }
    }
}
