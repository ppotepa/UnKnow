//! Packet QA of the interface brief (`docs/gameplay.md`): the checks of the QA table that
//! can be written as tests. Ratio, sameness, keys shown on the screen and waiting. The
//! results and what the tests found are written down in `docs/gameplay.md`.
//!
//! Nothing here reads a file at run time: the digest tables are taken in when the tests
//! are compiled, and the `swapped` layout table is a constant here (the same text was
//! written to a file and passed with `--layout FILE` to the program for the pictures).

use crate::focus::Holder;
use crate::game::{Game, Offer, Target};
use crate::screen::Screen;
use kernel::PersonId;
use platform::Key;
use world::{PlaceKind, Pos, Tile};

/// The default table with the side's parts in another order: the chat on top, then the
/// book, the focus card and the status last.
const SWAPPED: &str = "\
root  = row     world:60 side:40
world = layers  view bubbles prompt hint toasts keys
side  = column  chat:55 book:45 focus:96px status:2l
book  = tabs    self things people requests journal
chat  = column  threads:1l lines:1 composer:4l
";

/// The frame sizes of the QA table.
const SIZES: [(i32, i32); 4] = [(640, 480), (960, 540), (1280, 720), (1920, 1080)];

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

// ---------------------------------------------------------------------------------------
// 1. Ratio
// ---------------------------------------------------------------------------------------

#[test]
fn the_world_is_six_tenths_of_the_width_within_a_pixel_at_every_size_and_table() {
    let more = [(800, 600), (1366, 768), (2560, 1440), (3840, 2160)];
    for (w, h) in SIZES.into_iter().chain(more) {
        for table in [crate::screen::TABLE, SWAPPED] {
            let s = Screen::from_table_at(table, w, h).unwrap();
            assert!((s.world.w - w * 60 / 100).abs() <= 1, "{w}x{h}: world {}", s.world.w);
            // The dock, when the table has one, takes its share of the height under both.
            let above = h - s.dock.map_or(0, |d| d.h);
            assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, above), "{w}x{h}");
            assert_eq!((s.side.x, s.side.x + s.side.w, s.side.h), (s.world.w, w, above), "{w}x{h}: the side is the rest");
            if let Some(d) = s.dock {
                assert!((d.h - h * 15 / 100).abs() <= 1, "{w}x{h}: dock {}", d.h);
                assert_eq!((d.x, d.w, d.y + d.h), (0, w, h), "{w}x{h}: the dock is along the foot");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// 2. Sameness
// ---------------------------------------------------------------------------------------

/// The rows of `digests-live.csv` (which holds the 21 of `digests.csv` first): seed, mode,
/// script and the printed line.
fn live_rows() -> Vec<[String; 4]> {
    let csv = include_str!("../../../docs/ui-baseline/digests-live.csv");
    csv.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let c: Vec<String> = l.split("\",\"").map(|c| c.trim_matches('"').to_string()).collect();
            [c[0].clone(), c[1].clone(), c[2].clone(), c[3].clone()]
        })
        .collect()
}

#[test]
fn every_row_of_both_digest_tables_gives_its_line_at_two_sizes_and_with_the_swapped_table() {
    let base = include_str!("../../../docs/ui-baseline/digests.csv").lines().skip(1).filter(|l| !l.trim().is_empty()).count();
    let rows = live_rows();
    assert_eq!((base, rows.len()), (21, 24));
    let screens = [
        ("default 960x540", Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()),
        ("default 640x480", Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap()),
        ("swapped 1280x720", Screen::from_table_at(SWAPPED, 1280, 720).unwrap()),
    ];
    let mut csv = String::from("\"seed\",\"mode\",\"script\",\"line\"\n");
    for [seed, mode, script, mut line] in rows {
        let o = crate::parse_options(&args(&["--seed", &seed, "--demo", &mode, "--scenario", &script]));
        let mut first: Option<u64> = None;
        for (name, s) in screens {
            let g = crate::try_play_in(&o, s).expect("scripted play");
            if golden::updating() && first.is_none() {
                line = g.winter_summary(); // UPDATE_GOLDEN=1: the first size gives the recorded line
            }
            assert_eq!(g.winter_summary(), line, "{name}: {seed} {mode} {script}");
            // The session's own digest, which holds more than the printed line.
            let h = g.hash();
            assert_eq!(*first.get_or_insert(h), h, "{name}: session digest of {seed} {mode} {script}");
        }
        csv.push_str(&format!("\"{seed}\",\"{mode}\",\"{script}\",\"{line}\"\n"));
    }
    golden::check_at("docs/ui-baseline/digests-live.csv", &csv);
}

mod gameplay;
mod keys;
mod mouse;
pub(crate) use mouse::things_in_view;
mod vocabulary;
mod waiting;
