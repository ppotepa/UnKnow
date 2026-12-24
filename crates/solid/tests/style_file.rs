//! The style file of the game: the starting styling, as the mock-up's page saves it.
use solid::looks::start;
use solid::{Styling, Val};

const FILE: &str = include_str!("../../app-game/src/world-style.json");

#[test]
fn reading_the_games_style_file_and_writing_it_gives_the_same_text() -> Result<(), String> {
    let read = Styling::read(&Val::parse(FILE)?)?;
    assert_eq!(read.write().write(), FILE.trim_end());
    assert_eq!(read.write().write(), start().write().write());
    Ok(())
}
