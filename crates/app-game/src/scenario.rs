//! Bounded scripts through the same keys and frames as ordinary play.
//! No locations, developer keys or direct world changes are accepted.

use std::io;
use platform::Key;
use crate::game::Game;

const MAX_SPEC_BYTES: usize = 64 * 1024;
const MAX_TOKENS: usize = 4096;
const MAX_HOLD: u32 = 1_000_000;
const MAX_TOTAL_FRAMES: u32 = 2_000_000;
const MAX_VISIBLE_ROWS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Action {
    Key(Key, u32),
    Wait(u32),
    Choose(String),
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn length(text: &str) -> io::Result<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid("scenario duration must be decimal frames"));
    }
    let frames = text.parse::<u32>().map_err(|_| invalid("scenario duration exceeds its limit"))?;
    if frames == 0 || frames > MAX_HOLD { return Err(invalid("scenario duration must be 1..1000000 frames")); }
    Ok(frames)
}

fn parse(spec: &str) -> io::Result<Vec<Action>> {
    if spec.is_empty() || spec.len() > MAX_SPEC_BYTES || !spec.is_ascii() {
        return Err(invalid("scenario must be nonempty ASCII text of at most 65536 bytes"));
    }
    let mut actions = Vec::new();
    let mut total = 0u32;
    for token in spec.split(',') {
        if actions.len() == MAX_TOKENS { return Err(invalid("scenario has more than 4096 actions")); }
        let token = token.trim();
        if token.is_empty() { return Err(invalid("scenario contains an empty action")); }
        let (name, value) = match token.split_once(':') {
            Some((name, value)) => (name, Some(value)),
            None => (token, None),
        };
        let action = if name.eq_ignore_ascii_case("choose") {
            let choice = value.ok_or_else(|| invalid("choose requires a visible choice token"))?;
            if choice.is_empty() || choice.len() > 64 || !choice.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
                return Err(invalid("invalid visible choice token"));
            }
            Action::Choose(choice.to_string())
        } else {
            let frames = value.map(length).transpose()?.unwrap_or(1);
            if name.eq_ignore_ascii_case("wait") { Action::Wait(frames) }
            else {
                let key = match name.to_ascii_lowercase().as_str() {
                    "up" => Key::Up, "down" => Key::Down,
                    "left" => Key::Left, "right" => Key::Right,
                    "z" | "enter" | "confirm" => Key::Confirm,
                    "x" | "esc" | "cancel" => Key::Cancel,
                    "tab" | "menu" => Key::Menu,
                    "w" => Key::WalkUp, "s" => Key::WalkDown,
                    "a" => Key::WalkLeft, "d" => Key::WalkRight,
                    "e" => Key::Act, "t" => Key::Talk, "h" => Key::Hints,
                    "c" => Key::Page(0), "i" => Key::Page(1), "p" => Key::Page(2),
                    "r" => Key::Page(3), "j" => Key::Page(4), "g" => Key::Page(5), "m" => Key::Page(6),
                    _ => return Err(invalid("unknown or forbidden scenario key")),
                };
                Action::Key(key, frames)
            }
        };
        let cost = match &action {
            Action::Key(_, frames) => frames + 1,
            Action::Wait(frames) => *frames,
            // A choice may traverse every visible row with normal key taps.
            Action::Choose(_) => (MAX_VISIBLE_ROWS as u32 + 1) * 2,
        };
        total = total.checked_add(cost).filter(|n| *n <= MAX_TOTAL_FRAMES)
            .ok_or_else(|| invalid("scenario exceeds its 2000000-frame budget"))?;
        actions.push(action);
    }
    Ok(actions)
}

fn press(game: &mut Game, key: Key, frames: u32) {
    game.key(key, true);
    for _ in 0..frames { game.step(); }
    game.key(key, false);
    game.step();
}

fn choose(game: &mut Game, token: &str) -> io::Result<()> {
    for _ in 0..=MAX_VISIBLE_ROWS {
        let rows = game.winter_rows();
        if rows.is_empty() || rows.len() > MAX_VISIBLE_ROWS {
            return Err(invalid("scenario choice requires a visible menu of at most 256 rows"));
        }
        let mut matches = rows.iter().enumerate().filter(|(_, row)| row.0.eq_ignore_ascii_case(token));
        let target = matches.next().map(|(i, _)| i).ok_or_else(|| invalid(format!("scenario choice is not visible: {token}")))?;
        if matches.next().is_some() { return Err(invalid("scenario choice token is ambiguous")); }
        let cursor = game.winter_cursor().filter(|i| *i < rows.len())
            .ok_or_else(|| invalid("scenario choice requires a visible cursor"))?;
        if cursor == target {
            press(game, Key::Confirm, 1);
            return Ok(());
        }
        press(game, if cursor < target { Key::Down } else { Key::Up }, 1);
        if game.winter_cursor() == Some(cursor) { return Err(invalid("scenario menu cursor did not move")); }
    }
    Err(invalid("scenario choice navigation exceeded its limit"))
}

/// Plays a strict comma-separated script: normal key names optionally held
/// for `:N` frames, `Wait:N`, or `choose:VISIBLE_TOKEN`. Parsing finishes
/// before any key is sent; contextual choices fail when not currently shown.
pub(crate) fn run(game: &mut Game, spec: &str) -> io::Result<()> {
    let actions = parse(spec)?;
    for action in actions {
        match action {
            Action::Key(key, frames) => press(game, key, frames),
            Action::Wait(frames) => { for _ in 0..frames { game.step(); } }
            Action::Choose(token) => choose(game, &token)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_keys_holds_waits_and_visible_choices_parse() {
        assert_eq!(parse(" Right:30 ,Wait:60,Z,choose:Bread,choose:Wait,up,ESC,Tab ").unwrap(),
            [Action::Key(Key::Right, 30), Action::Wait(60), Action::Key(Key::Confirm, 1),
             Action::Choose("Bread".into()), Action::Choose("Wait".into()), Action::Key(Key::Up, 1),
             Action::Key(Key::Cancel, 1), Action::Key(Key::Menu, 1)]);
        assert_eq!(parse("choose:ask-source,Choose:Winter_2,Enter:2,wait").unwrap(),
            [Action::Choose("ask-source".into()), Action::Choose("Winter_2".into()), Action::Key(Key::Confirm, 2), Action::Wait(1)]);
    }

    #[test]
    fn the_new_key_words_parse_and_developer_keys_stay_refused() {
        assert_eq!(parse("W:20,a,S,d,E,T,C,I,P,R,J,H").unwrap(),
            [Action::Key(Key::WalkUp, 20), Action::Key(Key::WalkLeft, 1), Action::Key(Key::WalkDown, 1), Action::Key(Key::WalkRight, 1),
             Action::Key(Key::Act, 1), Action::Key(Key::Talk, 1), Action::Key(Key::Page(0), 1), Action::Key(Key::Page(1), 1),
             Action::Key(Key::Page(2), 1), Action::Key(Key::Page(3), 1), Action::Key(Key::Page(4), 1), Action::Key(Key::Hints, 1)]);
        for text in ["F1", "F2", "F3", "F4", "@", "@board"] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn malformed_durations_empty_actions_and_developer_commands_fail() {
        for text in ["", " ", ",", "Z,", ",Z", "Z,,Wait:1", "Right:", "Right:0", "Right:-1",
                     "Right:+1", "Right:1:2", "Right:4294967296", "Wait:1000001", "Wait: 3",
                     "F1", "F2", "F3", "F4", "@board", "|@square|", "Shift+Right:20", "Teleport:3",
                     "choose", "choose:", "choose:Bread:2", "choose:two words", "Right:🙂", "選択:1", "é", "Z\u{2003}"] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn script_size_action_count_and_actual_frame_budget_are_bounded() {
        assert!(parse(&"Z".repeat(MAX_SPEC_BYTES + 1)).is_err());
        assert!(parse(&vec!["Z"; MAX_TOKENS].join(",")).is_ok());
        assert!(parse(&vec!["Z"; MAX_TOKENS + 1].join(",")).is_err());
        assert!(parse("Wait:1000000,Wait:1000000").is_ok());
        assert!(parse("Right:1000000,Wait:1000000").is_err(), "release frame counts toward the limit");
        assert!(parse("Wait:1000000,Wait:1000000,Wait:1").is_err());
        assert!(parse(&format!("choose:{}", "a".repeat(65))).is_err());
    }
}
