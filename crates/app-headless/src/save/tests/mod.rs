//! Tests of the save format, by theme: resuming to the same world, tampering, older saves, organic
//! speech and learning, and the guards of the time word, sizes and publishing.

use kernel::GameTime;
use town::speech::Volume;
use world::{Params, Scenario};

use crate::chat_script::Cmd;
use crate::save::Options;

mod compat;
mod cuts;
mod damage;
mod data_id;
mod guards;
mod organic;
mod publish;
mod resume_equals;
mod spread;
mod tamper;
mod tile_width;

fn opts(will: &str, learn: &str, affect: bool, visitor: bool) -> Options {
    Options { will: will.into(), learn: learn.into(), affect, living: false, group: false, culture: false, visitor, speech: false, features: Default::default() }
}

fn params(seed: u64, scenario: Scenario) -> Params {
    Params { seed, scenario, ..Params::default() }
}

fn at(day: u64, h: u64, m: u64, s: u64) -> u64 {
    (sim::START_DAY + day) * GameTime::DAY + h * 3600 + m * 60 + s
}

fn say(at: u64, to: Option<&str>, text: &str) -> Cmd {
    Cmd::Speak { at, volume: Volume::Say, to: to.map(str::to_string), text: text.to_string() }
}
