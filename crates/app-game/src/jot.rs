//! What the game writes into its journal: the keys, the talks and trades, the
//! deeds and who saw them, what people learn and find false, the board, what
//! the simulation drained, and the morning's snapshot. Every change of state in
//! the game is written by one of these, through `journal.rs`.

use crate::converse::{tone_name, Pick, GROUPS};
use crate::game::{Game, Target};
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId};
use know::{Heard, Told};
use crate::reads;
use know::claim::Claim;
#[cfg(test)]
use overmind::claim_of;
use overmind::{item_word, spell_claim, Deal, Done, Exchange, Note, Op, Situation};
use platform::Key;
use sim::{Happening, StoresWhy, Timed};
use talk::{Act, Move};
use world::Relation;
#[cfg(test)]
use world::Gist;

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
        Key::WalkUp => "W",
        Key::WalkDown => "S",
        Key::WalkLeft => "A",
        Key::WalkRight => "D",
        Key::Act => "E",
        Key::Talk => "T",
        Key::Page(0) => "Page:0",
        Key::Page(1) => "Page:1",
        Key::Page(2) => "Page:2",
        Key::Page(3) => "Page:3",
        Key::Page(4) => "Page:4",
        Key::Page(5) => "Page:5",
        Key::Page(_) => "Page:6",
        Key::Hints => "H",
        Key::Fold => "V",
        Key::Dev1 => "F1",
        Key::Dev2 => "F2",
        Key::Dev3 => "F3",
        Key::Dev4 => "F4",
        Key::Run => "Shift",
        Key::Backspace => "Backspace",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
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
    #[cfg(test)]
    pub(crate) fn said(&self, c: &Gist) -> String {
        self.said_claim(&claim_of(c))
    }

    /// `said`, on a claim.
    pub(crate) fn said_claim(&self, c: &Claim) -> String {
        spell_claim(c, &self.log_names())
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
        // While the free line has the keys they are its own (side/say.rs): no key is a world key.
        // The chronicle has no kind for a sent line (`UtteranceAudit` is a research audit), so none is written.
        if !self.journal.on || self.typing() || !self.acts_on(key) {
            return None;
        }
        let text = format!("{} on:{}{}", key_word(key), self.screen(), if matches!(key, Key::Confirm | Key::Act) { self.pick_word() } else { String::new() });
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
        let key = key.plain();
        if matches!(key, Key::Hints) { return false; }
        if self.winter_cursor().is_some() { return matches!(key, Key::Up | Key::Down | Key::Confirm | Key::Cancel | Key::Menu); }
        if self.reading.is_some() {
            return matches!(key, Key::Up | Key::Down | Key::Confirm | Key::Cancel | Key::Menu);
        }
        if self.conv.is_some() || self.offer.is_some() {
            return matches!(key, Key::Up | Key::Down | Key::Confirm | Key::Cancel);
        }
        match key {
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Menu | Key::Dev2 | Key::Dev3 | Key::Dev4 => true,
            Key::Confirm => self.target().is_some(),
            Key::Talk => self.nearest().is_some(),
            Key::Page(_) => self.winter.is_none(),
            _ => false,
        }
    }

    /// The screen a key lands on.
    fn screen(&self) -> &'static str {
        if self.winter_cursor().is_some() { return "winter"; }
        let book = self.focus.holder() == crate::focus::Holder::Book;
        match (&self.reading, &self.conv, &self.offer) {
            (Some(_), ..) => "board",
            (_, Some(c), _) if c.trade => "trade",
            (_, Some(_), _) => "talk",
            (_, _, Some(_)) => "menu",
            _ if book => ["things", "self", "requests", "journal", "people", "gear", "map"][self.book.section.min(6)],
            _ => "walk",
        }
    }

    /// The screen a mouse act lands on, in the chronicle's word.
    pub(crate) fn screen_word(&self) -> &'static str {
        self.screen()
    }

    /// What a confirming key chooses, as ` pick:...`.
    fn pick_word(&self) -> String {
        // Enter in the free line goes to the addressee chosen in side/say.rs, never to the target in front.
        if self.typing() {
            return String::new();
        }
        let pick = if let Some(i) = self.winter_cursor() {
            self.winter_rows().get(i).map_or_else(|| "-".into(), |r| r.0.into())
        } else if let Some(i) = self.reading {
            format!("entry:{}", i + 1)
        } else if let Some(c) = &self.conv {
            self.menu().get(c.cursor).map_or("-".to_string(), |row| match &row.pick {
                Pick::Topic(None) | Pick::Nothing => token(&row.label),
                pick => self.row_word(pick),
            })
        } else if let Some(m) = &self.offer {
            let offer = self.offers(m.target).get(m.cursor).map_or("-".to_string(), |o| token(o.label()));
            format!("{offer} {}", self.target_word(m.target))
        } else if self.focus.holder() == crate::focus::Holder::Book && self.book.section == 0 {
            self.inventory().get(self.focus.row).map_or("-".to_string(), |&(item, _)| item_word(item).to_string())
        } else {
            self.target().map_or("-".to_string(), |t| self.target_word(t))
        };
        format!(" pick:{pick}")
    }

    /// A row of the talk's menu in one token.
    fn row_word(&self, pick: &Pick) -> String {
        match pick {
            Pick::Group(g) => token(GROUPS[*g].0),
            Pick::Act(a) => act_word(*a),
            Pick::Topic(Some(c)) => self.said_claim(c),
            Pick::Tone(t) => tone_name(*t).to_string(),
            Pick::Close => "close".to_string(),
            Pick::Ware(item, false) => format!("buy:{}", item_word(*item)),
            Pick::Ware(item, true) => format!("sell:{}", item_word(*item)),
            Pick::Bid(coins, _) => format!("coins:{coins}"),
            Pick::Town => "who-is-heeded".to_string(),
            Pick::Request(id) => format!("request:r{id}"),
            Pick::TakeUp(coins) => format!("take-up:{coins}"),
            Pick::Accept => "accept".to_string(),
            Pick::Listen => "listen-group".to_string(),
            Pick::JoinGroup => "join-group".to_string(),
            Pick::GroupTarget(who) => format!("address:{}", self.journal.name(*who)),
            Pick::GroupClaim(claim) => self.said_claim(claim),
            Pick::SharePrivate => "share-private".to_string(),
            Pick::SharePublic => "share-public".to_string(),
            Pick::LeaveGroup => "leave-group".to_string(),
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
            Target::Object(at) => format!("target:object({},{})", at.x, at.y),
        }
    }

    // ---- talks and trades ----

    /// Writes one exchange: the move, who overheard, and for each mind its
    /// situation, what it found false, and the operations carried out.
    pub(crate) fn jot_exchange(&mut self, ex: &Exchange, deal: Option<Deal>) {
        if !self.journal.on {
            return;
        }
        let mv = &ex.mv;
        let n = |p: PersonId| self.journal.name(p);
        let topic_claim = mv.claim();
        let topic = topic_claim.as_ref().map_or("-".to_string(), |c| self.said_claim(c));
        let bargain = deal.map_or(String::new(), |d| format!(" deal:{}>{} {} {} {}c", n(d.seller), n(d.buyer), item_word(d.item), d.count, d.coins));
        let said = self.move_words(mv, deal);
        let text = format!("{} {} {} {} {}{}{said}", n(mv.actor), n(mv.target), act_word(mv.act), tone_name(mv.tone), topic, bargain);
        let source = topic_claim.as_ref().and_then(|c| self.journal.source_claim(mv.actor, c));
        let cause = self.journal.cause();
        let id = self.jot(Kind::Move, &text, &[cause, source]);
        // A person who leaves the talk later names the player's latest line as the cause.
        if let Some(e) = id.filter(|_| mv.actor == self.player) {
            self.journal.talks.retain(|t| t.0 != mv.target);
            self.journal.talks.push((mv.target, e));
        }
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

    /// The sentence a move is said in, as the line of the move carries it: the
    /// bargain's words for a deal, else the words of the act about its topic.
    fn move_words(&self, mv: &Move, deal: Option<Deal>) -> String {
        let words = match deal {
            Some(d) => self.trade_words(mv.actor, if d.buyer == mv.actor { Act::Request } else { Act::Offer }, mv.tone, &d),
            None => {
                let (claim, about) = match mv.claim() {
                    Some(c) if reads::feeling_of(c, mv.target) => (None, reads::done_to(c)),
                    other => (other, None),
                };
                self.words_claim(mv.actor, mv.target, mv.act, mv.tone, claim, about)
            }
        };
        crate::journal::quoted(&words)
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
        let caught = done.iter().find_map(|d| match (&d.op, d.note, d.op.claim_ref()) {
            (&Op::Remember { who, .. }, Note::Done, Some(claim)) if who == s.me && reads::is_lie(claim) => reads::doer(claim),
            _ => None,
        });
        if let (Some(liar), Some(claim)) = (caught, s.mv.claim()) {
            let denial = done.iter().find_map(|d| match d.op {
                Op::Say { act: Act::Deny, topic: Some(_), .. } => d.op.claim(),
                _ => None,
            });
            let held = denial.or_else(|| {
                s.bears.iter().map(|b| b.claim.clone()).find(|b| know::contradicts_claims(b, claim) || reads::belies(b, claim))
            });
            return self.jot_refuted_claim(s.me, claim, liar, held.as_ref(), mv);
        }
        // A telling that the listener's own knowledge refutes.
        for d in done {
            if let (&Op::Tell { to, .. }, Some(Told { heard: Heard::Refuted { liar }, contradicted, .. })) = (&d.op, d.told.clone()) {
                let claim = d.op.claim().expect("a telling carries a claim");
                let held = contradicted.map(|b| b.claim);
                return self.jot_refuted_claim(to, &claim, liar, held.as_ref(), mv);
            }
        }
        None
    }

    /// `who` found `claim` false, knowing `held`; `liar` is who they blame.
    #[cfg(test)]
    pub(crate) fn jot_refuted(&mut self, who: PersonId, claim: &Gist, liar: PersonId, held: Option<Gist>, cause: Option<EventId>) -> Option<EventId> {
        self.jot_refuted_claim(who, &claim_of(claim), liar, held.as_ref().map(claim_of).as_ref(), cause)
    }

    /// `jot_refuted`, on claims.
    pub(crate) fn jot_refuted_claim(&mut self, who: PersonId, claim: &Claim, liar: PersonId, held: Option<&Claim>, cause: Option<EventId>) -> Option<EventId> {
        self.journal.at = self.sim.now();
        let place = self.place_of(who);
        self.journal.refuted_claim(who, claim, liar, held, place, cause)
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
            match (&d.op, d.told.clone()) {
                (&Op::Tell { from, to, .. }, Some(t)) if t.new_belief => {
                    let how = if t.heard == Heard::Doubted { " doubted" } else { "" };
                    let from = self.journal.name(from);
                    if let Some(claim) = d.op.claim() {
                        self.jot_learnt_claim(to, &claim, &format!("from:{from}{how}"), &[id]);
                    }
                }
                (&Op::Remember { who, .. }, _) => {
                    if let Some(claim) = d.op.claim() {
                        self.jot_learnt_claim(who, &claim, "remembers", &[id]);
                    }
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
    #[cfg(test)]
    pub(crate) fn jot_learnt(&mut self, who: PersonId, claim: &Gist, how: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        self.jot_learnt_claim(who, &claim_of(claim), how, causes)
    }

    /// `jot_learnt`, on a claim.
    pub(crate) fn jot_learnt_claim(&mut self, who: PersonId, claim: &Claim, how: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let whole = self.soc.minds.held(who, claim).map(|h| h.claim.clone());
        let place = self.place_of(who);
        self.journal.at = self.sim.now();
        self.journal.learnt_claim(who, claim, whole.as_ref(), how, place, causes)
    }

    /// One person tells another a claim outside the player's talks, as news
    /// passes on; `told` is how the listener took it.
    #[cfg(test)]
    pub(crate) fn jot_tell(&mut self, teller: PersonId, listener: PersonId, claim: &Gist, told: Told, cause: Option<EventId>) -> Option<EventId> {
        self.jot_tell_claim(teller, listener, &claim_of(claim), told, cause)
    }

    /// `jot_tell`, on a claim.
    pub(crate) fn jot_tell_claim(&mut self, teller: PersonId, listener: PersonId, claim: &Claim, told: Told, cause: Option<EventId>) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let whole = self.soc.minds.held(listener, claim).map(|h| h.claim.clone()).filter(|c| c != claim);
        let place = self.place_of(teller);
        self.journal.at = self.sim.now();
        self.journal.tell_claim(teller, listener, claim, told, whole.as_ref(), place, [cause, None])
    }

    /// A claim's strength in the town's talk moved outside any decision.
    #[cfg(test)]
    pub(crate) fn jot_rumour(&mut self, claim: &Gist, by: i8, before: u8, after: u8, cause: Option<EventId>) {
        self.jot_rumour_claim(&claim_of(claim), by, before, after, cause);
    }

    /// `jot_rumour`, on a claim.
    pub(crate) fn jot_rumour_claim(&mut self, claim: &Claim, by: i8, before: u8, after: u8, cause: Option<EventId>) {
        if self.journal.on {
            self.journal.at = self.sim.now();
            self.journal.rumour_claim(claim, by, before, after, cause);
        }
    }

    // ---- deeds ----

    /// A deed done. A claim of a deed is noted as reported by this event, and
    /// as the source of the doer's and the one done to's own memory of it.
    #[cfg(test)]
    pub(crate) fn jot_deed(&mut self, claim: Option<&Gist>, what: &str, cause: Option<EventId>) -> Option<EventId> {
        let claim = claim.map(claim_of);
        self.jot_deed_claim(claim.as_ref(), what, cause)
    }

    /// `jot_deed`, on a claim. The journal still keeps the deed as the frame it was written with.
    pub(crate) fn jot_deed_claim(&mut self, claim: Option<&Claim>, what: &str, cause: Option<EventId>) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let text = match claim {
            Some(c) => format!("{} {what}", self.said_claim(c)),
            None => what.to_string(),
        };
        let id = self.jot(Kind::Deed, &text, &[cause]);
        if let (Some(c), Some(e)) = (claim, id) {
            self.journal.deeds.push((c.clone(), e));
            for p in [reads::doer(c), reads::done_to(c)].into_iter().flatten() {
                self.journal.set_source_claim(p, c, id);
            }
        }
        id
    }

    /// The event that reported a deed of this run, if it was one, the whole
    /// of it or a blurred part.
    #[cfg(test)]
    pub(crate) fn deed_event(&self, claim: &Gist) -> Option<EventId> {
        self.deed_event_claim(&claim_of(claim))
    }

    /// `deed_event`, on a claim.
    pub(crate) fn deed_event_claim(&self, claim: &Claim) -> Option<EventId> {
        self.journal.deed_event_claim(claim)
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
            let text = format!("{} {}{}", self.journal.name(p), self.said_claim(took), if new { "" } else { " knew" });
            let id = self.jot_at(Kind::Seen, self.place_of(p), &text, &[deed]);
            if new {
                self.journal.set_source_claim(p, took, id);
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
        let by = match t.what {
            Happening::Stores { why: StoresWhy::Gift, .. } => self.journal.awaited("stores"),
            Happening::Shock { .. } => self.journal.awaited("shock"),
            Happening::TroubleEnded { .. } => self.journal.awaited("ended"),
            _ => None,
        };
        self.journal.timed_happening(t, &self.sim, by)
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
            let text = format!("{body} health:{} coins:{} beliefs:{}", self.soc.health[who.index()], self.life.coins(&self.soc, who), self.soc.minds.held_of(who).len());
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

    /// The event that put up a board entry, by its index on the board.
    pub(crate) fn board_event(&self, i: usize) -> Option<EventId> {
        let id = self.board.notes.get(i)?.id;
        self.journal.entry_event(id).filter(|_| self.journal.on)
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::journal::Journal;
    use kernel::Unit;
    use know::{Heard, Told};
    use world::social::{asks_feeling, deed};
    use know::fx::Belief;
    use world::{beast, Evidence, Params, Who, Stuff, Moment, Site};

    const DEMO: Params = Params { seed: 2, size: 44, people: 16, scenario: world::Scenario::Town };

    fn noon() -> Game {
        let mut g = Game::start(&DEMO, 32, Journal::on("test"));
        g.sim.advance(6 * 3600);
        g.prejot();
        g
    }

    /// Journal lines so far that are keys.
    fn key_lines(g: &Game) -> Vec<String> {
        g.journal.lines_from(0).iter().filter(|l| l.contains("KEY")).cloned().collect()
    }

    /// Letters typed in the free line are not world keys: the journal writes none of them, nor the Enter that sends.
    #[test]
    fn a_typed_line_writes_no_walking_keys() {
        let mut g = noon();
        g.enable_living();
        g.open_line();
        assert!(g.typing());
        let before = key_lines(&g).len();
        for k in [Key::WalkUp, Key::Act, Key::WalkLeft, Key::Talk, Key::Up, Key::Page(6), Key::Confirm] {
            g.key(k, true);
            g.key(k, false);
        }
        g.typed('h');
        g.typed('i');
        assert_eq!(key_lines(&g).len(), before, "{:?}", key_lines(&g));
        assert!(!key_lines(&g).iter().any(|l| l.contains("on:walk") && l.contains("pick:")), "no pick while typing");
    }

    /// The two last pages have their own words.
    #[test]
    fn the_last_two_pages_are_told_apart() {
        assert_eq!(key_word(Key::Page(5)), "Page:5");
        assert_eq!(key_word(Key::Page(6)), "Page:6");
    }

    /// Frames the game writes about: deeds whole and blurred, a feeling, a question, a lie.
    fn set(me: PersonId, other: PersonId) -> Vec<Gist> {
        let place = kernel::PlaceId(2);
        let mut out = vec![
            deed("Kill", me, Who::Beast(beast::BOAR), Stuff::None, place, 3),
            deed("Give", me, Who::Person(other), Stuff::Item(world::items::Item::Meat as u8), place, 4),
            deed("Insult", other, Who::Person(me), Stuff::None, place, 5),
            asks_feeling(me, other),
            Gist::new("Lie").agent(Who::Person(other)).patient(Who::Person(me)).on(Moment::Day(2)),
            Gist::new("Ruin").agent(Who::Beast(beast::BOAR)).thing(Stuff::Fields).on(Moment::Day(6)),
        ];
        let blurred: Vec<Gist> = out.iter().take(3).map(|f| Gist { place: Site::Unknown, ..*f }).collect();
        out.extend(blurred);
        out
    }

    fn told(heard: Heard, claim: Gist) -> Told {
        let b = Belief { claim, confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: kernel::GameTime(0), worn: 0 };
        Told { heard, new_belief: matches!(heard, Heard::New | Heard::Doubted), contradicted: matches!(heard, Heard::Doubted | Heard::Refuted { .. }).then_some(b.into()) }
    }

    /// Each twin writes what its frame form writes: the same lines, the same sources, the same
    /// deeds, over deeds whole and blurred, with beliefs held and not held.
    #[test]
    fn each_twin_equals_its_frame_form() {
        let mut old = noon();
        let mut new = noon();
        let (a, b) = (PersonId(1), PersonId(2));
        let fs = set(a, b);
        for (i, f) in fs.iter().enumerate() {
            let c = claim_of(f);
            assert_eq!(old.said(f), new.said_claim(&c));
            if i % 2 == 0 {
                for g in [&mut old, &mut new] {
                    let belief = Belief { claim: *f, confidence: Unit::from_percent(80), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
                    g.soc.minds.learn(b, belief);
                }
            }
            let (e1, e2) = (old.jot_deed(Some(f), "at:1,1", None), new.jot_deed_claim(Some(&c), "at:1,1", None));
            assert_eq!(e1, e2);
            assert_eq!(old.jot_deed(None, "plain", e1), new.jot_deed_claim(None, "plain", e2));
            assert_eq!(old.deed_event(f), new.deed_event_claim(&c));
            for h in [Heard::New, Heard::Known, Heard::Doubted, Heard::Refuted { liar: a }] {
                let t = told(h, *f);
                assert_eq!(old.jot_tell(a, b, f, t.clone(), e1), new.jot_tell_claim(a, b, &c, t.clone(), e2));
            }
            assert_eq!(old.jot_learnt(a, f, "from:board", &[e1]), new.jot_learnt_claim(a, &c, "from:board", &[e2]));
            assert_eq!(old.jot_learnt(b, f, "saw", &[e1]), new.jot_learnt_claim(b, &c, "saw", &[e2]));
            old.jot_rumour(f, 2, 10, 12, e1);
            new.jot_rumour_claim(&c, 2, 10, 12, e2);
            let held = fs[(i + 1) % fs.len()];
            assert_eq!(old.jot_refuted(a, f, b, Some(held), e1), new.jot_refuted_claim(a, &c, b, Some(&claim_of(&held)), e2));
            assert_eq!(old.jot_refuted(a, f, b, None, e1), new.jot_refuted_claim(a, &c, b, None, e2));
            let w = know::Witnessed { event: None, seen: vec![a, b], newly: vec![b], took: vec![claim_of(f), claim_of(&fs[(i + 2) % fs.len()])] };
            assert_eq!(old.jot_seen(e1, &w), new.jot_seen(e2, &w));
            assert_eq!(old.journal.deeds, new.journal.deeds);
        }
        assert_eq!(old.journal.lines_from(0), new.journal.lines_from(0));
        assert!(old.journal.lines_from(0).len() > 100);
    }
}
