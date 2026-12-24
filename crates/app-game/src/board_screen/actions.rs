//! What the board's buttons and keys do: follow, find the author, read, note, take up, give back.
//! Each answer is a toast drawn beside the board window (`board_toast`), and each button's reason to
//! be disabled is a line (`Can`), so that nothing the player presses is silent.

use super::*;

/// Whether each action of the open paper can be done now, or the words that say why not.
pub(crate) struct Can {
    pub accept: Result<(), String>,
    pub decline: Result<(), String>,
    pub track: Result<(), String>,
    pub find: Result<(), String>,
}

/// The words for a place the player has not been told of.
pub(crate) const NOT_KNOWN: &str = "Not known yet; ask around.";

impl Game {
    /// A toast caused by the board: it is drawn beside the board window, not at the foot of the world.
    pub(crate) fn board_toast(&mut self, text: String) {
        self.say_toast(text);
        self.board_view.toast_until = self.toast.as_ref().map(|t| t.1);
    }

    /// The piece of work a note stands for.
    fn opportunity_of(&self, note: usize) -> Option<Opportunity> {
        let id = town::opportunity::id_of(self.board.notes.get(note)?)?;
        self.opportunities().into_iter().find(|o| o.id == id)
    }

    /// The place where the author of a piece of work is to be found, when the player knows it: the one on
    /// the paper (a shift), or where a person works once a trade was seen at it.
    pub(crate) fn author_place(&self, op: &Opportunity) -> Option<kernel::PlaceId> {
        let works = self.known.get(op.issuer).is_some_and(|a| a.trade.is_some());
        op.place.or_else(|| works.then(|| self.sim.world().person(op.issuer).work))
    }

    /// A place as the player may name it: a home is only "A house".
    pub(crate) fn place_words(&self, id: kernel::PlaceId) -> String {
        let p = self.sim.world().place(id);
        if p.kind == world::PlaceKind::Home { "A house".to_string() } else { p.name.clone() }
    }

    /// What can be done with the paper at `note`, and why not when it cannot.
    pub(crate) fn board_can(&self, note: usize) -> Can {
        let op = self.opportunity_of(note);
        let n = &self.board.notes[note];
        let accept = self.accept_check(note, op.as_ref());
        let mine = matches!(op.as_ref().map(|o| o.status), Some(OpportunityStatus::Taken(w)) if w == self.player);
        let giveable = crate::tasks::task_of(n).is_some() || matches!(n.source, Source::Request(_));
        let decline = match (giveable, mine) {
            (true, true) => Ok(()),
            (true, false) => Err("You have not taken this up, so there is nothing to give back.".to_string()),
            _ => Err("There is nothing to give back here.".to_string()),
        };
        let track = if op.is_some() { Ok(()) } else { Err("There is nothing to follow on this paper.".to_string()) };
        // Find author always does something: it opens the map on a known place, else it sets the player asking around.
        let find = if op.is_some() { Ok(()) } else { Err("There is no author to look for on this paper.".to_string()) };
        Can { accept, decline, track, find }
    }

    /// Why the paper at `note` cannot be taken up now, or Ok.
    fn accept_check(&self, note: usize, op: Option<&Opportunity>) -> Result<(), String> {
        let n = &self.board.notes[note];
        if !matches!(n.section, Section::Work | Section::Requests) {
            return Err("There is nothing to take up on this paper.".to_string());
        }
        if !n.read {
            return Err("Read it first; then you can take it up.".to_string());
        }
        match op.map(|o| town::opportunity::can_accept(o, self.player)) {
            Some(Err(why)) => Err(why.to_string()),
            _ => Ok(()),
        }
    }

    /// Track: follows the piece of work under the cursor (a line in the status), or stops following it.
    pub(crate) fn board_track(&mut self) {
        let Some(op) = self.board_opportunity() else { return self.board_toast("There is nothing to follow on this paper.".to_string()) };
        if self.tracked == Some(op.id) {
            self.tracked = None;
            self.board_toast("You stop following it.".to_string());
        } else {
            self.tracked = Some(op.id);
            let place = if self.author_place(&op).is_some() { "The map marks the place." } else { "Where to find them is not known yet." };
            self.board_toast(format!("You follow it; the status shows it. {place}"));
        }
    }

    /// Find author: opens the map page on the issuer's place when the player knows it (the shift's place is
    /// on the paper; a trade seen at work tells where a person works), else says so.
    pub(crate) fn board_find_author(&mut self) {
        let Some(op) = self.board_opportunity() else { return self.board_toast("There is no author to look for on this paper.".to_string()) };
        let Some(place) = self.author_place(&op) else {
            // Not known: the useful thing is to ask around, and the Journal keeps the errand.
            let line = if self.known.named(op.issuer) {
                format!("Ask the residents where {} is.", self.mind_names().seen(op.issuer))
            } else {
                "Ask the residents who posted the paper and where to find them.".to_string()
            };
            if !self.diary.contains(&line) {
                self.diary.push(line.clone());
            }
            return self.board_toast(format!("{NOT_KNOWN} {line} It is in your journal."));
        };
        if !self.learned.contains(&place) {
            self.learned.push(place);
        }
        self.board_close();
        self.open_section(6);
    }

    /// The paper open in full, if there is one under the cursor.
    pub(crate) fn open_paper(&self) -> Option<usize> {
        let id = self.board_view.paper?;
        self.board_cursor().filter(|&i| self.board.notes[i].id == id)
    }

    /// A key while the board is open: Left and Right switch sections, Up and Down move among the
    /// papers, E or Enter reads the one under the cursor (and again puts it back on the cork), J
    /// notes it, T accepts it, Backspace puts an open paper back, Esc puts the board away.
    pub fn board_key(&mut self, key: Key) {
        let Some(cursor) = self.reading else { return };
        let n = self.board.shown(crate::notices::section(self)).len().max(1);
        let tabs = Section::ALL.len();
        let open = self.open_paper().is_some();
        match key {
            Key::Left => self.open_tab(self.board_tab + tabs - 1),
            Key::Right => self.open_tab(self.board_tab + 1),
            Key::Up | Key::Down => {
                let next = if key == Key::Up { (cursor + n - 1) % n } else { (cursor + 1) % n };
                self.reading = Some(next);
                // A paper open stays open on the next one, which is read as it opens.
                if open {
                    self.board_read();
                }
            }
            Key::Confirm if open => self.board_view.paper = None,
            Key::Confirm => self.board_read(),
            Key::Page(4) => self.board_note(),
            Key::Talk => self.board_accept(),
            Key::Delete => self.board_decline(),
            Key::Cancel | Key::Menu => self.board_close(),
            Key::Backspace if open => self.board_view.paper = None,
            _ => {}
        }
    }

    /// Puts the board away; what is posted by now is no longer new to the player.
    pub(crate) fn board_close(&mut self) {
        self.reading = None;
        self.board_view.paper = None;
        self.board_view.seen = Some(self.sim.now().day() as u32);
    }

    /// Read: opens the paper under the cursor in full, and its words go into the player's mind.
    pub(crate) fn board_read(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        self.board_view.paper = Some(self.board.notes[i].id);
        self.read_note(i);
    }

    /// Note: writes the paper under the cursor in the journal, once. It does not read it and does
    /// not take anything up.
    pub(crate) fn board_note(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let n = &self.board.notes[i];
        if self.board_view.noted.contains(&n.id) {
            return self.board_toast("It is in your journal already.".to_string());
        }
        let line = format!("From the board, day {}, {}: {}", crate::side::status::day_number(self, n.day.into()), n.category().to_lowercase(), n.text);
        self.board_view.noted.push(n.id);
        self.diary.push(line);
        self.board_toast("Written in your journal.".to_string());
    }

    /// Accept: takes up the job or request under the cursor. Only on the Jobs and Requests tabs, and
    /// only after the paper is read.
    pub(crate) fn board_accept(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let n = self.board.notes[i].clone();
        let op = self.board_opportunity();
        if let Err(why) = self.accept_check(i, op.as_ref()) {
            return self.board_toast(why);
        }
        let text = match n.source {
            _ if crate::tasks::task_of(&n).is_some() => self.accept_task(crate::tasks::task_of(&n).unwrap_or(0)),
            Source::Request(id) => self.accept_request(id, n.author),
            Source::Hands(place, _) => self.accept_work(place),
            _ => "There is nothing to take up on this paper.".to_string(),
        };
        self.board_toast(text);
    }

    /// Give back: the player returns a leader's task, or a request they agreed to do; it is open again.
    pub(crate) fn board_decline(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let n = self.board.notes[i].clone();
        let text = match (crate::tasks::task_of(&n), n.source) {
            (Some(id), _) => self.decline_task(id),
            (None, Source::Request(id)) => self.give_back_request(id),
            _ => "There is nothing to give back here.".to_string(),
        };
        self.board_toast(text);
    }

    /// The player gives back a request they agreed to do: the agreed terms lapse (`Life::withdraw`).
    fn give_back_request(&mut self, id: u32) -> String {
        if !self.life.withdraw(id, self.player) {
            return "You have not taken this up, so there is nothing to give back.".to_string();
        }
        "You give the request back. You may take it up again tomorrow.".to_string()
    }

    /// The player offers to do a request for its posted reward; the author answers.
    fn accept_request(&mut self, id: u32, author: Option<PersonId>) -> String {
        let today = self.sim.now().day() as u32;
        let Some(r) = self.life.request(id).filter(|r| r.open() && !r.beast_gone(&self.sim)) else {
            return "Nobody asks for this any more.".to_string();
        };
        let Some(with) = author.filter(|a| r.backs(*a)).or(r.backers.first().map(|b| b.0)) else {
            return "Nobody stands behind this request.".to_string();
        };
        if !r.may_offer(self.player, today) {
            return if r.terms_of(self.player).is_some_and(|t| t.answer == Answer::Agree) {
                "You have taken this up already.".to_string()
            } else {
                "You cannot take this up today.".to_string()
            };
        }
        let reward = r.reward();
        let cause = Cause::event(self.journal.cause());
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let (answer, paid) = self.life.take_up(self.player, with, id, reward, cause, &mut cx);
        let reports = self.life.take();
        self.write_town(&reports);
        let who = self.mind_names().seen(with);
        match answer {
            Answer::Agree => format!("You take it up for {who}: {paid} coins when it is done and known."),
            Answer::Counter => format!("{who} offers {paid} coins; speak to them to settle it."),
            _ => format!("{who} would not have you do it."),
        }
    }

    /// The player takes a shift the board speaks of, as at the register.
    fn accept_work(&mut self, place: kernel::PlaceId) -> String {
        match self.shift_offer().filter(|j| j.work == place) {
            Some(job) if self.start_trial(job, self.player) => {
                self.catch_up_town(kernel::GameTime::HOUR as u32);
                format!("You take the shift: {} coins when the hour is done.", job.wage)
            }
            _ => "Nobody needs a hand there that you can give now.".to_string(),
        }
    }

    /// What a paper says of the player's doings with it, for its open sheet.
    pub(super) fn standing(&self, p: &Paper) -> Vec<String> {
        let mut out = Vec::new();
        if p.read {
            out.push("Read.".to_string());
        }
        if p.noted {
            out.push("In your journal.".to_string());
        }
        let n = &self.board.notes[p.note];
        if let Source::Request(id) = n.source {
            if let Some(t) = self.life.request(id).and_then(|r| r.terms_of(self.player)) {
                out.push(match t.answer {
                    Answer::Agree => format!("You agreed to do it for {} coins.", t.reward),
                    Answer::Counter => format!("They offered {} coins; you have not answered.", t.reward),
                    Answer::Decline => "They would not have you do it.".to_string(),
                    Answer::Paid => "Done, and you were paid.".to_string(),
                    _ => "That is over.".to_string(),
                });
            }
        }
        out
    }

    /// Where the author of the paper is to be found, in words, for its open sheet: the place when the
    /// player knows it, else that it is not known yet. None for a paper that is no piece of work.
    pub(super) fn where_words(&self, p: &Paper) -> Option<String> {
        let op = self.opportunity_of(p.note)?;
        Some(match self.author_place(&op) {
            Some(place) => self.place_words(place),
            None => NOT_KNOWN.to_string(),
        })
    }
}
