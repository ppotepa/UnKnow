//! The leader's acts in the town (packet 6S5): the leader of `overmind::leader` reads the board
//! and what villagers report, and publishes or takes down tasks on the board. The leader acts on
//! their own picture only; the true state is never read here. Off unless a caller makes a
//! `Leadership`, so nothing changes in a run that has none.

use lingua::stock::Stock;
use crate::board::{Board, Note, Section, Source};
use overmind::leader::{Act, Character, Deed, Leader, Task};
use overmind::picture::Report;
use overmind::Society;

/// A task's note on the board is a warning with this bit set in its mark, over the task's id.
pub const TASK_MARK: u32 = 0x8000_0000;

/// The leader and the notes that carry their tasks.
#[derive(Clone, Debug)]
pub struct Leadership {
    pub leader: Leader,
    /// (task id, note id) of tasks now on the board.
    up: Vec<(u32, u32)>,
}

fn deed_word(d: Deed) -> &'static str {
    crate::speech::default_tongue().fixed(&match d {
        Deed::Bring => Stock::DeedBring,
        Deed::Make => Stock::DeedMake,
        Deed::Repair => Stock::DeedRepair,
        Deed::Find => Stock::DeedFind,
        Deed::Guard => Stock::DeedGuard,
    })
}

/// The words of a task on the board.
pub fn task_text(t: &Task) -> String {
    crate::speech::default_tongue().line(&Stock::TaskText { deed: deed_word(t.deed), deadline: t.deadline, budget: t.budget })
}

impl Leadership {
    /// The office holder leads, if the town has one.
    pub fn new(soc: &Society, character: Character) -> Option<Leadership> {
        soc.office().map(|who| Leadership { leader: Leader::new(who, character), up: Vec::new() })
    }

    /// A villager's report reaches the leader.
    pub fn report(&mut self, r: Report) {
        self.leader.hear(r);
    }

    /// One morning: read the board, act, and write the acts on the board. `purse` is what the
    /// common stores can pay out.
    pub fn step(&mut self, board: &mut Board, day: u32, purse: u32) -> Vec<Act> {
        crate::picture::read_board(self.leader.picture_mut(), board, day);
        let acts = self.leader.act(day, purse);
        for a in &acts {
            match *a {
                Act::Publish(id) => {
                    let Some(t) = self.leader.task(id) else { continue };
                    let note = board.next;
                    board.next += 1;
                    board.notes.push(Note {
                        id: note,
                        section: Section::Work,
                        source: Source::Warning(TASK_MARK | id),
                        claim: None,
                        text: task_text(t),
                        read: false,
                        author: Some(t.author),
                        backers: Vec::new(),
                        reward: t.budget.min(u32::from(u16::MAX)) as u16,
                        day,
                    });
                    self.up.push((id, note));
                }
                Act::Lapse(id, _) | Act::Fail(id) => {
                    if let Some(k) = self.up.iter().position(|&(t, _)| t == id) {
                        let (_, note) = self.up.remove(k);
                        board.notes.retain(|n| n.id != note);
                    }
                }
            }
        }
        acts
    }

    /// How many tasks are on the board now.
    pub fn on_board(&self) -> usize {
        self.up.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::living::Without;
    use crate::picture::true_state;
    use crate::Life;
    use kernel::Unit;
    use overmind::leader::TaskState;
    use overmind::picture::Measure;
    use overmind::Persona;
    use phrase::Notice;
    use sim::Sim;
    use world::{Evidence, Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    fn built() -> (Sim, Society, Life, Board) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        (sim, soc, life, board)
    }

    fn work(board: &Board) -> usize {
        board.notes.iter().filter(|n| matches!(n.source, Source::Warning(m) if m & TASK_MARK != 0)).count()
    }

    #[test]
    fn a_hidden_shortage_gets_no_response_until_a_report_arrives() {
        let (sim, soc, mut life, mut board) = built();
        let mut lead = Leadership::new(&soc, Character::default()).expect("a town has an office");
        life.living_mut().unwrap().without(Without::Food);
        let truth = true_state(&sim, &soc, &life, 0).get(Measure::Food).unwrap();
        let full = { let (sim2, soc2, life2, _) = built(); true_state(&sim2, &soc2, &life2, 0).get(Measure::Food).unwrap() };
        assert!(truth < full, "the shortage is true: {truth} against {full}");
        for day in 0..4 {
            assert!(lead.step(&mut board, day, 100).is_empty(), "day {day}: nothing reached the leader");
        }
        assert_eq!(work(&board), 0);
        lead.report(Report { measure: Measure::Food, value: truth.min(30), evidence: Evidence::Told, day: 4 });
        let acts = lead.step(&mut board, 4, 100);
        assert_eq!(acts.len(), 1, "now the leader answers: {acts:?}");
        assert_eq!(work(&board), 1);
        let n = board.notes.iter().find(|n| matches!(n.source, Source::Warning(_))).unwrap();
        assert_eq!((n.author, n.section), (Some(lead.leader.who), Section::Work));
        assert!(n.text.starts_with("Bring food"), "{}", n.text);
    }

    #[test]
    fn the_task_comes_down_when_the_cause_is_gone() {
        let (_, soc, _, mut board) = built();
        let mut lead = Leadership::new(&soc, Character::default()).unwrap();
        lead.report(Report { measure: Measure::Food, value: 10, evidence: Evidence::Told, day: 1 });
        lead.step(&mut board, 1, 100);
        assert_eq!(work(&board), 1);
        // The board's stores notice says there is bread for ten days.
        board.notes.push(Note { id: 900, section: Section::News, source: Source::Town(Notice::Stores { days: 10 }), claim: None, text: String::new(), read: false, author: None, backers: Vec::new(), reward: 0, day: 2 });
        lead.step(&mut board, 2, 100);
        assert_eq!(work(&board), 0, "the task is down");
        assert_eq!(lead.leader.task(1).unwrap().state, TaskState::Lapsed(overmind::leader::Lapse::CauseGone));
        assert_eq!(lead.on_board(), 0);
    }
}
