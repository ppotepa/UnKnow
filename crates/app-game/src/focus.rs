//! Who holds the keys while the side is shown: the world, the book, the chat, the
//! composer or a window. Ported from the prototype's `keys.rs` (`spikes/ui-pane`).
//! W, A, S and D walk while the world, the book or the chat holds the keys; the arrows
//! move the side's cursor and never walk. Kept on `Game` and in no hash: who holds the
//! keys decides nothing about the town, only where the next key goes.

use platform::Key;

/// The most holders the way back remembers.
const STACK_MAX: usize = 8;

/// Who has the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Holder {
    #[default]
    World,
    Book,
    Chat,
    /// The composer of a talk. Given when a talk opens in the side (`side::composer::sync`).
    Composer,
    /// A window over the world (packet WIN): walking, Tab and the tab letters do nothing.
    /// Given by the windows once they take keys through `Focus::give`.
    #[cfg_attr(not(test), allow(dead_code))]
    Window,
}

/// What the game must do after one key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Outcome {
    /// Walk: the slot of `Game::held` (0 up, 1 down, 2 left, 3 right).
    Walk(usize),
    /// An arrow for the holder's cursor.
    Cursor(Holder, Key),
    /// Enter (or Z) on the holder's row.
    Confirm(Holder),
    /// A tab letter: the book has the keys; open this page (0 self .. 4 journal).
    Page(u8),
    /// The keys moved to this holder.
    Focus(Holder),
    /// Not the side's key: the game handles it as it always has.
    Pass,
    Nothing,
}

/// Who has the keys now, the way back, and the book's cursor.
#[derive(Clone, Debug, Default)]
pub(crate) struct Focus {
    holder: Holder,
    stack: Vec<Holder>,
    /// The chosen row of the book's open page.
    pub(crate) row: usize,
    /// True when the free line of the chat exists (the living world is on): Tab from the world
    /// goes to it, as the composer's holder, before the book.
    pub(crate) line_on: bool,
}

/// The slot of `Game::held` a walk key holds.
pub(crate) fn walk_slot(key: Key) -> Option<usize> {
    match key {
        Key::WalkUp => Some(0),
        Key::WalkDown => Some(1),
        Key::WalkLeft => Some(2),
        Key::WalkRight => Some(3),
        _ => None,
    }
}

impl Focus {
    pub(crate) fn holder(&self) -> Holder {
        self.holder
    }

    /// The id of the widget of the side drawn as having the keys ("none" for the world
    /// and a window, which draws itself).
    pub(crate) fn widget(&self) -> &'static str {
        match self.holder {
            Holder::World | Holder::Window => "none",
            Holder::Book => "book",
            Holder::Chat => "lines",
            Holder::Composer => "composer",
        }
    }

    /// The keys go to `h`. The holder left is remembered for Esc; reaching the world
    /// forgets the way.
    pub(crate) fn give(&mut self, h: Holder) -> Outcome {
        if h == self.holder {
            return Outcome::Nothing;
        }
        if h == Holder::World {
            self.stack.clear();
        } else {
            if self.stack.len() >= STACK_MAX {
                self.stack.remove(0);
            }
            self.stack.push(self.holder);
        }
        self.holder = h;
        Outcome::Focus(h)
    }

    /// Esc: the keys go back one step.
    fn back(&mut self) -> Outcome {
        let was = self.holder;
        let mut to = Holder::World;
        while let Some(h) = self.stack.pop() {
            if h != was {
                to = h;
                break;
            }
        }
        self.holder = to;
        Outcome::Focus(to)
    }

    /// One key going down, with `talk` true while a talk is open.
    pub(crate) fn press(&mut self, key: Key, talk: bool) -> Outcome {
        let h = self.holder;
        let walks = matches!(h, Holder::World | Holder::Book | Holder::Chat);
        if let Some(slot) = walk_slot(key) {
            return if walks { Outcome::Walk(slot) } else { Outcome::Nothing };
        }
        match key {
            // Arrows never walk: from the world they give the side the keys.
            Key::Up | Key::Down | Key::Left | Key::Right => match h {
                Holder::World => self.give(if talk { Holder::Composer } else { Holder::Book }),
                _ => Outcome::Cursor(h, key),
            },
            // Tab: world, book, chat and round again.
            Key::Menu => match h {
                Holder::World => self.give(if self.line_on { Holder::Composer } else { Holder::Book }),
                Holder::Book => self.give(Holder::Chat),
                Holder::Chat => self.give(Holder::World),
                Holder::Composer | Holder::Window => Outcome::Nothing,
            },
            Key::Page(n) => match h {
                Holder::Composer | Holder::Window => Outcome::Nothing,
                _ => {
                    self.give(Holder::Book);
                    Outcome::Page(n)
                }
            },
            Key::Cancel => match h {
                Holder::World | Holder::Window => Outcome::Pass,
                _ => self.back(),
            },
            Key::Confirm => match h {
                Holder::World | Holder::Window => Outcome::Pass,
                _ => Outcome::Confirm(h),
            },
            // E acts on what is in the ring from the world and from the side.
            Key::Act => if walks { Outcome::Pass } else { Outcome::Nothing },
            _ => Outcome::Pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARROWS: [Key; 4] = [Key::Up, Key::Down, Key::Left, Key::Right];
    const WALKS: [Key; 4] = [Key::WalkUp, Key::WalkDown, Key::WalkLeft, Key::WalkRight];

    fn at(h: Holder) -> Focus {
        Focus { holder: h, ..Focus::default() }
    }

    #[test]
    fn w_a_s_d_walk_unless_a_window_or_the_composer_holds_the_keys() {
        for h in [Holder::World, Holder::Book, Holder::Chat] {
            for (i, k) in WALKS.into_iter().enumerate() {
                assert_eq!(at(h).press(k, false), Outcome::Walk(i), "{h:?}");
            }
        }
        for h in [Holder::Composer, Holder::Window] {
            for k in WALKS {
                assert_eq!(at(h).press(k, false), Outcome::Nothing, "{h:?}");
            }
        }
    }

    #[test]
    fn arrows_never_walk_and_the_first_gives_the_book_the_keys() {
        for k in ARROWS {
            let mut f = Focus::default();
            assert_eq!(f.press(k, false), Outcome::Focus(Holder::Book));
            assert_eq!(f.press(k, false), Outcome::Cursor(Holder::Book, k));
            let mut g = Focus::default();
            assert_eq!(g.press(k, true), Outcome::Focus(Holder::Composer), "a talk is open");
        }
    }

    #[test]
    fn tab_cycles_world_book_chat_and_esc_steps_back() {
        let mut f = Focus::default();
        assert_eq!(f.press(Key::Menu, false), Outcome::Focus(Holder::Book));
        assert_eq!(f.press(Key::Menu, false), Outcome::Focus(Holder::Chat));
        assert_eq!(f.press(Key::Menu, false), Outcome::Focus(Holder::World));
        assert!(f.stack.is_empty());
        f.press(Key::Menu, false);
        f.press(Key::Menu, false);
        assert_eq!(f.press(Key::Cancel, false), Outcome::Focus(Holder::Book));
        assert_eq!(f.press(Key::Cancel, false), Outcome::Focus(Holder::World));
        assert_eq!(f.press(Key::Cancel, false), Outcome::Pass);
        assert_eq!(at(Holder::Window).press(Key::Menu, false), Outcome::Nothing);
    }

    #[test]
    fn the_tab_letters_give_the_book_the_keys_except_in_a_window_or_the_composer() {
        for n in 0..5u8 {
            for h in [Holder::World, Holder::Book, Holder::Chat] {
                let mut f = at(h);
                assert_eq!(f.press(Key::Page(n), false), Outcome::Page(n));
                assert_eq!(f.holder(), Holder::Book);
            }
            for h in [Holder::Composer, Holder::Window] {
                let mut f = at(h);
                assert_eq!(f.press(Key::Page(n), false), Outcome::Nothing);
                assert_eq!(f.holder(), h);
            }
        }
    }

    #[test]
    fn enter_acts_on_the_holders_row_and_the_world_keeps_its_keys() {
        assert_eq!(at(Holder::Book).press(Key::Confirm, false), Outcome::Confirm(Holder::Book));
        assert_eq!(at(Holder::World).press(Key::Confirm, false), Outcome::Pass);
        assert_eq!(at(Holder::Book).press(Key::Act, false), Outcome::Pass);
        assert_eq!(at(Holder::Window).press(Key::Act, false), Outcome::Nothing);
        assert_eq!(at(Holder::Book).press(Key::Dev2, false), Outcome::Pass);
    }

    #[test]
    fn the_way_back_stays_small() {
        let mut f = Focus::default();
        let keys = [Key::Menu, Key::Page(1), Key::Up, Key::Cancel, Key::Page(3), Key::Menu, Key::Confirm];
        for i in 0..5000usize {
            f.press(keys[(i * 7 + i / 3) % keys.len()], i % 5 == 0);
            assert!(f.stack.len() <= STACK_MAX);
        }
    }
}
