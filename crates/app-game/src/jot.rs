//! What the game writes into its journal: the keys, the talks and trades, the
//! deeds and who saw them, what people learn and find false, the board, what
//! the simulation drained, and the morning's snapshot. Every change of state in
//! the game is written by one of these, through `journal.rs`.

use crate::converse::{tone_name, Pick, GROUPS};
use crate::game::{Game, Target};
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId};
use know::{Heard, Told};
use overmind::{item_word, spell_frame, Deal, Done, Exchange, Note, Op, Situation};
use platform::Key;
use sim::{Happening, StoresWhy, Timed};
use talk::Act;
use world::{About, Feeling, Frame, Ref, Relation, Verb};

/// A key in the words `--keys` takes.
fn key_word(key: Key) -> &'static str {
    match key {
        Key::Up => "Up",
        Key::Down => "Down",
        Key::Left => "Left",
        Key::Right => "Right",
        Key::Confirm => "Z",
        Key::Cancel => "X",
        Key::Menu => "Tab",
        Key::Text => "Text",
        Key::Dev1 => "F1",
        Key::Dev2 => "F2",
        Key::Dev3 => "F3",
        Key::Dev4 => "F4",
        Key::Run => "Shift",
    }
}

/// An act in one token, as the operations spell it.
fn act_word(a: Act) -> String {
    a.name().replace(' ', "-")
}

/// Text with its spaces joined, so that it stays one token.
fn token(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase()
}

impl Game {
    /// Writes an event at the player's place, now.
    pub(crate) fn jot(&mut self, kind: Kind, text: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let place = Some(self.place_here());
        self.jot_at(kind, place, text, causes)
    }

    /// Writes an event at a given place, now.
    pub(crate) fn jot_at(&mut self, kind: Kind, place: Option<PlaceId>, text: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        self.journal.at = self.sim.now();
        self.journal.push(kind, place, text, causes)
    }

    /// Where a person is, for the place of an event about them: the place
    /// they are inside, or the one whose door is nearest; the player's talk place for the player.
    pub(crate) fn place_of(&self, who: PersonId) -> Option<PlaceId> {
        if who == self.player {
            return Some(self.place_here());
        }
        let b = self.sim.bodies().get(who.index())?;
        b.inside.or_else(|| Some(crate::journal::nearest(self.sim.world(), self.tile_of(who))))
    }

    /// A frame in the operations' spelling, with the journal's names.
    pub(crate) fn said(&self, c: &Frame) -> String {
        spell_frame(c, &self.log_names())
    }

    /// The `RUN` line, at the very start.
    pub(crate) fn jot_run(&mut self) {
        let now = self.sim.now();
        self.journal.begin(self.sim.world(), now);
    }

    /// The `END` line with the state hash.
    pub fn jot_end(&mut self) {
        let hash = self.hash();
        self.journal.at = self.sim.now();
        self.journal.end(hash);
    }

    // ---- keys ----

    /// Writes a key the game acts on and makes it the scope of what follows.
    pub(crate) fn key_begin(&mut self, key: Key) -> Option<EventId> {
        if !self.journal.on || !self.acts_on(key) {
            return None;
        }
        let text = format!("{} on:{}{}", key_word(key), self.screen(), if key == Key::Confirm { self.pick_word() } else { String::new() });
        let id = self.jot(Kind::Key, &text, &[]);
        self.journal.open(id);
        id
    }

    /// Writes the run key going down or up.
    pub(crate) fn jot_run_key(&mut self, down: bool) {
        if self.journal.on {
            let text = format!("Shift {} on:{}", if down { "down" } else { "up" }, self.screen());
            self.jot(Kind::Key, &text, &[]);
        }
    }

    /// True when a key pressed now does something.
    fn acts_on(&self, key: Key) -> bool {
        if self.reading.is_some() || self.inv.is_some() {
            return matches!(key, Key::Up | Key::Down | Key::Confirm | Key::Cancel | Key::Menu);
        }
        if self.conv.is_some() || self.offer.is_some() {
            return matches!(key, Key::Up | Key::Down | Key::Confirm | Key::Cancel);
        }
        match key {
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Menu | Key::Dev2 | Key::Dev3 | Key::Dev4 => true,
            Key::Confirm => self.target().is_some(),
            _ => false,
        }
    }

    /// The screen a key lands on.
    fn screen(&self) -> &'static str {
        match (&self.reading, &self.conv, &self.offer, &self.inv) {
            (Some(_), ..) => "board",
            (_, Some(c), ..) if c.trade => "trade",
            (_, Some(_), ..) => "talk",
            (_, _, Some(_), _) => "menu",
            (_, _, _, Some(_)) => "things",
            _ => "walk",
        }
    }

    /// What a confirming key chooses, as ` pick:...`.
    fn pick_word(&self) -> String {
        let pick = if let Some(i) = self.reading {
            format!("entry:{}", i + 1)
        } else if let Some(c) = &self.conv {
            self.menu().get(c.cursor).map_or("-".to_string(), |row| match row.pick {
                Pick::Topic(None) | Pick::Nothing => token(&row.label),
                pick => self.row_word(pick),
            })
        } else if let Some(m) = &self.offer {
            let offer = self.offers(m.target).get(m.cursor).map_or("-".to_string(), |o| token(o.label()));
            format!("{offer} {}", self.target_word(m.target))
        } else if let Some(i) = self.inv {
            self.inventory().get(i).map_or("-".to_string(), |&(item, _)| item_word(item).to_string())
        } else {
            self.target().map_or("-".to_string(), |t| self.target_word(t))
        };
        format!(" pick:{pick}")
    }

    /// A row of the talk's menu in one token.
    fn row_word(&self, pick: Pick) -> String {
        match pick {
            Pick::Group(g) => token(GROUPS[g].0),
            Pick::Act(a) => act_word(a),
            Pick::Topic(Some(c)) => self.said(&c),
            Pick::Tone(t) => tone_name(t).to_string(),
            Pick::Close => "close".to_string(),
            Pick::Ware(item, false) => format!("buy:{}", item_word(item)),
            Pick::Ware(item, true) => format!("sell:{}", item_word(item)),
            Pick::Bid(coins, _) => format!("coins:{coins}"),
            Pick::Town => "who-is-heeded".to_string(),
            Pick::Topic(None) | Pick::Nothing => "-".to_string(),
        }
    }

    /// What a target is, in one token.
    fn target_word(&self, t: Target) -> String {
        match t {
            Target::Person(p) => format!("target:{}", self.journal.name(p)),
            Target::Stall(at) => format!("target:stall({},{})", at.x, at.y),
            Target::Store(p) | Target::Door(p) => format!("target:door(p{})", p.0),
            Target::Board => "target:board".to_string(),
            Target::Beast(i) => format!("target:{}", self.beasts.get(i).map_or("beast", |b| match b.beast {
                overmind::Beast::Boar => "boar",
                overmind::Beast::Squirrel => "squirrel",
            })),
            Target::Exit => "target:exit".to_string(),
        }
    }

    // ---- talks and trades ----

    /// Writes one exchange: the move, who overheard, and for each mind its
    /// situation, what it found false, and the operations carried out.
    pub(crate) fn jot_exchange(&mut self, ex: &Exchange, deal: Option<Deal>) {
        if !self.journal.on {
            return;
        }
        let mv = ex.mv;
        let n = |p: PersonId| self.journal.name(p);
        let topic = mv.topic.map_or("-".to_string(), |c| self.said(&c));
        let bargain = deal.map_or(String::new(), |d| format!(" deal:{}>{} {} {} {}c", n(d.seller), n(d.buyer), item_word(d.item), d.count, d.coins));
        let text = format!("{} {} {} {} {}{}", n(mv.actor), n(mv.target), act_word(mv.act), tone_name(mv.tone), topic, bargain);
        let source = mv.topic.and_then(|c| self.journal.source(mv.actor, &c));
        let cause = self.journal.cause();
        let id = self.jot(Kind::Move, &text, &[cause, source]);
        let heard: Vec<Option<EventId>> = ex.earshot.iter().map(|&p| {
            let name = self.journal.name(p);
            self.jot(Kind::Heard, &name, &[id])
        }).collect();
        let reply = match ex.log.first() {
            Some(first) => self.jot_decision(&first.0, &ex.done, id, None),
            None => None,
        };
        for (k, (_, done)) in ex.heard.iter().enumerate() {
            if let Some((s, _)) = ex.log.get(k + 1) {
                self.jot_decision(s, done, heard.get(k).copied().flatten(), None);
            }
        }
        if let Some((s, _)) = ex.log.last().filter(|_| ex.log.len() > 1) {
            self.jot_decision(s, &ex.own, id, reply);
        }
    }

    /// One mind's decision: its situation, a refutation if it found the move
    /// false, then its operations. Gives the event of the answer it said.
    fn jot_decision(&mut self, s: &Situation, done: &[Done], cause: Option<EventId>, second: Option<EventId>) -> Option<EventId> {
        let line = s.spell(&self.log_names());
        let text = line.strip_prefix("SIT ").unwrap_or(&line).to_string();
        let sit = self.jot(Kind::Sit, &text, &[cause, second]);
        let refuted = self.jot_refutation(s, done, cause);
        let ids = self.jot_done(done, [refuted, sit]);
        done.iter().zip(ids).find(|(d, _)| matches!(d.op, Op::Say { .. })).and_then(|(_, id)| id)
    }

    /// When a decision finds a claim false, writes `REFUTED` naming the move
    /// (or the overhearing of it) and the event that gave the belief contradicting it.
    fn jot_refutation(&mut self, s: &Situation, done: &[Done], mv: Option<EventId>) -> Option<EventId> {
        // The rules catch a lie when what the mind saw belies the claim.
        let caught = done.iter().find_map(|d| match (d.op, d.note) {
            (Op::Remember { who, claim }, Note::Done) if who == s.me && claim.verb == Verb::Lie => claim.doer(),
            _ => None,
        });
        if let (Some(liar), Some(claim)) = (caught, s.mv.topic) {
            let denial = done.iter().find_map(|d| match d.op {
                Op::Say { act: Act::Deny, topic: Some(c), .. } => Some(c),
                _ => None,
            });
            let held = denial.or_else(|| s.bears.iter().find(|b| know::contradicts(&b.claim, &claim) || b.claim.belies(&claim)).map(|b| b.claim));
            return self.jot_refuted(s.me, &claim, liar, held, mv);
        }
        // A telling that the listener's own knowledge refutes.
        for d in done {
            if let (Op::Tell { to, claim, .. }, Some(Told { heard: Heard::Refuted { liar }, contradicted, .. })) = (d.op, d.told) {
                return self.jot_refuted(to, &claim, liar, contradicted.map(|b| b.claim), mv);
            }
        }
        None
    }

    /// `who` found `claim` false, knowing `held`; `liar` is who they blame.
    fn jot_refuted(&mut self, who: PersonId, claim: &Frame, liar: PersonId, held: Option<Frame>, cause: Option<EventId>) -> Option<EventId> {
        let held_word = held.map_or("-".to_string(), |h| self.said(&h));
        let text = format!("{} {} liar:{} held:{}", self.journal.name(who), self.said(claim), self.journal.name(liar), held_word);
        let source = held.and_then(|h| self.journal.source(who, &h));
        self.jot_at(Kind::Refuted, self.place_of(who), &text, &[cause, source])
    }

    /// Writes the operations carried out, each caused by `causes`, with what
    /// each telling or memory put into a mind. Dropped operations changed
    /// nothing and are left out.
    pub(crate) fn jot_done(&mut self, done: &[Done], causes: [Option<EventId>; 2]) -> Vec<Option<EventId>> {
        if !self.journal.on {
            return vec![None; done.len()];
        }
        let mut ids = Vec::with_capacity(done.len());
        for d in done {
            if d.note == Note::Dropped {
                ids.push(None);
                continue;
            }
            let text = self.op_text(d);
            let id = self.jot(Kind::Op, &text, &causes);
            match (d.op, d.told) {
                (Op::Tell { from, to, claim }, Some(t)) if t.new_belief => {
                    let how = if t.heard == Heard::Doubted { " doubted" } else { "" };
                    let from = self.journal.name(from);
                    self.jot_learnt(to, &claim, &format!("from:{from}{how}"), &[id]);
                }
                (Op::Remember { who, claim }, _) => {
                    self.jot_learnt(who, &claim, "remembers", &[id]);
                }
                _ => {}
            }
            ids.push(id);
        }
        ids
    }

    /// An operation's spelling with how it fared and the value before and after.
    fn op_text(&self, d: &Done) -> String {
        let mut text = d.op.spell(&self.log_names());
        let remark = match d.note {
            Note::Done | Note::Dropped => "",
            Note::Clamped => " clamped",
            Note::Heard(Heard::New) => " heard:new",
            Note::Heard(Heard::Known) => " heard:known",
            Note::Heard(Heard::Doubted) => " heard:doubted",
            Note::Heard(Heard::Refuted { .. }) => " heard:refuted",
        };
        text.push_str(remark);
        if let Some(c) = d.change {
            text.push_str(&format!(" [{}>{}]", c.before, c.after));
        }
        text
    }

    /// A person gained a belief; the event is noted as where they got it.
    pub(crate) fn jot_learnt(&mut self, who: PersonId, claim: &Frame, how: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let text = format!("{} {} {how}", self.journal.name(who), self.said(claim));
        let id = self.jot_at(Kind::Learnt, self.place_of(who), &text, causes);
        self.journal.set_source(who, claim, id);
        // When it merged with a fragment held before, the fuller belief has it from here too.
        if let Some(whole) = self.soc.minds.holds(who, claim).map(|b| b.claim).filter(|c| c != claim) {
            self.journal.set_source(who, &whole, id);
        }
        id
    }

    /// One person tells another a claim outside the player's talks, as news
    /// passes on; `told` is how the listener took it.
    pub(crate) fn jot_tell(&mut self, teller: PersonId, listener: PersonId, claim: &Frame, told: Told, cause: Option<EventId>) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let text = format!("{} {} tell plain {} heard:{}", self.journal.name(teller), self.journal.name(listener), self.said(claim), heard_word(told.heard));
        let source = self.journal.source(teller, claim);
        let id = self.jot_at(Kind::Move, self.place_of(teller), &text, &[cause, source]);
        match told.heard {
            Heard::Refuted { liar } => {
                self.jot_refuted(listener, claim, liar, told.contradicted.map(|b| b.claim), id);
            }
            _ if told.new_belief => {
                let from = self.journal.name(teller);
                let how = if told.heard == Heard::Doubted { " doubted" } else { "" };
                self.jot_learnt(listener, claim, &format!("from:{from}{how}"), &[id]);
            }
            _ => {}
        }
        id
    }

    /// A claim's strength in the town's talk moved outside any decision.
    pub(crate) fn jot_rumour(&mut self, claim: &Frame, by: i8, before: u8, after: u8, cause: Option<EventId>) {
        if self.journal.on {
            let text = format!("RUMOUR {} {by:+} [{before}>{after}]", self.said(claim));
            self.jot_at(Kind::Op, None, &text, &[cause]);
        }
    }

    // ---- deeds ----

    /// A deed done. A claim of a deed is noted as reported by this event, and
    /// as the source of the doer's and the one done to's own memory of it.
    pub(crate) fn jot_deed(&mut self, claim: Option<&Frame>, what: &str, cause: Option<EventId>) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let text = match claim {
            Some(c) => format!("{} {what}", self.said(c)),
            None => what.to_string(),
        };
        let id = self.jot(Kind::Deed, &text, &[cause]);
        if let (Some(&c), Some(e)) = (claim, id) {
            self.journal.deeds.push((c, e));
            for p in [c.doer(), c.done_to()].into_iter().flatten() {
                self.journal.set_source(p, &c, id);
            }
        }
        id
    }

    /// The event that reported a deed of this run, if it was one, the whole
    /// of it or a blurred part.
    pub(crate) fn deed_event(&self, claim: &Frame) -> Option<EventId> {
        self.journal.deeds.iter().rev().find(|(c, _)| c == claim || c.covers(claim)).map(|&(_, e)| e)
    }

    /// Each witness of a deed, with what they took in of it (less from the
    /// edge of sight); those who did not hold it before have it from here.
    pub(crate) fn jot_seen(&mut self, deed: Option<EventId>, w: &know::Witnessed) -> Vec<(PersonId, Option<EventId>)> {
        let mut out = Vec::new();
        if !self.journal.on {
            return out;
        }
        for (&p, took) in w.seen.iter().zip(&w.took) {
            let new = w.newly.contains(&p);
            let text = format!("{} {}{}", self.journal.name(p), self.said(took), if new { "" } else { " knew" });
            let id = self.jot_at(Kind::Seen, self.place_of(p), &text, &[deed]);
            if new {
                self.journal.set_source(p, took, id);
            }
            out.push((p, id));
        }
        out
    }

    /// A person entering or leaving a place.
    pub(crate) fn jot_go(&mut self, who: PersonId, into: bool, place: PlaceId, cause: Option<EventId>) {
        if self.journal.on {
            let text = format!("{} {}:p{}", self.journal.name(who), if into { "in" } else { "out" }, place.0);
            self.jot_at(Kind::Go, Some(place), &text, &[cause]);
        }
    }

    // ---- what the simulation drained ----

    /// Writes one happening the simulation reported, at its own time. Gives its event.
    pub(crate) fn jot_happening(&mut self, t: &Timed) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        self.journal.at = t.at;
        let world = self.sim.world();
        let by = match t.what {
            Happening::Stores { why: StoresWhy::Gift, .. } => self.journal.awaited("stores"),
            Happening::Shock { .. } => self.journal.awaited("shock"),
            Happening::TroubleEnded { .. } => self.journal.awaited("ended"),
            _ => None,
        };
        let id = self.journal.happening(&t.what, world, by);
        if let (Happening::Incident { kind, at }, Some(e)) = (t.what, id) {
            let place = crate::board::nearest_place(self.sim.world(), at, None);
            let what = self.incident_code(kind, place);
            let claim = world::social::incident(what, place, self.sim.now().day() as u32);
            self.journal.incidents.push((claim, e));
        }
        id
    }

    // ---- the morning ----

    /// The snapshot: the town, each person, and each pair who are not strangers.
    pub(crate) fn jot_snapshot(&mut self) {
        if !self.journal.on {
            return;
        }
        let top: Vec<String> = self.soc.ranked().into_iter().filter(|&p| p != self.player).take(5).map(|p| self.journal.name(p)).collect();
        let office = self.soc.office().map_or("-".to_string(), |p| self.journal.name(p));
        let text = format!("{} top:{} office:{}", crate::journal::Journal::town_line(&self.sim), top.join(","), office);
        self.journal.snap = self.jot_at(Kind::Snap, None, &text, &[]);
        let people = self.player.0 + 1;
        for i in 0..people {
            let who = PersonId(i);
            let body = if who == self.player {
                let t = self.player_tension;
                let at = self.room_place().map_or_else(|| format!("out:{},{}", self.spot().x, self.spot().y), |p| format!("in:p{}", p.0));
                let p = crate::journal::pct;
                format!("you {at} tension:{}/{}/{}", p(t.anxiety), p(t.irritability), p(t.suspicion))
            } else {
                self.journal.body_line(&self.sim, who)
            };
            let goods = &self.soc.goods[who.index()];
            let text = format!("{body} health:{} coins:{} beliefs:{}", self.soc.health[who.index()], goods.coins, self.soc.minds.beliefs(who).len());
            self.jot_at(Kind::Snap, None, &text, &[]);
        }
        for a in 0..people {
            for b in (0..people).filter(|&b| b != a) {
                let r = self.soc.minds.relation(PersonId(a), PersonId(b));
                if r != Relation::STRANGER {
                    let text = format!("rel:{}>{} {}/{}/{}", self.journal.name(PersonId(a)), self.journal.name(PersonId(b)), r.familiarity, r.liking, r.trust);
                    self.jot_at(Kind::Snap, None, &text, &[]);
                }
            }
        }
    }

    /// The event a claim on the board reports: the deed, the incident or the
    /// quarrel of this run, the trouble, whoever first learnt it, or this
    /// morning's snapshot for what the town has long said.
    fn claim_cause(&self, c: &Frame) -> Option<EventId> {
        let j = &self.journal;
        if let Some(e) = self.deed_event(c) {
            return Some(e);
        }
        if let Some(&(_, e)) = j.incidents.iter().rev().find(|(i, _)| i == c) {
            return Some(e);
        }
        if let (Some(Feeling::Contempt), Some(who), Some(toward)) = (c.feeling(), c.doer(), c.done_to()) {
            if let Some(&(_, e)) = j.quarrels.iter().rev().find(|(q, _)| *q == (who, toward)) {
                return Some(e);
            }
        }
        if c.verb == Verb::Ruin && matches!(c.agent, Ref::Beast(_)) && j.trouble.is_some() && self.sim.trouble().is_some() {
            return j.trouble;
        }
        j.anyone_source(c).or(j.snap)
    }

    /// Today's board, one line an entry, each naming what it reports.
    pub(crate) fn jot_board(&mut self) {
        if !self.journal.on {
            return;
        }
        self.journal.board.clear();
        for i in 0..self.board.notes.len() {
            let note = self.board.notes[i].clone();
            let cause = note.claim.as_ref().map_or(self.journal.snap, |c| self.claim_cause(c));
            let about = note.claim.map_or("-".to_string(), |c| self.said(&c));
            let text = format!("{} about:{about} says:{}", i + 1, note.text);
            let id = self.jot_at(Kind::Board, None, &text, &[cause]);
            self.journal.board.push(id.unwrap_or(EventId(0)));
        }
    }

    /// The event of a board entry, by its index.
    pub(crate) fn board_event(&self, i: usize) -> Option<EventId> {
        self.journal.board.get(i).copied().filter(|_| self.journal.on)
    }
}

/// How a listener took a telling, in one word.
fn heard_word(h: Heard) -> &'static str {
    match h {
        Heard::New => "new",
        Heard::Known => "known",
        Heard::Doubted => "doubted",
        Heard::Refuted { .. } => "refuted",
    }
}
