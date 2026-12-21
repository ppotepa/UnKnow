//! The windows that lie over the world while a bubble is up: a bubble is placed beside them, not
//! under them (they are drawn after it). The same layouts the windows are drawn from.

use super::R;
use crate::game::Game;
use crate::windows::Win;

/// The box (x, y, w, h) of the window open now, if one is, on the frame.
pub(super) fn open(g: &Game) -> Option<R> {
    let font = pane::Font::proportional();
    let r = match crate::windows::kind(g)? {
        Win::Trade => {
            let v = crate::trade_screen::trade_view(g)?;
            crate::trade_screen::layout(g.screen.world, &v, &font).win
        }
        Win::Board => crate::board_screen::layout(g, &font).win,
        Win::Terms | Win::Register => crate::windows::layout(g, &font)?.win,
    };
    Some((r.x, r.y, r.w, r.h))
}
