//! The English side of the neutral listener read (contract C2, packet B02C).
//!
//! The port hands over a [`ListenerView`] in neutral terms. English needs its own [`LanguageContext`]: it is built
//! here, once for each read, from the view and from what the adapter itself taught the listener ([`taught`]), and
//! the graph, the hints and the compatibility attachment (the English [`Analysis`]) all come from that one read.
//! The other way, [`listener_facts`], turns an English context into facts for a caller that still holds one.
//!
//! What the view cannot say to English is a named [`Loss`], never a silent drop: [`losses`] lists them for a view.

use crate::concepts::Concept;
use crate::english::reference::{Kind, Mention};
use crate::english::{Analysis, Daypart, LanguageContext, Quality, Referent, Utterance};
use crate::mcl::Context;
use crate::plan::{Attachment, Gap, ListenerFacts, ListenerReading, ListenerView, MentionKind, PartOfDay, SearchStop, TurnReadings, ViewMention, ViewReferent};

use super::English;

#[cfg(test)]
mod tests;

/// What English keeps for a listener beside the neutral view: the ways of asking it was taught, the words it was
/// taught as kinds of known things, and its own last utterance (the English form of the prior turn).
struct Taught {
    learned: Vec<(String, String)>,
    coined: Vec<(String, Concept)>,
    last: Option<Utterance>,
}

/// The adapter-private attachment of a [`ListenerView`] for an English listener (`ListenerView::taught`).
pub fn taught(learned: Vec<(String, String)>, coined: Vec<(String, Concept)>, last: Option<Utterance>) -> Attachment {
    Attachment::of(Taught { learned, coined, last })
}

/// What the English adapter cannot take from a view as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// `prior` is given and `taught` holds no English last utterance: English reads only its own form of the last turn,
    /// so the prior meaning is not used.
    PriorMeaning,
    /// A referent (by id) has no concept: no pronoun can point at it, so it is left out.
    ReferentWithoutConcept(u32),
    /// A refusal mention (by place in the list) holds no English words: "Why not?" cannot go back to it.
    RefusalWithoutWords(usize),
    /// `knows` or `says` was not in strictly rising order. Repaired: English looks words up by bisection, so the copy it
    /// reads is sorted and without doubles.
    VocabularyOrder,
    /// `taught` is not what [`taught`] makes: ignored.
    ForeignTaught,
    /// A mention (by place in the list) has a quality the reader has no word for: it is read without one.
    QualityWithoutWord(usize),
}

fn kind_of(kind: MentionKind) -> Kind {
    match kind {
        MentionKind::Person => Kind::Person,
        MentionKind::Place => Kind::Place,
        MentionKind::Thing => Kind::Thing,
        MentionKind::Price => Kind::Price,
        MentionKind::Refusal => Kind::Refusal,
        MentionKind::Asked => Kind::Asked,
    }
}

fn mention_kind(kind: Kind) -> MentionKind {
    match kind {
        Kind::Person => MentionKind::Person,
        Kind::Place => MentionKind::Place,
        Kind::Thing => MentionKind::Thing,
        Kind::Price => MentionKind::Price,
        Kind::Refusal => MentionKind::Refusal,
        Kind::Asked => MentionKind::Asked,
    }
}

impl From<PartOfDay> for Daypart {
    fn from(part: PartOfDay) -> Self {
        match part {
            PartOfDay::Morning => Daypart::Morning,
            PartOfDay::Afternoon => Daypart::Day,
            PartOfDay::Evening => Daypart::Evening,
            PartOfDay::Night => Daypart::Night,
        }
    }
}

impl From<Daypart> for PartOfDay {
    fn from(part: Daypart) -> Self {
        match part {
            Daypart::Morning => PartOfDay::Morning,
            Daypart::Day => PartOfDay::Afternoon,
            Daypart::Evening => PartOfDay::Evening,
            Daypart::Night => PartOfDay::Night,
        }
    }
}

/// A list of concepts as English reads it (rising, without doubles), and whether the list had to be put right.
fn ordered(concepts: &[Concept]) -> (Vec<Concept>, bool) {
    let mut list = concepts.to_vec();
    let rising = list.windows(2).all(|pair| pair[0] < pair[1]);
    if !rising {
        list.sort();
        list.dedup();
    }
    (list, !rising)
}

/// The English context of a view, and what of the view it could not take.
fn context_of(view: &ListenerView<'_>) -> (LanguageContext, Vec<Loss>) {
    let mut lost = Vec::new();
    let (knows, knows_fixed) = ordered(view.knows);
    let (says, says_fixed) = ordered(view.says);
    if knows_fixed || says_fixed {
        lost.push(Loss::VocabularyOrder);
    }
    let own = view.taught.get::<Taught>();
    if own.is_none() && !view.taught.is_empty() {
        lost.push(Loss::ForeignTaught);
    }
    let mut referents = Vec::with_capacity(view.referents.len());
    for r in view.referents {
        match r.concept {
            Some(concept) => referents.push(Referent { id: r.id, concept, person: r.person, name: r.name.clone() }),
            None => lost.push(Loss::ReferentWithoutConcept(r.id)),
        }
    }
    let mut mentions = Vec::with_capacity(view.mentions.len());
    for (at, m) in view.mentions.iter().enumerate() {
        let said = m.said.get::<Utterance>().map(|u| Box::new(u.clone()));
        if matches!(m.kind, MentionKind::Refusal | MentionKind::Asked) && said.is_none() {
            lost.push(Loss::RefusalWithoutWords(at));
        }
        let quality = match m.quality {
            Some(c) => {
                let q = Quality::from_mcl(c);
                if q.is_none() {
                    lost.push(Loss::QualityWithoutWord(at));
                }
                q
            }
            None => None,
        };
        mentions.push(Mention { kind: kind_of(m.kind), concept: m.concept, name: m.name.clone(), id: m.id, coins: m.coins, plural: m.plural, said, quality, ago: m.ago });
    }
    let last = own.and_then(|t| t.last.clone());
    if view.prior.is_some() && last.is_none() {
        lost.push(Loss::PriorMeaning);
    }
    let context = LanguageContext {
        knows,
        says,
        referents,
        last,
        mentions,
        speaker_name: view.speaker_name.map(str::to_string),
        addressee_name: view.addressee_name.map(str::to_string),
        daypart: view.part_of_day.map(Daypart::from),
        here: view.here,
        learned: own.map(|t| t.learned.clone()).unwrap_or_default(),
        coined: own.map(|t| t.coined.clone()).unwrap_or_default(),
    };
    (context, lost)
}

/// What English cannot take from this view as it is. Empty: the view reads as the English context it stands for.
pub fn losses(view: &ListenerView<'_>) -> Vec<Loss> {
    context_of(view).1
}

/// The facts of an English context, for a caller that still holds one: the view of these facts gives the same context
/// back (`prior` stays empty, English keeping its own last utterance in `taught`). A pair of lists that were not in
/// order stays as it is; the adapter puts it right when it reads.
pub fn listener_facts(listener: &LanguageContext) -> ListenerFacts {
    ListenerFacts {
        knows: listener.knows.clone(),
        says: listener.says.clone(),
        referents: listener
            .referents
            .iter()
            .map(|r| ViewReferent { id: r.id, concept: Some(r.concept), person: r.person, name: r.name.clone() })
            .collect(),
        mentions: listener
            .mentions
            .iter()
            .map(|m| ViewMention {
                kind: mention_kind(m.kind),
                concept: m.concept,
                name: m.name.clone(),
                id: m.id,
                coins: m.coins,
                plural: m.plural,
                quality: m.quality.and_then(Quality::mcl),
                ago: m.ago,
                said: m.said.as_deref().map_or_else(Attachment::default, |u| Attachment::of(u.clone())),
            })
            .collect(),
        prior: None,
        speaker_name: listener.speaker_name.clone(),
        addressee_name: listener.addressee_name.clone(),
        part_of_day: listener.daypart.map(PartOfDay::from),
        here: listener.here,
        taught: taught(listener.learned.clone(), listener.coined.clone(), listener.last.clone()),
    }
}

impl English<'_> {
    /// One English read of a line for one English listener: the turns and the analysis of the same pass. The listener's
    /// vocabulary and referents govern both. A listener who has no place of its own stands where the context's own
    /// `SelfRec` record says. The compatibility form of `LanguagePort::read_for_listener`.
    pub(crate) fn read_english(&self, text: &str, context: &Context, listener: &LanguageContext) -> (TurnReadings, Analysis) {
        // the one primary read of a listener's turn: its whole read (every composition child, completion and repair)
        // debits one account when the switch is on, and the first stop met refuses any deed
        let ((mut turns, analysis), stop) = crate::english::graph::listener_turn(|| {
            if listener.here.is_none() && !context.records.is_empty() {
                return crate::english::turns::read_turn(text, &English::new(listener).context(context));
            }
            crate::english::turns::read_turn(text, listener)
        });
        if let Some(stop) = stop {
            refuse_deeds(&mut turns, text, stop);
        }
        (turns, analysis)
    }
}

/// A turn whose account ran out: no turn is kept (a search that was cut leaves no unique winner, and nothing may be
/// done from half a reading), and the first stop is named over the whole line.
fn refuse_deeds(read: &mut TurnReadings, text: &str, stop: SearchStop) {
    let end = text.trim_end().len();
    let whole = (text.len() - text.trim_start().len()).min(end)..end;
    read.turns.clear();
    read.truncated = true;
    read.declined = false;
    read.gaps.retain(|gap| !matches!(gap, Gap::SearchLimit(..)));
    read.gaps.insert(0, Gap::SearchLimit(whole, stop));
}

/// The neutral reading of one English read: graph, hints and the analysis, all from the same pass.
pub(super) fn read(adapter: &English<'_>, text: &str, context: &Context, view: &ListenerView<'_>) -> ListenerReading {
    let (listener, _) = context_of(view);
    let (turns, analysis) = adapter.read_english(text, context, &listener);
    let mut hints = crate::english::compat::hints_of(&analysis);
    // A line with no turn and no reading: what was caught of it, for a guess that is said as one.
    if turns.turns.is_empty() && analysis.readings.is_empty() && analysis.sentences.is_empty() {
        hints.partial = crate::english::partial::of(text, &listener);
    }
    ListenerReading { turns, hints, attached: crate::english::compat::attach(analysis) }.checked(text)
}
