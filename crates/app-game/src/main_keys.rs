//! The keys a run is given: "Z,Down,Right:30,Wait:60" parsed into held keys and fed to the game.

use super::*;
use super::session::{ResearchOptions};

/// Turns "Z,Down,Right:30,Wait:60" into keys, each held for a number of frames.
/// `None` is a wait. Unknown names are skipped.
pub(super) fn parse_keys(spec: &str) -> Vec<(Option<Key>, u32)> {
    let mut out = Vec::new();
    for token in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let (name, frames) = match token.split_once(':') {
            Some((n, f)) => (n, f.parse::<u32>().unwrap_or(1).max(1)),
            None => (token, 1),
        };
        let key = match name.to_ascii_lowercase().as_str() {
            "z" | "enter" => Some(Key::Confirm),
            "x" | "esc" => Some(Key::Cancel),
            "up" => Some(Key::Up),
            "down" => Some(Key::Down),
            "left" => Some(Key::Left),
            "right" => Some(Key::Right),
            "f2" => Some(Key::Dev2),
            "f3" => Some(Key::Dev3),
            "f4" => Some(Key::Dev4),
            "f5" => Some(Key::Dev5),
            "f6" => Some(Key::Dev6),
            "f7" => Some(Key::Dev7),
            "f8" => Some(Key::Dev8),
            "backspace" => Some(Key::Backspace),
            "delete" | "del" => Some(Key::Delete),
            "home" => Some(Key::Home),
            "end" => Some(Key::End),
            "pageup" => Some(Key::PageUp),
            "pagedown" => Some(Key::PageDown),
            "tab" | "menu" => Some(Key::Menu),
            "w" => Some(Key::WalkUp),
            "s" => Some(Key::WalkDown),
            "a" => Some(Key::WalkLeft),
            "d" => Some(Key::WalkRight),
            "e" => Some(Key::Act),
            "t" => Some(Key::Talk),
            "c" => Some(Key::Page(0)),
            "i" => Some(Key::Page(1)),
            "p" => Some(Key::Page(2)),
            "r" => Some(Key::Page(3)),
            "j" => Some(Key::Page(4)),
            "g" => Some(Key::Page(5)),
            "m" => Some(Key::Page(6)),
            "h" => Some(Key::Hints),
            "v" => Some(Key::Fold),
            "n" => Some(Key::Minimap),
            "l" => Some(Key::Portraits),
            "wait" => None,
            _ => continue,
        };
        out.push((key, frames));
    }
    out
}

/// The item a developer's script names, by its variant in lower case ("jerkin", "knife", "bread").
pub(super) fn item_named(name: &str) -> Option<world::items::Item> {
    world::items::Item::ALL.into_iter().find(|i| format!("{i:?}").eq_ignore_ascii_case(name.trim()))
}

/// Plays the keys into the game: each is pressed, held for its frames, released,
/// and one more frame passes; "Shift+" before a key runs. A part between bars that starts with "@", such as
/// "|@board|", moves the player there instead, for a developer's run.
pub(super) fn feed(game: &mut Game, spec: &str) {
    for part in spec.split('|') {
        // "type:Hello there" types text into the free line, as the window's characters do;
        // "!living" turns the living world on (for pictures taken without `--living on`);
        if let Some(text) = part.trim_start().strip_prefix("type:") {
            for c in text.chars() {
                game.typed(c);
            }
            game.step();
            continue;
        }
        // "paste:text" delivers text as Ctrl+V does.
        if let Some(text) = part.trim_start().strip_prefix("paste:") {
            game.pasted(text);
            game.step();
            continue;
        }
        // "!give:jerkin" puts an item in the player's hands; "!drag:jerkin>figure" or
        // "!drag:jerkin>world" carries an item of the book's open page there (for pictures).
        if let Some(name) = part.trim().strip_prefix("!give:") {
            if let Some(item) = item_named(name) {
                let me = game.player.index();
                game.soc.goods[me].add(item, 1);
            }
            continue;
        }
        if let Some(spec) = part.trim().strip_prefix("!drag:") {
            if let Some((item, to)) = spec.split_once('>').and_then(|(n, to)| Some((item_named(n)?, to))) {
                let _ = side::drag(game, item, to == "figure");
            }
            game.step();
            continue;
        }
        // "!turn:45" looks at the street from another side, so many degrees from the north (Alt and the mouse).
        if let Some(turn) = part.trim().strip_prefix("!turn:").and_then(|t| t.parse::<f64>().ok()) {
            game.turned.turn = turn.rem_euclid(360.0);
            continue;
        }
        if part.trim() == "!living" {
            game.enable_living();
            continue;
        }
        // "!research" turns research mode on with the net's minds and the affect model, for
        // pictures taken without `--research --will net --affect on`.
        if part.trim() == "!research" {
            ResearchOptions { research: true, minds: Some(town::minds::Config::with(town::minds::Mode::Net, true)), affect: true, speech: town::organic::SpeechMode::Old }.apply(game, game.sim.world().params.seed);
            continue;
        }
        match part.trim().strip_prefix('@') {
            Some(at) => game.place_player(at),
            None => press_keys(game, part),
        }
    }
}

pub(super) fn press_keys(game: &mut Game, spec: &str) {
    for token in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        // "dev:8" is the developer key 8 (speeds.rs): it does nothing without `--dev`.
        if let Some(c) = token.strip_prefix("dev:").and_then(|c| c.chars().next()) {
            game.developer_key(c);
            game.step();
            continue;
        }
        // "Click:320:200", "RClick", "Wheel:-1" and "Move:320:200" are the mouse.
        if let Some(word) = pointer::parse_word(token) {
            // A click on the side is the side's; any other goes to the pointer.
            match word {
                pointer::Word::Click(x, y) if side::click(game, x, y) => game.word(pointer::Word::Move(x, y)),
                pointer::Word::Drag(x, y, u, v) => {
                    if side::click(game, x, y) {
                        game.word(pointer::Word::Move(u, v));
                        side::release(game, u, v);
                    }
                }
                _ => game.word(word),
            }
            game.step();
            continue;
        }
        // "Shift+Right:30" walks right at a run.
        let run = token.len() > 6 && token[..6].eq_ignore_ascii_case("shift+");
        game.set_running(run);
        for (key, frames) in parse_keys(if run { &token[6..] } else { token }) {
            if let Some(k) = key {
                game.key(k, true);
            }
            for _ in 0..frames {
                game.step();
            }
            if let Some(k) = key {
                game.key(k, false);
            }
            game.step();
        }
        game.set_running(false);
    }
}

/// Prints the operations carried out since the last call, in the developer's run.
pub(super) fn print_log(game: &mut Game, dev: bool) {
    use std::io::Write;
    let lines = std::mem::take(&mut game.log);
    if dev {
        let mut out = std::io::stdout();
        for line in lines {
            let _ = writeln!(out, "{line}");
        }
    }
}
