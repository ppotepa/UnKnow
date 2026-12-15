//! A claim: one event meant, as an MCL message with the frame it came from kept as its view
//! (docs/lingua.md 13.1, step 3S1c). Not yet used by the rest of `know`.
//!
//! The view is read, the message is changed: order, equality, the hash bytes and the saved
//! token are the view's; `covers`, `merge`, `contradicts` and `blur` run on the message through
//! `lingua` and are proven equal to the frame's by `tests/claim_diff.rs`. A claim that is not
//! `exact` (a question about a role it also fills, or a time `About` more than 65,535 days)
//! falls back to the view's `Frame` method, so it is equal by construction.
use kernel::{Hash64, PersonId};
use lingua::mcl::frame_blur::blur_role;
use lingua::mcl::frame_conv::{from_frame, to_frame};
use lingua::mcl::frame_rules::contradicts_as_frame;
use lingua::mcl::Message;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use world::{Frame, Role};

/// One event meant. Eq, Ord and Hash go by the view alone.
#[derive(Clone, Debug)]
pub struct Claim {
    msg: Message,
    view: Frame,
    exact: bool,
}

impl Claim {
    /// The claim of a frame; total.
    pub fn from_frame(f: &Frame) -> Claim {
        let msg = from_frame(f);
        let exact = to_frame(&msg) == Ok(*f);
        Claim { msg, view: *f, exact }
    }

    /// The claim of a message, only when a frame can hold it; else the reasons `to_frame` gives
    /// (`source`, `attribute`, `certainty`, `act`, ...).
    pub fn try_from_message(m: &Message) -> Result<Claim, Vec<&'static str>> {
        let view = to_frame(m)?;
        Ok(Claim { msg: m.clone(), view, exact: true })
    }

    pub fn view(&self) -> &Frame {
        &self.view
    }

    pub fn message(&self) -> &Message {
        &self.msg
    }

    /// True when the message gives the view back.
    pub fn exact(&self) -> bool {
        self.exact
    }

    /// True when `o` says the same with equal or less detail, in the same mode.
    pub fn covers(&self, o: &Claim) -> bool {
        if self.view.verb != o.view.verb || self.view.mode != o.view.mode {
            return false;
        }
        if self.exact && o.exact {
            self.msg.covers(&o.msg)
        } else {
            self.view.covers(&o.view)
        }
    }

    /// Two compatible claims make one fuller claim; None where `Frame::merge` is None.
    pub fn merge(&self, o: &Claim) -> Option<Claim> {
        if !(self.exact && o.exact) {
            return self.view.merge(&o.view).map(|f| Claim::from_frame(&f));
        }
        let msg = self.msg.merge(&o.msg)?;
        let view = to_frame(&msg).ok()?;
        Some(Claim { msg, view, exact: true })
    }

    /// True when the two cannot both be so, by the frame's rule.
    pub fn contradicts(&self, o: &Claim) -> bool {
        if self.exact && o.exact {
            contradicts_as_frame(&self.msg, &o.msg)
        } else {
            self.view.contradicts(&o.view)
        }
    }

    /// The claim with one role blurred one rung.
    pub fn blur(&self, role: Role, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Claim {
        if self.exact {
            let msg = blur_role(&self.msg, role, kind_of, today);
            if let Ok(view) = to_frame(&msg) {
                return Claim { msg, view, exact: true };
            }
        }
        Claim::from_frame(&self.view.blur(role, kind_of, today))
    }

    /// How much is still known, by the view.
    pub fn specificity(&self) -> u8 {
        self.view.specificity()
    }

    /// The view's bytes.
    pub fn hash_into(&self, h: &mut Hash64) {
        self.view.hash_into(h);
    }

    /// The frame's token, version 1.
    pub fn encode(&self) -> String {
        self.view.encode()
    }

    pub fn decode(token: &str) -> Option<Claim> {
        Frame::decode(token).map(|f| Claim::from_frame(&f))
    }
}

impl PartialEq for Claim {
    fn eq(&self, o: &Claim) -> bool {
        self.view == o.view
    }
}

impl Eq for Claim {}

impl PartialOrd for Claim {
    fn partial_cmp(&self, o: &Claim) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Claim {
    fn cmp(&self, o: &Claim) -> Ordering {
        self.view.cmp(&o.view)
    }
}

impl Hash for Claim {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut h = Hash64::new();
        self.view.hash_into(&mut h);
        state.write_u64(h.finish());
    }
}
