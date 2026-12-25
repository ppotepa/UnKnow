//! Answers from what the person knows, one file for each family of questions (masterplan 4S2 to 4S7).
//! Each file reads the question it answers and gives the plan of the answer; `reply.rs` dispatches.
pub mod place;
pub mod combine;
pub mod people;
pub mod me;
pub mod own;
pub mod work;
pub mod requests;
pub(crate) mod takeup;
pub(crate) mod takeup_done;
pub(crate) mod query;
pub(crate) mod hush;
pub(crate) mod offers;
pub(crate) mod selfmodel;
pub(crate) mod townmodel;
pub(crate) mod canon;
pub(crate) mod coined;
pub(crate) mod frames_q;
pub(crate) mod kinds;
pub mod fallback;
pub mod recall;
pub(crate) mod day;
pub(crate) mod deeds;
pub(crate) mod extra;
pub mod talk;
pub(crate) mod followup;
pub mod time;
pub mod news;
pub(crate) mod notice;
pub(crate) mod exchange;
pub(crate) mod making;
pub(crate) mod wellbeing;
pub(crate) mod buying;
pub(crate) mod projection;
pub(crate) mod claims;
pub(crate) mod site;
pub(crate) mod telling;
pub(crate) mod when;
pub(crate) mod movement;
pub(crate) mod reach;
pub(crate) mod restated;
pub(crate) mod holdings;
pub(crate) mod works;
pub(crate) mod tasks;
pub(crate) mod opinion;
pub(crate) mod presence;
pub(crate) mod families;
pub(crate) mod plans;
pub(crate) mod habit;
pub(crate) mod unanswered;
pub(crate) mod nonanswer;
pub(crate) mod posted;
pub(crate) mod roles;
pub(crate) mod company;
pub(crate) mod conflict;
mod going;
mod caring;
mod common;
pub(crate) mod social;
pub(crate) mod quarrels;
pub(crate) mod weighed;
pub(crate) mod which;
pub(crate) mod modes;
pub(crate) mod sources;
mod owing;
mod ways;
pub(crate) mod visitor;
pub(crate) mod statement;

#[cfg(test)]
mod asked_tests;

#[cfg(test)]
mod projection_tests;

#[cfg(test)]
#[path = "../answers_native_tests.rs"]
mod native_tests;

/// The plan of a line built with `Say`. When the message cannot name something the plan names (a place
/// name the legend does not take, a kind it has no word for: the message then has an unknown there), the
/// message is not kept and the plan goes the adapter's way as before, so the text never changes.
pub(crate) trait Said {
    fn said(self) -> lingua::speech_plan::SpeechPlan;
}

impl Said for lingua::say::Say {
    fn said(self) -> lingua::speech_plan::SpeechPlan {
        use lingua::mcl::{Ent, Node};
        let mut p = self.plan();
        if let Some(c) = p.utt.content.as_mut() {
            let lossy = c.frame.as_ref().and_then(|f| f.message.as_ref()).is_some_and(|m| m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Unknown))));
            // An unknown participant inside a report cannot erase its attribution.
            let reported = c.frame.as_ref().and_then(|f| f.message.as_ref()).is_some_and(|m|
                matches!(m.nodes.first(), Some(Node::Op { op: lingua::mcl::Op::Says, .. })));
            if lossy && !reported {
                c.frame = None;
            }
        }
        p
    }
}
