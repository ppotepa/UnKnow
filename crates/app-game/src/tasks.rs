//! The leader's tasks as the player meets them (packet 7G8): posted on the board's Jobs tab by
//! the leader of `town::chain` (packet 6S8, 6S11), taken or given back at the board, listed on the
//! book's requests page, and paid through the town's stores when the errand is done.
//!
//! Off by default. `--leader calm|neurotic` turns the leader on, as the headless run does; with it
//! off nothing here runs and no hash moves. The town's chain is off by construction in the game, so
//! this option is the smallest honest way to have tasks appear: it is the same leader, the same
//! reports and the same stores, only the player may take a task too. The player has a day before
//! the villagers may offer for a fresh task (`Chain::head_start`).

use crate::game::Game;
use overmind::leader::{Character, TaskState};
use town::chain::Chain;
use town::leader::{task_text, TASK_MARK};
use town::{Note, Source};

/// What the player did with a task, for the book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Took {
    pub task: u32,
    /// The wage owed when it was taken; 0 for none.
    pub wage: u32,
    /// Given back by the player.
    pub gave_back: bool,
}

/// The task a note carries, if it is one of the leader's.
pub(crate) fn task_of(n: &Note) -> Option<u32> {
    match n.source {
        Source::Warning(m) if m & TASK_MARK != 0 => Some(m & !TASK_MARK),
        _ => None,
    }
}

/// `--leader calm|neurotic` among the arguments: the leader's character, or `None` for off.
pub(crate) fn leader_of(args: &[String]) -> Result<Option<Character>, String> {
    let Some(i) = args.iter().position(|a| a == "--leader") else { return Ok(None) };
    match args.get(i + 1).map(String::as_str) {
        None | Some("off") => Ok(None),
        Some("calm") => Ok(Some(Character::from_neuroticism(10))),
        Some("neurotic") => Ok(Some(Character::from_neuroticism(90))),
        Some(w) => Err(format!("unknown --leader {w}; use off, calm or neurotic")),
    }
}

impl Game {
    /// Turns the leader on; call it after `enable_living`. The leader is the town's office holder.
    pub fn enable_leader(&mut self, character: Character) {
        if let Some(mut chain) = Chain::new(&self.soc, character) {
            chain.head_start = 1;
            // the residents' talk knows who leads from the first line, not only after the first morning
            self.life.show_tasks(&chain);
            self.chain = Some(chain);
        }
    }

    /// The morning of the leader: the villagers' reports, the leader's acts, the stores. Tasks done
    /// come down from the board.
    pub(crate) fn leader_morning(&mut self) {
        let Some(chain) = self.chain.as_mut() else { return };
        let rep = self.life.living().map(|l| l.last_report.clone()).unwrap_or_default();
        chain.morning(self.sim.now(), self.sim.world(), &mut self.life, &mut self.soc, &mut self.board, &rep);
        self.life.show_tasks(chain);
        // A task that is over comes off the board.
        let over: Vec<u32> = chain.lead.leader.tasks().iter().filter(|t| matches!(t.state, TaskState::Done)).map(|t| t.id).collect();
        self.board.notes.retain(|n| task_of(n).is_none_or(|t| !over.contains(&t)));
    }

    /// Takes the task for the player. Returns the words for the toast.
    pub(crate) fn accept_task(&mut self, id: u32) -> String {
        let day = self.sim.now().day() as u32;
        let Some(chain) = self.chain.as_mut() else { return "There is nothing to take up on this paper.".to_string() };
        let Some(t) = chain.lead.leader.task(id) else { return "Nobody asks for this any more.".to_string() };
        match t.state {
            TaskState::Open => {}
            TaskState::Taken(w) if w == self.player => return "You have taken this up already.".to_string(),
            TaskState::Taken(_) => return "Someone has taken this up already.".to_string(),
            _ => return "Nobody asks for this any more.".to_string(),
        }
        let author = t.author;
        chain.take(&self.life, id, self.player, day);
        self.life.show_tasks(chain);
        let wage = chain.treasury.owed.iter().find(|o| o.0 == id).map_or(0, |o| o.2);
        self.took.push(super::tasks::Took { task: id, wage, gave_back: false });
        let who = self.mind_names().seen(author);
        if wage > 0 {
            format!("You take it up for {who}: {wage} coins when it is done.")
        } else {
            format!("You take it up for {who}; there is no wage.")
        }
    }

    /// Gives back the task under the cursor, if the player took it: it is open again.
    pub(crate) fn decline_task(&mut self, id: u32) -> String {
        let player = self.player;
        let Some(chain) = self.chain.as_mut() else { return "There is nothing to give back here.".to_string() };
        if !matches!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(w)) if w == player) {
            return "You have not taken this up.".to_string();
        }
        chain.lead.leader.reopen(id);
        chain.treasury.owed.retain(|o| o.0 != id);
        chain.errands.retain(|e| e.task != id);
        self.life.show_tasks(chain);
        if let Some(k) = self.took.iter_mut().find(|k| k.task == id) {
            k.gave_back = true;
        }
        "You give it back; it is open again.".to_string()
    }

    /// The book's lines for the leader's tasks the player knows of: those they took (and how they
    /// stand), then those read on the board and not taken.
    pub fn task_lines(&self) -> Vec<Vec<(String, bool)>> {
        let Some(chain) = &self.chain else { return Vec::new() };
        let names = self.mind_names();
        let mut out = Vec::new();
        for k in self.took.iter().rev() {
            let Some(t) = chain.lead.leader.task(k.task) else { continue };
            let by = names.seen(t.author);
            let state = match t.state {
                _ if k.gave_back && !matches!(t.state, TaskState::Taken(w) if w == self.player) => "You gave it back.".to_string(),
                TaskState::Taken(w) if w == self.player => format!("You took it up for {by}: {} coins when it is done.", k.wage),
                TaskState::Done if k.wage > 0 => format!("Done. You were paid {} coins by {by}.", k.wage),
                TaskState::Done => format!("Done, for {by}. There was no wage."),
                TaskState::Taken(_) => "Someone else has it now.".to_string(),
                TaskState::Failed => format!("You did not finish it by day {}.", crate::side::status::day_number(self, u64::from(t.deadline))),
                TaskState::Lapsed(_) => "It is not asked for any more.".to_string(),
                TaskState::Open => "It is open again.".to_string(),
            };
            out.push(vec![(task_text(t), true), (state, false)]);
        }
        let mine: Vec<u32> = self.took.iter().map(|k| k.task).collect();
        for n in self.board.notes.iter().filter(|n| n.read) {
            let Some(id) = task_of(n) else { continue };
            let Some(t) = chain.lead.leader.task(id).filter(|t| t.state == TaskState::Open && !mine.contains(&id)) else { continue };
            let by = names.seen(t.author);
            out.push(vec![(task_text(t), true), (format!("Posted by {by}: {} coins. Take it at the board.", t.budget), false)]);
        }
        out
    }

    /// The probe's lines for the tasks, one each: the leader's whole list.
    #[cfg(feature = "probe")]
    pub(crate) fn task_probe(&self) -> Vec<String> {
        let Some(chain) = &self.chain else { return Vec::new() };
        chain.lead.leader.tasks().iter().map(|t| {
            let state = match t.state {
                TaskState::Open => "open".to_string(),
                TaskState::Taken(w) if w == self.player => "taken-by-you".to_string(),
                TaskState::Taken(w) => format!("taken-by:{}", w.0),
                TaskState::Done => "done".to_string(),
                TaskState::Failed => "failed".to_string(),
                TaskState::Lapsed(_) => "lapsed".to_string(),
            };
            format!("task id={} state={state} budget={} deadline={} text=\"{}\"", t.id, t.budget, t.deadline, task_text(t))
        }).collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::organic_tests::purse;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    /// A game with the living world and a neurotic leader, at the board.
    fn game(seed: &str) -> Game {
        let mut g = crate::session_old(&crate::parse_options(&args(&["--seed", seed, "--living", "on", "--at", "board", "--board", "12"])), false);
        g.enable_leader(Character::from_neuroticism(90));
        g
    }

    /// Days run until the leader has a task with a wage open on the board; the board is then open on it, read.
    fn at_open_task(seed: &str) -> (Game, u32) {
        let mut g = game(seed);
        for _ in 0..20 {
            g.catch_up_town(86_400);
            if let Some(id) = g.chain.as_ref().unwrap().lead.leader.tasks().iter().find(|t| t.state == TaskState::Open && t.budget > 0).map(|t| t.id) {
                crate::feed(&mut g, "Z,Z");
                assert!(g.reading.is_some(), "the board is open");
                g.open_tab(1);
                let k = g.papers().iter().position(|p| task_of(&g.board.notes[p.note]) == Some(id)).expect("the task is on the Jobs tab");
                g.reading = Some(k);
                crate::feed(&mut g, "Z");
                return (g, id);
            }
        }
        panic!("the leader posted no task in 20 days");
    }

    fn page(g: &Game) -> String {
        g.request_lines().iter().flatten().map(|l| l.0.clone()).collect::<Vec<_>>().join(" | ")
    }

    #[test]
    fn a_task_is_posted_taken_finished_and_paid() {
        let (mut g, id) = at_open_task("1");
        let paper = g.papers().into_iter().find(|p| task_of(&g.board.notes[p.note]) == Some(id)).unwrap();
        assert_eq!(paper.category, "Job", "the paper says it is a job, not a warning");
        assert!(page(&g).contains("Posted by"), "read on the board, it is on the requests page: {}", page(&g));
        let before = purse(&g);
        crate::feed(&mut g, "T");
        let wage = g.took[0].wage;
        assert!(wage > 0, "a wage is owed from the stores");
        assert!(matches!(g.chain.as_ref().unwrap().lead.leader.task(id).unwrap().state, TaskState::Taken(w) if w == g.player));
        assert!(page(&g).contains("You took it up"), "{}", page(&g));
        // A second time says so and changes nothing.
        crate::feed(&mut g, "T");
        assert_eq!(g.took.len(), 1);
        crate::feed(&mut g, "X");
        for _ in 0..6 {
            g.catch_up_town(86_400);
            if g.chain.as_ref().unwrap().lead.leader.task(id).unwrap().state == TaskState::Done { break; }
        }
        let state = g.chain.as_ref().unwrap().lead.leader.task(id).unwrap().state;
        assert_eq!(state, TaskState::Done, "the errand was done: {}", page(&g));
        assert!(page(&g).contains(&format!("Done. You were paid {wage} coins")), "{}", page(&g));
        assert_eq!(purse(&g), before + wage, "the wage reached the player's purse");
        assert!(g.board.notes.iter().all(|n| task_of(n) != Some(id)), "a finished task is off the board");
    }

    #[test]
    fn a_task_given_back_is_open_again_and_owes_nothing() {
        let (mut g, id) = at_open_task("1");
        crate::feed(&mut g, "T");
        assert!(g.chain.as_ref().unwrap().treasury.owed.iter().any(|o| o.0 == id));
        crate::feed(&mut g, "Delete");
        let c = g.chain.as_ref().unwrap();
        assert_eq!(c.lead.leader.task(id).unwrap().state, TaskState::Open);
        assert!(c.treasury.owed.iter().all(|o| o.0 != id) && c.errands.iter().all(|e| e.task != id));
        assert!(page(&g).contains("You gave it back"), "{}", page(&g));
    }

    #[test]
    fn the_leader_is_off_unless_asked() {
        let mut g = crate::session_old(&crate::parse_options(&args(&["--seed", "1", "--living", "on"])), false);
        g.catch_up_town(86_400 * 5);
        assert!(g.chain.is_none() && g.board.notes.iter().all(|n| task_of(n).is_none()));
        assert_eq!(leader_of(&args(&["--leader", "off"])), Ok(None));
        assert!(leader_of(&args(&["--leader", "calm"])).unwrap().is_some());
        assert!(leader_of(&args(&["--leader", "x"])).is_err());
    }
}

/// The same journey through the probe's text: a task is posted, appears on the board and the
/// requests page, is taken, is finished and paid (7G8).
#[cfg(all(test, feature = "probe"))]
mod probe_tests {
    use super::*;
    use crate::probe::Machine;

    #[test]
    fn a_task_is_posted_read_taken_and_paid_by_probe_text() {
        let mut g = crate::session_old(&crate::parse_options(&["--seed".to_string(), "1".to_string(), "--living".to_string(), "on".to_string()]), false);
        g.enable_leader(Character::from_neuroticism(90));
        let mut m = Machine::new(0, None).unwrap();
        // Days pass until a task with a wage is open.
        let mut open = None;
        for _ in 0..20 {
            m.run(&mut g, "wait minutes=1440");
            let st = m.run(&mut g, "state");
            open = st.iter().find(|l| l.starts_with("task ") && l.contains("state=open") && !l.contains("budget=0 ")).cloned();
            if open.is_some() { break; }
        }
        let open = open.expect("a task is posted");
        let purse = |m: &mut Machine, g: &mut Game| m.run(g, "state").iter().find_map(|l| l.split("purse=").nth(1).map(|v| v.split(' ').next().unwrap().parse::<u32>().unwrap())).unwrap();
        let before = purse(&mut m, &mut g);
        let wage: u32 = open.split("budget=").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        // At the board: the Jobs tab shows the paper as a job; read it, and the requests page lists it.
        m.run(&mut g, "goto board");
        m.run(&mut g, "face n");
        m.run(&mut g, "act");
        m.run(&mut g, "key Z");
        m.run(&mut g, "key Right");
        let board = m.run(&mut g, "state");
        assert!(board.iter().any(|l| l.starts_with("board tab=jobs")), "{board:?}");
        assert!(board.iter().any(|l| l.starts_with("paper ") && l.contains("category=job") && l.contains("coins)")), "{board:?}");
        let k: usize = board.iter().find(|l| l.starts_with("paper ") && l.contains("category=job")).and_then(|l| l.split("n=").nth(1)).and_then(|v| v.split(' ').next()).and_then(|v| v.parse().ok()).unwrap();
        for _ in 0..k {
            m.run(&mut g, "key Down");
        }
        m.run(&mut g, "key Z");
        assert!(m.run(&mut g, "requests").iter().any(|l| l.contains("Posted by")), "read, it is on the page");
        // Taken.
        m.run(&mut g, "key T");
        let page = m.run(&mut g, "requests");
        assert!(page.iter().any(|l| l.contains("You took it up") && l.contains(&format!("{wage} coins"))), "{page:?}");
        assert!(m.run(&mut g, "state").iter().any(|l| l.starts_with("task ") && l.contains("state=taken-by-you")));
        m.run(&mut g, "close");
        // Finished and paid.
        for _ in 0..6 {
            m.run(&mut g, "wait minutes=1440");
        }
        let page = m.run(&mut g, "requests");
        assert!(page.iter().any(|l| l.contains(&format!("Done. You were paid {wage} coins"))), "{page:?}");
        assert_eq!(purse(&mut m, &mut g), before + wage);
    }
}
