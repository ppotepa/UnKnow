//! A claim: one event meant, as an MCL message with the frame it came from kept as its view
//! (docs/lingua.md 13.1, step 3S1c). Not yet used by the rest of `know`.
//!
//! Since step 4L1a the claim is its message: equality, the hash bytes and the saved token come
//! from the message's canonical form. The order is a key computed from the message that
//! reproduces the frame's old order (verb, then agent, patient, thing, place, time, mode), so that
//! every place that takes "the first" of a sorted set chooses as it did; a canonical order of
//! MCL's own is a later packet. `covers`, `merge`, `contradicts` and `blur` run on the message
//! through `lingua` and are proven equal to the frame's by `tests/claim_diff.rs`. A claim that is
//! not `exact` (a question about a role it also fills, or a time `About` more than 65,535 days)
//! falls back to the view's `Frame` method for those four, so it is equal by construction. The
//! view is still read by the callers; it goes at 4L1h.
use kernel::{Hash64, PersonId};
use lingua::mcl::frame_blur::blur_role;
use lingua::mcl::frame_conv::{from_frame, to_frame};
use lingua::mcl::frame_rules::contradicts_as_frame;
use lingua::mcl::token_v1;
use lingua::mcl::Message;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use world::{Frame, Mode, Ref, Role, Thing, When, Where};

/// The width of the order key: a leading byte, then verb (1), agent (5), patient (5), thing (3),
/// place (5), time (5) and mode (6).
const KEY: usize = 31;

/// One event meant. Eq and Hash go by the message's canonical bytes, Ord by the key of them.
#[derive(Clone)]
pub struct Claim {
    msg: Message,
    view: Frame,
    exact: bool,
    /// The message's canonical bytes (`Message::to_bytes`), computed once.
    canon: Box<[u8]>,
    /// The old frame order of the message, as bytes that compare as the frame did.
    key: [u8; KEY],
}

/// An enum tag, then its payload big-endian in a fixed width, so that bytes compare as the derived
/// `Ord` of the enum does (a payload is only compared when the tags are equal).
fn put(key: &mut [u8; KEY], at: &mut usize, tag: u8, payload: u32, width: usize) {
    key[*at] = tag;
    let b = payload.to_be_bytes();
    key[*at + 1..*at + 1 + width].copy_from_slice(&b[4 - width..]);
    *at += 1 + width;
}

fn put_ref(key: &mut [u8; KEY], at: &mut usize, r: Ref) {
    let (tag, p) = match r {
        Ref::Unknown => (0, 0),
        Ref::Someone => (1, 0),
        Ref::Kind(k) => (2, u32::from(k)),
        Ref::Person(p) => (3, p.0),
        Ref::Beast(b) => (4, u32::from(b)),
        Ref::Town => (5, 0),
        Ref::SomeBeast => (6, 0),
        Ref::Unspecified => (7, 0),
    };
    put(key, at, tag, p, 4);
}

/// The order key: what the claim's frame sorts by, as bytes.
fn order_key(f: &Frame) -> [u8; KEY] {
    let mut key = [0u8; KEY];
    let mut at = 1;
    key[at] = f.verb as u8;
    at += 1;
    put_ref(&mut key, &mut at, f.agent);
    put_ref(&mut key, &mut at, f.patient);
    let (tag, p, w) = match f.thing {
        Thing::None => (0, 0, 2),
        Thing::Item(k) => (1, u32::from(k), 2),
        Thing::Coins(n) => (2, u32::from(n), 2),
        Thing::Fields => (3, 0, 2),
        Thing::Stores => (4, 0, 2),
        Thing::Help => (5, 0, 2),
        Thing::Work => (6, 0, 2),
        Thing::Feeling(k) => (7, u32::from(k), 2),
    };
    put(&mut key, &mut at, tag, p, w);
    let (tag, p) = match f.place {
        Where::Unknown => (0, 0),
        Where::Outside => (1, 0),
        Where::InTown => (2, 0),
        Where::Wild(n) => (3, u32::from(n)),
        Where::Near(p) => (4, p.0),
        Where::At(p) => (5, p.0),
    };
    put(&mut key, &mut at, tag, p, 4);
    let (tag, p) = match f.time {
        When::Unknown => (0, 0),
        When::LongAgo => (1, 0),
        When::Lately => (2, 0),
        When::About(d) => (3, d),
        When::Day(d) => (4, d),
    };
    put(&mut key, &mut at, tag, p, 4);
    match f.mode {
        Mode::Fact => key[at] = 0,
        Mode::Not => key[at] = 1,
        Mode::Maybe => key[at] = 2,
        Mode::Wants(r) => {
            key[at] = 3;
            at += 1;
            put_ref(&mut key, &mut at, r);
        }
        Mode::Asks(role) => {
            key[at] = 4;
            key[at + 1] = role as u8;
        }
        Mode::AsksIf => key[at] = 5,
    }
    key
}

fn hex(text: &str) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut token = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        token.push(DIGITS[usize::from(b >> 4)] as char);
        token.push(DIGITS[usize::from(b & 15)] as char);
    }
    token
}

fn unhex(token: &str) -> Option<String> {
    if token.len() > 4096 || !token.len().is_multiple_of(2) {
        return None;
    }
    let bytes = token
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

impl Claim {
    /// The claim of a frame; total.
    pub fn from_frame(f: &Frame) -> Claim {
        let msg = from_frame(f);
        let read = to_frame(&msg);
        let exact = read == Ok(*f);
        Claim::build(msg, *f, exact)
    }

    /// Every claim is made here: the message's bytes and the order key are taken once.
    fn build(msg: Message, view: Frame, exact: bool) -> Claim {
        let canon = msg.to_bytes().into_boxed_slice();
        // The key is the view's, not what the message reads as: an inexact claim (a question
        // naming the role it asks) sorts as its frame did, not as the frame with that role empty.
        Claim { msg, view, exact, canon, key: order_key(&view) }
    }

    fn of_message(msg: Message, view: Frame) -> Claim {
        Claim::build(msg, view, true)
    }

    /// The claim of a message, only when a frame can hold it; else the reasons `to_frame` gives
    /// (`source`, `attribute`, `certainty`, `act`, ...).
    pub fn try_from_message(m: &Message) -> Result<Claim, Vec<&'static str>> {
        let view = to_frame(m)?;
        Ok(Claim::of_message(m.clone(), view))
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
        Some(Claim::of_message(msg, view))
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
                return Claim::of_message(msg, view);
            }
        }
        Claim::from_frame(&self.view.blur(role, kind_of, today))
    }

    /// How much is still known, by the view.
    pub fn specificity(&self) -> u8 {
        self.view.specificity()
    }

    /// The message's canonical bytes.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.canon.len() as u32).bytes(&self.canon);
    }

    /// The token, version 2: the message's text in hex. A claim that is not exact (a question about a
    /// role it also fills) carries after a `~` the frame's token of its view, so that a record of it
    /// replays as it was made while the view still exists (the message alone cannot hold the role);
    /// the part after the `~` goes with the view at 4L1h. A frame's token (version 1) is still read.
    pub fn encode(&self) -> String {
        if self.exact {
            hex(&self.msg.spell())
        } else {
            format!("{}~{}", hex(&self.msg.spell()), self.view.encode())
        }
    }

    /// The claim of a token of version 2, or of version 1 through the legacy reader; none for
    /// anything that is not canonical.
    pub fn decode(token: &str) -> Option<Claim> {
        if let Some((a, b)) = token.split_once('~') {
            let text = unhex(a)?;
            let frame = Frame::decode(b)?;
            let claim = Claim::from_frame(&frame);
            return (!claim.exact && claim.msg.spell() == text && Message::parse(&text).is_ok()).then_some(claim);
        }
        let text = unhex(token)?;
        let msg = if text.starts_with("mcl1") {
            let m = Message::parse(&text).ok()?;
            if m.spell() != text {
                return None;
            }
            m
        } else {
            // Version 1: the legacy reader gives the message; the frame it held is kept as the view
            // (while the view exists), so a record of an inexact claim replays as it was made.
            let msg = token_v1::decode(token)?;
            let claim = Claim::from_frame(&Frame::decode(token)?);
            return (claim.msg == msg).then_some(claim);
        };
        Claim::try_from_message(&msg).ok()
    }

    /// The token of version 1, for the readers of a legacy line that must write back what they read.
    pub fn encode_v1(&self) -> String {
        self.view.encode()
    }
}

/// A claim is shown as its view, as the frame was, until the view goes (4L1h): the pins of the
/// town print reports and requests with `{:?}`.
impl std::fmt::Debug for Claim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.view, f)
    }
}

impl PartialEq for Claim {
    fn eq(&self, o: &Claim) -> bool {
        // The key is part of equality so that equal claims compare Equal: two frames that share one
        // message (an inexact question) stay two claims, as they were, and Hash (canon only) agrees.
        self.canon == o.canon && self.key == o.key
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
        self.key.cmp(&o.key).then_with(|| self.canon.cmp(&o.canon))
    }
}

impl Hash for Claim {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut h = Hash64::new();
        h.bytes(&self.canon);
        state.write_u64(h.finish());
    }
}
