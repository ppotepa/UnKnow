//! The style file of the game, written as the mock-up's page saves one.
use solid::{style_for, Renderer, Styling, Val};

const FILE: &str = include_str!("../../app-game/src/world-style.json");

#[test]
fn reading_the_games_style_file_and_writing_it_gives_the_same_text() -> Result<(), String> {
    let read = Styling::read(&Val::parse(FILE)?)?;
    assert_eq!(read.write().write(), FILE.trim_end());
    for r in Renderer::ALL {
        assert_eq!((read.of(r).profile.key, style_for(&read, r).lines), ("old", 540.0), "{}", r.name());
    }
    Ok(())
}
