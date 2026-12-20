//! Save and resume of a running headless town, as an input-sourced checkpoint.
//!
//! Scope, plainly: this is not an image of the state. The engine is deterministic, and every piece
//! of state (minds, learner, affect, things, terrain, ledger, projects, conversations) is a pure
//! function of the seed, the options and the inputs. So a save holds only what the run was made
//! from: the format and engine versions, the minds configuration version, the world hash, the
//! parameters (seed, size, people, scenario), every option that changes the run (`--will`,
//! `--learn`, `--affect`, `--living`, `--group-conversations`, whether a visitor stands in the
//! town), the ordered external inputs with their game times (lines the visitor said, gotos), the
//! game time reached, and, as the check, the domain state hash at that time (`Town::hash`) with
//! the ledger and terrain digests and a digest of the printed events, each kept separately.
//!
//! Resume rebuilds the world from these, applies the inputs in order, stops at the saved time and
//! must reach the same hashes. Otherwise the save is rejected with a reason: an unknown format
//! version, a different engine or minds configuration, a changed world, a file edited or cut short
//! (its closing checksum), inputs removed, reordered or changed (the replay reaches another
//! state). Nothing is made up on resume: a resumed run equals the uninterrupted one by
//! construction, and the equality is checked every time.
//!
//! The cost is replay time: resuming day N costs about as much as running N days again. If that
//! grows too long, a full state image is a later option (see `docs/overmind.md`,
//! packets S1 and S2); the measured time to resume a 30-day road save is in the log.
//!
//! The file is text: the line `UKNOWN-SAVE-1`, `key=value` lines, one `in` line per input (tab
//! separated, text escaped), and a last line `end <hash>` whose hash covers every earlier line.

use kernel::GameTime;

// Private submodules; the paths below are the ones the rest of the crate has always used.
mod cli;
mod codec;
mod input;
mod options;
mod parts; // pure helpers of the format
mod publish;
mod replay;
mod session;
#[cfg(test)] mod tests;

pub use cli::{cli_resume, cli_save, parse_at};
pub(crate) use input::{input_line, parse_input};
pub use options::{Features, Options};
pub(crate) use options::option_key;
pub use session::Session;

/// The first line of a save, which is also its format version.
pub const FORMAT: &str = "UKNOWN-SAVE-1";
/// The game second a run starts at: 06:00 of the first day.
pub const START: u64 = sim::START_DAY * GameTime::DAY + 6 * 3600;
/// Current replay version. Only its immediate predecessor has a checked migration.
pub const ENGINE: &str = "headless-3";
