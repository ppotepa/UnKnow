//! A session of the chat lab: a town built from a scene, and the lines said to its people (docs/lingua.md
//! section 17). A line becomes events: what the villagers said that the visitor heard, notes and refusals.
//! The session is its lines: a scene or live line that was not refused is kept in the log, and every change of
//! the scene or undo rebuilds the town from the scene and says the live lines again.

use kernel::PersonId;
use town::speech::Reach;

use crate::Town;

mod commands;
mod memexport;
mod names;
mod replay;
mod scene;
mod speech;
mod state;
#[cfg(test)] mod tests;
mod why_facts;

pub use scene::Scene;
pub(crate) use names::first_name;
pub(crate) use replay::{folded, rebuild, Entry};
use replay::ReplayEvidence;

/// What a line of the session brought, for the screen or the transcript.
#[allow(dead_code)] // Why, Cmd, Opt and Choice are for the looks, which come in a later batch
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Say { who: String, text: String },
    Info(String),
    Err(String),
    Why { key: String, value: String },
    Status { key: String, value: String },
    Cmd { name: String, args: String, help: String },
    Opt { key: String, value: String, choices: Vec<String> },
    Choice { value: String, label: String },
}

pub struct Session {
    /// What the session was made from; the scene is this with the scene lines of the log folded in.
    pub(crate) base: Scene,
    pub(crate) scene: Scene,
    pub(crate) log: Vec<Entry>,
    pub(crate) town: Town,
    /// The game day the session's first line falls on; the clock counts days from it.
    day0: u64,
    pub(crate) who: PersonId,
    pub(crate) visitor: PersonId,
    /// The others standing by, with their tiles from the person spoken with.
    pub(crate) by: Vec<(PersonId, i32)>,
    /// What `play::setup` noted (a place not found, an ignored need); sent with the first answer.
    pending: Vec<Event>,
    /// `/why`: what the last line said did, as key and value, taken when that line was said.
    pub(crate) why: Option<Vec<(String, String)>>,
    /// `/heard`: the people the last line reached and how (the town's deliveries of that line, without those out of range); None before any line.
    pub(crate) last_heard: Option<Vec<(PersonId, Reach)>>,
    /// The MCL of the latest reply to the line being said (set while its reply is heard).
    reply_mcl: Option<lingua::mcl::Message>,
    worded: Vec<(u64, String, lingua::mcl::Message)>,
    reply_parts: Vec<(u64, usize, lingua::mcl::Message)>,
    evidence: Option<ReplayEvidence>,
    /// The folder `/memdir` or `--memdir` names: after every applied line a file per person with records is written there.
    pub(crate) memdir: Option<std::path::PathBuf>,
}
