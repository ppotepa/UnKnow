//! Hearing the town. When two townspeople talk (the town reports a telling)
//! while both are in the player's view, a bubble rises over the speaker. From
//! far away it is grey with three moving dots; nearer it shows some of the
//! words and dots for the rest; near enough it shows the whole sentence.
//!
//! What the player catches is a rule of the game, not of the picture: a seeded
//! draw by the band the player stands in. A near catch is the frame as told, a
//! middle one has lost a role or two, a far one is nothing. It enters the
//! player's knowledge like any bystander's, as hearsay with no teller, is
//! marked as overheard in the book, and is written to the chronicle with the
//! talk as its cause. The drawing reads the state and changes none of it.

use crate::game::Game;
use crate::known::How;
use kernel::rng::stream;
use kernel::{draw, draw_below, EventId, GameTime, PersonId, Unit};
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use talk::{Act, Tone};
use town::organic::{HeardSpeech, PerceivedSpeaker, SpeechEmission, SpeechId, SpeechMode};
use town::speech::Volume;
use town::{Report, What};
use world::{Attribute, Belief, Evidence, Frame, Skill, Verb};

/// Frames a talk bubble stays up: four seconds.
pub const SHOW: u64 = 240;
/// Talk bubbles at once.
const MOST: usize = 4;
/// Half the width and half the height, in world pixels round the player, of the part
/// of the town whose talks can be seen. Fixed, so that the frame's size decides nothing
/// the character learns: the half of a 640 by 480 view less a margin, as before.
const VIEW_HALF: (i32, i32) = (320 - 8, 240 - 24);
/// Share of a sentence's words heard in the middle band, in percent.
const HEARD: u32 = 50;

/// How well the player hears a talk, from nothing to all.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Band {
    /// Out of view, or in another room.
    Out,
    /// In view, too far to catch anything: a grey bubble.
    Far,
    /// Some of the words.
    Middle,
    /// All of it.
    Near,
}

/// A telling put into words: the report's mark, teller, listener, frame as told and sentence.
pub type Spoken = (u32, PersonId, PersonId, Frame, String);

/// A talk between townspeople the player can see, for a few seconds.
#[derive(Clone, Debug)]
pub struct Talk {
    pub speaker: PersonId,
    pub other: PersonId,
    /// The frame as told.
    pub claim: Frame,
    /// What the speaker said, in full.
    pub sentence: String,
    /// The frame at which it began, and at which it ends.
    pub born: u64,
    pub until: u64,
    /// Simulated time at which the speech began. It can be caught for SHOW
    /// game seconds, regardless of the rate at which they are advanced.
    pub began: GameTime,
    /// The town's report of the telling; salts the draws.
    pub mark: u32,
    /// The chronicle event of the telling.
    pub event: Option<EventId>,
    /// The best band the player has caught it in so far.
    pub caught: Band,
}

/// Something the player overheard, kept for the book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overheard {
    pub claim: Frame,
    /// The speaker, when the player had seen their face.
    pub from: Option<PersonId>,
    /// The telling that was heard, whether or not a chronicle is kept.
    pub mark: u32,
}

/// The talks in view and what the player has overheard.
#[derive(Clone, Default, Debug)]
pub struct Hearing {
    pub talks: Vec<Talk>,
    pub heard: Vec<Overheard>,
    /// What organic speech shows over heads; a view only, in no hash.
    pub speech: SpeechView,
}

/// What a bubble over a head holds.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Mark {
    /// The words the player perceived, with "..." for the lost ones.
    Words(String),
    /// The speaker is seen to talk but nothing was heard: a small marker, no text.
    Talking,
}

/// One line of the player's own `HeardSpeech` or own emission, ready for the transcript.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Said {
    /// The speaker the transcript names: `None` when the player did not take them for anyone known.
    pub speaker: Option<PersonId>,
    pub text: String,
}

/// What one emission shows to the player: at most one transcript line and one bubble.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Shown {
    pub line: Option<Said>,
    pub bubble: Option<Mark>,
    pub whisper: bool,
}

/// A bubble of organic speech standing over a head for a while.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct SpeechBubble {
    pub id: SpeechId,
    pub who: PersonId,
    pub mark: Mark,
    pub whisper: bool,
    /// The frame at which it goes.
    pub until: u64,
}

/// The view of organic speech: which emissions are already shown, and the bubbles standing.
/// Showing or hiding the bubbles changes nothing of the town; the transcript is always kept.
#[derive(Clone, Debug)]
pub struct SpeechView {
    done: Vec<SpeechId>,
    pub(crate) bubbles: Vec<SpeechBubble>,
    /// Whether bubbles are drawn at all (a test-only switch).
    pub(crate) show: bool,
}

impl Default for SpeechView {
    fn default() -> SpeechView {
        SpeechView { done: Vec::new(), bubbles: Vec::new(), show: true }
    }
}

/// What the player perceived of one emission. `heard` is the player's own `HeardSpeech` of it, if
/// any (none when clarity was nothing); `speaker_seen` is true when the speaker stands in view.
/// The player's own line is shown as sent; another's only as heard. Pure: reads nothing else.
pub(crate) fn project(player: PersonId, em: &SpeechEmission, heard: Option<&HeardSpeech>, speaker_seen: bool) -> Shown {
    let whisper = em.volume == Volume::Whisper;
    if em.speaker == player {
        let text = em.surface.clone();
        return Shown { line: Some(Said { speaker: Some(player), text: text.clone() }), bubble: Some(Mark::Words(text)), whisper };
    }
    let Some(h) = heard.filter(|h| h.clarity.0 > 0) else {
        let bubble = speaker_seen.then_some(Mark::Talking);
        return Shown { line: None, bubble, whisper };
    };
    let words = h.perceived_surface.clone();
    let (speaker, text, seen) = match &h.perceived_speaker {
        PerceivedSpeaker::Known(p) => (Some(*p), words.clone(), speaker_seen),
        PerceivedSpeaker::Seen(d) => (None, format!("{d}: {words}"), speaker_seen),
        PerceivedSpeaker::Unseen => (None, format!("Someone (unseen): {words}"), false),
    };
    Shown { line: Some(Said { speaker, text }), bubble: seen.then_some(Mark::Words(words)), whisper: h.tone == Volume::Whisper }
}

impl Hearing {
    /// The speech and perception state, independent of chronicle handles.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u32(self.talks.len() as u32);
        for t in &self.talks {
            h.u32(t.speaker.0).u32(t.other.0).u32(t.mark).u8(t.caught as u8);
            h.u64(t.born).u64(t.until).u64(t.began.0);
            t.claim.hash_into(h);
            h.u32(t.sentence.len() as u32).bytes(t.sentence.as_bytes());
        }
        h.u32(self.heard.len() as u32);
        for heard in &self.heard {
            heard.claim.hash_into(h);
            h.u32(heard.from.map_or(u32::MAX, |p| p.0)).u32(heard.mark);
        }
    }

    /// How the player came by a belief, if by overhearing: from whom, when known.
    pub fn of(&self, claim: &Frame) -> Option<Option<PersonId>> {
        self.heard.iter().rev().find(|o| o.claim.covers(claim)).map(|o| o.from)
    }
}

/// How loudly a deed is told: 1 for a warning, -1 for a confidence, else 0.
pub fn loudness(f: &Frame) -> i32 {
    match f.verb {
        Verb::Attack | Verb::Kill | Verb::Flee | Verb::Fright | Verb::Ruin | Verb::Quarrel | Verb::Insult | Verb::Rescue => 1,
        Verb::Feel | Verb::Owe | Verb::Steal | Verb::Lie | Verb::BreakPromise | Verb::Trespass => -1,
        _ => 0,
    }
}

/// The band for a distance in tiles, given how far the player hears whole
/// and in part, and how loud the talk is: a loud talk carries two tiles
/// further, a quiet one two tiles less.
pub fn band_for(steps: u32, (whole, part): (u32, u32), loud: i32) -> Band {
    let eff = (steps as i32 - 2 * loud).max(0) as u32;
    match eff {
        e if e <= whole => Band::Near,
        e if e <= part => Band::Middle,
        _ => Band::Far,
    }
}

/// The words of a sentence the middle band lets through: each word has a
/// seeded chance, at least one is kept and, past two words, one is lost; the
/// rest become dots. The same talk gives the same words every run.
pub fn partial(sentence: &str, seed: u64, mark: u32) -> String {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let roll = |i: usize| draw_below(seed, stream::VOICE, mark as u64, i as u64, 0x4845_4152, 100);
    let mut keep: Vec<bool> = (0..words.len()).map(|i| roll(i) < HEARD).collect();
    let best = (0..words.len()).min_by_key(|&i| roll(i));
    let worst = (0..words.len()).max_by_key(|&i| roll(i));
    if let (Some(b), Some(w)) = (best, worst) {
        if !keep.iter().any(|&k| k) {
            keep[b] = true;
        }
        if words.len() > 2 && keep.iter().all(|&k| k) {
            keep[w] = false;
        }
    }
    let mut out: Vec<&str> = Vec::new();
    for (word, k) in words.iter().zip(&keep) {
        if *k {
            out.push(word);
        } else if out.last() != Some(&"...") {
            out.push("...");
        }
    }
    out.join(" ")
}

impl Game {
    /// How far, in tiles, the player hears a talk whole and in part: from
    /// their Senses and Read skill. At the start, 5 and 10 tiles.
    pub fn ear(&self) -> (u32, u32) {
        let sheet = self.soc.people[self.player.index()].sheet;
        let reach = sheet.attribute(Attribute::Senses) as u32 * 3 + sheet.skill(Skill::Read) as u32 / 5;
        (reach / 5, reach * 2 / 5)
    }

    /// True when a person stands in the player's view, a fixed window round the player.
    fn in_view(&self, who: PersonId) -> bool {
        let (x, y) = self.feet(who);
        self.room.is_some() || ((x - self.x).abs() <= VIEW_HALF.0 && (y - self.y).abs() <= VIEW_HALF.1)
    }

    /// The band in which the player hears a talk now, from where they and the talkers stand.
    pub fn band(&self, t: &Talk) -> Band {
        if !self.observing || !self.with_player(t.speaker) || !self.with_player(t.other) {
            return Band::Out;
        }
        let steps = self.tile_of(t.speaker).steps_to(self.player_tile());
        band_for(steps, self.ear(), loudness(&t.claim))
    }

    pub(crate) fn visible_talks(&self) -> impl Iterator<Item = (Band, &Talk)> {
        self.hearing.talks.iter().filter_map(|t| {
            if t.until <= self.age || !self.in_view(t.speaker) || !self.in_view(t.other) {
                return None;
            }
            let band = self.band(t);
            (band != Band::Out).then_some((band, t))
        })
    }

    /// What the speaker says when telling `claim` to `to`: a sentence by the
    /// speaker's own manner, firmer for a warning.
    pub(crate) fn tell_words(&self, from: PersonId, to: PersonId, claim: Frame, mark: u32) -> String {
        let sheet = self.soc.people[from.index()].sheet;
        let held = self.soc.minds.holds(from, &claim);
        let tone = if loudness(&claim) > 0 { Tone::Firm } else { Tone::Plain };
        let said = phrase::Utterance { act: Act::Tell, tone, claim: Some(claim), evidence: held.map(|b| b.evidence).or(Some(Evidence::Told)), source: None, confidence: held.map_or(Unit::from_percent(80), |b| b.confidence), about: None };
        let tension = if from == self.player { self.player_tension } else { self.sim.tension(from) };
        let sp = phrase::Speaker { id: from, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, from.0 as u64, mark as u64, self.sim.now().0);
        phrase::say(&said, &sp, to, self.sim.now().day() as u32, &self.names(), seed)
    }

    /// Words every telling in a batch of reports, for the chronicle's line of
    /// it (written next) and for the bubble. Gives (mark, teller, listener, frame, sentence).
    pub(crate) fn speak_town(&mut self, reports: &[Report]) -> Vec<Spoken> {
        let mut out = Vec::new();
        for r in reports {
            if let What::Told { from, to, claim, .. }
                | What::GroupTold { from, to, claim, private: false, primary: true, .. } = &r.what
            {
                let words = self.tell_words(*from, *to, *claim, r.mark);
                if self.journal.on {
                    self.journal.spoken.push((*from, *to, *claim, words.clone()));
                }
                if *from != self.player {
                    out.push((r.mark, *from, *to, *claim, words));
                }
            }
        }
        out
    }

    /// Starts each telling and catches what the player can hear. Called after
    /// the reports are written so the chronicle can point to the telling.
    pub(crate) fn hear_town(&mut self, told: Vec<Spoken>) {
        if !self.observing { return; }
        let began = self.sim.now();
        for (mark, speaker, other, claim, sentence) in told {
            let event = self.journal.event_of_mark(mark);
            let talk = Talk { speaker, other, claim, sentence, born: self.age, until: self.age + SHOW, began, mark, event, caught: Band::Out };
            self.hearing.talks.push(talk);
            self.catch_up(self.hearing.talks.len() - 1);
        }
    }

    /// True when these two people began a telling at this game instant.
    pub fn talked_now(&self, a: PersonId, b: PersonId) -> bool {
        self.hearing.talks.iter().any(|t| {
            t.began == self.sim.now() && ((t.speaker, t.other) == (a, b) || (t.speaker, t.other) == (b, a))
        })
    }

    /// True when a talk bubble stands near enough to `who` to be covered by theirs.
    pub fn talking_near(&self, who: PersonId) -> bool {
        let at = self.tile_of(who);
        self.visible_talks().any(|(_, t)| self.tile_of(t.speaker).steps_to(at) < 6)
    }

    /// One frame of hearing: talks that ended go, and a talk the player has
    /// come nearer to is caught the better for it.
    pub(crate) fn hear_step(&mut self) {
        self.project_speech();
        let now = self.sim.now();
        self.hearing.talks.retain(|t| now.since(t.began) < SHOW);
        for i in 0..self.hearing.talks.len() {
            self.catch_up(i);
        }
    }

    /// Shows what the player perceived of each emission not yet shown, in organic mode only: the
    /// own line as sent, others' lines as heard, one transcript line and at most one bubble for
    /// each `SpeechId`. Reads the town and changes none of it.
    pub(crate) fn project_speech(&mut self) {
        let age = self.age;
        self.hearing.speech.bubbles.retain(|b| b.until > age);
        if self.life.speech_mode() != SpeechMode::Organic {
            return;
        }
        let player = self.player;
        let fresh: Vec<(SpeechEmission, Option<HeardSpeech>)> = {
            let chat = self.life.chat();
            let done = &self.hearing.speech.done;
            chat.emissions()
                .iter()
                .filter(|e| !done.contains(&e.id))
                .map(|e| (e.clone(), chat.heard_log().iter().rev().find(|h| h.speech == e.id && h.listener == player).cloned()))
                .collect()
        };
        for (em, heard) in fresh {
            let seen = em.speaker.index() < self.sim.bodies().len() && self.with_player(em.speaker) && self.in_view(em.speaker);
            let shown = project(player, &em, heard.as_ref(), seen || em.speaker == player);
            if let Some(l) = shown.line {
                let source = if em.speaker == player { crate::lines::Source::Said } else { crate::lines::Source::Heard };
                self.note_speech_line(em.at, source, l.speaker, l.text);
            }
            if let (Some(mark), true) = (shown.bubble, self.hearing.speech.show) {
                let bubbles = &mut self.hearing.speech.bubbles;
                // One head, one bubble; at the cap the oldest goes (the transcript keeps its line).
                bubbles.retain(|b| b.who != em.speaker);
                if bubbles.len() >= MOST {
                    bubbles.remove(0);
                }
                bubbles.push(SpeechBubble { id: em.id, who: em.speaker, mark, whisper: shown.whisper, until: age + SHOW });
            }
            self.hearing.speech.done.push(em.id);
        }
        let live: Vec<SpeechId> = self.life.chat().emissions().iter().map(|e| e.id).collect();
        self.hearing.speech.done.retain(|id| live.contains(id));
    }

    /// What of a talk is shown now: the whole sentence, some of it, or nothing.
    pub fn shown(&self, t: &Talk, band: Band) -> String {
        match band {
            Band::Near => t.sentence.clone(),
            Band::Middle => partial(&t.sentence, self.sim.world().params.seed, t.mark),
            _ => String::new(),
        }
    }

    /// Takes in a talk as far as the band the player stands in now allows,
    /// if that is better than what they caught before.
    fn catch_up(&mut self, i: usize) {
        let t = &self.hearing.talks[i];
        let band = self.band(t);
        if band <= t.caught {
            return;
        }
        let (speaker, other, claim, mark, event, began) = (t.speaker, t.other, t.claim, t.mark, t.event, t.began);
        self.hearing.talks[i].caught = band;
        if band < Band::Middle {
            if band == Band::Far {
                self.note_catch(began, crate::lines::Source::TooFar, speaker, String::new(), None);
            }
            return;
        }
        let now = self.sim.now();
        let seed = self.sim.world().params.seed;
        let frame = if band == Band::Near {
            claim
        } else {
            let steps = 1 + draw_below(seed, stream::TALK, self.player.0 as u64, mark as u64, 0x4845_4152, 2);
            let d = know::Draw { seed, who: self.player, salt: mark as u64 };
            self.soc.minds.lower(&claim, steps, d, now.day() as u32)
        };
        self.hear_spoken_claim(&frame, speaker, other, How::Overheard, false);
        let words = self.shown(&self.hearing.talks[i], band);
        self.note_catch(began, crate::lines::Source::Heard, speaker, words, Some(frame));
        if self.soc.minds.holds(self.player, &frame).is_some() {
            return;
        }
        let belief = Belief { claim: frame, confidence: Unit::from_percent(60), evidence: Evidence::Hearsay, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
        self.soc.minds.absorb(self.player, belief);
        let from = self.known.get(speaker).filter(|a| a.face.is_some()).map(|_| speaker);
        self.hearing.heard.push(Overheard { claim: frame, from, mark });
        let how = format!("overheard:{}{}", if band == Band::Near { "near" } else { "middle" }, from.map_or(String::new(), |p| format!(" from:{}", self.journal.name(p))));
        self.jot_learnt(self.player, &frame, &how, &[event]);
    }
}

/// Draws the bubbles of the talks in view over their speakers, the best heard
/// first; one that would cover a bubble already drawn is left out. Reads the
/// game only; the dots move with the frame counter.
pub fn draw_talks(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    if g.life.speech_mode() == SpeechMode::Organic {
        draw_speech(c, g, cam);
    }
    for (band, sx, sy, text, _) in talk_rects(c, g, cam) {
        if band == Band::Far {
            grey_bubble(c, g.screen.world, sx, sy, g.age);
        } else {
            ui::bubble_in(c, crate::screen::tuple(g.screen.world), sx, sy, &text);
        }
    }
}

/// A talk bubble placed on the frame: band, tail point, text and box (x, y, w, h).
pub(crate) type Placed = (Band, i32, i32, String, (i32, i32, i32, i32));

/// The talk bubbles to draw: band, tail point on the frame, text and box (x, y, w, h),
/// the best heard first, each kept inside the world and none covering another.
/// A speaker whose feet are outside the world is left out.
pub(crate) fn talk_rects(c: &Canvas, g: &Game, cam: (i32, i32)) -> Vec<Placed> {
    let v = g.screen.world;
    let mut shown: Vec<(Band, &Talk)> = g.visible_talks().collect();
    shown.sort_by_key(|(b, t)| (std::cmp::Reverse(*b), t.born));
    let mut out: Vec<Placed> = Vec::new();
    let mut speakers = Vec::new();
    for (band, t) in shown {
        if out.len() >= MOST { break; }
        if speakers.contains(&t.speaker) { continue; }
        let (x, y) = g.feet(t.speaker);
        if !v.contains(x - cam.0, (y - cam.1).min(v.y + v.h - 1)) { continue; }
        let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
        let text = g.shown(t, band);
        let rect = if band == Band::Far { grey_rect(v, sx, sy) } else { ui::bubble_rect_in(c, crate::screen::tuple(v), sx, sy, &text) };
        if out.iter().any(|r| overlap(r.4, rect)) {
            continue;
        }
        speakers.push(t.speaker);
        out.push((band, sx, sy, text, rect));
    }
    out
}

/// True when two rectangles (x, y, w, h) come within a few pixels of one another.
fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 + 6 && b.0 < a.0 + a.2 + 6 && a.1 < b.1 + b.3 + 14 && b.1 < a.1 + a.3 + 14
}

/// Where the grey bubble over a point stands: (x, y, w, h), kept inside the world `v`.
fn grey_rect(v: pane::Rect, x: i32, y: i32) -> (i32, i32, i32, i32) {
    let (w, h) = (34, 18);
    let bx = (x - w / 2).clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let by = (y - h - 5).clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    (bx, by, w, h)
}

/// A grey bubble with three dots, one of them lifting in turn.
fn grey_bubble(c: &mut Canvas, v: pane::Rect, x: i32, y: i32, age: u64) {
    let (bx, by, w, h) = grey_rect(v, x, y);
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, pal::SHADE);
    let tx = x.clamp(bx + 6, bx + w - 7);
    for i in 0..4 {
        c.fill(tx - (4 - i), by + h + i, 2 * (4 - i) + 1, 1, pal::INK);
        if 3 - i > 0 {
            c.fill(tx - (3 - i), by + h - 1 + i, 2 * (3 - i) + 1, 1, pal::SHADE);
        }
    }
    let lift = (age / 10 % 3) as i32;
    for k in 0..3 {
        let up = if k == lift { 3 } else { 0 };
        c.fill(bx + 7 + k * 9, by + 9 - up, 4, 4, pal::PAPER);
    }
}

/// Draws the bubbles of organic speech over the heads that spoke. A whisper has a dotted
/// border, a dim face and dim words; a speaker only seen to talk has a small bubble of three dots.
fn draw_speech(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    let v = g.screen.world;
    for b in &g.hearing.speech.bubbles {
        if b.until <= g.age || !(b.who == g.player || (g.with_player(b.who) && g.in_view(b.who))) {
            continue;
        }
        let (x, y) = if b.who == g.player { (g.x, g.y) } else { g.feet(b.who) };
        let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
        if !v.contains(sx, sy.min(v.y + v.h - 1)) {
            continue;
        }
        match &b.mark {
            Mark::Words(text) => words_bubble(c, v, sx, sy, text, b.whisper),
            Mark::Talking => {
                let (bx, by, w, h) = talking_rect(v, sx, sy);
                c.fill(bx, by, w, h, pal::INK);
                c.fill(bx + 1, by + 1, w - 2, h - 2, pal::PAPER);
                for k in 0..3 {
                    c.fill(bx + 4 + k * 4, by + h / 2 - 1, 2, 2, pal::INK);
                }
            }
        }
    }
}

/// Where the small talking marker over a point stands: (x, y, w, h), kept inside the world.
fn talking_rect(v: pane::Rect, x: i32, y: i32) -> (i32, i32, i32, i32) {
    let (w, h) = (18, 10);
    let bx = (x - w / 2).clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let by = (y - h - 3).clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    (bx, by, w, h)
}

/// A bubble of words; a whisper is drawn with a dotted border, a shaded face and a short tail.
fn words_bubble(c: &mut Canvas, v: pane::Rect, x: i32, y: i32, text: &str, whisper: bool) {
    let bounds = crate::screen::tuple(v);
    if !whisper {
        ui::bubble_in(c, bounds, x, y, text);
        return;
    }
    let (bx, by, w, h) = ui::bubble_rect_in(c, bounds, x, y, text);
    c.fill(bx, by, w, h, pal::SHADE);
    for i in 0..w {
        if i % 2 == 0 {
            c.fill(bx + i, by, 1, 1, pal::INK);
            c.fill(bx + i, by + h - 1, 1, 1, pal::INK);
        }
    }
    for j in 0..h {
        if j % 2 == 0 {
            c.fill(bx, by + j, 1, 1, pal::INK);
            c.fill(bx + w - 1, by + j, 1, 1, pal::INK);
        }
    }
    let above = by + h <= y + 1;
    let tx = x.clamp(bx + 8, bx + w - 9);
    for i in 0..3 {
        let ty = if above { by + h + i } else { by - 1 - i };
        c.fill(tx - (2 - i), ty, 2 * (2 - i) + 1, 1, pal::SHADE);
        c.fill(tx - (2 - i), ty, 1, 1, pal::INK);
        c.fill(tx + (2 - i), ty, 1, 1, pal::INK);
    }
    for (row, line) in ui::wrap(text, 160).iter().enumerate() {
        c.text(bx + 6, by + 4 + row as i32 * 10, line, pal::INK, 1);
    }
}

#[cfg(test)]
mod speech_tests {
    use super::*;
    use crate::lines::{Source as Src, Thread};
    use crate::{feed, session, Options};
    use kernel::GameTime;
    use town::organic::{PerceivedAddress, SpeechPlace, SpeechTarget};
    use world::Pos;

    const ME: PersonId = PersonId(9);
    const A: PersonId = PersonId(3);

    fn emission(id: u64, speaker: PersonId, surface: &str, volume: Volume) -> SpeechEmission {
        SpeechEmission {
            id: SpeechId(id),
            speaker,
            target: SpeechTarget::Open,
            at: GameTime(0),
            place: SpeechPlace { tile: Pos::new(0, 0), room: None },
            surface: surface.to_string(),
            volume,
            duration: 1,
            motive: None,
        }
    }

    fn heard(id: u64, who: PerceivedSpeaker, surface: &str, clarity: u16, tone: Volume) -> HeardSpeech {
        HeardSpeech {
            speech: SpeechId(id),
            listener: ME,
            at: GameTime(0),
            perceived_speaker: who,
            perceived_address: PerceivedAddress::Open,
            perceived_surface: surface.to_string(),
            clarity: Unit(clarity),
            tone,
        }
    }

    #[test]
    fn the_own_line_is_shown_as_sent() {
        let e = emission(1, ME, "How much is flour?", Volume::Say);
        let s = project(ME, &e, None, true);
        assert_eq!(s.line, Some(Said { speaker: Some(ME), text: "How much is flour?".into() }));
        assert_eq!(s.bubble, Some(Mark::Words("How much is flour?".into())));
        assert!(!s.whisper);
        assert!(project(ME, &emission(2, ME, "psst", Volume::Whisper), None, true).whisper);
    }

    #[test]
    fn another_line_is_shown_as_heard_with_its_gaps() {
        let e = emission(1, A, "We have flour for two coins", Volume::Say);
        let h = heard(1, PerceivedSpeaker::Known(A), "We have ... for two ...", 40_000, Volume::Say);
        let s = project(ME, &e, Some(&h), true);
        assert_eq!(s.line, Some(Said { speaker: Some(A), text: "We have ... for two ...".into() }));
        assert_eq!(s.bubble, Some(Mark::Words("We have ... for two ...".into())));
        // The true words appear nowhere.
        assert!(!format!("{s:?}").contains("flour"));
    }

    #[test]
    fn an_unseen_speaker_is_never_named_and_has_no_bubble() {
        let e = emission(1, A, "Mind the step", Volume::Call);
        let h = heard(1, PerceivedSpeaker::Unseen, "Mind the ...", 20_000, Volume::Call);
        let s = project(ME, &e, Some(&h), false);
        assert_eq!(s.line.unwrap(), Said { speaker: None, text: "Someone (unseen): Mind the ...".into() });
        assert_eq!(s.bubble, None);
        // Even when the speaker happens to stand in view, an unseen perception shows no bubble.
        assert_eq!(project(ME, &e, Some(&h), true).bubble, None);
        let d = heard(1, PerceivedSpeaker::Seen("a tall woman".into()), "Mind ...", 20_000, Volume::Call);
        assert_eq!(project(ME, &e, Some(&d), false).line.unwrap().text, "a tall woman: Mind ...");
    }

    #[test]
    fn seen_but_not_heard_is_a_marker_without_text_or_line() {
        let e = emission(1, A, "secret", Volume::Whisper);
        let s = project(ME, &e, None, true);
        assert_eq!((s.line, s.bubble), (None, Some(Mark::Talking)));
        // Clarity nothing counts as not heard; out of view there is nothing at all.
        let h = heard(1, PerceivedSpeaker::Known(A), "", 0, Volume::Whisper);
        assert_eq!(project(ME, &e, Some(&h), true).bubble, Some(Mark::Talking));
        let s = project(ME, &e, None, false);
        assert_eq!((s.line, s.bubble), (None, None));
    }

    fn options(warp: u32) -> Options {
        Options {
            seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp, mute: true, dev: false,
            keys: String::new(), board: crate::board::DEFAULT_SIZE, at: "tavern".to_string(), record: None, log: None, no_log: false, demo: None,
            group_conversations: false, scenario: None, no_trial: false, living: Some(true), road: false,
        }
    }

    /// An organic game in the tavern, the player having said a greeting and the town let run.
    fn organic_talk(show: bool) -> Game {
        let mut g = session(&options(120), false);
        g.hints_on = false;
        g.life.set_speech_mode(SpeechMode::Organic);
        g.hearing.speech.show = show;
        feed(&mut g, "W:40");
        feed(&mut g, "T|type:Hello there|Z");
        for _ in 0..60 {
            g.step();
        }
        g
    }

    #[test]
    fn one_speech_gives_one_line_and_at_most_one_bubble() {
        let g = organic_talk(true);
        let ems = g.life.chat().emissions();
        assert!(!ems.is_empty());
        assert!(g.life.chat().heard_log().iter().any(|h| h.listener == g.player), "the player is a listener");
        let here: Vec<_> = g.lines.in_thread(Thread::Here).filter(|l| matches!(l.source, Src::Said | Src::Heard)).collect();
        let said: Vec<_> = here.iter().filter(|l| l.source == Src::Said).collect();
        assert_eq!(said.len(), 1, "{here:?}");
        assert_eq!(said[0].text, "Hello there");
        assert!(here.len() <= ems.len(), "more lines than emissions: {here:?}");
        let b = &g.hearing.speech.bubbles;
        let mut ids: Vec<_> = b.iter().map(|b| b.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), b.len(), "an id has two bubbles");
        let mut who: Vec<_> = b.iter().map(|b| b.who).collect();
        who.sort();
        who.dedup();
        assert_eq!(who.len(), b.len(), "a head has two bubbles");
        assert!(b.len() <= MOST);
        // Drawing them, the player's own among them, reads the game and breaks nothing.
        let mut frame = crate::screen::test_frame();
        crate::view::game(&mut Canvas::new(&mut frame), &g);
    }

    #[test]
    fn the_bubbles_on_or_off_change_no_domain_hash() {
        let on = organic_talk(true);
        let off = organic_talk(false);
        let hash = |g: &Game| town::domain_hash(&g.sim, &g.soc, &g.life, &g.board);
        assert_eq!(hash(&on), hash(&off));
        assert_eq!(on.life.chat().emissions().len(), off.life.chat().emissions().len());
        assert!(off.hearing.speech.bubbles.is_empty());
        assert!(!on.hearing.speech.bubbles.is_empty() || on.age > 0);
        // The transcript is kept either way.
        assert_eq!(on.lines.today().len(), off.lines.today().len());
    }
}
