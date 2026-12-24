//! What the job pays and what it asks to be done, of the request the resident would name.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::{work_request, Ask};
use crate::answers::Said as _;

/// "What does the job pay?": the reward of that request.
pub(crate) fn pay_asked(a: &Ask) -> Option<SpeechPlan> {
    let r = work_request(a)?;
    Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).certainty(Certainty::Sure).register(a.reg).said())
}
