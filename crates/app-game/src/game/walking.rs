//! The world the player moves in: what is witnessed and learnt, lines spoken, the doors and the walk.

use super::*;

impl Game {
    /// The player sees something happen `steps` away and remembers it; `event`
    /// is what they saw, for the chronicle. As for anyone, what is seen from
    /// beyond the reach of the player's senses is taken in with less detail.
    pub(crate) fn witness_claim(&mut self, claim: &Claim, steps: u32, event: Option<kernel::EventId>) {
        let now = self.sim.now();
        let senses = self.soc.people[self.player.index()].sheet.attribute(world::Attribute::Senses);
        let dark = !(6..21).contains(&now.hour());
        let reach = know::reach(senses, dark, false);
        let seed = self.sim.world().params.seed;
        let draw = know::Draw { seed, who: self.player, salt: now.0 };
        // What is taken in is the frame `muffled` lowers, wrapped once: the mind's rule is over the view.
        let took = self.soc.minds.muffled_claim(claim, steps.saturating_sub(reach), senses, draw, now.day() as u32);
        if !self.soc.minds.has_seen_claim(self.player, &took) {
            let belief = claims::learned(&took, 90, Evidence::Witnessed, 0, now);
            self.soc.minds.absorb_held(self.player, belief);
            let seen = overmind::spell_claim(&took, &self.mind_names());
            self.note_line_claim(crate::lines::Thread::Here, crate::lines::Source::Saw, None, seen, Some(&took));
            self.jot_learnt_claim(self.player, &took, "saw", &[event]);
        }
    }

    /// The frame form of `witness_claim`, for tests: the frame is taken as its claim.
    #[cfg(test)]
    pub(crate) fn witness(&mut self, claim: Gist, steps: u32, event: Option<kernel::EventId>) {
        self.witness_claim(&overmind::claim_of(&claim), steps, event);
    }

    /// What the player takes from a happening near them; `event` is the happening's own.
    pub(super) fn learn_from(&mut self, h: Happening, event: Option<kernel::EventId>) {
        let here = self.player_tile();
        match h {
            Happening::Attacked { who, beast, at, .. } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let claim = claims::attacked(&self.sim, beast, who, at, self.sim.now().day() as u32);
                self.witness_claim(&claim, at.steps_to(here), event);
            }
            Happening::Talk { a, b, heated } if self.with_player(a) && self.tile_of(a).steps_to(here) <= SIGHT => {
                let feeling = if heated { Feeling::Contempt } else { Feeling::Liking };
                let steps = self.tile_of(a).steps_to(here);
                self.witness_claim(&claims::felt(a, feeling, b), steps, event);
            }
            Happening::Incident { kind, at } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let place = crate::board::nearest_place(self.sim.world(), at, None);
                let what = self.incident_code(kind, place);
                let claim = claims::incident_seen(what, place, self.sim.now().day() as u32);
                self.witness_claim(&claim, at.steps_to(here), event);
            }
            _ => {}
        }
    }

    /// Words a moment for one person through the voice.
    pub(super) fn line(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) -> (String, bool) {
        let world = self.sim.world();
        let now = self.sim.now();
        let cue = Cue {
            speaker: world.person(who),
            tension: self.sim.tension(who),
            activity: self.sim.bodies()[who.index()].activity,
            occasion,
            hour: now.hour(),
            mood: self.sim.mood(),
            town: &world.name,
            other: other.map(|o| world.person(o)),
            salt: draw(world.params.seed, stream::VOICE, who.index() as u64, self.age, now.0),
        };
        self.voice.line_named(&cue)
    }

    pub(crate) fn blocked(&self, x: i32, y: i32) -> bool {
        // The player's feet are a box half a tile wide and a quarter tall.
        let half = self.tile / 4;
        let top = y - self.tile / 4;
        [(x - half, top), (x + half - 1, top), (x - half, y - 1), (x + half - 1, y - 1)].iter().any(|&(px, py)| !self.standable(Pos::new(px.div_euclid(self.tile), py.div_euclid(self.tile))))
    }

    /// Pixels the player walks in one frame. Running doubles it, and the player's rate (speeds.rs)
    /// multiplies it. Fast time (F4, `pace`) does not: it speeds the world, not the walk.
    pub fn walk_speed(&self) -> i32 {
        let base = (self.tile / 16).max(1);
        base * if self.running { 2 } else { 1 } * self.speeds.of(crate::speeds::Rate::Player) as i32
    }

    /// The player starts or stops running, as the run key goes down or up.
    pub fn set_running(&mut self, on: bool) {
        if self.running != on {
            self.running = on;
            self.jot_run_key(on);
        }
    }

    /// The place whose door the player is pushing against, going up with the
    /// feet box just under it.
    pub(super) fn door_ahead(&self) -> Option<PlaceId> {
        let (x, y) = (self.x, self.y - self.tile / 4 - 1);
        let at = Pos::new(x.div_euclid(self.tile), y.div_euclid(self.tile));
        self.sim.world().places.iter().find(|p| p.indoor && p.entry == at).map(|p| p.id)
    }

    /// Walking into a door: an open public place is entered; a home or a shut
    /// place stops the player in front of it.
    pub(super) fn push_door(&mut self, place: PlaceId) {
        if !self.public_open(place) {
            if self.toast.is_none() {
                let words = match self.shut_words(place) {
                    Some(shut) => Some(shut),
                    None if self.sim.world().place(place).kind == PlaceKind::Home && self.invited(place) => Some("This is a home. E goes in.".to_string()),
                    None if self.sim.world().place(place).kind == PlaceKind::Home => Some("This is a home. E knocks, or goes in uninvited.".to_string()),
                    None => None,
                };
                if let Some(words) = words {
                    self.say_toast(words);
                }
            }
            return;
        }
        self.held = [false; 4];
        self.walked = 0;
        let cause = self.pushed;
        self.journal.open(cause);
        self.enter(place);
        self.journal.close(cause);
    }

    pub(super) fn walk(&mut self) {
        let dx = self.held[3] as i32 - self.held[2] as i32;
        let dy = self.held[1] as i32 - self.held[0] as i32;
        if dx == 0 && dy == 0 {
            self.walked = 0;
            return;
        }
        self.facing = if dy > 0 {
            Facing::Down
        } else if dy < 0 {
            Facing::Up
        } else if dx < 0 {
            Facing::Left
        } else {
            Facing::Right
        };
        // A pixel at a time, the axes apart, so the player slides along obstacles.
        let (mut moved, mut door) = (false, None);
        for _ in 0..self.walk_speed() {
            if dx != 0 && !self.blocked(self.x + dx, self.y) {
                self.x += dx;
                moved = true;
            }
            if dy != 0 && !self.blocked(self.x, self.y + dy) {
                self.y += dy;
                moved = true;
            } else if dy < 0 && self.room.is_none() {
                door = door.or(self.door_ahead());
            }
        }
        self.walked = if moved { self.walked + 1 } else { 0 };
        if let Some(place) = door {
            self.push_door(place);
        }
    }

    pub(super) fn hears(&self, who: PersonId) -> bool {
        self.with_player(who) && self.tile_of(who).steps_to(self.player_tile()) <= EARSHOT
    }

    /// True when a bubble over `who` would be heard and would not cover another.
    pub(super) fn room_to_speak(&self, who: PersonId) -> bool {
        // Bubbles of people standing together would cover each other, so one speaks at a time.
        let at = self.tile_of(who);
        let crowded = self.bubbles.iter().any(|b| b.who == who || self.tile_of(b.who).steps_to(at) < 6);
        self.hears(who) && self.bubbles.len() < 4 && !crowded && !self.talking_near(who)
    }

    /// In organic speech a resident's line exists only as an emission of `Chat`: the template
    /// voice, the legacy chat and the passing remarks are silent (their motive arrives in O03).
    pub(super) fn legacy_voice_off(&self) -> bool {
        self.life.speech_mode() == town::organic::SpeechMode::Organic
    }

    pub(super) fn say(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) {
        if self.legacy_voice_off() { return; }
        if self.hears(who) {
            let (text, named) = self.line(who, other, occasion);
            self.say_line(who, text, other.filter(|_| named));
        }
    }

    /// The limit on drawn bubbles cannot hide an audible name from memory.
    /// A person answers a gift in the player's hands: the words are written in the chat and
    /// float over their head, whatever the speech mode. Nothing in any rule reads them.
    pub(crate) fn thank(&mut self, who: PersonId, text: &str) {
        let line = self.line_at(self.sim.now(), crate::lines::Thread::Here, crate::lines::Source::Heard, Some(who), text.to_string(), None);
        self.lines.push(line);
        self.bubbles.retain(|b| b.who != who);
        self.bubbles.push(Bubble { who, text: text.to_string(), until: self.age + BUBBLE_FRAMES });
    }

    pub(super) fn say_line(&mut self, who: PersonId, text: String, named: Option<PersonId>) {
        if self.legacy_voice_off() || !self.hears(who) { return; }
        if let Some(person) = named {
            self.hear_name(person, crate::known::How::Overheard, false);
        }
        self.note_line_claim(crate::lines::Thread::Here, crate::lines::Source::Heard, Some(who), text.clone(), None);
        if self.room_to_speak(who) {
            self.bubbles.push(Bubble { who, text, until: self.age + BUBBLE_FRAMES });
        }
    }

    /// Two people talk calmly. The one who stands lower speaks first, and greets
    /// one who stands well above them by name; news from a heeded teller is
    /// repeated aloud by the listener, naming the teller.
    pub(super) fn chat_claim(&mut self, a: PersonId, b: PersonId, told: Option<&Claim>) {
        if self.legacy_voice_off() { return; }
        // A telling in view has its own bubble.
        if self.talked_now(a, b) {
            return;
        }
        let (sa, sb) = (self.soc.standing_of(a), self.soc.standing_of(b));
        let (low, high) = if sb < sa { (b, a) } else { (a, b) };
        if let Some(claim) = told.filter(|_| sa >= crate::board::HIGH) {
            let words = self.repeat_claim(b, a, claim);
            return self.say_line(b, words, Some(a));
        }
        if sa.abs_diff(sb) >= 25 {
            let seed = draw(self.sim.world().params.seed, stream::VOICE, low.0 as u64, high.0 as u64, self.sim.now().0);
            let words = phrase::greet_up(&self.names().short(high), seed);
            return self.say_line(low, words, Some(high));
        }
        self.say(low, Some(high), Occasion::Chat);
    }

    /// `who` passes on a claim they were told by `teller`, naming them.
    pub(super) fn repeat_claim(&self, who: PersonId, teller: PersonId, claim: &Claim) -> String {
        let sheet = self.soc.people[who.index()].sheet;
        let frame = phrase::Utterance { act: talk::Act::Tell, tone: talk::Tone::Plain, claim: None, evidence: Some(Evidence::Told), source: Some(teller), confidence: Unit::from_percent(80), about: None }.with_claim(claim);
        let sp = phrase::Speaker { id: who, wits: sheet.attribute(world::Attribute::Wits), warmth: sheet.attribute(world::Attribute::Warmth), tension: self.sim.tension(who) };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, who.0 as u64, 0x5245_5045, self.sim.now().0);
        phrase::say(&frame, &sp, PersonId(u32::MAX), self.sim.now().day() as u32, &self.names(), seed)
    }
}
