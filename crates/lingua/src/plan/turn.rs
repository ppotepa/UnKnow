//! A turn as a small graph of moves (docs/lingua.md section 22).
//!
//! One line can hold several moves, and a move keeps what a [`Message`] cannot carry: where its
//! words stand, under what scope it was said, and which of its roles are still open. Nothing here
//! knows the town. A reader proposes turns; only the listener binds them and decides.

/// Version of the listener graph contract, independent of the save format.
pub const CONTRACT_VERSION: u16 = 2;

use super::{Gap, Readings, Standing};
use crate::mcl::{Act, Ent, Message, Node, NodeId, Op, Role};
use std::ops::Range;

/// The most moves of one turn. A reader that finds more sets [`TurnReadings::truncated`].
pub const MAX_MOVES: usize = 8;
/// The most turns a reader hands over for one line.
pub const MAX_TURNS: usize = 16;

/// Under what a move was said. Only a `Direct` move may ever lead to a deed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// Said for itself.
    Direct,
    /// Under the speaker's own words about asking: "I am asking if ...", "I wonder whether ...".
    Asked,
    /// Someone's words retold: "he said that ...".
    Reported,
    /// A condition or what would follow from it: "if you sold it, ...".
    Supposed,
    /// Words named as words.
    Quoted,
}

impl Scope {
    /// The scope the meaning itself shows, for a reader that tells no scope of its own: what stands
    /// under a condition or in somebody's words or mind is never said for itself. A joined line is as
    /// far from being said for itself as the farthest of its parts.
    pub fn of(meaning: &Message) -> Scope {
        let node = |id: NodeId| meaning.nodes.get(usize::from(id.0));
        let mut scope = Scope::Direct;
        let mut open = vec![NodeId(0)];
        // Each node is taken once, so this ends for a message nobody has validated too.
        let mut seen = vec![false; meaning.nodes.len()];
        while let Some(at) = open.pop() {
            let Some(current) = node(at) else { continue };
            if std::mem::replace(&mut seen[usize::from(at.0)], true) {
                continue;
            }
            if let Node::Ev { roles, .. } = current {
                open.extend(roles.iter().map(|(_, child)| *child));
            }
            let Node::Op { op, args } = current else { continue };
            let mine = args.first().and_then(|h| node(*h)) == Some(&Node::En(Ent::Speaker));
            let found = match op {
                Op::If(_) | Op::InCase | Op::AsIf => Scope::Supposed,
                Op::AsksWhether | Op::AsksFor(_) if mine => Scope::Asked,
                Op::Says | Op::AsksWhether | Op::AsksFor(_) => Scope::Reported,
                Op::Believes | Op::Knows | Op::Wants | Op::Wishes if !mine && meaning.act != Act::AskIf => Scope::Reported,
                _ => {
                    open.extend(args.iter().copied());
                    continue;
                }
            };
            scope = scope.max(found);
            open.extend(args.iter().copied());
        }
        scope
    }
}

/// Why a role has no definite value yet. The kinds are never folded into one another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Open {
    /// The speaker left it open on purpose ("something", "anyone"). It is an answer, not a gap,
    /// and nothing of the talk before may fill it.
    Indefinite,
    /// The role the question asks for.
    Asked,
    /// A pronoun or a bare "the" that points at something said or seen before.
    Anaphor,
    /// A word the reader does not know stands here.
    Unknown,
    /// The meaning needs the role and the line does not give it.
    Missing,
}

/// A role of an event of a move that is not settled by the line alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// The event in the move's message.
    pub event: NodeId,
    pub role: Role,
    pub open: Open,
    /// The words that stand for it; empty at the end of the move when there are none.
    pub source: Range<usize>,
}

/// What a line puts first. MCL has no focus, so it is kept beside the meaning, never in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FocusKind {
    /// "only X".
    Only,
    /// "still X".
    Still,
    /// "even X".
    Even,
    /// "It was X who ...", "What I need is X": the clause is plain and X was put forward.
    Cleft,
}

/// A focus on one node of the move's message. A move has at most one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus {
    pub kind: FocusKind,
    pub node: NodeId,
}

/// What a move carries beside its meaning and its slots. All of it is optional and bounded: one focus, one lost focus,
/// at most one lost role of each kind (`Role::ALL`). Nothing here is part of a [`Message`], a codec or a save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// What the line put forward, when the reader placed it on a node.
    pub focus: Option<Focus>,
    /// A focus the reader saw and could not place: said openly, not dropped.
    pub focus_lost: Option<FocusKind>,
    /// The roles the wording of this move could not say (a move built from a part that was really said).
    pub lost: Vec<Role>,
}

/// The terms of a deal: the amount (a quantity or a price), the time it holds for and the deadline.
pub const DEAL_TERMS: [Role; 3] = [Role::Amount, Role::Time, Role::Until];

/// Whether an act proposes or settles something for the speaker.
fn settles(act: Act) -> bool {
    matches!(act, Act::Request | Act::Order | Act::Offer | Act::Promise | Act::Propose | Act::Accept | Act::Refuse | Act::Cancel)
}

/// Whether wording a message without the `lost` roles drops a term of a deal that its act proposes or settles: what is
/// said then is no longer the deal that was meant, and nothing may be done on it.
pub fn loses_deal(message: &Message, lost: &[Role]) -> bool {
    settles(message.act) && lost.iter().any(|role| DEAL_TERMS.contains(role))
}

/// One thing done with the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub source: Range<usize>,
    pub scope: Scope,
    pub meaning: Message,
    pub slots: Vec<Slot>,
    pub marks: Marks,
}

impl Move {
    /// A move with no marks.
    pub fn plain(source: Range<usize>, scope: Scope, meaning: Message, slots: Vec<Slot>) -> Move {
        Move { source, scope, meaning, slots, marks: Marks::default() }
    }

    /// Whether the move could lead to a deed once the listener has bound and checked it: said for
    /// itself, by an act that proposes or settles something, with no role open and no term of a deal lost in the
    /// wording. "I will buy something" is understood and still settles nothing, so an indefinite role counts as open here.
    pub fn can_act(&self) -> bool {
        self.proposes() && self.slots.is_empty() && !loses_deal(&self.meaning, &self.marks.lost)
    }

    /// Whether the speaker proposes or settles something for itself here, whatever roles are still open.
    pub fn proposes(&self) -> bool {
        self.scope == Scope::Direct && settles(self.meaning.act)
    }
}

/// How one move bears on another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bond {
    /// The later move says again, in other words, what the speaker had meant before the first one
    /// turned the listener's reading down ("No, I am asking if ...").
    Restates,
    And,
    Or,
    But,
    Because,
    SoThat,
    If,
    Unless,
    Before,
    After,
    While,
    Although,
    /// "As I was saying, ...": the move goes back to what was said before the last thing said.
    Resumes,
}

/// The place `Link::from` has when the link runs from what was said before this line: "But ...", "That's why ...".
pub const BEFORE: u8 = u8::MAX;

/// A labelled link between two moves of one turn, by their places in [`Turn::moves`], or from what was said before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    pub from: u8,
    pub to: u8,
    pub bond: Bond,
    /// A word says so. False when the reader only supposes it from the order.
    pub explicit: bool,
}

/// One way to take the whole line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// In the order they were said.
    pub moves: Vec<Move>,
    pub links: Vec<Link>,
    /// 0 to 100.
    pub confidence: u8,
}

impl Turn {
    /// Checks the shape: links point at moves, meanings are valid and slots point at their events.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.moves.is_empty() || self.moves.len() > MAX_MOVES {
            return Err("number of moves");
        }
        if self.confidence > 100 {
            return Err("confidence");
        }
        let outside = |l: &Link| (l.from != BEFORE && l.from as usize >= self.moves.len()) || l.to as usize >= self.moves.len();
        if self.links.iter().any(|l| l.from == l.to || outside(l)) {
            return Err("link");
        }
        for m in &self.moves {
            if m.meaning.validate().is_err() {
                return Err("meaning");
            }
            if m.slots.iter().any(|s| s.event.0 as usize >= m.meaning.nodes.len()) {
                return Err("slot");
            }
            let focus_outside = m.marks.focus.is_some_and(|f| f.node.0 as usize >= m.meaning.nodes.len());
            if focus_outside || (m.marks.focus.is_some() && m.marks.focus_lost.is_some()) {
                return Err("focus");
            }
            if m.marks.lost.len() > Role::ALL.len() {
                return Err("marks");
            }
        }
        Ok(())
    }

    /// [`Turn::validate`], and the turn as a reading of this very text: every span (of a move, of a slot, of a part not
    /// understood) lies in the text on byte boundaries, and every slot names an event of its move's message, a role
    /// that event holds (a role the meaning needs and the line does not give may be missing) and an entity as its target.
    pub fn validate_in(&self, text: &str) -> Result<(), &'static str> {
        self.validate()?;
        for m in &self.moves {
            if !within(&m.source, text) {
                return Err("move source");
            }
            for node in &m.meaning.nodes {
                if let Node::Nx { start, len } = node {
                    let (start, end) = (usize::from(*start), usize::from(*start) + usize::from(*len));
                    if *len > 0 && !within(&(start..end), text) {
                        return Err("part not understood");
                    }
                }
            }
            for slot in &m.slots {
                if !within(&slot.source, text) {
                    return Err("slot source");
                }
                let Some(Node::Ev { roles, .. }) = m.meaning.nodes.get(usize::from(slot.event.0)) else {
                    return Err("slot target");
                };
                match roles.iter().find(|(role, _)| *role == slot.role) {
                    Some((_, to)) if matches!(m.meaning.nodes.get(usize::from(to.0)), Some(Node::En(_))) => {}
                    Some(_) => return Err("slot target"),
                    None if slot.open == Open::Missing => {}
                    None => return Err("slot role"),
                }
            }
        }
        Ok(())
    }
}

/// Whether a span of bytes lies in the text, from one character to another.
fn within(span: &Range<usize>, text: &str) -> bool {
    span.start <= span.end && span.end <= text.len() && text.is_char_boundary(span.start) && text.is_char_boundary(span.end)
}

/// What a reader made of one line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnReadings {
    /// Best first. Two of the same confidence are a tie, and a tie is not settled here.
    pub turns: Vec<Turn>,
    pub gaps: Vec<Gap>,
    /// The reader does not cover this kind of line at all. Only then may an older reader be asked:
    /// a gap (other than a `Gap::Conversion` alone), a tie or a search cut short is an answer, not an invitation to guess elsewhere.
    pub declined: bool,
    /// The reader stopped at a limit, so a reading may be missing.
    pub truncated: bool,
}

impl TurnReadings {
    /// The reader has nothing to say about lines of this kind.
    pub fn declined() -> Self {
        Self { declined: true, ..Self::default() }
    }

    /// The port's standing on the whole line. It read the line when a turn has the shape of a turn; it refused it when
    /// it answered with turns none of which is one, with a gap, or with a search cut short; it passed it on only when it
    /// answered nothing at all. A `Gap::Conversion` is no answer about the line: the reader holds a reading that it
    /// cannot state as a typed meaning without a loss, so it has no turn to give and does not refuse the line. Alone (no
    /// turn, no other gap, no cut search) it passes the line on, as an answer of nothing does, and the older reading
    /// the adapter attached stays for the caller. Every other gap is a refusal. Nothing revives a refusal. The one copy
    /// of this rule: `ListenerReading::standing`, `english::graph::standing` and the town's choice of a reading all
    /// read it from here.
    pub fn standing(&self) -> Standing {
        if self.turns.iter().any(|turn| turn.validate().is_ok()) {
            Standing::Read
        } else if !self.turns.is_empty() || self.gaps.iter().any(|gap| !matches!(gap, Gap::Conversion(_))) || self.truncated {
            Standing::Refused
        } else {
            Standing::PassedOn
        }
    }

    /// Plain readings as turns of one move each, for an adapter without a reader of turns.
    pub fn of(readings: Readings) -> Self {
        let declined = readings.candidates.is_empty() && readings.gaps.is_empty();
        let truncated = readings.candidates.len() > MAX_TURNS;
        let mut turns: Vec<Turn> = readings.candidates.into_iter().map(|c| Turn {
            moves: vec![Move { source: c.source, scope: Scope::of(&c.meaning), meaning: c.meaning, slots: Vec::new(), marks: Default::default() }],
            links: Vec::new(),
            confidence: c.confidence.min(100),
        }).collect();
        turns.sort_by_key(|t| std::cmp::Reverse(t.confidence));
        turns.truncate(MAX_TURNS);
        Self { turns, gaps: readings.gaps, declined, truncated }
    }

    /// The readings as a reading of this text must be: turns that are not ([`Turn::validate_in`]) are dropped, never
    /// mended; the rest are best first (equal confidence keeps the reader's order) and at most `MAX_TURNS`. Whatever was
    /// dropped or cut says that a reading may be missing (`truncated`), and a reader that dropped a turn has not declined
    /// the line. A reading that already is as it must be comes back unchanged.
    pub fn checked(mut self, text: &str) -> Self {
        let read = self.turns.len();
        self.turns.retain(|turn| turn.validate_in(text).is_ok());
        let mut cut = self.turns.len() != read;
        self.turns.sort_by_key(|turn| std::cmp::Reverse(turn.confidence));
        if self.turns.len() > MAX_TURNS {
            self.turns.truncate(MAX_TURNS);
            cut = true;
        }
        if cut {
            self.truncated = true;
            self.declined = false;
        }
        self
    }

    /// The turns with what each line implies written into its moves (`mcl::implied`), whatever port read them: a time, an
    /// aspect, the certainty of a question. No node moves, so the slots stay true. A no-op while the switch is off.
    pub fn implied(mut self) -> Self {
        for mv in self.turns.iter_mut().flat_map(|turn| turn.moves.iter_mut()) {
            mv.meaning = crate::mcl::implied::fill_in_place(mv.meaning.clone());
        }
        self
    }

    /// The one best turn, when nothing stands beside it, nothing of the line was left unread and the
    /// search was complete.
    pub fn only(&self) -> Option<&Turn> {
        let best = self.turns.first()?;
        let tied = self.turns.get(1).is_some_and(|t| t.confidence == best.confidence);
        (!tied && !self.truncated && self.gaps.is_empty()).then_some(best)
    }

    /// Whether a compatibility planner that cannot identify the authorizing move must keep the turn read-only.
    pub fn protects_deeds(&self) -> bool {
        // The compatibility planner has no source-move ID. A single complete
        // actionable move is the only case where attribution is unambiguous.
        let Some(turn) = self.only() else { return true };
        !matches!(turn.moves.as_slice(), [source] if source.can_act())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Candidate;

    fn message(line: &str) -> Message {
        Message::parse(line).unwrap()
    }

    fn wish() -> Message {
        message("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing")
    }

    fn candidate(confidence: u8) -> Candidate {
        Candidate { source: 0..4, meaning: wish(), confidence }
    }

    #[test]
    fn plain_readings_become_turns_of_one_direct_move() {
        let read = TurnReadings::of(Readings { candidates: vec![candidate(60), candidate(90)], gaps: Vec::new() });
        assert!(!read.declined && !read.truncated);
        assert_eq!(read.turns.iter().map(|t| t.confidence).collect::<Vec<_>>(), [90, 60]);
        let best = read.only().unwrap();
        assert_eq!(best.validate(), Ok(()));
        assert_eq!(best.moves[0].scope, Scope::Direct);
        assert!(!best.moves[0].can_act(), "a question never acts");
    }

    #[test]
    fn a_tie_a_cut_search_and_a_gap_are_not_a_refusal_to_read() {
        let tie = TurnReadings::of(Readings { candidates: vec![candidate(70), candidate(70)], gaps: Vec::new() });
        assert!(tie.only().is_none() && !tie.declined);
        let gap = TurnReadings::of(Readings { candidates: Vec::new(), gaps: vec![Gap::Unknown(0..4)] });
        assert!(gap.only().is_none() && !gap.declined);
        assert!(TurnReadings::of(Readings::default()).declined);
        let many = TurnReadings::of(Readings { candidates: (0..=MAX_TURNS).map(|i| candidate(i as u8)).collect(), gaps: Vec::new() });
        assert!(many.truncated && many.turns.len() == MAX_TURNS && many.only().is_none());
    }

    #[test]
    fn only_a_settled_direct_move_can_act() {
        let offer = message("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Flour | n3 En addressee");
        let direct = Move { source: 0..9, scope: Scope::Direct, meaning: offer, slots: Vec::new(), marks: Default::default() };
        assert!(direct.can_act());
        for scope in [Scope::Asked, Scope::Reported, Scope::Supposed, Scope::Quoted] {
            assert!(!Move { scope, ..direct.clone() }.can_act(), "{scope:?}");
        }
        let open = Slot { event: NodeId(0), role: Role::Theme, open: Open::Indefinite, source: 0..9 };
        assert!(!Move { slots: vec![open], ..direct }.can_act());
    }

    #[test]
    fn only_a_single_complete_actionable_reading_can_reach_deed_checks() {
        let offer = message("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Flour | n3 En addressee");
        let direct = Move { source: 0..4, scope: Scope::Direct, meaning: offer, slots: Vec::new(), marks: Default::default() };
        let read = |moves| {
            TurnReadings { turns: vec![Turn { moves, links: Vec::new(), confidence: 80 }], gaps: Vec::new(), declined: false, truncated: false }
        };
        assert!(!read(vec![direct.clone()]).protects_deeds());
        let question = Move { meaning: wish(), ..direct.clone() };
        assert!(read(vec![question.clone()]).protects_deeds());
        assert!(read(vec![question.clone(), direct.clone()]).protects_deeds());
        let mut tied = read(vec![direct.clone()]);
        tied.turns.extend(read(vec![question]).turns);
        assert!(tied.protects_deeds());
        for scope in [Scope::Asked, Scope::Reported, Scope::Supposed, Scope::Quoted] {
            assert!(read(vec![Move { scope, ..direct.clone() }]).protects_deeds(), "{scope:?}");
        }
        let missing = Slot { event: NodeId(0), role: Role::Amount, open: Open::Missing, source: 4..4 };
        assert!(read(vec![Move { slots: vec![missing], ..direct }]).protects_deeds());
        assert!(TurnReadings::of(Readings::default()).protects_deeds());
    }

    #[test]
    fn a_turn_with_a_dangling_link_or_slot_is_refused() {
        let one = Move { source: 0..4, scope: Scope::Direct, meaning: wish(), slots: Vec::new(), marks: Default::default() };
        let turn = Turn { moves: vec![one.clone(), one.clone()], links: vec![Link { from: 0, to: 1, bond: Bond::Restates, explicit: true }], confidence: 80 };
        assert_eq!(turn.validate(), Ok(()));
        let mut dangling = turn.clone();
        dangling.links[0].to = 2;
        assert_eq!(dangling.validate(), Err("link"));
        let mut loose = turn.clone();
        loose.moves[0].slots.push(Slot { event: NodeId(9), role: Role::Theme, open: Open::Missing, source: 4..4 });
        assert_eq!(loose.validate(), Err("slot"));
        let crowded = Turn { moves: vec![one; MAX_MOVES + 1], links: Vec::new(), confidence: 80 };
        assert_eq!(crowded.validate(), Err("number of moves"));
    }
}
