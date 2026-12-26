//! The frame step of the game: the world's step, the settled frame, catching up the town, fading and the state hash.

use super::*;

/// How far the world's part of a frame came.
enum Stepped {
    /// The simulation rate is zero: the world did not move.
    Stood,
    /// The town did not finish its advance: the frame ends here.
    Unfinished,
    Ran,
}

impl Game {
    /// Advances the session by one frame.
    pub fn step(&mut self) {
        self.side.tick(&self.lines);
        if self.winter_finished() { return; }
        self.serve_before_world();
        // The world waits while the player chooses or looks at their things. While a talk
        // is open it goes on at the talk's pace and the player stands (packet LIVE).
        // A talk face to face goes at the same pace.
        let talking = self.busy() || self.say.face.is_some();
        if talking {
            if !self.talk_due() {
                return;
            }
        } else {
            self.follow_route();
            self.walk();
        }
        // The developer's simulation rate: at zero the world stands still; the player and the frame do not.
        let rate = self.speeds.of(crate::speeds::Rate::Simulation);
        let seconds = if talking { rate } else { self.due_seconds(rate) };
        let world = if rate > 0 && seconds == 0 { self.step_between_seconds() } else { self.step_world(seconds, talking) };
        match world {
            Stepped::Stood => self.settle_frame(),
            Stepped::Unfinished => {}
            Stepped::Ran => self.serve_after_world(),
        }
    }

    /// The game seconds this step owes the town: the world's time scale, times fast time and the developer's rate, a
    /// sixtieth of it a step. What does not make a whole second stays owed.
    fn due_seconds(&mut self, rate: u32) -> u32 {
        self.clock_owed += u32::from(self.sim.world().params.tempo.time_scale) * self.pace * rate;
        let seconds = self.clock_owed / STEPS_PER_SECOND;
        self.clock_owed %= STEPS_PER_SECOND;
        seconds
    }

    /// The frame's counters and what the interface does before the world moves: places learnt, hints and the open talk.
    fn serve_before_world(&mut self) {
        self.age += 1;
        if self.age.is_multiple_of(u64::from(self.speeds.of(crate::speeds::Rate::Animation))) {
            self.anim += 1;
        }
        self.refresh_known();
        crate::side::learn_places(self);
        crate::hints::check(self);
        // A talk that ended, or that the bell cut short, lets the person addressed go.
        self.keep_talk();
    }

    /// The world's part of a frame: `seconds` of game time, none when time stands. It reads nothing of what the
    /// interface is doing; `talking` says that the time runs at the pace of a talk, which is then watched.
    fn step_world(&mut self, seconds: u32, talking: bool) -> Stepped {
        if seconds == 0 {
            return Stepped::Stood;
        }
        self.before_the_town();
        if !town::advance(self, seconds) { return Stepped::Unfinished; }
        if talking {
            self.watch_talk();
        }
        crate::wild::roam(self, seconds);
        self.after_the_town();
        Stepped::Ran
    }

    /// A step that owes the town no whole second yet: the world is not stopped, only its clock and its beasts wait.
    fn step_between_seconds(&mut self) -> Stepped {
        self.before_the_town();
        self.after_the_town();
        Stepped::Ran
    }

    /// What a step does about the player before the town moves: who is in reach, what is heard, where the town looks.
    fn before_the_town(&mut self) {
        self.keep_group_reach();
        self.hear_step();
        self.life.move_focus(self.street_tile());
    }

    /// What a step does about the player after the town moved.
    fn after_the_town(&mut self) {
        self.keep_group_reach();
        self.carry_home();
        self.hear_step();
        self.neighbour_approach();
    }

    /// What the interface does after the world has moved: the chat's pulse, a passing word, and the frame's end.
    fn serve_after_world(&mut self) {
        crate::side::say::pulse(self);

        if self.age.is_multiple_of(PASSING_EVERY) && !self.legacy_voice_off() {
            let near: Vec<PersonId> = (0..self.sim.bodies().len() as u32)
                .map(PersonId)
                .filter(|&who| self.hears(who))
                .collect();
            if !near.is_empty() {
                let seed = self.sim.world().params.seed;
                let pick = draw_below(seed, stream::VOICE, self.age, 0, self.sim.now().0, near.len() as u32);
                self.say(near[pick as usize], None, Occasion::Passing);
            }
        }
        self.settle_frame();
    }

    /// What ends a frame whatever the world did: bubbles, marks and the toast run out by the frame count.
    pub(super) fn settle_frame(&mut self) {
        let age = self.age;
        self.bubbles.retain(|b| b.until > age);
        self.marks.retain(|m| m.1 > age);
        if self.toast.as_ref().is_some_and(|t| t.1 <= age) {
            self.toast = None;
        }
    }

    /// Advance the town without letting an absent or unconscious player observe it.
    pub(crate) fn catch_up_town(&mut self, seconds: u32) -> bool {
        self.observing = false;
        self.sim.clear_player();
        let finished = town::advance(self, seconds);
        self.sim.set_player(self.x, self.y, self.floor);
        self.observing = true;
        finished
    }

    /// The town lives `days` before the player comes (decision 433): it acts, meets, learns and forgets as ever, no line is
    /// worded, and the player's first day is the one after.
    pub(crate) fn live_unseen(&mut self, days: u32) {
        self.life.set_mute(true);
        self.catch_up_town(days * GameTime::DAY as u32);
        self.life.set_mute(false);
        self.sim.count_from_today();
    }

    /// Resolve pending events before any later change of context.
    pub(crate) fn prejot(&mut self) {
        let mut happenings = std::mem::take(&mut self.happenings);
        self.sim.drain_timed(&mut happenings);
        for timed in happenings.drain(..) {
            let event = self.jot_happening(&timed);
            if self.observing {
                self.learn_from(timed.what, event);
            }
            let told = self.town_step(&timed, event);
            if !self.observing {
                continue;
            }
            match timed.what {
                Happening::Talk { a, b, heated: true } => self.say(a, Some(b), Occasion::Quarrel),
                Happening::Talk { a, b, heated: false } => match told {
                    Some((speaker, claim)) => self.chat_claim(speaker, if speaker == a { b } else { a }, Some(&claim)),
                    None => self.chat_claim(a, b, None),
                },
                Happening::Startle { who } => self.say(who, None, Occasion::Startled),
                Happening::News { from, to, .. } => self.say(from, Some(to), Occasion::Rumour),
                _ => {}
            }
        }
        self.happenings = happenings;
    }

    /// The player's tension settles toward rest with time, a game minute at a time,
    /// by half in an hour.
    pub(super) fn fade(&mut self) {
        let now = self.sim.now();
        let passed = now.since(self.faded);
        if passed < GameTime::MINUTE {
            return;
        }
        let t = &mut self.player_tension;
        let half = GameTime::HOUR;
        t.anxiety = decay_toward(t.anxiety, PLAYER_REST.anxiety, passed, half);
        t.irritability = decay_toward(t.irritability, PLAYER_REST.irritability, passed, half);
        t.suspicion = decay_toward(t.suspicion, PLAYER_REST.suspicion, passed, half);
        self.faded = now;
    }

    /// A hash of the session's state.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.bytes(b"session-v3").u64(town::domain_hash(&self.sim, &self.soc, &self.life, &self.board)).i32(self.x).i32(self.y).u64(self.age);
        h.u32(self.pace).u32(self.clock_owed).u8(self.facing as u8).u8(self.running as u8).u64(self.faded.0);
        for key in self.held { h.u8(key as u8); }
        // The word before the board's cursor held the old full-screen book's cursor (shut:
        // u64::MAX) and the last word its scroll (0). Both stay as constants, so that the
        // digests of the baseline are unchanged.
        h.u64(u64::MAX).u64(self.reading.map_or(u64::MAX, |v| v as u64));
        h.u64(self.board_tab as u64).u64(self.book.section as u64).u64(0);
        for d in &self.ground {
            h.u32(d.floor.place().map_or(u32::MAX, |p| p.0)).u8(d.floor.level() as u8).i32(d.x).i32(d.y).u8(d.item as u8);
        }
        h.u8(self.offer.is_some() as u8);
        if let Some(menu) = &self.offer {
            h.u64(menu.cursor as u64);
            match menu.target {
                Target::Person(p) => h.u8(0).u32(p.0),
                Target::Stall(p) => h.u8(1).i32(p.x).i32(p.y),
                Target::Store(p) => h.u8(2).u32(p.0),
                Target::Board => h.u8(3),
                Target::Beast(k) => h.u8(4).u64(k as u64),
                Target::Door(p) => h.u8(5).u32(p.0),
                Target::Exit => h.u8(6),
                Target::Object(p) => h.u8(7).i32(p.x).i32(p.y),
                Target::Fixture(f) => h.u8(8).u32(f.place.0).u8(f.level as u8).u64(f.nr as u64),
            };
        }
        let t = self.player_tension;
        h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0);
        h.u8(self.conv.is_some() as u8);
        if let Some(c) = &self.conv {
            h.u32(c.who.0).u8(c.stage as u8).u64(c.cursor as u64).u64(c.group as u64);
            h.u8(c.act as u8).u8(c.trade as u8).u8(c.town as u8).u32(c.request.unwrap_or(u32::MAX));
            h.u32(c.group_id.unwrap_or(u32::MAX))
                .u32(c.group_target.map_or(u32::MAX, |p| p.0))
                .u8(c.group_claim.is_some() as u8);
            if let Some(claim) = &c.group_claim { claim.hash_into(&mut h); }
            h.u8(c.reply.map_or(u8::MAX, |a| a as u8)).u8(c.topic.is_some() as u8);
            if let Some(f) = &c.topic { f.hash_into(&mut h); }
            c.talk.hash_into(&mut h);
            h.u8(c.deal.is_some() as u8);
            if let Some(d) = c.deal {
                h.u32(d.seller.0).u32(d.buyer.0).u8(d.item as u8).u32(d.count as u32).u32(d.coins);
            }
            h.bytes(c.line.as_bytes()).bytes(c.said.as_bytes());
        }
        h.u32(self.listening_group.unwrap_or(u32::MAX)).u32(self.group_lines.len() as u32);
        for line in &self.group_lines {
            h.u32(line.id).u32(line.from.0).u32(line.to.0).u8(line.private as u8)
                .bytes(line.text.as_bytes());
            line.claim.hash_into(&mut h);
        }
        for b in &self.bubbles {
            h.u32(b.who.index() as u32).u64(b.until).bytes(b.text.as_bytes());
        }
        for n in &self.board.notes {
            h.bytes(n.text.as_bytes()).u8(n.read as u8);
        }
        for b in &self.beasts {
            h.i32(b.at.x).i32(b.at.y).u8(b.alive as u8);
        }
        h.u32(self.strikes).u32(self.ended.unwrap_or(u32::MAX)).u8(self.carrying.is_some() as u8);
        h.u32(self.room_place().map_or(u32::MAX, |p| p.0)).u8(self.floor.level() as u8);
        if let Some((deed, until)) = &self.carrying {
            claims::of_deed(&deed).hash_into(&mut h);
            h.i32(deed.at.x).i32(deed.at.y).u64(until.0);
        }
        self.known.hash_into(&mut h);
        h.u64(self.board.size as u64);
        h.u64(self.sim.pending_hash());
        self.pointer.hash_into(&mut h);
        self.hearing.hash_into(&mut h);
        if let Some(w) = &self.winter { w.hash_into(&mut h); }
        h.u8(self.climbed as u8).u64(self.took.len() as u64);
        for &crate::tasks::Took { task, wage, gave_back } in &self.took {
            h.u32(task).u32(wage).u8(gave_back as u8);
        }
        // The chain has no hash of its own; its debug form holds every field of it.
        h.bytes(format!("{:?}", self.chain).as_bytes());
        h.finish()
    }
}

#[cfg(test)]
mod tests;
