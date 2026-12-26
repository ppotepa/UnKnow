//! What one listener has when a line arrives (packet P08, docs/lingua.md section 22).
//!
//! A [`Hearing`] says what reached this listener. A [`ThreadView`] is a bounded copy of what the pair of
//! speaker and listener has open in their talk. Both own their data: no reference to [`Chat`] or [`Conv`]
//! is kept, so the reader, the binder and the observer can share them without `&Chat`. Nothing in the live
//! route calls this yet (P09 wires it in).
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use lingua::verdict::Trouble;
use lingua::mentions::Mention;
use lingua::concepts::Concept;

use super::interpret::{Anchor, Claim, LocationTopic};
use super::{Chat, Delivery, Quote, Reach, STALE};

/// Open prices copied into a view: the cap `Conv::open` keeps when a price is said.
pub(super) const VIEW_OPEN: usize = 4;
/// Mentions copied into a view: the cap `reference::note` keeps.
pub(super) const VIEW_MENTIONS: usize = lingua::mentions::KEEP;
/// Locations copied into a view: the cap of `Conv::note_location`.
pub(super) const VIEW_LOCATIONS: usize = 8;
/// Reports copied into a view: the cap `Conv::reports` keeps when a report is said.
pub(super) const VIEW_REPORTS: usize = 8;

/// Which line, said by whom, heard by whom and when.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct TurnKey {
    pub line: u64,
    pub speaker: PersonId,
    pub listener: PersonId,
    pub heard_at: GameTime,
}

/// What reached one listener. The text is what they heard: a blurred line carries the blurred words, and
/// the original never enters this record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Hearing {
    pub key: TurnKey,
    /// The words as heard; empty when nothing reached the listener.
    pub text: String,
    /// Some of the words were lost on the way.
    pub blurred: bool,
    /// The line was said to this listener.
    pub to_me: bool,
    /// The line was said to somebody else.
    pub to_other: bool,
    /// The listener pays attention: addressed, named or already in the talk.
    pub attends: bool,
}

impl Hearing {
    /// `to` is whom the speaker addressed, if anyone. `heard` is what reached the listener.
    pub(super) fn new(key: TurnKey, heard: String, blurred: bool, to: Option<PersonId>, attends: bool) -> Hearing {
        Hearing {
            key,
            text: heard,
            blurred,
            to_me: to == Some(key.listener),
            to_other: to.is_some_and(|to| to != key.listener),
            attends,
        }
    }

    /// From the delivery made to this listener: only its `heard` text is taken, never the original line.
    pub(super) fn from_delivery(key: TurnKey, to: Option<PersonId>, blurred: bool, attends: bool, delivery: &Delivery) -> Hearing {
        Hearing::new(key, delivery.heard.clone(), blurred, to, attends && delivery.reach != Reach::OutOfRange)
    }

    /// Something reached the listener.
    pub(super) fn audible(&self) -> bool {
        !self.text.is_empty()
    }
}

/// The clarification the pair left open, for the listener who asked it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ClarifyView {
    pub original: String,
    pub trouble: Trouble,
}

/// What a pair has open in its talk, copied out of one `Conv`. Empty (`Default`) when the pair has no talk,
/// the talk is closed, or it is older than `STALE`.
///
/// Who writes each field of the `Conv` it is copied from (all in `Chat::speak` after delivery, so that only a
/// part really heard changes the talk, except where noted):
/// - `anchor`: `Anchor::delivered`; replaced at each delivery.
/// - `open`: fresh in-stock prices, at most `VIEW_OPEN`, oldest dropped first; a sale or withdrawal removes one.
/// - `mentions`: `engage` (what was heard) and `speak` (what was said), newest first, at most `VIEW_MENTIONS`.
/// - `locations`: `speak` sets a row for the pair; `engage` clears the row of the listener. At most `VIEW_LOCATIONS`.
/// - `follow_topic`: `speak`, replaced at each delivery.
/// - `claim`: `speak`; kept only while it is shared by this pair (`Claim::shared`).
/// - `last_question`: `speak`, the question the resident last answered here.
/// - `clarification`: `speak` sets it; `take_clarification` consumes it. Copied only for the listener it was asked of.
/// - `reports`: `speak`, news ids said here, at most `VIEW_REPORTS`, oldest dropped first.
/// - `started` and `idle`: `engage` creates the talk and refreshes `last_at`.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct ThreadView {
    /// The talk this was copied from; `None` for an empty view.
    pub conv: Option<u32>,
    pub started: GameTime,
    /// Seconds since the last line of the talk.
    pub idle: u64,
    pub anchor: Anchor,
    /// Prices said between this pair and not yet taken, oldest first.
    pub open: Vec<Quote>,
    /// Newest first.
    pub mentions: Vec<Mention>,
    /// Oldest first, `(speaker, listener, topic)`.
    pub locations: Vec<(PersonId, PersonId, LocationTopic)>,
    pub follow_topic: Option<(Concept, lingua::mcl::Message)>,
    pub claim: Option<Claim>,
    pub last_question: Option<u64>,
    pub clarification: Option<ClarifyView>,
    /// Oldest first.
    pub reports: Vec<u64>,
}

impl ThreadView {
    pub(super) fn is_empty(&self) -> bool {
        self.conv.is_none()
    }
}

/// The last `cap` rows of a list kept oldest first.
fn newest<T: Clone>(rows: &[T], cap: usize) -> Vec<T> {
    rows[rows.len().saturating_sub(cap)..].to_vec()
}

impl Chat {
    /// What `speaker` and `listener` have open in their talk at `now`. Reads only; it consumes no clarification
    /// and expires nothing. Only the talk of this very pair is read, so a bystander of a line said to somebody
    /// else gets an empty view, and a price quoted to another visitor is not in it.
    pub(super) fn view_of(&self, listener: PersonId, speaker: PersonId, now: GameTime) -> ThreadView {
        let Some(c) = self.conv_of(listener, speaker).map(|i| &self.convs[i]).filter(|c| !c.closed) else {
            return ThreadView::default();
        };
        let idle = now.since(c.last_at);
        if idle > STALE || c.members.len() != 2 {
            return ThreadView::default();
        }
        let pair = |a: PersonId, b: PersonId| (a == listener && b == speaker) || (a == speaker && b == listener);
        let open: Vec<Quote> = c.open.iter().copied().filter(|q| pair(q.me, q.asker)).collect();
        let locations: Vec<_> = c.locations.iter().copied().filter(|(by, to, _)| pair(*by, *to)).collect();
        ThreadView {
            conv: Some(c.id),
            started: c.started,
            idle,
            anchor: c.anchor,
            open: newest(&open, VIEW_OPEN),
            mentions: c.mentions.iter().take(VIEW_MENTIONS).cloned().collect(),
            locations: newest(&locations, VIEW_LOCATIONS),
            follow_topic: c.follow_topic.clone(),
            claim: c.claim.clone().filter(|claim| claim.shared(speaker, listener) || claim.shared(listener, speaker)),
            last_question: c.exchange.as_ref().filter(|e| pair(e.by, e.to)).map(|e| e.question),
            clarification: c.clarification.as_ref()
                .filter(|q| q.player == speaker && q.listener == listener)
                .map(|q| ClarifyView { original: q.original.clone(), trouble: q.trouble.clone() }),
            reports: newest(&c.reports, VIEW_REPORTS),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Clarification, Conv, Exchange, Member};
    use kernel::{Hash64, PlaceId};
    use know::context::Context;
    use lingua::verdict::Kind as Gap;
    use world::things::ThingId;

    const HOST: PersonId = PersonId(1);
    const ONE: PersonId = PersonId(10);
    const TWO: PersonId = PersonId(11);
    const NOW: GameTime = GameTime(100_000);

    fn conv(id: u32, a: PersonId, b: PersonId, at: GameTime) -> Conv {
        Conv {
            id,
            members: vec![Member { who: a, engagement: 0, last: at }, Member { who: b, engagement: 0, last: at }],
            ctx: Context::new(id),
            refs: Vec::new(),
            last: None,
            mentions: Vec::new(),
            relatives: Vec::new(),
            last_at: at,
            closed: false,
            newest: Vec::new(),
            quote: None,
            open: Vec::new(),
            pardoned: Vec::new(),
            haggled: 0,
            manner: Default::default(),
            order: None,
            last_said: None,
            last_parts: None,
            last_ground: None,
            told_news: None,
            which: None,
            forms: Vec::new(),
            locations: Vec::new(),
            anchor: Anchor::None,
            story: None,
            dispute: None,
            suspended: None,
            claim: None,
            reports: Vec::new(),
            delivered_news: Vec::new(),
            follow_topic: None,
            asked: None,
            clarification: None,
            exchange: None,
            last_told: None,
            last_heard: None,
            started: at,
            guess: None,
            opens: Vec::new(),
        }
    }

    fn price(asker: PersonId, stack: u32) -> Quote {
        Quote { me: HOST, asker, thing: ThingId(stack), qty: 1, coins: 3 }
    }

    fn key(listener: PersonId) -> TurnKey {
        TurnKey { line: 7, speaker: ONE, listener, heard_at: NOW }
    }

    fn delivery(listener: PersonId, reach: Reach, understood: bool, heard: &str) -> Delivery {
        Delivery { listener, reach, understood, heard: heard.to_string() }
    }

    fn chat_with(c: Conv) -> Chat {
        let mut chat = Chat::new();
        chat.convs.push(c);
        chat
    }

    #[test]
    fn one_sentence_gives_three_hearings_and_no_shared_thread() {
        let mut talk = conv(1, HOST, ONE, NOW);
        talk.open.push(price(ONE, 5));
        talk.anchor = Anchor::News;
        let chat = chat_with(talk);
        let said = "How much is the bread?";
        let third = PersonId(12);
        let addressed = Hearing::from_delivery(key(HOST), Some(HOST), false, true, &delivery(HOST, Reach::Attentive, true, said));
        let overheard = Hearing::from_delivery(key(third), Some(HOST), false, false, &delivery(third, Reach::Understood, true, said));
        let whispered = Hearing::from_delivery(key(third), Some(HOST), false, false, &delivery(third, Reach::OutOfRange, false, ""));
        assert!(addressed.to_me && !addressed.to_other && addressed.attends && addressed.audible());
        assert!(!overheard.to_me && overheard.to_other && !overheard.attends && overheard.audible());
        assert!(!whispered.to_me && whispered.to_other && !whispered.audible());
        assert_ne!(addressed, overheard);
        assert_ne!(overheard, whispered);
        assert_ne!(addressed, whispered);
        let mine = chat.view_of(HOST, ONE, NOW);
        assert!(!mine.is_empty() && mine.open.len() == 1 && mine.anchor == Anchor::News);
        assert!(chat.view_of(third, ONE, NOW).is_empty());
        assert!(chat.view_of(third, HOST, NOW).is_empty());
    }

    #[test]
    fn a_blurred_line_carries_the_blurred_text() {
        let original = "How much is the bread?";
        let d = delivery(HOST, Reach::Heard, false, "How much is ... bread?");
        let h = Hearing::from_delivery(key(HOST), Some(HOST), true, true, &d);
        assert!(h.blurred && h.text == "How much is ... bread?" && h.text != original);
    }

    #[test]
    fn a_price_quoted_to_another_visitor_is_not_in_my_view() {
        let mut talk = conv(1, HOST, ONE, NOW);
        talk.open.push(price(ONE, 5));
        // a row for somebody else that stands in the same talk is left out, too
        talk.open.push(price(TWO, 6));
        let chat = chat_with(talk);
        assert_eq!(chat.view_of(HOST, ONE, NOW).open, vec![price(ONE, 5)]);
        assert!(chat.view_of(HOST, TWO, NOW).is_empty());
        assert!(chat.view_of(TWO, ONE, NOW).is_empty());
    }

    #[test]
    fn a_stale_or_closed_talk_gives_an_empty_view() {
        let mut talk = conv(1, HOST, ONE, NOW);
        talk.open.push(price(ONE, 5));
        let mut chat = chat_with(talk);
        assert!(!chat.view_of(HOST, ONE, GameTime(NOW.0 + STALE)).is_empty());
        let late = GameTime(NOW.0 + STALE + 1);
        assert!(chat.view_of(HOST, ONE, late).is_empty());
        assert_eq!(chat.convs.len(), 1, "the talk still exists");
        chat.convs[0].closed = true;
        assert!(chat.view_of(HOST, ONE, NOW).is_empty());
    }

    #[test]
    fn building_a_view_twice_changes_no_hash_and_no_state() {
        let mut talk = conv(1, HOST, ONE, NOW);
        talk.open.push(price(ONE, 5));
        talk.reports.push(3);
        talk.locations.push((ONE, HOST, LocationTopic::OwnWork(PlaceId(2))));
        talk.exchange = Some(Exchange { by: HOST, to: ONE, latest: true, question: 9, pair: None, answer: None, words: String::new(), in_focus: false });
        talk.clarification = Some(Clarification {
            player: ONE,
            listener: HOST,
            original: "Where is".to_string(),
            trouble: Trouble { kind: Gap::Unknown { span: (0, 1), class: "noun".to_string() }, certain: true },
        });
        let chat = chat_with(talk);
        let hash = |chat: &Chat| {
            let mut h = Hash64::new();
            chat.hash_into(&mut h);
            h.finish()
        };
        let before = hash(&chat);
        let first = chat.view_of(HOST, ONE, NOW);
        let second = chat.view_of(HOST, ONE, NOW);
        assert_eq!(first, second);
        assert_eq!(hash(&chat), before);
        assert!(chat.convs[0].clarification.is_some(), "the clarification was not consumed");
        assert_eq!(first.last_question, Some(9));
        assert_eq!(first.clarification.as_ref().map(|q| q.original.as_str()), Some("Where is"));
        // the same clarification is not for the other side, nor for a third person
        assert!(chat.view_of(ONE, HOST, NOW).clarification.is_none());
        assert_eq!(first.reports, vec![3]);
        assert_eq!(first.locations.len(), 1);
    }

    #[test]
    fn the_caps_hold_at_the_limit_and_one_over() {
        let mention = |n: u32| Mention {
            kind: lingua::mentions::Kind::Price,
            concept: Concept::Bread,
            name: None,
            id: Some(n),
            coins: None,
            plural: false,
            said: None,
            quality: None,
            ago: 0,
        };
        for over in [0usize, 1] {
            let mut talk = conv(1, HOST, ONE, NOW);
            for n in 0..(VIEW_OPEN + over) as u32 {
                talk.open.push(price(ONE, n));
            }
            for n in 0..(VIEW_MENTIONS + over) as u32 {
                talk.mentions.push(mention(n));
            }
            for n in 0..(VIEW_LOCATIONS + over) as u32 {
                talk.locations.push((ONE, HOST, LocationTopic::OwnWork(PlaceId(n))));
            }
            for n in 0..(VIEW_REPORTS + over) as u64 {
                talk.reports.push(n);
            }
            let view = chat_with(talk).view_of(HOST, ONE, NOW);
            assert_eq!(view.open.len(), VIEW_OPEN);
            assert_eq!(view.mentions.len(), VIEW_MENTIONS);
            assert_eq!(view.locations.len(), VIEW_LOCATIONS);
            assert_eq!(view.reports.len(), VIEW_REPORTS);
            // the oldest row goes, the newest stays (mentions are newest first)
            assert_eq!(view.open.last().map(|q| q.thing), Some(ThingId((VIEW_OPEN + over - 1) as u32)));
            assert_eq!(view.reports.first().copied(), Some(over as u64));
            assert_eq!(view.mentions.first().and_then(|m| m.id), Some(0));
        }
    }
}
