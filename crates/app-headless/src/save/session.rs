//! A town running from a seed and options, with the inputs given to it so far.

use std::io;

use kernel::Hash64;
use town::living::Without;
use world::{Params, Scenario};

use super::codec::Save;
use super::{parts, Options, ENGINE};
use crate::chat_script::{Cmd, Stage};
use crate::journal::Journal;
use crate::{RunSetup, Tally, Town};

/// A town running from a seed and options, with the inputs given to it so far.
pub struct Session {
    pub town: Town,
    pub stage: Option<Stage>,
    pub params: Params,
    pub opts: Options,
    pub inputs: Vec<Cmd>,
    /// Resources removed at day 0 (`--without`), a paired control.
    pub without: Vec<Without>,
    /// The fixture the town started from (`--fixture`), or none for a generated town.
    pub fixture: Option<String>,
    /// The hash of the world as generated, before anything changed it.
    pub world: u64,
}

/// Reads a `--fixture` word: whether the player stands in it, and whether the farmer is far.
pub fn parse_fixture(word: &str) -> Option<(bool, bool)> {
    match word {
        "flour" | "flour-no-player" | "flour-far" | "flour-far-no-player" => Some((word == "flour" || word == "flour-far", word.starts_with("flour-far"))),
        _ => None,
    }
}

fn events_digest(lines: &[String]) -> (u64, u64) {
    let mut h = Hash64::new();
    for l in lines {
        h.u64(l.len() as u64).bytes(l.as_bytes());
    }
    (lines.len() as u64, h.finish())
}

impl Session {
    /// A town at 06:00 of the first day, its first morning done; `echo` prints the visitor's lines.
    #[cfg(test)]
    pub fn new(params: &Params, opts: &Options, echo: bool) -> io::Result<Session> {
        Session::new_without(params, opts, &[], echo)
    }

    /// Like `new`, with the resources of `without` taken away at day 0 (needs the living world).
    pub fn new_without(params: &Params, opts: &Options, without: &[Without], echo: bool) -> io::Result<Session> {
        Session::build(params, opts, without, None, echo)
    }

    /// A town started from a fixture (`flour`, `flour-no-player`, `flour-far`, `flour-far-no-player`),
    /// which carries its own world and living world; the seed is the params' seed.
    pub fn new_fixture(params: &Params, opts: &Options, fixture: &str, echo: bool) -> io::Result<Session> {
        Session::build(params, opts, &[], Some(fixture), echo)
    }

    fn build(params: &Params, opts: &Options, without: &[Without], fixture: Option<&str>, echo: bool) -> io::Result<Session> {
        let mut opts = opts.clone();
        opts.living |= opts.visitor || params.scenario == Scenario::Road;
        let setup = RunSetup { days: 1, capture_choices: true, group_conversations: opts.group, minds: opts.minds()?, middle: false, lived: 0 };
        let mut town = match fixture {
            Some(word) => {
                let (with_player, far) = parse_fixture(word).ok_or_else(|| io::Error::other(format!("unknown fixture {word:?}")))?;
                if opts.visitor || !without.is_empty() {
                    return Err(io::Error::other("a fixture takes neither a visitor nor --without"));
                }
                Town::from_flour(town::fixtures::flour_with(with_player, params.seed, far), params.seed, Journal::off(), None, setup.minds, None, true)
            }
            None => Town::start(params, Journal::off(), None, None, None, setup)?,
        };
        if fixture.is_none() && !opts.living && !without.is_empty() {
            return Err(io::Error::other("--without needs the living world"));
        }
        opts.configure(&mut town, params, fixture.is_some(), without);
        let world = town.sim.world().hash();
        let stage = opts.visitor.then(|| Stage::open(&mut town, "save", echo));
        Ok(Session { town, stage, params: params.clone(), opts, inputs: Vec::new(), without: without.to_vec(), fixture: fixture.map(str::to_string), world })
    }

    /// The game second now.
    pub fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    /// Gives the town an input at its time (never back in time); needs a visitor.
    pub fn input(&mut self, cmd: Cmd) {
        let stage = self.stage.as_mut().expect("inputs need a visitor");
        stage.apply(&mut self.town, &cmd);
        self.inputs.push(cmd);
    }

    /// Lets game time pass to `to`, a second at a time while a reply waits when there is a visitor.
    pub fn advance_to(&mut self, to: u64) {
        match self.stage.as_mut() {
            Some(stage) => stage.flow(&mut self.town, to),
            None => {
                let now = self.town.sim.now().0;
                // A jump longer than a u32 of seconds goes in pieces; a short one is one piece, as before.
                for step in parts::time_chunks(to.saturating_sub(now)) {
                    self.town.advance(step, &mut Tally::default()).expect("advance without a file");
                }
            }
        }
    }

    /// Every printed event in order: what the visitor and the town said, then the decisions taken.
    pub fn events(&self) -> Vec<String> {
        let mut v = self.stage.as_ref().map(|s| s.log.clone()).unwrap_or_default();
        v.extend(self.town.captured_choices.iter().cloned());
        v
    }

    /// The checkpoint of this moment.
    pub fn save(&self) -> Save {
        let (ledger, terrain) = match self.town.life.living() {
            Some(l) => {
                let (mut a, mut b) = (Hash64::new(), Hash64::new());
                l.ledger.digest(&mut a);
                l.terrain.digest(&mut b);
                (a.finish(), b.finish())
            }
            None => (0, 0),
        };
        Save {
            engine: ENGINE.to_string(),
            minds: self.opts.minds_version().unwrap_or_default(),
            world: self.world,
            params: self.params.clone(),
            opts: self.opts.clone(),
            at: self.now(),
            state: self.town.hash(),
            ledger,
            terrain,
            events: events_digest(&self.events()),
            inputs: self.inputs.clone(),
            without: self.without.clone(),
            fixture: self.fixture.clone(),
            data: Some(parts::data_id()),
        }
    }
}
