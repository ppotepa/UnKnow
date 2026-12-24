//! The stranger's winter register. The UI and the windowless driver select
//! from exactly the same rows. Only the town can reserve or settle a place.

use crate::game::Game;
use crate::known::How;
use chronicle::Kind;
use kernel::{EventId, GameTime, Hash64, PersonId, PlaceId};
use platform::Key;
use town::demo::{Clock, Phase, Span};
use town::household::{Route, Winter, RENT};
use town::register::Dispute;
use town::{Cause, Ctx};
use world::items::Item;
use world::Pos;

pub(crate) struct Session {
    pub clock: Clock,
    pub beds: Winter,
    pub square: Pos,
    pub case: Option<Dispute>,
    pub cursor: Option<usize>,
    pub reply: String,
    pub reviewed: Option<bool>,
    pub dinner: String,
    pub approaches: town::approach::Approaches,
    pub shift: Option<town::shift::Shift>,
    pub listening: bool,
    pub changing: bool,
    // Observability only. Never consulted by any rule or included in a hash.
    last: Option<EventId>,
}

impl Session {
    pub fn hash_into(&self, h: &mut Hash64) {
        h.bytes(b"winter-v1");
        self.clock.hash_into(h);
        self.approaches.hash_into(h);
        h.u8(self.listening as u8).u8(self.changing as u8).u8(self.shift.is_some() as u8);
        if let Some(s) = &self.shift { s.hash_into(h); }
        self.beds.hash_into(h);
        h.i32(self.square.x).i32(self.square.y).u8(self.case.is_some() as u8);
        if let Some(case) = &self.case { case.hash_into(h); }
        h.u64(self.cursor.map_or(u64::MAX, |i| i as u64));
        h.u8(self.reviewed.map_or(2, u8::from));
        for s in [&self.reply, &self.dinner] { h.u64(s.len() as u64).bytes(s.as_bytes()); }
    }

    pub fn outcome(&self) -> &'static str {
        match (self.beds.route(), self.beds.place()) {
            (Some(Route::Promise), None) if self.beds.pledged() => "Pending",
            (Some(Route::Promise), None) => "Missed",
            (Some(Route::Promise), Some(_)) => "Promise",
            (Some(Route::Bread), Some(_)) => "Bread",
            (Some(Route::Rent), Some(_)) => "Rent",
            (Some(Route::Sponsor), Some(_)) => "Sponsor",
            _ => "Bench",
        }
    }

    fn result(&self) -> String {
        let place = self.beds.place().map_or_else(|| "-".into(), |p| p.0.to_string());
        let worker = match self.reviewed { Some(true) => "returned", Some(false) => "away", None => "unknown" };
        format!("phase:{:?} outcome:{} place:{place} worker:{worker}", self.clock.phase(), self.outcome())
    }
}

impl Game {
    pub(crate) fn open_winter(&mut self, span: Span, trial: bool) {
        let clock = Clock::new(self.sim.now(), span);
        self.sim.count_from_today();
        let square = self.player_tile();
        let beds = Winter::new(self.sim.world(), &self.soc.goods, self.player, clock.bell);
        let last = self.jot(Kind::Op, &format!("BOWL_OPEN days:{} bell:{}", span.days(), clock.bell.0), &[self.journal.snap]);
        let case = beds.sponsor().zip(beds.host(Route::Bread)).and_then(|(worker, witness)| {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.open_dispute(worker, witness, self.player, Cause::event(last), &mut cx)
        });
        let reports = self.life.take();
        self.write_town(&reports);
        for who in [beds.host(Route::Bread), beds.host(Route::Rent), beds.host(Route::Promise),
                     case.as_ref().map(|c| c.worker), case.as_ref().map(|c| c.witness)].into_iter().flatten() {
            self.known.hear_name(who, How::Board, self.sim.now().day() as u32);
        }
        self.winter = Some(Session { clock, square, beds, case, cursor: Some(0), reviewed: None,
            shift: (trial && span == Span::Week).then(town::shift::Shift::default), listening: false, changing: false,
            reply: String::new(), dinner: String::new(), approaches: Default::default(), last });
    }

    /// The host feels each stay arrangement that ended (nothing with affect off).
    fn feel_winter(&mut self) {
        let Some(w) = self.winter.as_mut() else { return };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        w.beds.feel_ended(&mut cx);
    }

    pub(crate) fn winter_summary(&self) -> String {
        let result = self.winter.as_ref().map_or_else(String::new, Session::result);
        format!("seed:{} {result} hash:{:016x}", self.sim.world().params.seed, self.hash())
    }

    pub(crate) fn winter_cursor(&self) -> Option<usize> { self.winter.as_ref()?.cursor }

    pub(crate) fn winter_place(&self) -> Option<PlaceId> { self.winter.as_ref()?.beds.place() }

    pub(crate) fn winter_finished(&self) -> bool {
        self.winter.as_ref().is_some_and(|s| s.clock.phase() == Phase::Finished)
    }

    /// The name once the player has learnt it (the register and its signatures are
    /// documents they read), else what can be seen of the person.
    pub(crate) fn winter_name(&self, who: PersonId) -> String {
        if self.known.named(who) { self.sim.world().person(who).name.clone() } else { self.known.describe(self.sim.world(), who) }
    }

    /// `winter_name` for the start of a sentence.
    pub(crate) fn winter_name_start(&self, who: PersonId) -> String {
        let n = self.winter_name(who);
        let mut c = n.chars();
        c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
    }

    pub(crate) fn at_register(&self) -> bool {
        self.room.is_none() && self.winter.as_ref().is_some_and(|s| self.player_tile().steps_to(s.square) <= 3)
    }

    fn willing(&self, w: &Session) -> bool {
        w.reviewed == Some(true) && w.case.as_ref().is_some_and(|c| c.persuaded(&self.sim, &self.soc.minds)
            && self.soc.goods[c.worker.index()].count(Item::Bread) > 0)
    }

    pub(crate) fn winter_rows(&self) -> Vec<(&'static str, String)> {
        let Some(w) = &self.winter else { return Vec::new() };
        if w.cursor.is_none() { return Vec::new(); }
        match w.clock.phase() {
            Phase::Dinner => return vec![("Dawn", "Stay until morning".into())],
            Phase::Morning => return vec![("Finish", "Finish this story".into())],
            Phase::Open => {}
            _ => return Vec::new(),
        }
        if w.approaches.pending().is_some() {
            return vec![("Hear", "Hear them out".into()), ("Refuse", "Not now".into())];
        }
        let mut rows = Vec::new();
        if self.at_register() && w.changing {
            self.winter_offers(w, &mut rows);
            rows.push(("Keep", "Keep my current place".into()));
            return rows;
        }
        if self.at_register() {
            if let Some(case) = w.case.clone().filter(|c| c.signed(&self.soc.minds)) {
                if !case.has_count(&self.soc.minds) {
                    rows.push(("Ask", format!("Check the stock count signed by {}", self.winter_name(case.witness))));
                } else if w.reviewed.is_none() {
                    rows.push(("Share", format!("Send the signed count to {}", self.winter_name(case.worker))));
                }
            }
            if let Some(j) = self.shift_offer() {
                rows.push(("Shift", format!("Pack sacks for {}   1 hour, {} coins", self.winter_name(j.payer), j.wage)));
            }
            if w.beds.pledged() {
                rows.push(("Deliver", "Deliver the promised loaf now".into()));
            }
            if w.beds.route().is_none() {
                self.winter_offers(w, &mut rows);
            } else if w.beds.pledged() || w.beds.route() != Some(Route::Promise) {
                rows.push(("Change", "Review other terms before switching".into()));
            }
        }
        if self.story_listener().is_some() {
            rows.push(("PassOn", "Pass along the last story you heard".into()));
        }
        if self.near_teller().is_some() {
            rows.push(("Listen", "Ask a nearby resident for a local story".into()));
        }
        rows.push(("Book", "Open your pack and journal".into()));
        rows.push(("Hour", "Rest for one hour".into()));
        if w.clock.day(self.sim.now()) < w.clock.span.days() {
            rows.push(("Noon", "Sleep until tomorrow at noon".into()));
        }
        rows.push(("Wait", if w.beds.pledged() { "Wait for dinner and forfeit the place".into() } else { "Wait until the dinner bell".into() }));
        rows.push(("Walk", "Go back to town".into()));
        rows
    }

    fn winter_offers(&self, w: &Session, rows: &mut Vec<(&'static str, String)>) {
        for route in [Route::Sponsor, Route::Bread, Route::Rent, Route::Promise] {
            if w.beds.route() == Some(route) { continue; }
            let Some(host) = w.beds.host(route) else { continue };
            let name = self.winter_name(host);
            rows.push(match route {
                Route::Sponsor if self.willing(w) => ("Sponsor", format!("Accept a neighbour's share at {name}'s table")),
                Route::Sponsor => continue,
                Route::Bread => ("Bread", format!("Give a loaf for a place with {name}")),
                Route::Rent => ("Rent", format!("Pay {RENT} coins for a place with {name}")),
                Route::Promise => ("Promise", format!("Promise {name} a loaf here before the bell")),
            });
        }
    }

    pub(crate) fn winter_key(&mut self, key: Key) {
        let Some(cursor) = self.winter_cursor() else { return };
        let rows = self.winter_rows();
        let Some(w) = self.winter.as_mut() else { return };
        match key {
            Key::Up => w.cursor = Some(cursor.saturating_sub(1)),
            Key::Down => w.cursor = Some((cursor + 1).min(rows.len().saturating_sub(1))),
            Key::Cancel | Key::Menu if w.clock.phase() == Phase::Open => {
                if w.changing { w.changing = false; w.cursor = Some(0); }
                else if w.approaches.pending().is_some() { self.winter_pick("Refuse"); }
                else { w.cursor = None; }
            }
            Key::Confirm => {
                if let Some((token, _)) = rows.get(cursor) { self.winter_pick(token); }
            }
            _ => {}
        }
    }

    pub(crate) fn winter_note(&mut self, text: &str) {
        let prior = self.winter.as_ref().and_then(|w| w.last);
        let next = self.jot(Kind::Op, text, &[self.journal.cause(), prior]);
        if let Some(w) = &mut self.winter { w.last = next; }
    }

    fn winter_pick(&mut self, token: &str) {
        let now = self.sim.now();
        let Some(w) = &self.winter else { return };
        let clock = w.clock;
        let case = w.case.clone();
        let willing = self.willing(w);
        let w = self.winter.as_mut().unwrap();
        w.cursor = Some(0);
        w.listening = false;
        w.changing = false;
        match token {
            "Keep" => return,
            "Change" => { w.changing = true; return; }
            "PassOn" => { self.pass_story(); return; }
            "Shift" => { self.pack_sacks(); return; }
            "Hear" | "Refuse" => { self.answer_neighbour(token == "Hear"); return; }
            "Listen" => { self.listen_to_tale(); return; }
            "Walk" => { w.cursor = None; return; }
            // The pack: the side's book at the things page, with the keys.
            "Book" => {
                w.cursor = None;
                crate::side::open_page(self, 1);
                self.focus.give(crate::focus::Holder::Book);
                return;
            }
            "Dawn" => {
                w.clock.acknowledge();
                self.catch_up_town(clock.dawn().since(now) as u32);
                return;
            }
            "Finish" => {
                w.clock.acknowledge();
                let result = w.result();
                self.winter_note(&format!("BOWL_RESULT {result}"));
                return;
            }
            _ if !clock.open(now) => return,
            "Wait" | "Hour" | "Noon" => {
                let to = match token {
                    "Hour" => now.plus(GameTime::HOUR),
                    "Noon" => GameTime((now.day() + 1) * GameTime::DAY + 12 * GameTime::HOUR),
                    _ => clock.bell,
                };
                self.winter_note(&format!("BOWL_REST until:{}", to.min(clock.bell).0));
                self.catch_up_town(to.since(now) as u32);
                return;
            }
            _ => {}
        }
        let mut denied = false;
        let reply = match token {
            "Ask" | "Share" => {
                let Some(c) = case else { return };
                let submit = token == "Share";
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                let read = c.read(&mut self.life, submit, Cause::event(self.journal.cause()), &mut cx);
                let reports = self.life.take();
                self.write_town(&reports);
                if !read {
                    "The papers no longer agree.".into()
                } else if !submit {
                    format!("{} counted all {} loaves. 'I checked twice.' Forward the signed count or keep it to yourself.", self.winter_name_start(c.witness), c.loaves)
                } else {
                    let returned = c.persuaded(&self.sim, &self.soc.minds);
                    self.winter.as_mut().unwrap().reviewed = Some(returned);
                    if returned {
                        if let Some(host) = self.winter.as_ref().unwrap().beds.host(Route::Sponsor) {
                            self.known.hear_name(host, How::Board, now.day() as u32);
                        }
                        format!("{} sends word. 'I'll go back. There's a loaf here for you if you still need a place.'", self.winter_name_start(c.worker))
                    } else {
                        format!("{} still has doubts. The place stays vacant.", self.winter_name_start(c.worker))
                    }
                }
            }
            "Deliver" => {
                if w.beds.deliver(&mut self.soc.goods, now) { "One loaf delivered. Your winter place is secure.".into() }
                else { denied = true; "You need a loaf in your pack.".into() }
            }
            "Bread" | "Rent" | "Sponsor" | "Promise" => {
                let route = match token {
                    "Bread" => Route::Bread, "Rent" => Route::Rent,
                    "Sponsor" => Route::Sponsor, _ => Route::Promise,
                };
                if !w.beds.accept(&mut self.soc.goods, route, route != Route::Sponsor || willing, now) {
                    denied = true;
                    "The payment is short. Your previous terms still stand.".into()
                } else if w.beds.pledged() {
                    "The bed is held. Bring one loaf back to the square before the bell or lose it.".into()
                } else {
                    "The household has set aside a portion for you. Your bowl has a place.".into()
                }
            }
            _ => return,
        };
        if token == "Ask" && !denied {
            self.note_line_claim(crate::lines::Thread::Board, crate::lines::Source::Read, None, reply.clone(), None);
        }
        self.life.one_purse_held(&mut self.soc, town::purse::WHY_BED);
        self.winter.as_mut().unwrap().reply = reply;
        self.feel_winter();
        let status = self.winter.as_ref().unwrap().result();
        let filed = if denied { "BOWL_DENIED" } else { "BOWL_FILE" };
        self.winter_note(&format!("{filed} action:{token} {status}"));
        // Reading the page is free. Checking or filing an entry takes time.
        town::advance(self, (5 * GameTime::MINUTE) as u32);
    }

    pub(crate) fn winter_pause(&mut self) -> bool {
        if self.winter.as_ref().is_some_and(|s| s.shift.is_some()) { self.progress_trial(); }
        let Some(w) = self.winter.as_mut() else { return false };
        let now = self.sim.now();
        match w.clock.advance(now) {
            Some(Phase::Dinner) => {
                w.beds.close(&mut self.soc.goods, now);
                self.life.one_purse_held(&mut self.soc, town::purse::WHY_BED);
                self.feel_winter();
                let w = self.winter.as_mut().unwrap();
                w.cursor = Some(0);
                self.held = [false; 4];
                self.stop_walk();
                let text = self.dinner_words();
                let w = self.winter.as_mut().unwrap();
                w.dinner = text;
                let result = w.result();
                self.winter_note(&format!("BOWL_BELL {result}"));
                true
            }
            Some(Phase::Morning) => {
                w.cursor = Some(0);
                self.winter_note("BOWL_DAWN");
                true
            }
            _ => matches!(w.clock.phase(), Phase::Dinner | Phase::Morning | Phase::Finished),
        }
    }

    fn story_listener(&self) -> Option<PersonId> {
        self.near_player(self.player).into_iter().find_map(|(p, range)| {
            (range <= 2 && self.sim.bodies()[p.index()].activity != world::Activity::Sleep
                && self.life.tales.can_pass(self.player, p)).then_some(p)
        })
    }

    fn pass_story(&mut self) {
        let Some(to) = self.story_listener() else { return };
        let Some(tale) = self.life.tales.pass(self.player, to, self.sim.now()) else { return };
        let text = format!("TALE you {} origin:{} {}", self.journal.name(to), self.journal.name(tale.origin),
            crate::journal::quoted(&tale.words(self.sim.world())));
        self.jot(Kind::Op, &text, &[self.journal.cause()]);
        if let Some(w) = &mut self.winter {
            w.reply = "You tell your neighbour what you heard and who told you.".into();
            w.listening = true;
        }
        town::advance(self, (5 * GameTime::MINUTE) as u32);
    }

    fn near_teller(&self) -> Option<PersonId> {
        self.nearest().filter(|who| self.sim.bodies()[who.index()].activity != world::Activity::Sleep)
    }

    fn listen_to_tale(&mut self) {
        let Some(who) = self.near_teller() else { return };
        // Organic speech: what the player knows of residents comes only from what they heard;
        // this out-of-band recall is off.
        if self.life.speech_mode() == town::organic::SpeechMode::Organic {
            if let Some(w) = &mut self.winter { w.reply = "Your neighbour stays quiet.".into(); w.listening = true; }
            return;
        }
        let cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let heard = self.life.recall(who, self.player, Cause::event(self.journal.cause()), &cx);
        let reports = self.life.take();
        self.write_town(&reports);
        let story = self.life.tales.heard(self.player).filter(|_| heard);
        let reply = if let Some(t) = story {
            if let Some(parent) = t.parent { self.hear_name(parent, How::Told(who), false); }
            t.words(self.sim.world())
        } else { "Your neighbour stays quiet.".into() };
        if let Some(w) = &mut self.winter { w.reply = reply; w.listening = true; }
        town::advance(self, (5 * GameTime::MINUTE) as u32);
    }

    pub(crate) fn neighbour_approach(&mut self) {
        if self.winter.is_none() || self.busy() || !self.observing || !self.age.is_multiple_of(30) { return; }
        let now = self.sim.now();
        let near: Vec<_> = self.near_player(self.player).into_iter().filter(|(_, steps)| *steps <= 2).map(|p| p.0).collect();
        let w = self.winter.as_mut().unwrap();
        if !w.clock.open(now) { return; }
        if let Some(a) = w.approaches.offer(&self.sim, &self.soc, self.player, &near) {
            w.cursor = Some(0);
            self.held = [false; 4];
            self.stop_walk();
            self.winter_note(&format!("BOWL_APPROACH by:{} until:{}", a.who.0, a.until.0));
        }
    }

    fn answer_neighbour(&mut self, yes: bool) {
        let Some(w) = self.winter.as_mut() else { return };
        let Some(a) = w.approaches.pending() else { return };
        let now = self.sim.now();
        let who = a.who;
        let here = self.with_player(who) && self.tile_of(who).steps_to(self.player_tile()) <= 2;
        let subject = a.subject.clone();
        let accept = yes && here && now < a.until && self.soc.minds.held(who, &subject).is_some();
        let w = self.winter.as_mut().unwrap();
        w.approaches.resolve(who, now, accept);
        w.cursor = None;
        self.winter_note(if accept { "BOWL_HEAR" } else { "BOWL_REFUSE" });
        if !accept { return; }
        let words = self.tell_words_claim(who, self.player, &subject, now.0 as u32);
        let told = self.soc.minds.tell_held(who, self.player, &subject, now);
        self.jot_tell_claim(who, self.player, &subject, told, self.journal.cause());
        self.hear_spoken_of(&subject, who, self.player, How::Told(who), true);
        self.town_settle();
        self.begin_talk(who);
        if let Some(c) = &mut self.conv {
            c.line = words;
            c.topic = Some(subject.clone());
        }
    }

    fn dinner_words(&self) -> String {
        let w = self.winter.as_ref().unwrap();
        let Some(host) = w.beds.route().and_then(|r| w.beds.host(r)).filter(|_| w.beds.place().is_some()) else {
            return if w.outcome() == "Missed" {
                "The clerk crosses out the promise. No loaf came before the bell. You take your blue bowl to the public bench.".into()
            } else {
                "The last warm room fills. You are welcome at supper. Tonight you sleep on the public bench.".into()
            };
        };
        let table = self.winter_name_start(host);
        let mut words = match w.beds.route() {
            Some(Route::Sponsor) => format!("{table} makes room for your blue bowl. The loaf beside it came from {}.", self.winter_name(w.beds.sponsor().unwrap())),
            Some(Route::Rent) => format!("{table} counts the rent and breaks the household loaf. Your blue bowl is by the fire."),
            _ => format!("{table} breaks the loaf you brought. Half comes back to you beside your chipped blue bowl."),
        };
        if let Some(case) = w.case.as_ref().filter(|c| c.can_credit(host, &self.soc.minds)) {
            words.push_str(&format!(" '{0} wrote to me. You were the one who cleared up that business with the bread.'", self.winter_name_start(case.worker)));
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Params;

    #[test]
    fn the_register_shows_only_names_the_player_has_learnt() {
        let mut g = Game::new(&Params::default(), 32);
        g.catch_up_town(12 * 3600);
        g.open_winter(Span::Week, false);
        let w = g.winter.as_ref().unwrap();
        let named: Vec<PersonId> = [w.beds.host(Route::Bread), w.beds.host(Route::Rent), w.beds.host(Route::Promise),
            w.case.as_ref().map(|c| c.worker), w.case.as_ref().map(|c| c.witness)].into_iter().flatten().collect();
        assert!(!named.is_empty());
        // After reading the register the names on it are learnt from the board.
        for &who in &named {
            let fact = g.known.get(who).and_then(|a| a.name).expect("name learnt");
            assert!(matches!(fact.how, How::Board));
            assert_eq!(g.winter_name(who), g.sim.world().person(who).name);
        }
        // Before it, nothing spells a name that is not known.
        g.known = Default::default();
        let texts: Vec<String> = g.winter_rows().into_iter().map(|r| r.1)
            .chain(super::super::winter_view::register_text(&g).into_iter().flatten()).collect();
        for &who in &named {
            let name = g.sim.world().person(who).name.clone();
            assert!(texts.iter().all(|t| !t.contains(&name)), "{name} shown before it was learnt");
            assert_ne!(g.winter_name(who), name);
        }
    }
}
