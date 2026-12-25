//! The keys of the game: movement, the side, the offers and the keys that talk to the nearest person.

use super::*;

impl Game {
    pub fn key(&mut self, key: Key, down: bool) {
        if crate::turned::alt(self, key, down) {
            return;
        }
        if down {
            self.side.skip();
            self.stop_walk();
        }
        let event = if down { self.key_begin(key) } else { None };
        if event.is_some() && matches!(key.plain(), Key::Up | Key::Down | Key::Left | Key::Right) {
            self.pushed = event;
        }
        self.key_inner(key, down);
        // A talk that opened or closed moves the keys to or from the composer (side/composer.rs).
        crate::side::composer::sync(self);
        self.journal.close(event);
    }

    pub(super) fn key_inner(&mut self, key: Key, down: bool) {
        // PageUp and PageDown turn the chat stream by a page while the side has the keys; they
        // never walk and are never typed, so they are taken before the typed line sees them.
        if matches!(key, Key::PageUp | Key::PageDown) {
            if down {
                crate::side::chat_page(self, key == Key::PageDown);
            }
            return;
        }
        // The developer's looks change whatever is open: they are never typed.
        if crate::looks_on::key(self, key, down) {
            return;
        }
        // While the free line has the keys, they are its own (side/say.rs).
        if crate::side::say::key(self, key, down) {
            return;
        }
        // While a talk is in the side, Tab and the chat's keys are the side's; the rest go to the talk.
        if crate::side::composer::key(self, key, down) {
            return;
        }
        if key == Key::Hints {
            if down {
                self.hints_on = !self.hints_on;
            }
            return;
        }
        if key == Key::Minimap {
            if down {
                crate::minimap::toggle(self);
            }
            return;
        }
        if key == Key::Portraits {
            if down {
                self.portraits = self.portraits.other();
            }
            return;
        }
        if key == Key::Fold {
            if down {
                self.fold = !self.fold;
            }
            return;
        }
        if !self.busy() {
            return self.key_side(key, down);
        }
        // A list of offers, a talk, a window or the register has the keys: the arrows (and
        // W, A, S, D) move its cursor, E or Enter chooses, Esc goes back.
        // The board takes J and T too: note and accept.
        if down && (self.reading.is_some() || !matches!(key, Key::Talk | Key::Page(_))) {
            self.press(key.plain());
        }
    }

    /// T in organic normal play opens the typed line (decision 364): addressed to the partner of the open talk while
    /// that talk is not closed (the town's own state, `Chat::engaged`) and the partner stands in reach of a word,
    /// unless another stands within the nearest reach and the partner does not; the nearest person when no talk is open.
    pub(super) fn type_to_nearest(&mut self) {
        match self.addressee_for_typing() {
            Some(who) => self.open_line_to(who),
            None => self.open_line(),
        }
    }

    /// T opens a talk with the nearest person (the menu talk: old speech and the winter demo).
    pub(super) fn talk_to_nearest(&mut self) {
        if let Some(who) = self.nearest() {
            self.held = [false; 4];
            self.walked = 0;
            self.bubbles.retain(|b| b.who != who);
            self.begin_talk(who);
        }
    }

    /// True when the side is not on show: folded away by V, in `Side` for good, in the other
    /// layouts until a talk needs it.
    pub(crate) fn side_hidden(&self) -> bool {
        self.fold && !(self.screen.layout != crate::screen::Layout::Side && self.conv.is_some())
    }

    /// A key while nothing is open over the world: W, A, S, D walk, the arrows move the
    /// side's cursor and the book lives in the side (`focus.rs`).
    pub(super) fn key_side(&mut self, key: Key, down: bool) {
        use crate::focus::{Holder, Outcome};
        if crate::turned::del(self, key, down) {
            return;
        }
        if let Some(slot) = crate::focus::walk_slot(key) {
            if !down {
                self.held[slot] = false;
            } else if let Outcome::Walk(slot) = self.focus.press(key, self.conv.is_some()) {
                self.held[slot] = true;
            }
            return;
        }
        if !down {
            return;
        }
        match key {
            // In organic normal play T opens the box to type in, addressed to the nearest person.
            // Old speech and the winter demo keep the menu talk with the nearest person.
            Key::Talk if self.typed_talk() => return self.type_to_nearest(),
            Key::Talk => return self.talk_to_nearest(),
            // In the demo, Tab opens the winter register as it always has.
            Key::Menu if self.winter.is_some() => return self.press(key),
            _ => {}
        }
        match self.focus.press(key, self.conv.is_some()) {
            Outcome::Pass => self.press(key.plain()),
            Outcome::Page(n) => {
                self.fold = false;
                crate::side::open_page(self, n)
            }
            Outcome::Cursor(Holder::Book, k) => crate::side::book_cursor(self, k),
            Outcome::Cursor(Holder::Chat, k) => crate::side::chat_cursor(self, k),
            Outcome::Confirm(Holder::Book) => crate::side::book_confirm(self),
            Outcome::Confirm(Holder::Chat) => crate::side::chat_confirm(self),
            _ => {}
        }
    }

    /// The book's section for a page key: 0 self, 1 things, 2 people, 3 requests, 4 journal, 5 gear, 6 map.
    pub(crate) fn page_section(page: u8) -> usize {
        match page {
            0 => 1,
            1 => 0,
            2 => 4,
            3 => 2,
            4 => 3,
            5 => 5,
            _ => 6,
        }
    }

    /// True while a list of offers, a talk, the register or the board is open.
    pub fn busy(&self) -> bool {
        self.winter_cursor().is_some() || self.offer.is_some() || self.conv.is_some() || self.reading.is_some()
    }

    pub(crate) fn press(&mut self, key: Key) {
        if self.winter_cursor().is_some() {
            self.winter_key(key);
            return;
        }
        if self.reading.is_some() {
            self.board_key(key);
            return;
        }
        if self.conv.is_some() {
            self.talk_key(key);
            return;
        }
        if self.offer.is_some() {
            self.offer_key(key);
            return;
        }
        match key {
            // In the demo, Tab opens the winter register again.
            Key::Menu => {
                if let Some(w) = &mut self.winter {
                    self.held = [false; 4];
                    self.walked = 0;
                    w.cursor = Some(0);
                }
            }
            Key::Confirm => {
                // A pile of what was dropped, underfoot or in front, is picked up.
                if self.pick_up_near() {
                    return;
                }
                // Acting on a table, counter or shelf with nobody and nothing else in reach; an object at hand
                // (a tree, a bed, a table, a chest) opens the list of what it offers.
                if self.target().is_none() {
                    let had = self.toast.is_some();
                    let said = self.act_facing();
                    // A table is looked at by the first E (the line says what lies on it), listed by the next.
                    if said && !had {
                        return;
                    }
                    if let Some(goal) = crate::objects::in_reach(self) {
                        if let Some(t) = self.target_of(goal) {
                            self.held = [false; 4];
                            self.walked = 0;
                            self.offer = Some(OfferMenu { target: t, cursor: 0 });
                            return;
                        }
                    }
                    if said {
                        return;
                    }
                }
                if let Some(target) = self.target() {
                    self.held = [false; 4];
                    self.walked = 0;
                    // A person with nothing to offer (organic normal play, no meat) has no list.
                    if !self.offers(target).is_empty() {
                        self.offer = Some(OfferMenu { target, cursor: 0 });
                    }
                }
            }
            // The town overlay (F2) is a developer's tool: without `--dev` the key does nothing.
            Key::Dev2 => {
                if self.dev {
                    self.overlay = !self.overlay;
                }
            }
            Key::Dev3 => {
                self.journal.awaits("shock", self.journal.cause());
                self.sim.shock(ShockKind::Fright, self.street_tile(), Unit::from_percent(80));
            }
            Key::Dev4 => self.pace = if self.pace == 1 { 60 } else { 1 },
            _ => {}
        }
    }

    /// A key while the offer menu is open.
    pub(super) fn offer_key(&mut self, key: Key) {
        let Some(target) = self.offer.as_ref().map(|m| m.target) else { return };
        let offers = self.offers(target);
        let Some(menu) = self.offer.as_mut() else { return };
        match key {
            Key::Up => menu.cursor = (menu.cursor + offers.len() - 1) % offers.len(),
            Key::Down => menu.cursor = (menu.cursor + 1) % offers.len(),
            Key::Cancel => self.offer = None,
            Key::Confirm => {
                let (target, offer) = (menu.target, offers[menu.cursor]);
                self.offer = None;
                match (target, offer) {
                    (Target::Person(who), Offer::Talk) => {
                        self.bubbles.retain(|b| b.who != who);
                        self.begin_talk(who);
                    }
                    (_, Offer::Listen) => {
                        if let Some((id, _)) = self.group_conversation_here() {
                            self.begin_group_conversation(id);
                        }
                    }
                    (_, Offer::Trade) => {
                        if let Some(who) = self.keeper(target) {
                            self.bubbles.retain(|b| b.who != who);
                            self.begin_trade(who);
                        }
                    }
                    (Target::Person(who), Offer::Give) => {
                        self.give_meat(who);
                    }
                    (Target::Person(who), Offer::GiveWood) => {
                        self.give_wood(who);
                    }
                    (Target::Person(who), Offer::GiveHerbs) => {
                        self.give_herbs(who);
                    }
                    (Target::Person(who), Offer::GiveHide) => {
                        self.give_hide(who);
                    }
                    (Target::Person(who), Offer::GiveBread) => {
                        self.give_bread(who);
                    }
                    (Target::Store(id), Offer::Stores) => {
                        self.store_meat(id);
                    }
                    (Target::Person(_), Offer::Stores) => {
                        if let Some(id) = self.room_place() {
                            self.store_meat(id);
                        }
                    }
                    (_, Offer::Read) => self.reading = Some(0),
                    (Target::Store(id) | Target::Door(id), Offer::Enter | Offer::Intrude) => self.enter(id),
                    (_, Offer::Leave) => self.leave(),
                    (t, Offer::Use(a)) => {
                        crate::objects::perform_offer(self, t, a);
                    }
                    // A held key or a quick second click waits out the swing (`combat.rs`); `strike` itself does not.
                    // A bare toast, not a line of the chat: a held key would write it every frame.
                    (Target::Beast(_), Offer::Strike) if !self.pointer.combat.ready(self.age) => {
                        self.toast = Some(("You are still swinging.".to_string(), self.age + 30));
                    }
                    (Target::Beast(i), Offer::Strike) => {
                        self.pointer.combat.swung(self.age);
                        self.strike(i);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
