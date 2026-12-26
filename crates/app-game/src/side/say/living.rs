//! What the game does with the free line: typing, history, sending, and the replies that come back.

use super::*;
use crate::game::Target;

/// What the player says on choosing Talk.
const GREETING: &str = "Hello.";

impl Game {
    /// Turns the living world on: real things in the town, and the free line in the chat.
    pub(crate) fn enable_living(&mut self) {
        if self.say.on {
            return;
        }
        self.life.set_living(&self.sim);
        self.say.on = true;
        self.sync_stand();
    }

    /// True while the free line has the keys.
    pub(crate) fn typing(&self) -> bool {
        typing(self)
    }

    /// A character typed by the player. It goes into the line when the line has the keys.
    pub(crate) fn typed(&mut self, c: char) {
        if !typing(self) {
            return;
        }
        match c {
            '\u{8}' => {
                self.say.hint = None;
                self.say.editor.backspace()
            }
            '\u{7f}' => {
                self.say.hint = None;
                self.say.editor.delete()
            }
            '\r' | '\n' => self.send_line(),
            c => {
                self.say.browse = None;
                self.say.hint = None;
                self.say.editor.insert(c);
                // A resident waiting on the player keeps waiting while the player types.
                self.life.talk_typing(self.player, self.sim.now());
            }
        }
    }

    /// Up (`older`) or Down while the box has the keys: the line sent before the one shown, or
    /// the one after it. Past the newest, Down walks the offered lines and Up walks back out of them.
    pub(super) fn recall(&mut self, older: bool) {
        let n = self.say.history.len();
        let at = match (self.say.browse, older) {
            (None, true) if self.say.hint.is_some() => return self.step_hint(false),
            (None, true) => n.checked_sub(1),
            (None, false) => return self.step_hint(true),
            (Some(i), true) => Some(i.saturating_sub(1)),
            (Some(i), false) => (i + 1 < n).then_some(i + 1),
        };
        self.say.browse = at;
        match at {
            Some(i) => {
                let text = self.say.history[i].clone();
                self.say.editor.set(&text);
            }
            None => {
                self.say.editor.take();
            }
        }
    }

    /// Makes the offered lines anew when the addressee, the minute or the lines sent have changed.
    pub(super) fn refresh_hints(&mut self) {
        // A chosen line holds the row: its own words may name another person.
        if self.say.hint.is_some() {
            return;
        }
        let Some(to) = addressee(self).filter(|_| typing(self)) else {
            self.say.hints.clear();
            self.say.hints_for = None;
            return;
        };
        let key = (to, self.sim.now().0 / 60, self.say.history.len());
        if self.say.hints_for == Some(key) {
            return;
        }
        self.say.hints_for = Some(key);
        let offered = town::suggest::suggestions(&self.life, &self.sim, &self.soc, &self.board, self.player, to, &self.say.named, &|p| self.known.recognised(p));
        self.say.hints = offered.into_iter().map(|s| s.text).filter(|t| !self.say.history.iter().any(|h| h.eq_ignore_ascii_case(t))).collect();
    }

    /// Moves to the next or the previous offered line, through the empty box. A typed draft is never replaced.
    fn step_hint(&mut self, next: bool) {
        let n = self.say.hints.len();
        if n == 0 {
            return;
        }
        let at = match (self.say.hint, next) {
            (None, true) => Some(0),
            (None, false) => Some(n - 1),
            (Some(i), true) => (i + 1 < n).then_some(i + 1),
            (Some(i), false) => i.checked_sub(1),
        };
        self.choose_hint(at);
    }

    /// A click on an offered line.
    pub(crate) fn take_hint(&mut self, i: usize) {
        if i < self.say.hints.len() {
            self.choose_hint(Some(i));
        }
    }

    fn choose_hint(&mut self, at: Option<usize>) {
        if self.say.hint.is_none() && !self.say.editor.text().is_empty() {
            return;
        }
        self.say.hint = at;
        self.say.browse = None;
        match at.and_then(|i| self.say.hints.get(i)) {
            Some(text) => {
                let text = text.clone();
                self.say.editor.set(&text);
            }
            None => {
                self.say.editor.take();
            }
        }
    }

    /// Text pasted by the player. It goes into the line when the line has the keys.
    pub(crate) fn pasted(&mut self, text: &str) {
        if typing(self) {
            self.say.hint = None;
            self.say.editor.paste(text);
        }
    }

    /// Tells the town's speech whose names the player has learnt: a resident says no other.
    pub(crate) fn sync_known(&mut self) {
        let known: Vec<u32> = (0..self.player.0).filter(|&i| self.known.named(PersonId(i))).collect();
        self.life.set_known_names(known);
    }

    /// Tells the chat where the player stands, when that changed.
    pub(super) fn sync_stand(&mut self) {
        let stand = self.stand();
        if self.say.stand != Some(stand) {
            self.say.stand = Some(stand);
            self.life.set_visitors(vec![stand], self.soc.goods[self.player.index()].coins);
        }
    }

    /// Sends what is in the line: aloud, called out while Shift is held, or by a slash
    /// command (`/w`, `/c`, `/s`, `/to`). Nothing happens for an empty line. A line that
    /// cannot go (an unknown command, nobody near by that name) stays in the line.
    pub(super) fn send_line(&mut self) {
        let raw = self.say.editor.text().to_string();
        if let Some(deed) = slash::deed(&raw) {
            return self.do_deed(deed, &raw);
        }
        if self.send(&raw).is_some() {
            self.close_line();
            // face to face the next line is typed at once: Esc leaves the box, and Esc again the talk
            match self.say.face {
                Some(who) => {
                    // the one who waits has their line: the wait begins again
                    self.life.talk_said(self.sim.now());
                    self.open_line_to(who)
                }
                None => {
                    self.focus.give(Holder::World);
                }
            }
        }
    }

    /// `/trade`, `/give` and `/listen`: what the addressee's offer list would do. Refused, with
    /// the line left open, when nobody is addressed or their list does not hold it now.
    fn do_deed(&mut self, deed: slash::Deed, raw: &str) {
        let slash::Deed::Do(offer) = deed else {
            return self.refuse("Give what? bread, hide, wood, herbs or meat.".to_string());
        };
        let Some(who) = self.say.to.filter(|&p| slash::in_reach(self, p)) else {
            return self.refuse("Nobody is addressed.".to_string());
        };
        let target = Target::Person(who);
        if !self.offers(target).contains(&offer) {
            return self.refuse("That cannot be done just now.".to_string());
        }
        if self.say.history.last().map(String::as_str) != Some(raw) {
            self.say.history.push(raw.to_string());
            if self.say.history.len() > HISTORY {
                self.say.history.remove(0);
            }
        }
        self.close_line();
        self.focus.give(Holder::World);
        self.take_offer(target, offer);
    }

    /// Closes the box to type in, dropping what was typed: an unsent draft is never speech.
    pub(crate) fn close_line(&mut self) {
        self.life.show_offers(Vec::new());
        self.say.line = false;
        self.say.to = None;
        self.say.browse = None;
        self.say.editor.take();
        self.say.hints.clear();
        self.say.hint = None;
        self.say.hints_for = None;
        self.say.named.clear();
    }

    /// T opens the box to type in and gives it the keys. Anything held or walked towards stops,
    /// so that typing never moves the player; the world goes on.
    pub(crate) fn open_line(&mut self) {
        self.held = [false; 4];
        self.stop_walk();
        // Shift is held to run, never to call: a key held down at T is let go of here, and the
        // window loop passes no Shift while the box has the keys.
        self.set_running(false);
        self.say.browse = None;
        self.say.line = true;
        self.focus.give(Holder::Composer);
    }

    /// Talk on a person in organic speech: opens the box to type in, addressed to them.
    pub(crate) fn open_line_to(&mut self, who: PersonId) {
        self.open_line();
        self.say.to = Some(who);
    }

    /// Talk, chosen from a person's list or menu in typed speech: the box opens addressed to them and
    /// the player says "Hello." first, so that the person answers with their own greeting (the town's
    /// greeting answerers) and the box is never met empty.
    ///
    /// A talk already open with them, or one the town still holds between the two, is only given the
    /// keys again (no second greeting). A person who sleeps or is out of reach is not greeted: the box
    /// opens and a toast says why. Who is greeted is seen face to face from then on (`Game::face_to_face`).
    pub(crate) fn talk_to(&mut self, who: PersonId) {
        let open = self.say.line && self.say.to == Some(who) || self.life.chat().engaged(self.player) == Some(who);
        self.open_line_to(who);
        if open {
            if slash::in_reach(self, who) {
                self.face_to(who);
            }
            return;
        }
        if self.sim.bodies().get(who.index()).is_some_and(|b| b.activity == world::Activity::Sleep) {
            return self.refuse("They are asleep.".to_string());
        }
        if !slash::in_reach(self, who) {
            return self.refuse("They are too far to hear you.".to_string());
        }
        if self.send(GREETING).is_none() {
            return self.refuse("Your greeting did not go out.".to_string());
        }
        self.face_to(who);
    }

    /// The talk with `who` is face to face from now on: they stop, turn to the player and wait as in a
    /// talk of the menu (`Life::hold_talk`), and the town goes on at the pace of a talk.
    fn face_to(&mut self, who: PersonId) {
        self.say.face = Some(who);
        if self.life.waiting().is_none_or(|w| w.who != who) {
            let (player, x, y) = (self.player, self.x, self.y);
            let mut cx = town::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.hold_talk(who, player, x, y, &mut cx);
        }
    }

    /// The path of a sent line, apart from the editor: parses it, finds the addressee among
    /// those near, speaks it into the town and writes it in the thread as the player said
    /// it. The deliveries when it went; `None` when it did not.
    pub(crate) fn send(&mut self, raw: &str) -> Option<Vec<Delivery>> {
        if raw.trim().is_empty() {
            return None;
        }
        let parsed = match slash::parse(raw) {
            Ok(p) => p,
            Err(slash::Bad::Unknown(c)) => {
                self.refuse(format!("Unknown command {c}. Use /w, /c, /s, /to, /trade, /give or /listen."));
                return None;
            }
            Err(slash::Bad::Empty) => return None,
        };
        let to = match &parsed.to {
            Some(name) => match slash::resolve(self, name) {
                Some(p) => Some(p),
                None => {
                    self.refuse("Nobody near answers to that.".to_string());
                    return None;
                }
            },
            None if parsed.plain => slash::vocative(self, &parsed.text).or(self.say.to.filter(|&p| slash::in_reach(self, p))),
            None => None,
        };
        // A plain line that is a trade or work act is done through the window's own state (typed_trade.rs), so
        // that the menu and the typed sentence reach the same deal; the town's other readers need not take it up.
        if parsed.plain && (self.typed_trade_line(to, &parsed.text) || self.typed_work_line(to, &parsed.text)) {
            self.note_line_claim(Thread::Here, Source::Said, Some(self.player), parsed.text.clone(), None);
            if self.journal.on {
                let none = || "-".to_string();
                let deal = town::trace::Reading { reader: "deal".to_string(), construction: none(), act: none(), root: none(), unknown: none(), asks: false };
                self.jot_typed(None, to, Volume::Say, &parsed.text, Some(&deal), None);
            }
            if self.say.history.last().map(String::as_str) != Some(raw) {
                self.say.history.push(raw.to_string());
                if self.say.history.len() > HISTORY {
                    self.say.history.remove(0);
                }
            }
            self.say.browse = None;
            return Some(Vec::new());
        }
        let volume = if parsed.plain && self.running { Volume::Call } else { parsed.volume };
        self.sync_known();
        self.sync_stand();
        let from = self.stand();
        let id = self.life.next_line_id();
        let utter = Utter { id, speaker: self.player, from, text: parsed.text.clone(), volume, to };
        self.life.show_offers(self.opportunities());
        // The reads of the line are kept only while it is said, for the journal.
        let journal = self.journal.on;
        if journal {
            self.life.set_lab(true);
        }
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(utter, &mut cx)
        };
        if journal {
            let reads = self.life.take_lab();
            self.life.set_lab(false);
            // The addressee's own read of the line, else the first one.
            let read = reads.iter().find(|r| r.line == id && Some(r.listener) == to).or_else(|| reads.iter().find(|r| r.line == id)).map(town::trace::reading_of);
            let reach = to.and_then(|p| deliveries.iter().find(|d| d.listener == p).map(|d| d.reach));
            self.jot_typed(Some(id), to, volume, &parsed.text, read.as_ref(), reach);
        }
        let name = to.map(|p| self.known.short_label(self.sim.world(), p));
        let channel = if parsed.plain {
            None
        } else if volume == Volume::Say {
            name.as_ref().map(|n| format!("say to {n}"))
        } else {
            channel(volume, name.as_deref())
        };
        let text = match channel {
            Some(c) => format!("{c}: {}", parsed.text),
            None => parsed.text,
        };
        self.note_line_claim(Thread::Here, Source::Said, Some(self.player), text, None);
        self.waiting_on(to, &deliveries);
        if self.say.history.last().map(String::as_str) != Some(raw) {
            self.say.history.push(raw.to_string());
            if self.say.history.len() > HISTORY {
                self.say.history.remove(0);
            }
        }
        self.say.browse = None;
        Some(deliveries)
    }

    /// Who a reply may come from: those the line was said to who took it up. They show the dots
    /// of a reply that is due (`bubbles::draw_pending`).
    pub(super) fn waiting_on(&mut self, to: Option<PersonId>, deliveries: &[Delivery]) {
        let mut who: Vec<PersonId> = deliveries
            .iter()
            .filter(|d| d.listener != self.player && (d.reach == Reach::Responding || (Some(d.listener) == to && d.reach == Reach::Attentive)))
            .map(|d| d.listener)
            .collect();
        who.sort();
        who.dedup();
        self.say.waiting = who;
    }

    /// A line that cannot go: a notice only, never a line of the chat.
    pub(super) fn refuse(&mut self, text: String) {
        self.toast = Some((text, self.age + 240));
    }

    /// Replies that reached the player are held 60 to 120 frames (longer for longer words, in
    /// order; the dots show over the speaker meanwhile), then go into the thread, with a bubble over
    /// the speaker. The hold is the view's: the town answered at once.
    pub(super) fn hear_chat(&mut self) {
        for (spoken, heard) in self.life.take_speech() {
            let who: PersonId = spoken.utter.speaker;
            if who == self.player {
                continue;
            }
            let Some(d) = heard.iter().find(|d| d.listener == self.player && d.reach != Reach::OutOfRange) else { continue };
            let text = d.heard.clone();
            self.jot_reply(&spoken, &text);
            if self.say.waiting.contains(&who) || addressee(self) == Some(who) {
                self.say.named = town::suggest::names_in(&spoken.plan);
                self.say.hints_for = None;
            }
            // Per speaker, as `bubbles::hold`: a long reply of one does not delay another.
            let last = self.say.held.iter().filter(|h| h.0 == who).map(|h| h.2).max();
            let due = crate::bubbles::spaced(self.age + crate::bubbles::hold_for(who, &text), last);
            self.say.held.push((who, text, due));
        }
        self.release_held();
    }

    /// Lets out the held replies whose time has come, each speaker's in order. The town's outbox
    /// carries every reply in organic speech too, where `bubbles::project_speech` holds the same
    /// reply by the same rule from the same frame: the two holds run side by side, not one after
    /// the other (the legacy bubble made here is not drawn in organic speech).
    fn release_held(&mut self) {
        while let Some(k) = self.say.held.iter().position(|h| h.2 <= self.age) {
            let (who, text, _) = self.say.held.remove(k);
            self.note_line_claim(Thread::Here, Source::Heard, Some(who), text.clone(), None);
            if who.index() < self.sim.bodies().len() && self.with_player(who) && self.bubbles.len() < 4 && !self.bubbles.iter().any(|b| b.who == who) {
                self.bubbles.push(Bubble { who, text: shown(&text), until: self.age + BUBBLE_FRAMES });
            }
        }
    }
}
