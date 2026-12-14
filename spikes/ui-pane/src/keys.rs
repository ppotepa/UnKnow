//! Logical keys and who has them: a small, pure state machine. Integers only, no clock.

use crate::hints::Context;

/// The most holders the way back remembers.
pub const STACK_MAX: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The tabs of the book, opened by C, I, P, R, J.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BookTab {
    SelfTab,
    Things,
    People,
    Requests,
    Journal,
}

/// The keys after the change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    /// W A S D.
    Walk(Dir),
    /// The arrow keys.
    Cursor(Dir),
    /// E.
    Act,
    /// T.
    Talk,
    /// Enter.
    Confirm,
    /// Esc.
    Back,
    /// Tab.
    Switch,
    /// C I P R J.
    Tab(BookTab),
    /// H.
    Hints,
    /// Shift.
    Run,
}

impl Key {
    /// Every key, once.
    pub const ALL: [Key; 20] = [
        Key::Walk(Dir::Up),
        Key::Walk(Dir::Down),
        Key::Walk(Dir::Left),
        Key::Walk(Dir::Right),
        Key::Cursor(Dir::Up),
        Key::Cursor(Dir::Down),
        Key::Cursor(Dir::Left),
        Key::Cursor(Dir::Right),
        Key::Act,
        Key::Talk,
        Key::Confirm,
        Key::Back,
        Key::Switch,
        Key::Tab(BookTab::SelfTab),
        Key::Tab(BookTab::Things),
        Key::Tab(BookTab::People),
        Key::Tab(BookTab::Requests),
        Key::Tab(BookTab::Journal),
        Key::Hints,
        Key::Run,
    ];
}

/// The word a scripted play uses for a key.
pub fn word(key: Key) -> &'static str {
    match key {
        Key::Walk(Dir::Up) => "W",
        Key::Walk(Dir::Left) => "A",
        Key::Walk(Dir::Down) => "S",
        Key::Walk(Dir::Right) => "D",
        Key::Cursor(Dir::Up) => "Up",
        Key::Cursor(Dir::Down) => "Down",
        Key::Cursor(Dir::Left) => "Left",
        Key::Cursor(Dir::Right) => "Right",
        Key::Act => "E",
        Key::Talk => "T",
        Key::Confirm => "Enter",
        Key::Back => "Esc",
        Key::Switch => "Tab",
        Key::Tab(BookTab::SelfTab) => "C",
        Key::Tab(BookTab::Things) => "I",
        Key::Tab(BookTab::People) => "P",
        Key::Tab(BookTab::Requests) => "R",
        Key::Tab(BookTab::Journal) => "J",
        Key::Hints => "H",
        Key::Run => "Shift",
    }
}

/// The key for a word; an unknown word is None. Words are exact (case counts).
pub fn from_word(w: &str) -> Option<Key> {
    Some(match w {
        "W" => Key::Walk(Dir::Up),
        "A" => Key::Walk(Dir::Left),
        "S" => Key::Walk(Dir::Down),
        "D" => Key::Walk(Dir::Right),
        "Up" => Key::Cursor(Dir::Up),
        "Down" => Key::Cursor(Dir::Down),
        "Left" => Key::Cursor(Dir::Left),
        "Right" => Key::Cursor(Dir::Right),
        "E" => Key::Act,
        "T" => Key::Talk,
        "Enter" => Key::Confirm,
        "Esc" => Key::Back,
        "Tab" => Key::Switch,
        "C" => Key::Tab(BookTab::SelfTab),
        "I" => Key::Tab(BookTab::Things),
        "P" => Key::Tab(BookTab::People),
        "R" => Key::Tab(BookTab::Requests),
        "J" => Key::Tab(BookTab::Journal),
        "H" => Key::Hints,
        "Shift" => Key::Run,
        _ => return None,
    })
}

/// Who has the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holder {
    World,
    Book,
    Chat,
    Composer,
    Window(u32),
}

/// Passes the outcome of a key to the hints: after `Outcome::Hints(on)` the `Hints` are
/// set to `on`, so `Focus` and `Hints` agree. Any other outcome changes nothing.
pub fn apply_hints(outcome: &Outcome, hints: &mut crate::hints::Hints) {
    if let Outcome::Hints(on) = outcome {
        hints.set_on(*on);
    }
}

/// What the game must do after one key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Walk(Dir),
    Cursor(Holder, Dir),
    Act,
    OpenTalk,
    Say,
    OpenTab(BookTab),
    Focus(Holder),
    Close(u32),
    EndTalk,
    Hints(bool),
    /// Added: Enter in the book, the chat or a window; the holder takes its row.
    Confirm(Holder),
    /// Added: Shift, run.
    Run,
    Nothing,
}

/// Who has the keys now, and the way back.
#[derive(Clone, Debug)]
pub struct Focus {
    holder: Holder,
    stack: Vec<Holder>,
    tab: BookTab,
    hints: bool,
    talk: bool,
    target: bool,
    near: bool,
    /// The composer got the keys back by an arrow, Tab or a click while the talk was open.
    back_in_talk: bool,
}

impl Default for Focus {
    fn default() -> Self {
        Focus::new()
    }
}

impl Focus {
    /// The world has the keys, the book is on Self, hints are on, no talk.
    pub fn new() -> Focus {
        Focus { holder: Holder::World, stack: Vec::new(), tab: BookTab::SelfTab, hints: true, talk: false, target: false, near: false, back_in_talk: false }
    }

    pub fn holder(&self) -> Holder {
        self.holder
    }
    pub fn stack(&self) -> &[Holder] {
        &self.stack
    }
    pub fn tab(&self) -> BookTab {
        self.tab
    }
    pub fn hints_on(&self) -> bool {
        self.hints
    }
    pub fn talk_open(&self) -> bool {
        self.talk
    }

    /// The game tells whether the ring holds a target.
    pub fn set_target(&mut self, on: bool) {
        self.target = on;
    }

    /// The game tells whether a person is near enough to talk to.
    pub fn set_near(&mut self, on: bool) {
        self.near = on;
    }

    fn in_window(&self) -> bool {
        matches!(self.holder, Holder::Window(_))
    }

    fn push(&mut self, h: Holder) {
        if self.stack.len() >= STACK_MAX {
            self.stack.remove(0);
        }
        self.stack.push(h);
    }

    /// Pops to the first holder that is not `not`; the world if none.
    fn pop_not(&mut self, not: Holder) -> Holder {
        while let Some(h) = self.stack.pop() {
            if h != not {
                return h;
            }
        }
        Holder::World
    }

    /// The keys go to `h`. Leaving the world remembers it; reaching it forgets the way.
    fn give(&mut self, h: Holder) -> Outcome {
        if h == self.holder {
            return Outcome::Nothing;
        }
        // The composer is entered from where the player was, and Esc returns there.
        if self.holder == Holder::World || (h == Holder::Composer && self.holder != Holder::Composer) {
            self.push(self.holder);
        }
        if h == Holder::World {
            self.stack.clear();
        }
        // Reaching an open talk's composer by moving about, not by T, is a step to go back from.
        self.back_in_talk = h == Holder::Composer && self.talk;
        self.holder = h;
        Outcome::Focus(h)
    }

    /// A window opens and takes the keys; the holder is kept for the way back.
    pub fn open_window(&mut self, id: u32) {
        if self.holder == Holder::Window(id) {
            return;
        }
        let was = self.holder;
        self.push(was);
        self.holder = Holder::Window(id);
    }

    /// The id (in the layout table) of the widget drawn as having the keys. The world has
    /// none, and a window draws itself, so those give None. The chat is its lines.
    pub fn widget(&self) -> Option<&'static str> {
        match self.holder {
            Holder::World | Holder::Window(_) => None,
            Holder::Book => Some("book"),
            Holder::Chat => Some("lines"),
            Holder::Composer => Some("composer"),
        }
    }

    /// One key, one step.
    ///
    /// Esc goes back one step. In the composer it ends the talk only when there is nothing
    /// left to go back to inside the talk: if the keys came to the composer by T (or the talk
    /// has just opened), Esc ends the talk; if the composer got the keys back by an arrow, Tab
    /// or a click while the talk was already open, Esc returns the keys to the previous holder
    /// and the talk stays open.
    ///
    /// In the chat the arrows act on it, and `press` says so with `Outcome::Cursor(Holder::Chat,
    /// dir)`: Left and Right change the thread, Up and Down scroll the lines.
    ///
    /// The H key flips the hints and says so with `Outcome::Hints(on)`; this is the one place
    /// that decides, and the caller passes the outcome on with `apply_hints`.
    pub fn press(&mut self, key: Key) -> Outcome {
        let h = self.holder;
        match key {
            // Rule 1: the world does not stop; only a window holds the walkers back.
            Key::Walk(d) => {
                if self.in_window() {
                    Outcome::Nothing
                } else {
                    Outcome::Walk(d)
                }
            }
            // Rule 2: arrows never walk.
            Key::Cursor(d) => match h {
                Holder::World => {
                    let to = if self.talk { Holder::Composer } else { Holder::Book };
                    self.give(to)
                }
                _ => Outcome::Cursor(h, d),
            },
            Key::Act => {
                if self.target && matches!(h, Holder::World | Holder::Book | Holder::Chat) {
                    Outcome::Act
                } else {
                    Outcome::Nothing
                }
            }
            // Rule 3.
            Key::Talk => match h {
                Holder::Window(_) | Holder::Composer => Outcome::Nothing,
                _ if self.talk => {
                    let o = self.give(Holder::Composer);
                    self.back_in_talk = false;
                    o
                }
                _ if self.near => {
                    self.talk = true;
                    self.give(Holder::Composer);
                    self.back_in_talk = false;
                    Outcome::OpenTalk
                }
                _ => Outcome::Nothing,
            },
            Key::Confirm => match h {
                Holder::World => Outcome::Nothing,
                Holder::Composer => Outcome::Say,
                _ => Outcome::Confirm(h),
            },
            // Rules 3, 4, 5.
            Key::Back => match h {
                Holder::World => Outcome::Nothing,
                Holder::Window(id) => {
                    self.holder = self.stack.pop().unwrap_or(Holder::World);
                    Outcome::Close(id)
                }
                Holder::Composer => {
                    let to = self.pop_not(Holder::Composer);
                    self.holder = to;
                    if self.talk && self.back_in_talk {
                        self.back_in_talk = false;
                        Outcome::Focus(to)
                    } else if self.talk {
                        self.talk = false;
                        Outcome::EndTalk
                    } else {
                        Outcome::Focus(to)
                    }
                }
                Holder::Book | Holder::Chat => {
                    let to = self.pop_not(h);
                    self.holder = to;
                    Outcome::Focus(to)
                }
            },
            // Rule 7.
            Key::Switch => match h {
                Holder::Window(_) => Outcome::Nothing,
                Holder::World | Holder::Composer => self.give(Holder::Book),
                Holder::Book => self.give(Holder::Chat),
                Holder::Chat => self.give(if self.talk { Holder::Composer } else { Holder::Book }),
            },
            // Rule 6: not in a window, not in the composer.
            Key::Tab(t) => match h {
                Holder::Window(_) | Holder::Composer => Outcome::Nothing,
                _ => {
                    self.tab = t;
                    self.give(Holder::Book);
                    Outcome::OpenTab(t)
                }
            },
            Key::Hints => {
                if h == Holder::Composer {
                    Outcome::Nothing
                } else {
                    self.hints = !self.hints;
                    Outcome::Hints(self.hints)
                }
            }
            Key::Run => {
                if self.in_window() {
                    Outcome::Nothing
                } else {
                    Outcome::Run
                }
            }
        }
    }

    /// Rule 8: a click gives the keys to what was clicked. A window is modal: while one
    /// holds the keys, a click on anything else changes nothing.
    pub fn click(&mut self, on: Holder) -> Outcome {
        if self.in_window() {
            return Outcome::Nothing;
        }
        match on {
            Holder::Window(_) => Outcome::Nothing,
            Holder::Composer if !self.talk => Outcome::Nothing,
            _ => self.give(on),
        }
    }

    fn does(&self, k: Key) -> Outcome {
        self.clone().press(k)
    }

    /// The strip with the keys each entry stands for; made by trying each key on a clone.
    fn strip_keys(&self) -> Vec<(&'static str, &'static str, Vec<Key>)> {
        let mut out: Vec<(&'static str, &'static str, Vec<Key>)> = Vec::new();
        let live = |keys: &[Key]| -> Vec<Key> { keys.iter().copied().filter(|k| self.does(*k) != Outcome::Nothing).collect() };
        let walk = live(&[Key::Walk(Dir::Up), Key::Walk(Dir::Down), Key::Walk(Dir::Left), Key::Walk(Dir::Right)]);
        if !walk.is_empty() {
            out.push(("WASD", "go", walk));
        }
        if self.does(Key::Run) != Outcome::Nothing {
            out.push(("Shift", "run", vec![Key::Run]));
        }
        let arrows = live(&[Key::Cursor(Dir::Up), Key::Cursor(Dir::Down), Key::Cursor(Dir::Left), Key::Cursor(Dir::Right)]);
        if let Some(first) = arrows.first() {
            let word = match self.does(*first) {
                Outcome::Cursor(Holder::Composer, _) => "group",
                Outcome::Cursor(Holder::Chat, _) => "thread",
                Outcome::Cursor(..) => "row",
                _ => "side",
            };
            out.push(("Arrows", word, arrows));
        }
        for (label, key, word) in [("E", Key::Act, "act"), ("T", Key::Talk, "talk")] {
            if self.does(key) != Outcome::Nothing {
                out.push((label, word, vec![key]));
            }
        }
        let word = match self.does(Key::Confirm) {
            Outcome::Nothing => None,
            Outcome::Say => Some("say"),
            _ => Some("ok"),
        };
        if let Some(word) = word {
            out.push(("Enter", word, vec![Key::Confirm]));
        }
        let word = match self.does(Key::Back) {
            Outcome::Nothing => None,
            Outcome::Close(_) => Some("close"),
            _ => Some("back"),
        };
        if let Some(word) = word {
            out.push(("Esc", word, vec![Key::Back]));
        }
        if self.does(Key::Switch) != Outcome::Nothing {
            out.push(("Tab", "side", vec![Key::Switch]));
        }
        let tabs = live(&[
            Key::Tab(BookTab::SelfTab),
            Key::Tab(BookTab::Things),
            Key::Tab(BookTab::People),
            Key::Tab(BookTab::Requests),
            Key::Tab(BookTab::Journal),
        ]);
        if !tabs.is_empty() {
            out.push(("CIPRJ", "book", tabs));
        }
        if self.does(Key::Hints) != Outcome::Nothing {
            out.push(("H", "hints", vec![Key::Hints]));
        }
        if matches!(self.holder, Holder::Book | Holder::Chat) {
            out = self.fold_for_side(out);
        }
        out
    }

    /// When the book or the chat has the keys the strip leads with that holder's own keys
    /// (Arrows, Enter, Esc, Tab), and the keys that still belong to the world are folded into
    /// one entry, "WASD E T" / "world" (E or T left out when `press` does nothing for it).
    /// Running is shown with walking when the world has the keys: with the side holding the
    /// keys the separate Shift entry is dropped (its key is still counted as covered by the
    /// folded entry). The tab letters and H stay as they are.
    fn fold_for_side(&self, entries: Vec<(&'static str, &'static str, Vec<Key>)>) -> Vec<(&'static str, &'static str, Vec<Key>)> {
        let mut own = Vec::new();
        let mut world: Vec<Key> = Vec::new();
        let mut label = String::new();
        let mut tail = Vec::new();
        for (l, w, k) in entries {
            match l {
                "WASD" | "E" | "T" => {
                    if !label.is_empty() {
                        label.push(' ');
                    }
                    label.push_str(l);
                    world.extend(k);
                }
                "Shift" => world.extend(k),
                "CIPRJ" | "H" => tail.push((l, w, k)),
                _ => own.push((l, w, k)),
            }
        }
        if !label.is_empty() {
            // The label lives as long as the program: the few possible labels are fixed.
            let label: &'static str = match label.as_str() {
                "WASD" => "WASD",
                "WASD E" => "WASD E",
                "WASD T" => "WASD T",
                _ => "WASD E T",
            };
            own.push((label, "world", world));
        }
        own.extend(tail);
        own
    }

    /// The key strip: pairs of a label and what it does now, in a fixed order. A key
    /// whose `press` does nothing is not in it.
    pub fn strip(&self) -> Vec<(&'static str, &'static str)> {
        self.strip_keys().into_iter().map(|(l, w, _)| (l, w)).collect()
    }

    /// What the key strip should say, from what `press` would really do.
    pub fn context(&self) -> Context {
        let h = self.holder;
        let acts = matches!(h, Holder::World | Holder::Book | Holder::Chat);
        Context {
            target: self.target && acts,
            can_talk: (self.near || self.talk) && acts,
            composing: h == Holder::Composer,
            window_open: self.in_window(),
            hints_on: self.hints,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> Focus {
        Focus::new()
    }

    #[test]
    fn rule1_walking_works_unless_a_window_holds() {
        let mut f = w();
        f.set_near(true);
        for h in [Holder::World, Holder::Book, Holder::Chat] {
            f.holder = h;
            assert_eq!(f.press(Key::Walk(Dir::Left)), Outcome::Walk(Dir::Left));
        }
        f.press(Key::Talk);
        assert!(f.talk_open() && f.holder() == Holder::Composer);
        assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Walk(Dir::Up));
        f.open_window(3);
        assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Nothing);
    }

    #[test]
    fn rule2_arrows_never_walk() {
        let mut f = w();
        assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Focus(Holder::Book));
        assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Holder::Book, Dir::Down));
        // With a talk open, the side that answers is the composer.
        let mut g = w();
        g.set_near(true);
        g.press(Key::Talk);
        g.holder = Holder::World;
        assert_eq!(g.press(Key::Cursor(Dir::Up)), Outcome::Focus(Holder::Composer));
        for k in Key::ALL {
            if let Key::Cursor(_) = k {
                let mut f = w();
                assert!(!matches!(f.press(k), Outcome::Walk(_)));
            }
        }
    }

    #[test]
    fn rule3_talk_and_esc() {
        let mut f = w();
        assert_eq!(f.press(Key::Talk), Outcome::Nothing, "nobody near");
        f.set_near(true);
        f.press(Key::Cursor(Dir::Up)); // book
        assert_eq!(f.press(Key::Talk), Outcome::OpenTalk);
        assert_eq!(f.holder(), Holder::Composer);
        assert!(f.talk_open());
        assert_eq!(f.press(Key::Back), Outcome::EndTalk);
        assert_eq!(f.holder(), Holder::Book);
        assert!(!f.talk_open());
        assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::World));
        // From the world, and back to the world.
        assert_eq!(f.press(Key::Talk), Outcome::OpenTalk);
        assert_eq!(f.press(Key::Back), Outcome::EndTalk);
        assert_eq!(f.holder(), Holder::World);
    }

    #[test]
    fn rule4_windows_take_and_return_the_keys() {
        let mut f = w();
        f.press(Key::Cursor(Dir::Up));
        f.open_window(7);
        assert_eq!(f.holder(), Holder::Window(7));
        f.open_window(9);
        assert_eq!(f.holder(), Holder::Window(9));
        assert_eq!(f.press(Key::Back), Outcome::Close(9));
        assert_eq!(f.holder(), Holder::Window(7));
        assert_eq!(f.press(Key::Back), Outcome::Close(7));
        assert_eq!(f.holder(), Holder::Book);
    }

    #[test]
    fn rule5_esc_in_the_world_does_nothing() {
        let mut f = w();
        assert_eq!(f.press(Key::Back), Outcome::Nothing);
        assert_eq!(f.holder(), Holder::World);
        assert!(f.stack().is_empty());
    }

    #[test]
    fn rule6_tab_letters() {
        let mut f = w();
        assert_eq!(f.press(Key::Tab(BookTab::Journal)), Outcome::OpenTab(BookTab::Journal));
        assert_eq!((f.holder(), f.tab()), (Holder::Book, BookTab::Journal));
        f.press(Key::Switch);
        assert_eq!(f.holder(), Holder::Chat);
        assert_eq!(f.press(Key::Tab(BookTab::People)), Outcome::OpenTab(BookTab::People));
        assert_eq!(f.holder(), Holder::Book);
        f.open_window(1);
        assert_eq!(f.press(Key::Tab(BookTab::Things)), Outcome::Nothing);
        assert_eq!(f.tab(), BookTab::People);
        // The composer keeps letters: a line is being chosen there.
        let mut g = w();
        g.set_near(true);
        g.press(Key::Talk);
        assert_eq!(g.press(Key::Tab(BookTab::Things)), Outcome::Nothing);
        assert_eq!(g.holder(), Holder::Composer);
    }

    #[test]
    fn rule7_tab_moves_between_book_and_chat() {
        let mut f = w();
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Book));
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Chat));
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Book));
        f.set_near(true);
        f.press(Key::Talk);
        f.press(Key::Switch); // composer -> book
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Chat));
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Composer));
        f.open_window(2);
        assert_eq!(f.press(Key::Switch), Outcome::Nothing);
    }

    #[test]
    fn rule8_click_gives_the_keys() {
        let mut f = w();
        assert_eq!(f.click(Holder::Chat), Outcome::Focus(Holder::Chat));
        assert_eq!(f.click(Holder::Chat), Outcome::Nothing);
        assert_eq!(f.click(Holder::Book), Outcome::Focus(Holder::Book));
        assert_eq!(f.click(Holder::World), Outcome::Focus(Holder::World));
        assert!(f.stack().is_empty());
        assert_eq!(f.click(Holder::Composer), Outcome::Nothing, "no talk");
        f.set_near(true);
        f.press(Key::Talk);
        f.click(Holder::World);
        assert_eq!(f.click(Holder::Composer), Outcome::Focus(Holder::Composer));
        f.open_window(5);
        assert_eq!(f.click(Holder::World), Outcome::Nothing);
        assert_eq!(f.holder(), Holder::Window(5));
    }

    #[test]
    fn every_key_goes_to_a_word_and_back() {
        for k in Key::ALL {
            assert_eq!(from_word(word(k)), Some(k), "{:?}", k);
        }
        let mut words: Vec<&str> = Key::ALL.iter().map(|k| word(*k)).collect();
        words.sort();
        words.dedup();
        assert_eq!(words.len(), 20);
        for bad in ["", "w", "Space", "Escape", "Z", "X", " E"] {
            assert_eq!(from_word(bad), None, "{:?}", bad);
        }
    }

    #[test]
    fn a_long_scripted_play() {
        use Holder::*;
        use Outcome as O;
        let mut f = w();
        f.set_target(true);
        f.set_near(true);
        let script: [(&str, Outcome, Holder); 14] = [
            ("W", O::Walk(Dir::Up), World),
            ("D", O::Walk(Dir::Right), World),
            ("E", O::Act, World),
            ("T", O::OpenTalk, Composer),
            ("Down", O::Cursor(Composer, Dir::Down), Composer),
            ("Enter", O::Say, Composer),
            ("A", O::Walk(Dir::Left), Composer),
            ("Esc", O::EndTalk, World),
            ("Esc", O::Nothing, World),
            ("J", O::OpenTab(BookTab::Journal), Book),
            ("Tab", O::Focus(Chat), Chat),
            ("Tab", O::Focus(Book), Book),
            ("Esc", O::Focus(World), World),
            ("H", O::Hints(false), World),
        ];
        for (i, (w, out, holder)) in script.iter().enumerate() {
            let k = from_word(w).unwrap();
            assert_eq!(f.press(k), *out, "step {} {}", i, w);
            assert_eq!(f.holder(), *holder, "step {} {}", i, w);
        }
        // Then the board window: open by E, read, close.
        assert_eq!(f.press(Key::Act), Outcome::Act);
        f.open_window(3);
        assert_eq!(f.holder(), Window(3));
        assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Window(3), Dir::Down));
        assert_eq!(f.press(Key::Confirm), Outcome::Confirm(Window(3)));
        assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Nothing);
        assert_eq!(f.press(Key::Back), Outcome::Close(3));
        assert_eq!(f.holder(), World);
        assert_eq!(f.press(Key::Tab(BookTab::People)), Outcome::OpenTab(BookTab::People));
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Chat));
        assert_eq!(f.press(Key::Back), Outcome::Focus(World));
        assert!(f.stack().is_empty());
        assert!(!f.hints_on());
    }

    #[test]
    fn nothing_panics_and_the_stack_stays_small() {
        let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
        for h in holders {
            for k in Key::ALL {
                for (near, target, talk) in [(false, false, false), (true, true, true)] {
                    let mut f = w();
                    f.holder = h;
                    f.near = near;
                    f.target = target;
                    f.talk = talk;
                    f.press(k);
                    let _ = f.context();
                    assert!(f.stack().len() <= STACK_MAX);
                }
            }
        }
        // A long pseudo-random play with windows opening now and then.
        let mut f = w();
        f.set_near(true);
        f.set_target(true);
        let mut s: u32 = 12345;
        for i in 0..50_000u32 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = (s >> 16) as usize;
            match r % 11 {
                0 => f.open_window((r % 5) as u32),
                1 => {
                    f.click([Holder::World, Holder::Book, Holder::Chat, Holder::Composer][r % 4]);
                }
                _ => {
                    f.press(Key::ALL[r % Key::ALL.len()]);
                }
            }
            assert!(f.stack().len() <= STACK_MAX, "step {}", i);
            let _ = f.context();
        }
    }

    #[test]
    fn strip_matches_press_everywhere() {
        let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
        for h in holders {
            for bits in 0..8u32 {
                let mut f = w();
                f.holder = h;
                f.target = bits & 1 != 0;
                f.near = bits & 2 != 0;
                f.talk = bits & 4 != 0;
                let entries = f.strip_keys();
                let mut covered: Vec<Key> = Vec::new();
                for (label, _, keys) in &entries {
                    assert!(!keys.is_empty(), "{} empty", label);
                    for k in keys {
                        assert_ne!(f.clone().press(*k), Outcome::Nothing, "{:?} {:?} {}", h, bits, label);
                        covered.push(*k);
                    }
                }
                for k in Key::ALL {
                    if f.clone().press(k) != Outcome::Nothing {
                        assert!(covered.contains(&k), "{:?} {} not in strip of {:?}", k, bits, h);
                    }
                }
                let labels: Vec<&str> = f.strip().iter().map(|e| e.0).collect();
                if matches!(h, Holder::Window(_)) {
                    assert!(!labels.contains(&"WASD"));
                }
                if h == Holder::World && bits == 0 {
                    assert!(!labels.contains(&"E") && !labels.contains(&"T"));
                }
            }
        }
    }

    #[test]
    fn esc_in_the_composer_goes_back_one_step() {
        // By T: Esc ends the talk.
        let mut f = w();
        f.set_near(true);
        f.press(Key::Talk);
        assert_eq!(f.press(Key::Back), Outcome::EndTalk);
        // By arrow from the world with the talk open: Esc returns, the talk stays.
        let mut f = w();
        f.set_near(true);
        f.press(Key::Talk);
        f.click(Holder::World);
        assert_eq!(f.press(Key::Cursor(Dir::Up)), Outcome::Focus(Holder::Composer));
        assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::World));
        assert!(f.talk_open());
        // By Tab from the chat, and by click from the book.
        f.press(Key::Switch);
        f.press(Key::Switch);
        assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Composer));
        assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::Chat));
        assert!(f.talk_open());
        f.click(Holder::Composer);
        assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::Chat));
        assert!(f.talk_open());
        // By T again: the talk ends.
        f.press(Key::Talk);
        assert_eq!(f.press(Key::Back), Outcome::EndTalk);
        assert!(!f.talk_open());
    }

    #[test]
    fn a_holder_names_its_widget_and_the_chat_arrows_say_what_they_do() {
        let mut f = w();
        assert_eq!(f.widget(), None);
        f.press(Key::Switch);
        assert_eq!(f.widget(), Some("book"));
        f.press(Key::Switch);
        assert_eq!(f.widget(), Some("lines"));
        assert_eq!(f.press(Key::Cursor(Dir::Left)), Outcome::Cursor(Holder::Chat, Dir::Left));
        assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Holder::Chat, Dir::Down));
        assert!(f.strip().contains(&("Arrows", "thread")));
        f.open_window(1);
        assert_eq!(f.widget(), None);
        let mut g = w();
        g.set_near(true);
        g.press(Key::Talk);
        assert_eq!(g.widget(), Some("composer"));
    }

    #[test]
    fn hints_on_off_agree_through_apply_hints() {
        let mut f = w();
        let mut h = crate::hints::Hints::new();
        for i in 0..7 {
            if i == 3 {
                f.set_near(true);
                f.press(Key::Talk); // in the composer H does nothing
            }
            let o = f.press(Key::Hints);
            apply_hints(&o, &mut h);
            assert_eq!(h.is_on(), f.hints_on(), "after press {}", i);
            if i == 3 {
                f.press(Key::Back);
            }
        }
    }

    #[test]
    fn the_old_hint_strip_differs_from_the_true_one() {
        use crate::hints;
        let ctx = |f: &Focus| hints::keys(&f.context());
        fn labels(v: Vec<(&'static str, &'static str)>) -> Vec<&'static str> {
            v.into_iter().map(|e| e.0).collect()
        }
        // In a window: the old one lists WASD and Tab; the true one does not.
        let mut f = w();
        f.open_window(1);
        assert!(labels(ctx(&f)).contains(&"WASD") && labels(ctx(&f)).contains(&"Tab"));
        let t = labels(f.strip());
        assert!(!t.contains(&"WASD") && !t.contains(&"Tab"));
        // In the book: the old one omits arrows, Enter, Esc and the letters; the true one has them.
        let mut f = w();
        f.press(Key::Switch);
        let old = labels(ctx(&f));
        let t = labels(f.strip());
        for l in ["Arrows", "Enter", "Esc", "CIPRJ"] {
            assert!(!old.contains(&l) && t.contains(&l), "{}", l);
        }
    }

    #[test]
    fn the_strip_fits_one_line_for_every_holder_and_situation() {
        let font = crate::Font::proportional();
        let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
        for h in holders {
            for bits in 0..8u32 {
                let mut f = w();
                f.holder = h;
                f.target = bits & 1 != 0;
                f.near = bits & 2 != 0;
                f.talk = bits & 4 != 0;
                let entries = f.strip();
                // A key is its text plus 8 px of cap; the word follows; entries are 10 px apart.
                let total: i32 = entries.iter().map(|(k, wd)| font.measure(k, 1) + 8 + font.measure(wd, 1)).sum::<i32>()
                    + 10 * (entries.len() as i32 - 1).max(0);
                assert!(total <= 560, "{:?} {} -> {} px", h, bits, total);
            }
        }
    }

    #[test]
    fn the_strip_tells_the_truth() {
        let mut f = w();
        f.set_near(true);
        f.set_target(true);
        let c = f.context();
        assert!(c.target && c.can_talk && !c.composing && !c.window_open && c.hints_on);
        f.press(Key::Talk);
        let c = f.context();
        assert!(c.composing && !c.can_talk && !c.target);
        f.press(Key::Back);
        f.open_window(1);
        let c = f.context();
        assert!(c.window_open && !c.target && !c.can_talk);
    }
}
