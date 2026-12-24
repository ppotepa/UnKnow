//! Admission and audit of what a resident says (wave O01, packet E2).
//!
//! A resident may assert a fact only if its own knowledge supports it, or it
//! deliberately deceives, which is recorded as such. Questions, wishes,
//! offers, promises, opinions, figures of speech, guesses and "I don't know"
//! assert nothing and need no support.
//!
//! Two functions, kept apart on purpose:
//! - [`admit`] runs on the speaker's side before a line is said. It reads only
//!   the speaker's own beliefs ([`SpeakerView`]), never the world.
//! - [`audit`] is research only: it classifies what was said against the
//!   world at the reference time. It is pure, feeds nothing back into any
//!   mind, and its tags are never part of anything a listener receives
//!   (`HeardSpeech` has no such field). Its record is the chronicle kind
//!   `UtteranceAudit`, spelled by [`AuditTags::line`].
//!
//! Which state a plan claims is read from the line's message ([`claim_of`]): the plan is
//! text-level meaning, the message holds the state it asserts. Nothing is wired
//! into speech yet; fixed point only, no clock, no hash maps.

use know::state::{StateKey, StateView};
use know::Minds;
use kernel::{GameTime, PersonId, PlaceId};
use lingua::acts::Act;
use lingua::marks::Certainty;
use lingua::speech_plan::SpeechPlan;
use world::things::{At, Kind, Things};
use world::{Evidence, World};

use crate::handle::lies_at;

/// Base of the state kinds used for stock: `STOCK_BASE + kind of thing`.
pub const STOCK_BASE: u16 = 0x0100;

/// The state key of how many things of `kind` a person or place holds.
pub fn stock_key(kind: Kind, subject: u32) -> StateKey {
    StateKey { kind: STOCK_BASE + kind as u16, subject }
}

/// Who or what holds stock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holder {
    Person(PersonId),
    Place(PlaceId),
}

/// What is true now in a snapshot of the things: how many of `kind` the
/// holder has, counting what lies in their containers. The caller passes the
/// snapshot that is the reference time. Read only. What a place has is a matter of the
/// place: all that lies in its building, on every level, or on its ground.
pub fn world_stock(world: &World, things: &Things, kind: Kind, holder: Holder) -> i32 {
    let mut n = 0u32;
    for id in things.ids() {
        let Some(t) = things.get(id) else { continue };
        if t.kind != kind { continue; }
        let mine = match holder {
            Holder::Person(h) => things.root(id) == At::Held(h),
            Holder::Place(h) => lies_at(world, things, id) == Some(h),
        };
        if mine { n += u32::from(t.qty); }
    }
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// What is true, as the audit is given it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Truth {
    /// `None` when the world cannot be asked.
    pub value: Option<i32>,
    /// When the state last changed, if known: a belief held before it is stale.
    pub changed_at: Option<GameTime>,
}

impl Truth {
    pub fn of(value: i32) -> Truth { Truth { value: Some(value), changed_at: None } }
    pub fn unknown() -> Truth { Truth { value: None, changed_at: None } }
    pub fn changed(mut self, at: GameTime) -> Truth { self.changed_at = Some(at); self }
}

/// The state a plan asserts: a key and, when said, its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Claim { pub key: StateKey, pub value: Option<i32> }

/// The state a message asserts, read through `know::state::from_message` (lingua.md 13.4, 3S5b):
/// the claim a line carries is its message. A line whose message asserts no state (none at all, or
/// one that is not "the subject has the kind") has no claim, and is admitted as before.
pub fn claim_of(message: Option<&lingua::mcl::Message>) -> Option<Claim> {
    let (key, value) = know::state::from_message(message?)?;
    Some(Claim { key, value })
}

/// The state a line asserts, read from the line's own message (3S5: nothing is passed beside the plan).
/// A message that is itself "the subject has the kind" gives its own key. Otherwise `key` is the state
/// the speaker speaks of (a candidate's `evidence`: the shelf of the work place, or one's own stock) and
/// the words give the value: "I have 3 wheat." claims 3; "I need wheat." and "Nobody brings me wheat."
/// claim the shortage and say no value; any other line claims nothing.
pub fn claim_of_plan(plan: Option<&SpeechPlan>, key: Option<StateKey>) -> Option<Claim> {
    use lingua::mcl::{legend, Node, Role};
    let plan = plan?;
    let m = plan.utt.content.as_ref()?.frame.as_ref()?.message.as_deref()?;
    if let Some(c) = claim_of(Some(m)) {
        return Some(c);
    }
    let key = key?;
    if plan.utt.act != Act::Assert {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let is = |n: &str| legend::concept(n) == Some(*concept);
    if is("Have") && !attrs.negative {
        // the number is an amount, or the count of the thing described ("I have 3 wheat." counts the wheat)
        let value = roles.iter().find(|(r, _)| *r == Role::Amount).and_then(|(_, id)| match m.nodes.get(usize::from(id.0)) {
            Some(Node::Nu { n, coins: false }) => Some(*n as i32),
            _ => None,
        }).or_else(|| roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| match m.nodes.get(usize::from(id.0)) {
            Some(Node::En(lingua::mcl::Ent::Desc { count: Some(n), .. })) => Some(i32::from(*n)),
            _ => None,
        }));
        return Some(Claim { key, value });
    }
    if is("Need") || (is("Bring") && attrs.negative) {
        return Some(Claim { key, value: None });
    }
    None
}

/// The message that asserts `claim`: the inverse of [`claim_of`].
pub fn claim_message(claim: Claim) -> lingua::mcl::Message {
    know::state::to_message(claim.key, claim.value)
}

/// The speaker's own knowledge at the time of speaking. Nothing else.
#[derive(Clone, Copy)]
pub struct SpeakerView<'a> { pub minds: &'a Minds, pub who: PersonId, pub now: GameTime }

/// Why a speaker deceives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motive { Gain, Protect, Spare, Mischief }

/// A fact a licensed inference rests on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Premise { pub key: StateKey, pub value: i32 }

/// What the speaker means beyond the act: sincere, an opinion, a figure of
/// speech, an inference from premises, or a deliberate falsehood.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Intent {
    Sincere,
    Opinion,
    Figurative,
    Inference(Vec<Premise>),
    Deceive(Motive),
    /// News of a deed: no state to check; the support is that of the claim the speaker holds.
    Held(Support),
}

/// What supports an admitted assertion.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Support {
    /// Nothing is asserted, so nothing is needed.
    NotAssertive,
    /// The speaker saw it: the state held at `held_at`, seen at `learnt_at`.
    Observation { held_at: GameTime, learnt_at: GameTime },
    /// The speaker was told: `teller` is who told them, `hops` the length of the chain.
    Told { teller: Option<PersonId>, hops: u8, evidence: Evidence, held_at: GameTime, learnt_at: GameTime },
    /// Concluded from premises the speaker holds.
    Inference { premises: Vec<(Premise, GameTime)> },
}

impl Support {
    /// When the supported state held (the oldest premise for an inference).
    pub fn held_at(&self) -> Option<GameTime> {
        match self {
            Support::NotAssertive => None,
            Support::Observation { held_at, .. } | Support::Told { held_at, .. } => Some(*held_at),
            Support::Inference { premises } => premises.iter().map(|(_, t)| *t).min(),
        }
    }
}

/// Why a plan was refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reason {
    /// An assertion that names no state.
    NoClaim,
    /// The speaker holds no belief about it.
    NoBelief,
    /// The speaker holds a belief but not its value.
    ValueUnknown,
    /// The speaker believes otherwise, and is not deceiving.
    ContradictsOwnBelief { believed: i32 },
    /// An inference with no premises, or one the speaker does not hold.
    PremiseUnsupported(StateKey),
    /// A deceiving plan whose speaker believes nothing to the contrary.
    NotDeception,
}

/// The outcome of admission.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Admission {
    Admitted(Support),
    AdmittedAsDeception { motive: Motive },
    Refused(Reason),
}

/// True when saying the plan with this intent asserts a fact.
pub fn asserts(plan: &SpeechPlan, intent: &Intent) -> bool {
    plan.utt.act == Act::Assert
        && !matches!(plan.certainty, Certainty::Guess | Certainty::DontKnow)
        && !matches!(intent, Intent::Opinion | Intent::Figurative)
}

fn support_of(v: &StateView) -> Support {
    if v.teller.is_none() && v.hops == 0 && matches!(v.evidence, Evidence::Witnessed | Evidence::Own) {
        Support::Observation { held_at: v.held_at, learnt_at: v.learnt_at }
    } else {
        Support::Told { teller: v.teller, hops: v.hops, evidence: v.evidence, held_at: v.held_at, learnt_at: v.learnt_at }
    }
}

/// Decides whether the speaker may say this plan. Reads only the speaker's
/// own beliefs; the world is never consulted.
pub fn admit(plan: &SpeechPlan, claim: Option<Claim>, view: &SpeakerView, intent: &Intent) -> Admission {
    if !asserts(plan, intent) { return Admission::Admitted(Support::NotAssertive); }
    if let Intent::Held(s) = intent { return Admission::Admitted(s.clone()); }
    let Some(claim) = claim else { return Admission::Refused(Reason::NoClaim) };
    let own = view.minds.state(view.who, claim.key, view.now);
    if let Intent::Deceive(motive) = intent {
        // A lie needs something to lie against: the speaker believes otherwise.
        let believed = own.and_then(|v| v.value);
        return match (believed, claim.value) {
            (Some(b), Some(c)) if b != c => Admission::AdmittedAsDeception { motive: *motive },
            _ => Admission::Refused(Reason::NotDeception),
        };
    }
    if let Intent::Inference(premises) = intent {
        if premises.is_empty() { return Admission::Refused(Reason::PremiseUnsupported(claim.key)); }
        let mut held = Vec::with_capacity(premises.len());
        for p in premises {
            match view.minds.state(view.who, p.key, view.now) {
                Some(v) if v.value == Some(p.value) => held.push((*p, v.held_at)),
                _ => return Admission::Refused(Reason::PremiseUnsupported(p.key)),
            }
        }
        return Admission::Admitted(Support::Inference { premises: held });
    }
    let Some(v) = own else { return Admission::Refused(Reason::NoBelief) };
    match (v.value, claim.value) {
        (None, Some(_)) => Admission::Refused(Reason::ValueUnknown),
        (Some(b), Some(c)) if b != c => Admission::Refused(Reason::ContradictsOwnBelief { believed: b }),
        _ => Admission::Admitted(support_of(&v)),
    }
}

/// How firmly a speaker holds an admitted assertion (organic mode): a fact told by a source the
/// speaker has little reason to trust (mean below 0.4 on stock reports, with the estimate fairly
/// settled) is held as heard, not asserted. Everything else keeps the plan's own certainty.
pub fn held_certainty(plan: &SpeechPlan, admission: &Admission, minds: &Minds, who: PersonId) -> Certainty {
    use know::other::TrustDomain;
    use kernel::Fx;
    if plan.certainty != Certainty::Sure { return plan.certainty; }
    let Admission::Admitted(Support::Told { teller: Some(t), .. }) = admission else { return plan.certainty };
    let (mean, uncertainty) = minds.trust(who, *t, TrustDomain::StockReport).estimate();
    if mean < Fx::from_ratio(2, 5) && uncertainty <= Fx::from_ratio(1, 2) { Certainty::Heard } else { plan.certainty }
}

/// How the world stands against what was said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TruthStatus { Entailed, Contradicted, NotCheckable, Ambiguous }

impl TruthStatus {
    pub fn word(self) -> &'static str {
        match self {
            TruthStatus::Entailed => "entailed",
            TruthStatus::Contradicted => "contradicted",
            TruthStatus::NotCheckable => "not_checkable",
            TruthStatus::Ambiguous => "ambiguous",
        }
    }
}

/// The audit's tags. Independent of each other. Research only: nothing a
/// listener receives, nothing a mind reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuditTags {
    /// A fact was asserted that the speaker's knowledge did not support.
    pub unsupported_assertion: bool,
    /// Sincere, and the world contradicts it.
    pub honest_error: bool,
    /// The support is older than the last change of the state.
    pub stale_belief: bool,
    /// The plan was a deceive act.
    pub intentional_deception: bool,
    pub truth_status: TruthStatus,
}

impl AuditTags {
    /// The text of a chronicle `UtteranceAudit` event.
    pub fn line(&self, speaker: PersonId) -> String {
        format!(
            "p{} unsupported={} honest_error={} stale={} deception={} truth={}",
            speaker.0,
            u8::from(self.unsupported_assertion),
            u8::from(self.honest_error),
            u8::from(self.stale_belief),
            u8::from(self.intentional_deception),
            self.truth_status.word(),
        )
    }
}

/// Classifies what was said against `truth` at the reference time. Pure; the
/// result is for research and trace only.
pub fn audit(plan: &SpeechPlan, claim: Option<Claim>, truth: Truth, view: &SpeakerView, intent: &Intent) -> AuditTags {
    let said = asserts(plan, intent);
    let admission = admit(plan, claim, view, intent);
    let deceived = said && matches!(intent, Intent::Deceive(_));
    let unsupported = said && matches!(admission, Admission::Refused(_));
    let status = match (said, claim, truth.value) {
        (true, Some(Claim { value: Some(c), .. }), Some(t)) => if c == t { TruthStatus::Entailed } else { TruthStatus::Contradicted },
        (true, Some(Claim { value: None, .. }), Some(_)) => TruthStatus::Ambiguous,
        _ => TruthStatus::NotCheckable,
    };
    let stale = match (&admission, truth.changed_at) {
        (Admission::Admitted(s), Some(changed)) => s.held_at().is_some_and(|h| h < changed),
        _ => false,
    };
    AuditTags {
        unsupported_assertion: unsupported,
        honest_error: said && !deceived && status == TruthStatus::Contradicted,
        stale_belief: stale,
        intentional_deception: deceived,
        truth_status: status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use know::state::Stability;
    use lingua::concepts::Concept;
    use lingua::speech_plan::Content;

    const MERCHANT: PersonId = PersonId(1);
    const BAKER: PersonId = PersonId(2);
    const LISTENER: PersonId = PersonId(3);

    fn at(h: u64, m: u64) -> GameTime { GameTime(0).plus(h * GameTime::HOUR + m * GameTime::MINUTE) }
    fn loaves() -> StateKey { stock_key(Kind::Loaf, MERCHANT.0) }

    fn plan(act: Act, certainty: Certainty) -> SpeechPlan {
        let mut c = Content::new(Concept::Have);
        c.qty = Some(10);
        lingua::say::Say::of_content(act, &c).certainty(certainty).plan()
    }
    fn say_ten() -> SpeechPlan { plan(Act::Assert, Certainty::Sure) }
    fn ten() -> Option<Claim> { Some(Claim { key: loaves(), value: Some(10) }) }
    fn view(m: &Minds, now: GameTime) -> SpeakerView<'_> { SpeakerView { minds: m, who: MERCHANT, now } }

    fn merchant_saw_ten() -> Minds {
        let mut m = Minds::new(8);
        m.observe_state(MERCHANT, loaves(), 10, at(9, 0), at(9, 0), Stability::Mutable);
        m
    }

    #[test]
    fn merchant_stale_stock_is_honest_error_not_lie() {
        let m = merchant_saw_ten();
        let now = at(13, 0);
        let v = view(&m, now);
        let adm = admit(&say_ten(), ten(), &v, &Intent::Sincere);
        assert_eq!(adm, Admission::Admitted(Support::Observation { held_at: at(9, 0), learnt_at: at(9, 0) }));
        let truth = Truth::of(0).changed(at(12, 0));
        let tags = audit(&say_ten(), ten(), truth, &v, &Intent::Sincere);
        assert!(tags.honest_error && tags.stale_belief);
        assert!(!tags.intentional_deception && !tags.unsupported_assertion);
        assert_eq!(tags.truth_status, TruthStatus::Contradicted);
    }

    #[test]
    fn merchant_who_saw_the_sale_cannot_assert_ten() {
        let mut m = merchant_saw_ten();
        m.observe_state(MERCHANT, loaves(), 0, at(12, 0), at(12, 0), Stability::Mutable);
        let v = view(&m, at(13, 0));
        assert_eq!(admit(&say_ten(), ten(), &v, &Intent::Sincere), Admission::Refused(Reason::ContradictsOwnBelief { believed: 0 }));
        let tags = audit(&say_ten(), ten(), Truth::of(0), &v, &Intent::Sincere);
        assert!(tags.unsupported_assertion);
        // Never believed anything at all: refused as well.
        let none = Minds::new(8);
        assert_eq!(admit(&say_ten(), ten(), &view(&none, at(13, 0)), &Intent::Sincere), Admission::Refused(Reason::NoBelief));
        assert_eq!(admit(&say_ten(), None, &view(&none, at(13, 0)), &Intent::Sincere), Admission::Refused(Reason::NoClaim));
    }

    #[test]
    fn t06_deliberate_falsehood_is_tagged_privately() {
        let m = merchant_saw_ten();
        let v = view(&m, at(9, 30));
        let lie = Intent::Deceive(Motive::Gain);
        let claim = Some(Claim { key: loaves(), value: Some(0) });
        let plan = plan(Act::Assert, Certainty::Sure);
        assert_eq!(admit(&plan, claim, &v, &lie), Admission::AdmittedAsDeception { motive: Motive::Gain });
        let tags = audit(&plan, claim, Truth::of(10), &v, &lie);
        assert!(tags.intentional_deception && !tags.honest_error && !tags.unsupported_assertion);
        // Lying about what one does not know against is not deception.
        let blank = Minds::new(8);
        assert_eq!(admit(&plan, claim, &view(&blank, at(9, 30)), &lie), Admission::Refused(Reason::NotDeception));
        // The tag lives in the audit only: the exhaustive pattern names the field...
        let AuditTags { intentional_deception, .. } = tags;
        assert!(intentional_deception);
        // ...and the listener-side type has no field about deception, motive, intent or audit.
        // The pattern below has no `..`: a field added to `HeardSpeech` stops this from compiling until the field is
        // named here and passes the ban. It reads no source text, so moving or splitting organic.rs cannot blind it.
        fn every_field(h: &crate::organic::HeardSpeech) {
            let crate::organic::HeardSpeech { speech: _, listener: _, at: _, perceived_speaker: _, perceived_address: _, perceived_surface: _, clarity: _, tone: _ } = h;
        }
        let _: fn(&crate::organic::HeardSpeech) = every_field;
        const FIELDS: [&str; 8] = ["speech", "listener", "at", "perceived_speaker", "perceived_address", "perceived_surface", "clarity", "tone"];
        for field in FIELDS {
            for banned in ["decep", "motive", "intent", "audit", "frame", "lie"] {
                assert!(!field.contains(banned), "HeardSpeech must not carry `{banned}`: field `{field}`");
            }
        }
    }

    #[test]
    fn t07_questions_wishes_opinions_figures_assert_nothing() {
        let blank = Minds::new(8);
        let v = view(&blank, at(13, 0));
        let cases = [
            (plan(Act::AskIf, Certainty::Sure), Intent::Sincere),
            (plan(Act::Request, Certainty::Sure), Intent::Sincere),
            (plan(Act::Offer, Certainty::Sure), Intent::Sincere),
            (plan(Act::Promise, Certainty::Sure), Intent::Sincere),
            (plan(Act::Assert, Certainty::Sure), Intent::Opinion),
            (plan(Act::Assert, Certainty::Sure), Intent::Figurative),
            (plan(Act::Assert, Certainty::Guess), Intent::Sincere),
            (plan(Act::Assert, Certainty::DontKnow), Intent::Sincere),
        ];
        for (p, intent) in cases {
            assert!(!asserts(&p, &intent), "{:?} {:?}", p.utt.act, intent);
            assert_eq!(admit(&p, ten(), &v, &intent), Admission::Admitted(Support::NotAssertive));
            let tags = audit(&p, ten(), Truth::of(0), &v, &intent);
            assert!(!tags.unsupported_assertion && !tags.honest_error && !tags.stale_belief && !tags.intentional_deception);
            assert_eq!(tags.truth_status, TruthStatus::NotCheckable);
        }
    }

    #[test]
    fn licensed_inference_lists_premises() {
        let mut m = Minds::new(8);
        let flour = stock_key(Kind::Flour, BAKER.0);
        let oven = stock_key(Kind::Loaf, BAKER.0);
        m.observe_state(MERCHANT, flour, 5, at(8, 0), at(8, 0), Stability::Mutable);
        m.observe_state(MERCHANT, oven, 0, at(9, 0), at(9, 0), Stability::Mutable);
        let v = view(&m, at(10, 0));
        let claim = Some(Claim { key: stock_key(Kind::Loaf, 99), value: Some(1) });
        let premises = vec![Premise { key: flour, value: 5 }, Premise { key: oven, value: 0 }];
        let adm = admit(&say_ten(), claim, &v, &Intent::Inference(premises.clone()));
        assert_eq!(adm, Admission::Admitted(Support::Inference { premises: vec![(premises[0], at(8, 0)), (premises[1], at(9, 0))] }));
        let Admission::Admitted(s) = adm else { unreachable!() };
        assert_eq!(s.held_at(), Some(at(8, 0)));
        // A premise the speaker does not hold, or holds otherwise, or none at all: refused.
        let bad = vec![Premise { key: flour, value: 9 }];
        assert_eq!(admit(&say_ten(), claim, &v, &Intent::Inference(bad)), Admission::Refused(Reason::PremiseUnsupported(flour)));
        assert!(matches!(admit(&say_ten(), claim, &v, &Intent::Inference(Vec::new())), Admission::Refused(Reason::PremiseUnsupported(_))));
    }

    #[test]
    fn told_by_source_keeps_the_chain() {
        let mut m = Minds::new(8);
        m.hear_state(MERCHANT, Some(BAKER), loaves(), Some(10), at(9, 0), at(11, 0), Stability::Mutable);
        let v = view(&m, at(13, 0));
        let Admission::Admitted(s) = admit(&say_ten(), ten(), &v, &Intent::Sincere) else { panic!("told is support") };
        assert_eq!(s, Support::Told { teller: Some(BAKER), hops: 1, evidence: Evidence::Told, held_at: at(9, 0), learnt_at: at(11, 0) });
        // Told only that a belief exists, without the value: cannot assert a number.
        let mut n = Minds::new(8);
        n.hear_state(MERCHANT, Some(BAKER), loaves(), None, at(9, 0), at(11, 0), Stability::Mutable);
        assert_eq!(admit(&say_ten(), ten(), &view(&n, at(13, 0)), &Intent::Sincere), Admission::Refused(Reason::ValueUnknown));
        let _ = LISTENER;
    }

    #[test]
    fn stock_adapter_reads_the_world_and_the_line_is_one_line() {
        use world::things::Owner;
        let w = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        let mut t = Things::new();
        t.spawn(Kind::Loaf, At::Held(MERCHANT), 7, Owner::Person(MERCHANT)).unwrap();
        assert_eq!(world_stock(&w, &t, Kind::Loaf, Holder::Person(MERCHANT)), 7);
        assert_eq!(world_stock(&w, &t, Kind::Loaf, Holder::Person(BAKER)), 0);
        let m = merchant_saw_ten();
        let tags = audit(&say_ten(), ten(), Truth::of(7), &view(&m, at(13, 0)), &Intent::Sincere);
        let line = tags.line(MERCHANT);
        assert!(!line.contains('\n') && line.contains("truth=contradicted"));
    }
    #[test]
    fn low_trust_source_is_held_uncertain() {
        use know::other::TrustDomain;
        let mut m = Minds::new(8);
        m.hear_state(MERCHANT, Some(BAKER), loaves(), Some(10), at(9, 0), at(11, 0), Stability::Mutable);
        let adm = |m: &Minds| admit(&say_ten(), ten(), &view(m, at(13, 0)), &Intent::Sincere);
        // No evidence either way: asserted as before.
        assert_eq!(held_certainty(&say_ten(), &adm(&m), &m, MERCHANT), Certainty::Sure);
        // One wrong report is not yet settled; three are.
        m.note_outcome(MERCHANT, BAKER, TrustDomain::StockReport, false, at(12, 0));
        assert_eq!(held_certainty(&say_ten(), &adm(&m), &m, MERCHANT), Certainty::Sure);
        m.note_outcome(MERCHANT, BAKER, TrustDomain::StockReport, false, at(12, 0));
        m.note_outcome(MERCHANT, BAKER, TrustDomain::StockReport, false, at(12, 0));
        assert_eq!(held_certainty(&say_ten(), &adm(&m), &m, MERCHANT), Certainty::Heard);
        // Trust in another domain, or in another source, does not carry over; what was seen is not hedged.
        let mut other = Minds::new(8);
        other.hear_state(MERCHANT, Some(BAKER), loaves(), Some(10), at(9, 0), at(11, 0), Stability::Mutable);
        other.note_outcome(MERCHANT, BAKER, TrustDomain::Price, false, at(12, 0));
        other.note_outcome(MERCHANT, BAKER, TrustDomain::Price, false, at(12, 0));
        other.note_outcome(MERCHANT, BAKER, TrustDomain::Price, false, at(12, 0));
        assert_eq!(held_certainty(&say_ten(), &adm(&other), &other, MERCHANT), Certainty::Sure);
        let seen = merchant_saw_ten();
        assert_eq!(held_certainty(&say_ten(), &adm(&seen), &seen, MERCHANT), Certainty::Sure);
    }
}
