//! What the drawers of one frame share: the theme and the font, the pointer as it lies on the frame, the piece of
//! work the player follows (found once a step) and, for tests, a count of what was built. View state, in no hash.

use crate::game::Game;
use pane::{Font, Pointer, Theme};
use std::cell::RefCell;
use town::opportunity::{Opportunity, OpportunityId};

/// What a theme is made from: the world's seed and the colours of the frame's palette.
type Looked = (u64, [platform::Rgb; 64], Theme);
/// What the followed work was found for: the game, its world, the step and the paper.
type Sought = (usize, u64, u64, kernel::GameTime, OpportunityId);

thread_local! {
    static THEME: RefCell<Option<Looked>> = const { RefCell::new(None) };
    static FOLLOWED: RefCell<Option<(Sought, Opportunity)>> = const { RefCell::new(None) };
}

/// The theme of `frame`'s palette and the font. The theme is made again only when the world or the palette changes.
pub(crate) fn look(g: &Game, frame: &platform::Frame) -> (Theme, Font) {
    let seed = g.sim.world().params.seed;
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = THEME.with(|kept| {
        let mut kept = kept.borrow_mut();
        match &*kept {
            Some((s, c, theme)) if *s == seed && *c == colors => *theme,
            _ => {
                let theme = Theme::generate(seed, &colors);
                *kept = Some((seed, colors, theme));
                theme
            }
        }
    });
    (theme, Font::proportional())
}

/// The game's mouse in frame pixels, far away when it is not over the frame; no button and no wheel.
pub(crate) fn hover(g: &Game) -> Pointer {
    if g.pointer.shown {
        Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() }
    } else {
        Pointer { x: -1000, y: -1000, ..Default::default() }
    }
}

/// The piece of work the player follows. The town's list is made and sorted once a step for it; what is read of the
/// found piece (its words, reward and issuer) does not change while it is listed.
pub(crate) fn followed(g: &Game) -> Option<Opportunity> {
    let id = g.tracked?;
    let sought = (std::ptr::from_ref(g) as usize, g.sim.world().params.seed, g.age, g.sim.now(), id);
    FOLLOWED.with(|kept| {
        if let Some((_, op)) = kept.borrow().as_ref().filter(|k| k.0 == sought) {
            return Some(op.clone());
        }
        count(Built::Followed);
        let op = g.opportunities().into_iter().find(|o| o.id == id)?;
        *kept.borrow_mut() = Some((sought, op.clone()));
        Some(op)
    })
}

/// What is counted as it is built.
#[derive(Clone, Copy)]
pub(crate) enum Built {
    Book,
    Chat,
    Followed,
    /// A book drawn off screen to read a click.
    Scratch,
}

#[cfg(test)]
thread_local! {
    static COUNTS: [std::cell::Cell<u64>; 4] = Default::default();
}

/// Notes one building of `what`; nothing outside tests.
pub(crate) fn count(what: Built) {
    #[cfg(test)]
    COUNTS.with(|c| c[what as usize].set(c[what as usize].get() + 1));
    #[cfg(not(test))]
    let _ = what;
}

/// How often `what` was built on this thread.
#[cfg(test)]
pub(crate) fn built(what: Built) -> u64 {
    COUNTS.with(|c| c[what as usize].get())
}
