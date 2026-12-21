//! Work the town offers the player, seen as one list whatever paper or mouth it came from: the
//! requests on the board, the leader's tasks and the winter shift, and the offers residents make in
//! talk. The first three are a projection of what the engine already holds; the spoken ones are the
//! state of `opportunity_state.rs` (`Opportunities`, in `Life`, hashed once there is one).

use lingua::stock::Stock;
use crate::board::{Section, Source};
use crate::leader::TASK_MARK;
use crate::report::Answer;
use crate::shift::Job;
use crate::{Board, Life};
use kernel::{CityId, GameTime, PersonId, PlaceId};
use overmind::leader::TaskState;
use overmind::Society;
use sim::Sim;
use world::items::Item;

pub use crate::opportunity_state::{delivery_reward, Opportunities, Spoken, IDLE_DAYS};

/// A piece of work, by number. The number is the same however it is heard of and on every tick.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct OpportunityId(pub u32);

/// Where the work came from in today's engine. One id however it was heard of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// The leader's task, by its id.
    Task(u32),
    /// A request, by its id.
    Request(u32),
    /// The winter hand.
    Shift,
    /// An offer made in talk (wave 2).
    Spoken(u32),
}

/// Where a piece of work stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpportunityStatus {
    Open,
    /// Taken up by this person (the player, for the games' purposes).
    Taken(PersonId),
    Done,
    Lapsed,
    /// Taken up by someone other than the player.
    TakenByOther(PersonId),
}

/// Bits of the ways the player may have heard of a piece of work.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Channels(pub u8);

impl Channels {
    pub const BOARD: u8 = 1;
    pub const SPOKEN: u8 = 2;
    pub const RUMOUR: u8 = 4;
    pub const DIRECT: u8 = 8;

    /// True when the player heard of it by this way (one of the bits above).
    pub fn has(self, bit: u8) -> bool {
        self.0 & bit != 0
    }

    /// These ways and one more.
    pub fn with(self, bit: u8) -> Channels {
        Channels(self.0 | bit)
    }
}

/// One piece of work the town offers.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Opportunity {
    pub id: OpportunityId,
    pub city: CityId,
    pub origin: Origin,
    pub issuer: PersonId,
    /// Where the work is done, if it is somewhere.
    pub place: Option<PlaceId>,
    /// What the issuer asks to be brought or made, if it is goods.
    pub wants: Vec<(Item, u16)>,
    pub reward: u32,
    pub deadline: Option<GameTime>,
    pub status: OpportunityStatus,
    pub channels: Channels,
    /// Day posted or first spoken of.
    pub day: u32,
    /// The words of the paper or the offer, as the board shows them.
    pub text: String,
}

/// A leader's task as the game's chain holds it. The chain lives in the game, not in `Life`, so
/// the game builds these from `chain.lead.leader.tasks()` and hands them to `listed`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TaskView {
    pub id: u32,
    pub author: PersonId,
    /// The coins from the common stores for whoever does it.
    pub wage: u32,
    /// The day by which it is to be done.
    pub deadline: u32,
    pub state: TaskState,
}

/// The id a board note stands for (stable across ticks): a request `n` is `n | 1<<28`, a leader's
/// task is `task | 2<<28`, a shift is `place | 3<<28`. Other notes stand for no work.
pub fn id_of(note: &crate::board::Note) -> Option<OpportunityId> {
    match note.source {
        Source::Request(n) => Some(OpportunityId(n | 1 << 28)),
        Source::Warning(m) if m & TASK_MARK != 0 => Some(OpportunityId((m & !TASK_MARK) | 2 << 28)),
        Source::Hands(place, _) => Some(OpportunityId(place.0 | 3 << 28)),
        _ => None,
    }
}

/// The request a note stands for, as the book of requests holds it.
fn request_of(sim: &Sim, life: &Life, note: &crate::board::Note, rid: u32, player: PersonId, city: CityId) -> Option<Opportunity> {
    let r = life.request(rid)?;
    let agreed = r.terms.iter().find(|t| t.answer == Answer::Agree).map(|t| t.taker);
    let status = if r.done.is_some() {
        OpportunityStatus::Done
    } else if r.lapsed || r.beast_gone(sim) {
        OpportunityStatus::Lapsed
    } else {
        match agreed {
            Some(w) if w == player => OpportunityStatus::Taken(w),
            Some(w) => OpportunityStatus::TakenByOther(w),
            None => OpportunityStatus::Open,
        }
    };
    Some(Opportunity {
        id: id_of(note)?,
        city,
        origin: Origin::Request(rid),
        issuer: r.author,
        place: None,
        wants: Vec::new(),
        reward: u32::from(r.reward()),
        deadline: None,
        status,
        channels: Channels(Channels::BOARD),
        day: r.day,
        text: note.text.clone(),
    })
}

/// The leader's task a note stands for. A task the chain no longer holds reads as lapsed, as the
/// game says when the player tries to take it.
fn task_of(note: &crate::board::Note, tid: u32, tasks: &[TaskView], player: PersonId, city: CityId) -> Option<Opportunity> {
    let (issuer, reward, deadline, status) = match tasks.iter().find(|t| t.id == tid) {
        Some(t) => {
            let status = match t.state {
                TaskState::Open => OpportunityStatus::Open,
                TaskState::Taken(w) if w == player => OpportunityStatus::Taken(w),
                TaskState::Taken(w) => OpportunityStatus::TakenByOther(w),
                TaskState::Done => OpportunityStatus::Done,
                TaskState::Failed | TaskState::Lapsed(_) => OpportunityStatus::Lapsed,
            };
            (t.author, t.wage, Some(GameTime(u64::from(t.deadline) * GameTime::DAY)), status)
        }
        None => (note.author?, u32::from(note.reward), None, OpportunityStatus::Lapsed),
    };
    Some(Opportunity {
        id: id_of(note)?,
        city,
        origin: Origin::Task(tid),
        issuer,
        place: None,
        wants: Vec::new(),
        reward,
        deadline,
        status,
        channels: Channels(Channels::BOARD),
        day: note.day,
        text: note.text.clone(),
    })
}

/// The shift a note stands for: the wage and the hour are the job's, when it is still on offer.
fn shift_of(note: &crate::board::Note, place: PlaceId, absent: PersonId, jobs: &[Job], city: CityId) -> Option<Opportunity> {
    let job = jobs.iter().find(|j| j.work == place);
    Some(Opportunity {
        id: id_of(note)?,
        city,
        origin: Origin::Shift,
        issuer: job.map(|j| j.payer).or(note.author).unwrap_or(absent),
        place: Some(place),
        wants: Vec::new(),
        reward: job.map_or(0, |j| j.wage),
        deadline: job.map(|j| j.due),
        status: OpportunityStatus::Open,
        channels: Channels(Channels::BOARD),
        day: note.day,
        text: note.text.clone(),
    })
}

/// Every open or recent opportunity today's engine knows, projected from the board notes, the
/// requests, the leader's tasks and the winter shift. Order: by id; one entry for one piece of work.
/// `tasks` and `jobs` come from the game, which holds the chain and the shift (`TaskView` is built
/// from `chain.lead.leader.tasks()`, `jobs` from `Shift::vacancy`); `player` decides who is "taken by other".
#[allow(clippy::too_many_arguments)]
pub fn listed(sim: &Sim, _soc: &Society, board: &Board, life: &Life, city: CityId, tasks: &[TaskView], jobs: &[Job], player: PersonId) -> Vec<Opportunity> {
    let mut out: Vec<Opportunity> = Vec::new();
    for note in &board.notes {
        if !matches!(note.section, Section::Work | Section::Requests) {
            continue;
        }
        let Some(id) = id_of(note) else { continue };
        if out.iter().any(|o| o.id == id) {
            continue;
        }
        let op = match note.source {
            Source::Request(rid) => request_of(sim, life, note, rid, player, city),
            Source::Warning(m) => task_of(note, m & !TASK_MARK, tasks, player, city),
            Source::Hands(place, absent) => shift_of(note, place, absent, jobs, city),
            _ => None,
        };
        out.extend(op);
    }
    out.extend(life.opportunities().projected(city));
    out.sort_by_key(|o| o.id);
    out
}

/// One acceptance for every origin: whether the player may take this up, or the game's own words
/// for why not. The checks the paths for tasks, requests, shifts and spoken offers share: it is not
/// the player's own, and nobody has it, and it has not ended.
pub fn can_accept(op: &Opportunity, player: PersonId) -> Result<(), &'static str> {
    if op.issuer == player {
        return Err(refusal(Stock::RefuseOwn));
    }
    match op.status {
        OpportunityStatus::Open => Ok(()),
        OpportunityStatus::Taken(w) if w == player => Err(refusal(Stock::RefuseYouTook)),
        OpportunityStatus::Taken(_) | OpportunityStatus::TakenByOther(_) => Err(refusal(Stock::RefuseTaken)),
        OpportunityStatus::Done | OpportunityStatus::Lapsed => Err(refusal(Stock::RefuseGone)),
    }
}

/// The game's words for why an offer cannot be taken up, from the language.
pub(crate) fn refusal(s: Stock) -> &'static str {
    crate::speech::default_tongue().fixed(&s)
}

/// `can_accept` at a moment: also refused once the deadline, if there is one, has gone by.
pub fn can_accept_at(op: &Opportunity, player: PersonId, now: GameTime) -> Result<(), &'static str> {
    can_accept(op, player)?;
    match op.deadline {
        Some(d) if d < now => Err(refusal(Stock::RefuseLate)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commerce::fixture::{town, Town};
    use crate::request::Request;
    use crate::Note;
    use know::claim::Claim;
    use world::{Gist, Stuff, Who};

    const PLAYER: PersonId = PersonId(0);

    fn note(id: u32, section: Section, source: Source, author: Option<PersonId>, reward: u16) -> Note {
        Note { id, section, source, claim: None, text: format!("paper {id}"), read: false, author, backers: Vec::new(), reward, day: 3 }
    }

    fn request(id: u32, backers: Vec<(PersonId, u16)>) -> Request {
        let want = Claim::from_gist(&Gist::new("Bring").thing(Stuff::Item(Item::Bread as u8)).agent(Who::Person(PersonId(9))));
        Request { id, want, author: backers[0].0, backers, day: 2, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None }
    }

    fn list(t: &Town, tasks: &[TaskView], jobs: &[Job]) -> Vec<Opportunity> {
        listed(&t.sim, &t.soc, &t.board, &t.life, CityId::default(), tasks, jobs, PLAYER)
    }

    #[test]
    fn a_request_note_projects_to_one_opportunity_with_its_summed_reward() {
        let mut t = town();
        t.life.requests.push(request(4, vec![(PersonId(1), 8), (PersonId(2), 5)]));
        t.board.notes.push(note(10, Section::Requests, Source::Request(4), Some(PersonId(1)), 13));
        let ops = list(&t, &[], &[]);
        assert_eq!(ops.len(), 1);
        let op = &ops[0];
        assert_eq!((op.id, op.origin, op.issuer, op.reward), (OpportunityId(4 | 1 << 28), Origin::Request(4), PersonId(1), 13));
        assert_eq!((op.status, op.deadline, op.channels), (OpportunityStatus::Open, None, Channels(Channels::BOARD)));
        assert!(op.wants.is_empty() && op.channels.has(Channels::BOARD) && !op.channels.has(Channels::SPOKEN));
    }

    #[test]
    fn a_shift_note_carries_its_wage_and_due_time() {
        let mut t = town();
        let due = GameTime(GameTime::DAY + 7 * GameTime::HOUR);
        let job = Job { worker: PersonId(5), work: PlaceId(3), payer: PersonId(6), wage: 10, due };
        t.board.notes.push(note(11, Section::Work, Source::Hands(PlaceId(3), PersonId(5)), None, 0));
        let ops = list(&t, &[], &[job]);
        assert_eq!(ops.len(), 1);
        assert_eq!((ops[0].reward, ops[0].deadline, ops[0].origin), (10, Some(due), Origin::Shift));
        assert_eq!((ops[0].place, ops[0].issuer), (Some(PlaceId(3)), PersonId(6)));
    }

    #[test]
    fn a_task_taken_by_another_reads_taken_by_other() {
        let mut t = town();
        t.board.notes.push(note(12, Section::Work, Source::Warning(TASK_MARK | 7), Some(PersonId(2)), 12));
        let mut task = TaskView { id: 7, author: PersonId(2), wage: 12, deadline: 9, state: TaskState::Taken(PersonId(8)) };
        let ops = list(&t, &[task], &[]);
        assert_eq!(ops[0].status, OpportunityStatus::TakenByOther(PersonId(8)));
        assert_eq!(ops[0].deadline, Some(GameTime(9 * GameTime::DAY)));
        task.state = TaskState::Taken(PLAYER);
        assert_eq!(list(&t, &[task], &[])[0].status, OpportunityStatus::Taken(PLAYER));
        assert_eq!(can_accept(&list(&t, &[task], &[])[0], PLAYER), Err("You have taken this up already."));
        assert_eq!(can_accept(&ops[0], PLAYER), Err("Someone has taken this up already."));
    }

    #[test]
    fn ids_are_stable_between_two_listings() {
        let mut t = town();
        t.life.requests.push(request(4, vec![(PersonId(1), 8)]));
        t.board.notes.push(note(10, Section::Requests, Source::Request(4), Some(PersonId(1)), 8));
        t.board.notes.push(note(12, Section::Work, Source::Warning(TASK_MARK | 7), Some(PersonId(2)), 12));
        t.board.notes.push(note(11, Section::Work, Source::Hands(PlaceId(3), PersonId(5)), None, 0));
        let task = TaskView { id: 7, author: PersonId(2), wage: 12, deadline: 9, state: TaskState::Open };
        let (a, b) = (list(&t, &[task], &[]), list(&t, &[task], &[]));
        assert_eq!(a, b);
        assert_eq!(a.len(), 3);
        assert!(a.windows(2).all(|w| w[0].id < w[1].id), "ordered by id");
        t.board.notes.reverse();
        assert_eq!(list(&t, &[task], &[]), a, "the order of the notes changes nothing");
    }

    #[test]
    fn the_same_work_has_one_id_whatever_note_shows_it() {
        let mut t = town();
        t.life.requests.push(request(4, vec![(PersonId(1), 8)]));
        let on_requests = note(10, Section::Requests, Source::Request(4), Some(PersonId(1)), 8);
        let on_work = note(20, Section::Work, Source::Request(4), Some(PersonId(1)), 8);
        assert_eq!(id_of(&on_requests), id_of(&on_work));
        t.board.notes.push(on_requests);
        t.board.notes.push(on_work);
        assert_eq!(list(&t, &[], &[]).len(), 1);
        assert_eq!(id_of(&note(1, Section::News, Source::Sells(PlaceId(1)), None, 0)), None);
    }

    #[test]
    fn can_accept_refuses_a_lapsed_one_in_the_games_words() {
        let mut t = town();
        let mut r = request(4, vec![(PersonId(1), 8)]);
        r.lapsed = true;
        t.life.requests.push(r);
        t.board.notes.push(note(10, Section::Requests, Source::Request(4), Some(PersonId(1)), 8));
        let op = list(&t, &[], &[]).remove(0);
        assert_eq!(op.status, OpportunityStatus::Lapsed);
        assert_eq!(can_accept(&op, PLAYER), Err("Nobody asks for this any more."));
        let open = Opportunity { status: OpportunityStatus::Open, ..op };
        assert_eq!(can_accept(&open, PLAYER), Ok(()));
        let own = Opportunity { issuer: PLAYER, ..open };
        assert_eq!(can_accept(&own, PLAYER), Err("That is yours to do already."));
    }

    #[test]
    fn a_spoken_offer_is_listed_once_the_player_has_heard_of_it_and_is_late_after_its_evening() {
        let mut t = town();
        let id = t.life.opportunities_mut().offer(PersonId(1), None, Item::Bread, 2, 3, 0).unwrap();
        assert!(list(&t, &[], &[]).is_empty());
        t.life.opportunities_mut().told(id, PersonId(1));
        let ops = list(&t, &[], &[]);
        assert_eq!(ops.len(), 1);
        assert_eq!((ops[0].id, ops[0].origin, ops[0].wants.clone()), (id, Origin::Spoken(1), vec![(Item::Bread, 2)]));
        assert!(ops[0].channels.has(Channels::SPOKEN));
        let evening = ops[0].deadline.unwrap();
        assert_eq!(can_accept_at(&ops[0], PLAYER, evening), Ok(()));
        assert_eq!(can_accept_at(&ops[0], PLAYER, GameTime(evening.0 + 1)), Err(refusal(Stock::RefuseLate)));
    }
}
