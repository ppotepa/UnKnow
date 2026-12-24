//! The development probe: a tiny text server on 127.0.0.1 that lets an agent (or a person)
//! read what the game shows as structured text and drive the player, without pictures.
//!
//! One line in, zero or more lines out, then `end`. Errors are `err <reason>`. Commands that
//! take time (walking, waiting) are jobs: the frame loop drives one job a frame, so with a
//! window the world keeps going as the player plays, and with `--no-window` frames advance
//! only inside commands, which makes a probed run deterministic.
//!
//! The probe is an adapter (it opens a socket) and is built only with `--features probe`.
//! It reads the same models the side draws (decision 37: only what the character can know),
//! and drives the game through its keys, as `--keys` does.

mod control;
mod machine;
mod mouse;
mod protocol;
mod state;
mod transport;
mod walk;

pub(crate) use protocol::Args;
pub(crate) use transport::{serve_headless, Probe};
// What the tests, here and in other modules, name through `probe`.
#[cfg(test)]
pub(crate) use machine::Machine;
#[cfg(test)]
pub(crate) use protocol::value;
#[cfg(test)]
pub(crate) use state::{look, state};
#[cfg(test)]
use protocol::{help, parse, words, Cmd, Dest, Dir, Row};

#[cfg(test)]
mod trade_rows {
    use super::Machine;
    use crate::game::Game;

    /// The game `--seed 1 --living on` starts, built as `serve_headless` builds it.
    fn town() -> Game {
        let o = crate::parse_options(&["--seed", "1", "--living", "on"].map(String::from));
        let mut g = crate::session(&o, false);
        g.screen = crate::layout(crate::frame_size());
        g
    }

    #[test]
    fn probe_lists_the_trade_rows() {
        let mut g = town();
        let mut m = Machine::new(0, None).unwrap();
        m.run(&mut g, "goto inn");
        let inn = g.room_place().expect("the inn");
        let keeper = g.inside(inn).into_iter().find(|&p| g.is_keeper(p)).expect("the keeper inside");
        g.stand_where(keeper);
        // the list opens at Talk, and Trade is under it
        for line in ["act", "key Down", "key Z"] {
            m.run(&mut g, line);
        }
        let state = m.run(&mut g, "state");
        let rows: Vec<&String> = state.iter().filter(|l| l.starts_with("trade ")).collect();
        assert!(!rows.is_empty(), "no trade rows while the trade window is open: {state:?}");
        assert!(rows.iter().any(|l| l.contains("label=\"buy ") && l.contains("c\"")), "no buy row with a price: {rows:?}");
        assert!(rows.iter().any(|l| l.contains("label=\"sell ") && l.contains("c\"")), "no sell row with a price: {rows:?}");
        assert!(rows.iter().enumerate().all(|(i, l)| l.starts_with(&format!("trade n={}", i + 1))), "rows are not numbered from 1: {rows:?}");
        // With the window shut, no trade rows appear.
        m.run(&mut g, "close");
        assert!(m.run(&mut g, "state").iter().all(|l| !l.starts_with("trade ")));
    }
}

#[cfg(test)]
mod tests;
