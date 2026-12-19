//! The one input line of the screen, as pure state. Positions are counted in chars.

pub struct Composer {
    chars: Vec<char>,
    cursor: usize,
    history: Vec<String>,
    /// The index in `history` shown now while browsing; None while typing.
    browsing: Option<usize>,
    /// What was typed before browsing began.
    draft: String,
}

impl Composer {
    pub fn new() -> Self {
        Composer {
            chars: Vec::new(),
            cursor: 0,
            history: Vec::new(),
            browsing: None,
            draft: String::new(),
        }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    /// The cursor in chars.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Replaces the text; the cursor goes to the end. Ends browsing the history.
    pub fn set(&mut self, s: &str) {
        self.browsing = None;
        self.replace_text(s);
    }

    pub fn insert(&mut self, c: char) {
        self.browsing = None;
        self.chars.insert(self.cursor, c);
        self.cursor += 1;
    }

    /// Inserts pasted text; newlines and tabs become spaces.
    pub fn insert_str(&mut self, s: &str) {
        self.browsing = None;
        let flat = s.replace("\r\n", "\n");
        for c in flat.chars() {
            let c = if c == '\n' || c == '\r' || c == '\t' { ' ' } else { c };
            self.chars.insert(self.cursor, c);
            self.cursor += 1;
        }
    }

    pub fn backspace(&mut self) {
        self.browsing = None;
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        self.browsing = None;
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        if self.cursor < self.chars.len() {
            self.cursor += 1;
        }
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.chars.len();
    }

    /// Shows the previous line of the history.
    pub fn older(&mut self) {
        let next = match self.browsing {
            None => {
                if self.history.is_empty() {
                    return;
                }
                self.draft = self.text();
                self.history.len() - 1
            }
            Some(0) => return,
            Some(index) => index - 1,
        };
        self.browsing = Some(next);
        let line = self.history[next].clone();
        self.replace_text(&line);
    }

    /// Shows the next line of the history; past the newest, gives back what was being typed.
    pub fn newer(&mut self) {
        match self.browsing {
            None => {}
            Some(index) if index + 1 < self.history.len() => {
                self.browsing = Some(index + 1);
                let line = self.history[index + 1].clone();
                self.replace_text(&line);
            }
            Some(_) => {
                self.browsing = None;
                let draft = std::mem::take(&mut self.draft);
                self.replace_text(&draft);
            }
        }
    }

    /// Empties the box and returns its text. A non-empty line is remembered,
    /// unless it repeats the last one.
    pub fn take(&mut self) -> String {
        let line = self.text();
        self.chars.clear();
        self.cursor = 0;
        self.browsing = None;
        self.draft.clear();
        if !line.is_empty() && self.history.last() != Some(&line) {
            self.history.push(line.clone());
        }
        line
    }

    fn replace_text(&mut self, s: &str) {
        self.chars = s.chars().collect();
        self.cursor = self.chars.len();
    }
}

impl Default for Composer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(s: &str) -> Composer {
        let mut composer = Composer::new();
        for c in s.chars() {
            composer.insert(c);
        }
        composer
    }

    #[test]
    fn inserts_polish_letters_by_chars() {
        let mut composer = typed("ąęśż");
        assert_eq!(composer.text(), "ąęśż");
        assert_eq!(composer.cursor(), 4);
        composer.left();
        composer.insert('ł');
        assert_eq!(composer.text(), "ąęśłż");
        assert_eq!(composer.cursor(), 4);
    }

    #[test]
    fn set_puts_the_cursor_at_the_end() {
        let mut composer = typed("abc");
        composer.home();
        composer.set("zażółć");
        assert_eq!(composer.text(), "zażółć");
        assert_eq!(composer.cursor(), 6);
    }

    #[test]
    fn insert_str_turns_line_breaks_and_tabs_into_spaces() {
        let mut composer = Composer::new();
        composer.insert_str("a\r\nb\nc\rd\te");
        assert_eq!(composer.text(), "a b c d e");
        assert_eq!(composer.cursor(), 9);
    }

    #[test]
    fn insert_str_goes_at_the_cursor() {
        let mut composer = typed("ąe");
        composer.left();
        composer.insert_str("ęś");
        assert_eq!(composer.text(), "ąęśe");
        assert_eq!(composer.cursor(), 3);
    }

    #[test]
    fn backspace_and_delete_work_around_the_cursor() {
        let mut composer = typed("ąęśż");
        composer.left();
        composer.backspace();
        assert_eq!(composer.text(), "ąęż");
        assert_eq!(composer.cursor(), 2);
        composer.delete();
        assert_eq!(composer.text(), "ąę");
        assert_eq!(composer.cursor(), 2);
        composer.backspace();
        composer.backspace();
        composer.backspace();
        assert_eq!(composer.text(), "");
        assert_eq!(composer.cursor(), 0);
        composer.delete();
        assert_eq!(composer.text(), "");
    }

    #[test]
    fn cursor_moves_and_stops_at_the_ends() {
        let mut composer = typed("ab");
        composer.left();
        composer.left();
        composer.left();
        assert_eq!(composer.cursor(), 0);
        composer.right();
        assert_eq!(composer.cursor(), 1);
        composer.end();
        composer.right();
        assert_eq!(composer.cursor(), 2);
        composer.home();
        assert_eq!(composer.cursor(), 0);
    }

    #[test]
    fn take_empties_the_box_and_remembers_the_line() {
        let mut composer = typed("ząb");
        assert_eq!(composer.take(), "ząb");
        assert_eq!(composer.text(), "");
        assert_eq!(composer.cursor(), 0);
        composer.older();
        assert_eq!(composer.text(), "ząb");
    }

    #[test]
    fn take_forgets_empty_lines_and_repeats() {
        let mut composer = typed("one");
        composer.take();
        composer.take();
        composer.insert_str("one");
        composer.take();
        composer.older();
        assert_eq!(composer.text(), "one");
        composer.older();
        assert_eq!(composer.text(), "one");
        composer.newer();
        composer.insert_str("two");
        composer.take();
        composer.older();
        assert_eq!(composer.text(), "two");
        composer.older();
        assert_eq!(composer.text(), "one");
    }

    #[test]
    fn history_walks_back_and_forth_and_gives_back_the_draft() {
        let mut composer = typed("first");
        composer.take();
        composer.insert_str("second");
        composer.take();
        composer.insert_str("draft");

        composer.older();
        assert_eq!(composer.text(), "second");
        composer.older();
        assert_eq!(composer.text(), "first");
        composer.older();
        assert_eq!(composer.text(), "first");
        composer.newer();
        assert_eq!(composer.text(), "second");
        composer.newer();
        assert_eq!(composer.text(), "draft");
        composer.newer();
        assert_eq!(composer.text(), "draft");
    }

    #[test]
    fn editing_a_recalled_line_makes_it_the_draft() {
        let mut composer = typed("first");
        composer.take();
        composer.older();
        composer.insert('!');
        assert_eq!(composer.text(), "first!");
        composer.older();
        assert_eq!(composer.text(), "first");
        composer.newer();
        assert_eq!(composer.text(), "first!");
    }

    #[test]
    fn newer_and_older_do_nothing_without_history() {
        let mut composer = typed("x");
        composer.newer();
        composer.older();
        assert_eq!(composer.text(), "x");
    }
}
