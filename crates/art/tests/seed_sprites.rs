//! Missing sprites in the art crate (packet 8G1, seed suite list): every key of every category that
//! the crate can make draws something on seeds 1 to 50, at every level of detail, with palette
//! indexes that the palette defines (0 to 63) or the clear value. Tests only.

use art::asset::{draw, keys_of, levels_of};
use art::{Cell, CATEGORIES, CLEAR};

fn visible(cell: &Cell) -> usize {
    cell.px.iter().filter(|&&v| v != CLEAR).count()
}

#[test]
fn every_key_of_every_category_draws_over_fifty_seeds() {
    let seeds: Vec<u64> = (1..=50).collect();
    let mut failures = Vec::new();
    let mut total = 0usize;
    for cat in CATEGORIES {
        let keys = keys_of(cat, &seeds, levels_of(cat));
        total += keys.len();
        for key in keys {
            match draw(&key) {
                Err(e) => failures.push(format!("{key}: {e}")),
                Ok(cell) => {
                    if visible(&cell) == 0 {
                        failures.push(format!("{key} draws nothing"));
                    } else if let Some(v) = cell.px.iter().find(|&&v| v != CLEAR && v >= art::style::COLOURS) {
                        failures.push(format!("{key} uses palette index {v}"));
                    }
                }
            }
        }
    }
    assert!(total > 0, "no keys at all");
    assert!(failures.is_empty(), "{} of {total} keys failed:\n{}", failures.len(), failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
