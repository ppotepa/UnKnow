//! The old realizer, kept as the fallback and the check of the composer: its coverage of a plan and the inner realization.

use super::*;

/// How many times this thread has run the old realizer for a text (packet 4L11): with the composer
/// on, a line is worded without it unless the composer has a gap for it.
pub fn old_realizer_calls() -> u32 {
    OLD_CALLS.with(std::cell::Cell::get)
}

/// The old realizer's text of a plan, with the concepts it used and the roles it lost.
pub(super) fn old_realize(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> (String, Vec<Concept>, Vec<Role>) {
    OLD_CALLS.with(|n| n.set(n.get() + 1));
    let mut r = R { var, cx, used: Vec::new(), lost: Vec::new(), curt: plan.register == Register::Curt };
    let mut text = String::new();
    // a plan that says "I don't know" says nothing else
    if plan.certainty == Certainty::DontKnow
        && matches!(plan.utt.act, Act::Assert | Act::Offer | Act::Promise)
        && plan.utt.content.is_none()
    {
        text = format!("{}.", cap_first(&r.dont_know()));
    } else if let Some((body, end)) = r.clause_text(plan) {
        text = format!("{}{end}", cap_first(&body));
    } else if let Some(c) = &plan.utt.content {
        r.lose_all(c);
    }
    (text, r.used, r.lost)
}

/// The concepts the composer's line of a plan uses and the roles it cannot say.
pub(super) fn coverage(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> (Vec<Concept>, Vec<Role>) {
    let mut r = R { var, cx, used: Vec::new(), lost: Vec::new(), curt: plan.register == Register::Curt };
    if let Some(c) = &plan.utt.content {
        match plan.utt.act {
            // These acts say a word of their own and drop the content they were given.
            Act::Greet | Act::Thank | Act::Praise | Act::Apologize | Act::Accept => r.lose_all(c),
            Act::Farewell => {
                let timed = c.time != Time::None && c.pred == Concept::See;
                if timed && matches!(c.time, Time::Tomorrow | Time::Later | Time::Today) {
                    r.cover(c);
                } else if timed {
                    r.lose(Role::Time);
                } else {
                    r.lose_all(c);
                }
            }
            Act::Refuse => {
                let price = c.pred == Concept::Buy && c.agent == Arg::Speaker && !c.neg;
                let stock = c.pred == Concept::Have && !c.neg && c.agent == Arg::Speaker && c.thing == Arg::None && c.qty.is_some();
                let can_say = !c.neg && c.agent == Arg::Speaker && !matches!(c.pred, Concept::Be | Concept::Name | Concept::Cost);
                if !price && !stock && can_say {
                    r.cover(c);
                } else {
                    r.lose_all(c);
                }
            }
            // An offer or a promise is the speaker's own; whose else it is, the agent is lost.
            Act::Offer => {
                if c.agent != Arg::Speaker && !(c.agent == Arg::Addressee && c.place != Arg::None) && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Promise => {
                if c.agent != Arg::Speaker && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Propose => {
                if real_arg(&c.agent) && !matches!(c.agent, Arg::Third(4) | Arg::Speaker) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Request => {
                if c.agent != Arg::Speaker && c.agent != Arg::Addressee && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            _ => r.cover(c),
        }
    }
    (r.used, r.lost)
}

/// The concept itself or the nearest more general one the speaker says. A concept outside the counted vocabulary
/// (`Concept::MORE`: "wolf", "steal", "there is") is a word everybody has.
pub(super) fn said_as(c: Concept, cx: &LanguageContext) -> Option<Concept> {
    if Concept::MORE.contains(&c) {
        return Some(c);
    }
    let mut cur = Some(c);
    while let Some(k) = cur {
        if cx.says.binary_search(&k).is_ok() {
            return Some(k);
        }
        cur = lex::general(k);
    }
    None
}

/// Whether the speaker can say the concept or a more general one.
pub(super) fn sayable(c: Concept, cx: &LanguageContext) -> bool {
    said_as(c, cx).is_some()
}

/// The plan in the speaker's own words: every concept the speaker lacks is the nearest more general one they have
/// ("an axe" is "a tool"), its message to be made again. None when the speaker has every word as it is.
pub(super) fn in_own_words(plan: &SpeechPlan, cx: &LanguageContext) -> Option<SpeechPlan> {
    let mut p = plan.clone();
    let c = p.utt.content.as_mut()?;
    own_words(c, cx).then_some(p)
}

/// Puts the speaker's words in a clause and the clauses under it; true when any was changed.
fn own_words(c: &mut Content, cx: &LanguageContext) -> bool {
    // A stand-in for an event with no concept of its own is worded from its message as it is.
    if c.pred == Concept::Do && c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(super::super::adapt::is_standin) {
        return false;
    }
    let mut changed = false;
    if let Some(k) = said_as(c.pred, cx).filter(|k| *k != c.pred) {
        c.pred = k;
        changed = true;
    }
    let named = [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.owner, &mut c.place, &mut c.source];
    for arg in named.into_iter().chain(c.participants.iter_mut().map(|(_, a)| a)).chain(c.link.iter_mut().map(|l| &mut l.holder)) {
        if let Arg::Thing { concept, .. } = arg {
            if let Some(k) = said_as(*concept, cx).filter(|k| *k != *concept) {
                *concept = k;
                changed = true;
            }
        }
    }
    if let Some(r) = c.reason.as_mut() {
        changed |= own_words(r, cx);
    }
    if let Some(l) = c.link.as_mut() {
        for o in l.others.iter_mut() {
            changed |= own_words(o, cx);
        }
    }
    if changed {
        if let Some(f) = c.frame.as_mut() {
            f.message = None;
        }
    }
    changed
}

/// The plan with the roles in `lost` left out, its message to be made again from what is left (6L8).
pub(in crate::english) fn pruned(plan: &SpeechPlan, lost: &[Role]) -> Option<SpeechPlan> {
    let mut p = plan.clone();
    // An offer or a promise is the speaker's own: with whose else it was left out, the speaker makes it.
    let own = matches!(p.utt.act, Act::Offer | Act::Promise);
    let c = p.utt.content.as_mut()?;
    for r in lost {
        match r {
            Role::Agent => {
                c.agent = if own { Arg::Speaker } else { Arg::None };
                c.source = Arg::None;
            }
            Role::Patient => c.patient = Arg::None,
            Role::Thing => c.thing = Arg::None,
            Role::Owner => c.owner = Arg::None,
            Role::Place => c.place = Arg::None,
            Role::Time => c.time = Time::None,
            Role::Qty => {
                c.qty = None;
                c.coins = None;
            }
        }
    }
    // A plan that stands in for an event the English side has no concept of (`Do`) cannot be made again from what is left:
    // its message stays, and is worded whole.
    let standin = c.pred == Concept::Do && c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| super::super::adapt::is_standin(m));
    if let Some(f) = c.frame.as_mut().filter(|_| !standin) {
        f.message = None;
    }
    Some(p)
}

pub(super) fn realize_inner(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32, composer: bool, old_ok: bool) -> Option<Realization> {
    if plan.utt.act == Act::Assert && plan.certainty == Certainty::Sure {
        if let Some(c) = &plan.utt.content {
            if let Some(years) = super::speech::stated_age(c) {
                let text = if c.brief_age { format!("I am {years}.") } else { format!("I am {years} years old.") };
                return Some(Realization { text, used: vec![Concept::Year], lost: Vec::new() });
            }
        }
    }
    // A line with one wording of its own is said so, whichever realizer is on.
    if let Some(text) = set_line(plan) {
        return Some(Realization { text, used: Vec::new(), lost: Vec::new() });
    }
    let mut fresh: Option<(String, Vec<Concept>, Vec<Role>)> = None;
    if composer {
        let (used, lost) = coverage(plan, cx, var);
        // A plan that loses a concept the speaker lacks is left to the old realizer, whose partial text
        // the callers read; the acts that say a word of their own and drop their content are composed.
        let own_word = matches!(plan.utt.act, Act::Greet | Act::Thank | Act::Praise | Act::Apologize | Act::Accept | Act::Farewell | Act::Refuse | Act::Clarify);
        if !lost.is_empty() && !own_word {
            note_composer("old: a concept the speaker lacks");
            if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                eprintln!("COMPGAP\tlacks {lost:?}\t{:?}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default());
            }
        } else {
            let own = in_own_words(plan, cx);
            match composed(own.as_ref().unwrap_or(plan), cx, var) {
                Ok(t) => {
                    note_composer("composed");
                    fresh = Some((t, used, lost));
                }
                Err(g) => {
                    note_composer(&format!("old: {}", gap_kind(&g)));
                    if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                        eprintln!("COMPGAP\t{g:?}\t{:?}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default());
                    }
                }
            }
        }
    }
    // A speaker who lacks a concept of the plan says the rest (the old realizer's partial line): the composer words
    // the plan with those roles left out, when the event itself can be said (6L8).
    if fresh.is_none() && old_ok && composer {
        let (used, lost) = coverage(plan, cx, var);
        let event_said = plan.utt.content.as_ref().is_some_and(|c| sayable(c.pred, cx));
        if !lost.is_empty() && event_said {
            let own = in_own_words(plan, cx);
            if let Some(Ok(t)) = pruned(own.as_ref().unwrap_or(plan), &lost).map(|p| composed(&p, cx, var)) {
                note_composer("composed without what the speaker lacks");
                fresh = Some((t, used, lost));
            }
        } else if !lost.is_empty() && plan.utt.content.is_some() {
            // The event itself has no word of the speaker's: there is no line, and every role is reported lost.
            note_composer("nothing said: the event has no word");
            fresh = Some((String::new(), used, lost));
        }
    }
    let (mut text, used, lost) = match fresh {
        Some(f) => f,
        None if old_ok => {
            let r = old_realize(plan, cx, var);
            if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                if composer { eprintln!("OLDCALL\t{:?}\t{}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default(), r.0); }
            }
            r
        }
        None => return None,
    };
    if phrase != 0 && lost.is_empty() {
        text = dress(text, plan, cx, phrase);
    }
    let cue = plan.utt.cue.or(if plan.emoji { Some(Cue::Smile) } else { None });
    if let Some(cue) = cue {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&cue_text(cue));
    }
    let mut used = used;
    used.sort();
    used.dedup();
    Some(Realization { text, used, lost })
}

/// The greeting for a part of the day.
pub(super) fn greeting_for(d: Daypart) -> &'static str {
    match d {
        Daypart::Morning => "good morning",
        Daypart::Day => "good day",
        Daypart::Evening | Daypart::Night => "good evening",
    }
}

impl R<'_> {
    /// What of a clause the speaker can say: every concept it holds, or the nearest more general
    /// one; a role whose concept cannot be said is lost. The composer words the clause itself.
    pub(super) fn cover(&mut self, c: &Content) {
        if self.avail(c.pred).is_none() {
            self.lose_all(c);
            return;
        }
        let roles = [
            (&c.agent, Role::Agent),
            (&c.patient, Role::Patient),
            (&c.thing, Role::Thing),
            (&c.owner, Role::Owner),
            (&c.place, Role::Place),
            (&c.source, Role::Agent),
        ];
        for (arg, role) in roles {
            if let Arg::Thing { concept, .. } = arg {
                if self.avail(*concept).is_none() {
                    self.lose(role);
                }
            }
        }
        let mut time = Some(&c.time);
        while let Some(t) = time {
            time = None;
            match t {
                Time::Today if self.avail(Concept::Today).is_none() => self.lose(Role::Time),
                Time::Tonight if self.avail(Concept::Night).is_none() => self.lose(Role::Time),
                Time::Tomorrow if self.avail(Concept::Tomorrow).is_none() => self.lose(Role::Time),
                Time::Yesterday if self.avail(Concept::Yesterday).is_none() => self.lose(Role::Time),
                Time::Day(_) if self.exact(Concept::Day).is_none() => self.lose(Role::Time),
                Time::Until(inner) => time = Some(inner),
                _ => {}
            }
        }
        if c.coins.is_some() && self.exact(Concept::Coin).is_none() {
            self.lose(Role::Qty);
        }
        if let Some(r) = &c.reason {
            self.cover(r);
        }
        if let Some(l) = &c.link {
            for o in &l.others {
                self.cover(o);
            }
        }
    }
}

impl R<'_> {
    /// The concept itself only: a coin is not a thing, a name is not a thing.
    pub(super) fn exact(&mut self, c: Concept) -> Option<Concept> {
        if self.cx.says.binary_search(&c).is_ok() {
            if !self.used.contains(&c) {
                self.used.push(c);
            }
            Some(c)
        } else {
            None
        }
    }
}

fn set_line(plan: &SpeechPlan) -> Option<String> {
    let content = plan.utt.content.as_ref()?;
    let own = content.frame.as_ref().and_then(|f| f.message.as_deref().cloned());
    let message = own.unwrap_or_else(|| crate::english::adapt::reading_to_mcl_free(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty }).0);
    crate::english::constructions::set_lines::wording(&message, plan.register)
}
