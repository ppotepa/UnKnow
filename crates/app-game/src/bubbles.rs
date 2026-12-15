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
use crate::{claims, reads};
use know::claim::Claim;

use kernel::rng::stream;
use kernel::{draw, draw_below, EventId, GameTime, PersonId, Unit};
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use talk::{Act, Tone};
use town::organic::{HeardSpeech, PerceivedAddress, PerceivedSpeaker, SpeechEmission, SpeechId, SpeechMode, SpeechTarget};
use town::speech::Volume;
use town::{Report, What};
use world::{Attribute, Evidence, Skill};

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
/// Frames over which a talk's bubble fades before it goes: four steps of a quarter each.
pub const FADE: u64 = 30;
/// The ordered-dither thresholds of a 2 by 2 cell: a pixel is kept at fade level `l` when its
/// threshold is below `l`, so level 4 keeps all, level 2 half and level 1 a quarter.
const DITHER: [u8; 4] = [0, 2, 3, 1];

/// How much of a bubble that is up until frame `until` is drawn at frame `age`, in quarters: 4
/// whole, falling over its last `FADE` frames, and `None` once it is gone.
pub(crate) fn fade_of(until: u64, age: u64) -> Option<u8> {
    let left = until.checked_sub(age)?;
    let level = (left * 4 / FADE).min(4) as u8;
    (level > 0).then_some(level)
}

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
pub type Spoken = (u32, PersonId, PersonId, Claim, String);

/// A talk between townspeople the player can see, for a few seconds.
#[derive(Clone, Debug)]
pub struct Talk {
    pub speaker: PersonId,
    pub other: PersonId,
    /// The claim as told.
    pub claim: Claim,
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
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Overheard {
    pub claim: Claim,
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
    /// How the line was said, as the player took it.
    pub volume: Volume,
    /// The line was taken to be for the player: a reply, not talk overheard.
    pub to_me: bool,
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
    /// The lines of the record that were taken to be for the player (day, second, speaker): the
    /// stream words them as replies, in plain ink, and not as talk overheard.
    to_me: Vec<(u32, u32, PersonId)>,
}

/// The most replies the view remembers having been for the player.
const REPLIES: usize = 256;

impl SpeechView {
    /// Marks a line as a reply to the player, as a test does without an emission.
    #[cfg(test)]
    pub(crate) fn mark_reply_for_test(&mut self, day: u32, second: u32, who: PersonId) {
        self.to_me.push((day, second, who));
    }

    /// Whether the line of the record at (`day`, `second`) by `who` was a reply to the player.
    pub(crate) fn was_to_me(&self, day: u32, second: u32, who: PersonId) -> bool {
        self.to_me.contains(&(day, second, who))
    }
}

impl Default for SpeechView {
    fn default() -> SpeechView {
        SpeechView { done: Vec::new(), bubbles: Vec::new(), show: true, to_me: Vec::new() }
    }
}

/// What the player perceived of one emission. `heard` is the player's own `HeardSpeech` of it, if
/// any (none when clarity was nothing); `speaker_seen` is true when the speaker stands in view.
/// The player's own line is shown as sent; another's only as heard. Pure: reads nothing else.
pub(crate) fn project(player: PersonId, em: &SpeechEmission, heard: Option<&HeardSpeech>, speaker_seen: bool) -> Shown {
    let whisper = em.volume == Volume::Whisper;
    if em.speaker == player {
        let text = em.surface.clone();
        return Shown { line: Some(Said { speaker: Some(player), text: text.clone() }), bubble: Some(Mark::Words(text)), whisper, volume: em.volume, to_me: false };
    }
    let Some(h) = heard.filter(|h| h.clarity.0 > 0) else {
        let bubble = speaker_seen.then_some(Mark::Talking);
        return Shown { line: None, bubble, whisper, volume: em.volume, to_me: false };
    };
    let words = h.perceived_surface.clone();
    // A speaker seen and not known is told by what can be seen of them, which the stream words
    // from the record (`known`), so that two strangers are told apart by the end of it.
    let (speaker, text, seen) = match &h.perceived_speaker {
        PerceivedSpeaker::Known(p) => (Some(*p), words.clone(), speaker_seen),
        PerceivedSpeaker::Seen(_) => (Some(em.speaker), words.clone(), speaker_seen),
        PerceivedSpeaker::Unseen => (None, format!("Someone (unseen): {words}"), false),
    };
    let to_me = h.perceived_address == PerceivedAddress::ToMe;
    Shown { line: Some(Said { speaker, text }), bubble: seen.then_some(Mark::Words(words)), whisper: h.tone == Volume::Whisper, volume: h.tone, to_me }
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

    /// How the player came by a belief, if by overhearing: from whom, when known. What was
    /// overheard is read newest first, and the first that covers the claim counts.
    pub fn of_claim(&self, claim: &Claim) -> Option<Option<PersonId>> {
        self.heard.iter().rev().find(|o| o.claim.covers(claim)).map(|o| o.from)
    }
}

/// The frames a bubble of words stays up: the time to read it, four seconds for a short line and
/// four frames more for each character past forty, to twelve seconds.
pub(crate) fn stay(text: &str) -> u64 {
    (SHOW + 4 * (text.chars().count() as u64).saturating_sub(40)).min(3 * SHOW)
}

/// The people of the town (the first `upto` ids) whose first name `words` holds: a capitalised
/// word equal to it. A word that opens a sentence counts only when a comma follows it ("Ada,
/// come in"), so that "Will you stay?" names nobody.
pub(crate) fn names_in(world: &world::World, upto: u32, words: &str) -> Vec<PersonId> {
    let chars: Vec<char> = words.chars().collect();
    let mut found: Vec<String> = Vec::new();
    let mut i = 0;
    let mut initial = true;
    while i < chars.len() {
        if !chars[i].is_alphabetic() {
            if matches!(chars[i], '.' | '!' | '?') {
                initial = true;
            }
            i += 1;
            continue;
        }
        let from = i;
        while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '\'' || chars[i] == '-') {
            i += 1;
        }
        let word: String = chars[from..i].iter().collect();
        let next = chars.get(i).copied();
        if word.chars().next().is_some_and(char::is_uppercase) && (!initial || next == Some(',')) {
            found.push(word);
        }
        initial = false;
    }
    (0..upto)
        .map(PersonId)
        .filter(|p| world.people.get(p.index()).is_some_and(|x| x.name.split_whitespace().next().is_some_and(|f| found.iter().any(|w| w == f))))
        .collect()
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
        band_for(steps, self.ear(), reads::loudness(&t.claim))
    }

    /// How much of a talk's bubble is drawn now, in quarters (4 whole, 1 a quarter): it fades in
    /// the last `FADE` frames of its time and is `None` once gone.
    pub fn talk_fade(&self, t: &Talk) -> Option<u8> {
        fade_of(t.until, self.age)
    }

    pub(crate) fn visible_talks(&self) -> impl Iterator<Item = (Band, &Talk)> {
        self.hearing.talks.iter().filter_map(|t| {
            if self.talk_fade(t).is_none() || !self.in_view(t.speaker) || !self.in_view(t.other) {
                return None;
            }
            let band = self.band(t);
            (band != Band::Out).then_some((band, t))
        })
    }

    /// What the speaker says when telling `claim` to `to`: a sentence by the
    /// speaker's own manner, firmer for a warning.
    pub(crate) fn tell_words_claim(&self, from: PersonId, to: PersonId, claim: &Claim, mark: u32) -> String {
        let sheet = self.soc.people[from.index()].sheet;
        let held = self.soc.minds.held(from, claim);
        let tone = if reads::loudness(claim) > 0 { Tone::Firm } else { Tone::Plain };
        let said = phrase::Utterance { act: Act::Tell, tone, claim: None, evidence: held.as_ref().map(|h| h.evidence).or(Some(Evidence::Told)), source: None, confidence: held.as_ref().map_or(Unit::from_percent(80), |h| h.confidence), about: None }.with_claim(claim);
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
            if let What::Told { from, to, .. } | What::GroupTold { from, to, private: false, primary: true, .. } = &r.what {
                let claim = r.claim().expect("a telling carries a claim");
                let words = self.tell_words_claim(*from, *to, claim, r.mark);
                if self.journal.on {
                    self.journal.spoken.push((*from, *to, claim.clone(), words.clone()));
                }
                if *from != self.player {
                    out.push((r.mark, *from, *to, claim.clone(), words));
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
                let own = em.speaker == player;
                let source = if own { crate::lines::Source::Said } else { crate::lines::Source::Heard };
                // A whisper or a call is marked in the stream by its channel, as the line is
                // written; a reply to the player is a line of that person's thread.
                let to = match em.target {
                    SpeechTarget::Person(p) if own => Some(self.known.short_label(self.sim.world(), p)),
                    _ => None,
                };
                let text = match crate::side::say::channel(shown.volume, to.as_deref()) {
                    Some(c) if l.speaker.is_some() => format!("{c}: {}", l.text),
                    _ => l.text.clone(),
                };
                let at = em.at;
                let (day, second) = (at.day() as u32, at.second_of_day() as u32);
                if let (Some(p), true) = (l.speaker, shown.to_me && !own) {
                    let view = &mut self.hearing.speech;
                    view.to_me.push((day, second, p));
                    if view.to_me.len() > REPLIES {
                        view.to_me.remove(0);
                    }
                }
                self.lines.push(crate::lines::Line { day, second, thread: crate::lines::Thread::Here, source, speaker: l.speaker, text, claim: None });
                if !own {
                    if let Some(h) = heard.as_ref().filter(|h| h.clarity.0 > 0) {
                        self.learn_names(em.speaker, &h.perceived_surface, shown.to_me, seen);
                    }
                }
            }
            if let (Some(mark), true) = (shown.bubble, self.hearing.speech.show) {
                let bubbles = &mut self.hearing.speech.bubbles;
                // One head, one bubble; at the cap the oldest goes (the transcript keeps its line).
                bubbles.retain(|b| b.who != em.speaker);
                if bubbles.len() >= MOST {
                    bubbles.remove(0);
                }
                let stay = match &mark {
                    Mark::Words(t) => stay(t),
                    Mark::Talking => SHOW,
                };
                bubbles.push(SpeechBubble { id: em.id, who: em.speaker, mark, whisper: shown.whisper, until: age + stay });
            }
            self.hearing.speech.done.push(em.id);
        }
        let live: Vec<SpeechId> = self.life.chat().emissions().iter().map(|e| e.id).collect();
        self.hearing.speech.done.retain(|id| live.contains(id));
    }

    /// The player takes in the names a villager said in their hearing. The speaker's own name
    /// ("My name is Ada") ties to the face when the speaker is near and seen; a name said of
    /// another is heard, told by the speaker when the line was for the player, else overheard.
    pub(crate) fn learn_names(&mut self, speaker: PersonId, words: &str, to_me: bool, seen: bool) {
        let named = names_in(self.sim.world(), self.player.0, words);
        for who in named {
            if who == speaker {
                self.hear_name(who, if to_me { How::Greeted } else { How::Overheard }, seen);
            } else {
                self.hear_name(who, if to_me { How::Told(speaker) } else { How::Overheard }, false);
            }
        }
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
        let (speaker, other, mark, event, began) = (t.speaker, t.other, t.mark, t.event, t.began);
        self.hearing.talks[i].caught = band;
        if band < Band::Middle {
            if band == Band::Far {
                self.note_catch_claim(began, crate::lines::Source::TooFar, speaker, String::new(), None);
            }
            return;
        }
        // The talk's claim is taken once, here; what the mind lowers is its view's, wrapped.
        let told = self.hearing.talks[i].claim.clone();
        let now = self.sim.now();
        let seed = self.sim.world().params.seed;
        let claim = if band == Band::Near {
            told
        } else {
            let steps = 1 + draw_below(seed, stream::TALK, self.player.0 as u64, mark as u64, 0x4845_4152, 2);
            let d = know::Draw { seed, who: self.player, salt: mark as u64 };
            self.soc.minds.lower_claim(&told, steps, d, now.day() as u32)
        };
        self.hear_spoken_of(&claim, speaker, other, How::Overheard, false);
        let words = self.shown(&self.hearing.talks[i], band);
        self.note_catch_claim(began, crate::lines::Source::Heard, speaker, words, Some(&claim));
        if self.soc.minds.held(self.player, &claim).is_some() {
            return;
        }
        self.soc.minds.absorb_held(self.player, claims::learned(&claim, 60, Evidence::Hearsay, 1, now));
        let from = self.known.get(speaker).filter(|a| a.face.is_some()).map(|_| speaker);
        self.hearing.heard.push(Overheard { claim: claim.clone(), from, mark });
        let how = format!("overheard:{}{}", if band == Band::Near { "near" } else { "middle" }, from.map_or(String::new(), |p| format!(" from:{}", self.journal.name(p))));
        self.jot_learnt_claim(self.player, &claim, &how, &[event]);
    }
}

/// A box on the frame: x, y, width, height.
type R = (i32, i32, i32, i32);

/// The most lines of text a bubble holds; more are cut, the last ending in "..".
const MAX_LINES: usize = 5;
/// The width the words of a bubble wrap to, in pixels, and the height of its tail.
const WRAP_PX: i32 = 160;
const TAIL: i32 = 6;

/// The lines a bubble holds for `text`: wrapped, at most `MAX_LINES`.
pub(crate) fn bubble_lines(text: &str) -> Vec<String> {
    let mut lines = ui::wrap(text, WRAP_PX);
    if lines.len() > MAX_LINES {
        lines.truncate(MAX_LINES);
        if let Some(last) = lines.last_mut() {
            let keep = (WRAP_PX / 8 - 2).max(1) as usize;
            let cut: String = last.chars().take(keep).collect();
            *last = format!("{}..", cut.trim_end());
        }
    }
    lines
}

/// A bubble of words placed: its box, the tail's x, whether it stands above its point, its lines.
struct Pop {
    rect: R,
    tx: i32,
    above: bool,
    lines: Vec<String>,
}

fn near(a: R, b: R) -> bool {
    a.0 < b.0 + b.2 + 2 && b.0 < a.0 + a.2 + 2 && a.1 < b.1 + b.3 + 2 && b.1 < a.1 + a.3 + 2
}

/// Places a bubble whose tail points at (x, y), inside `v`: centred over the point if it can,
/// else shifted to either side of it, else below it, taking the first place that covers none of
/// the boxes in `avoid`. When none is free it stays centred.
fn place(c: &Canvas, v: pane::Rect, x: i32, y: i32, lines: Vec<String>, avoid: &[R]) -> Pop {
    let widest = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0);
    let (w, h) = ((widest + 12).max(24), lines.len().max(1) as i32 * 10 + 8);
    let x = x.clamp(v.x - v.w, v.x + 2 * v.w);
    let y = y.clamp(v.y - v.h, v.y + 2 * v.h);
    let mut first = None;
    for above in [true, false] {
        let top = if above { y - h - TAIL + 1 } else { y + TAIL };
        if above && top < v.y + 2 {
            continue;
        }
        let by = top.clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
        for left in [x - w / 2, x - w + 14, x - 14] {
            let bx = left.clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
            let pop = Pop { rect: (bx, by, w, h), tx: x.clamp(bx + 8, bx + w - 9), above, lines: Vec::new() };
            if first.is_none() {
                first = Some((bx, by, above));
            }
            if !avoid.iter().any(|&a| near(a, pop.rect)) {
                return Pop { lines, ..pop };
            }
        }
    }
    let (bx, by, above) = first.unwrap_or((v.x + 2, v.y + 2, true));
    Pop { rect: (bx, by, w, h), tx: x.clamp(bx + 8, bx + w - 9), above, lines }
}

/// Draws a placed bubble: a plain one with an ink border, a whisper dotted on a shaded face.
fn draw_pop(c: &mut Canvas, pop: &Pop, whisper: bool) {
    let (bx, by, w, h) = pop.rect;
    let face = if whisper { pal::SHADE } else { pal::PAPER };
    c.fill(bx, by, w, h, if whisper { face } else { pal::INK });
    if whisper {
        for i in (0..w).step_by(2) {
            c.fill(bx + i, by, 1, 1, pal::INK);
            c.fill(bx + i, by + h - 1, 1, 1, pal::INK);
        }
        for j in (0..h).step_by(2) {
            c.fill(bx, by + j, 1, 1, pal::INK);
            c.fill(bx + w - 1, by + j, 1, 1, pal::INK);
        }
    } else {
        c.fill(bx + 1, by + 1, w - 2, h - 2, face);
    }
    let reach = if whisper { 3 } else { TAIL };
    for i in 0..=reach {
        let hw = reach - i;
        let ty = if pop.above { by + h - 1 + i } else { by - i };
        if whisper {
            c.fill(pop.tx - hw, ty, 2 * hw + 1, 1, face);
            c.fill(pop.tx - hw, ty, 1, 1, pal::INK);
            c.fill(pop.tx + hw, ty, 1, 1, pal::INK);
        } else {
            c.fill(pop.tx - hw, ty, 2 * hw + 1, 1, pal::INK);
            if hw >= 1 {
                c.fill(pop.tx - hw + 1, ty, 2 * hw - 1, 1, pal::PAPER);
            }
        }
    }
    for (i, line) in pop.lines.iter().enumerate() {
        c.text(bx + 6, by + 4 + i as i32 * 10, line, pal::INK, 1);
    }
}

/// What is shown over heads now: the bubbles of organic speech, the dots of replies due, and the
/// talks of villagers, each placed to cover none of those before it.
struct Layout {
    /// Each bubble of words with its fade level (4 whole).
    speech: Vec<(usize, Pop, u8)>,
    /// A dimmed bubble with moving dots over a speaker seen to talk and not heard: its index,
    /// box, tail x and fade level.
    marks: Vec<(usize, R, i32, u8)>,
    talks: Vec<Placed>,
    /// The villagers a reply is due from, with the box of their dots.
    pending: Vec<(PersonId, R)>,
}

fn layout(c: &Canvas, g: &Game, cam: (i32, i32)) -> Layout {
    let v = g.screen.world;
    let mut out = Layout { speech: Vec::new(), marks: Vec::new(), talks: Vec::new(), pending: Vec::new() };
    let mut taken: Vec<R> = Vec::new();
    if g.life.speech_mode() == SpeechMode::Organic {
        for (i, b) in g.hearing.speech.bubbles.iter().enumerate() {
            let Some(level) = fade_of(b.until, g.age) else { continue };
            if !(b.who == g.player || (g.with_player(b.who) && g.in_view(b.who))) {
                continue;
            }
            let (x, y) = if b.who == g.player { (g.x, g.y) } else { g.feet(b.who) };
            let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
            if !v.contains(sx, sy.min(v.y + v.h - 1)) {
                continue;
            }
            match &b.mark {
                Mark::Words(text) => {
                    let pop = place(c, v, sx, sy, bubble_lines(text), &taken);
                    taken.push(pop.rect);
                    out.speech.push((i, pop, level));
                }
                Mark::Talking => {
                    let r = grey_rect(v, sx, sy);
                    taken.push(r);
                    out.marks.push((i, r, sx, level));
                }
            }
        }
        // The dots of a reply due: over each villager the line was for, until one speaks.
        if g.life.chat().reply_pending(g.player) {
            for &who in &g.say.waiting {
                let speaking = g.hearing.speech.bubbles.iter().any(|b| b.who == who && b.until > g.age);
                if speaking || who.index() >= g.sim.bodies().len() || !g.with_player(who) || !g.in_view(who) {
                    continue;
                }
                let (x, y) = g.feet(who);
                let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
                if !v.contains(sx, sy.min(v.y + v.h - 1)) {
                    continue;
                }
                let r = grey_rect(v, sx, sy);
                taken.push(r);
                out.pending.push((who, r));
            }
        }
    }
    out.talks = talk_rects(c, g, cam, &taken);
    out
}

/// The boxes of every bubble, dot and marker over heads now, on the frame: what a hint card must
/// not cover.
pub(crate) fn rects(c: &Canvas, g: &Game, cam: (i32, i32)) -> Vec<(i32, i32, i32, i32)> {
    let l = layout(c, g, cam);
    l.speech.iter().map(|(_, p, _)| p.rect).chain(l.marks.iter().map(|m| m.1)).chain(l.pending.iter().map(|m| m.1)).chain(l.talks.iter().map(|t| t.4)).collect()
}

/// Draws the bubbles over the heads: the speech the player perceived, the three dots of a reply
/// due and the talks of villagers in view, the best heard first. None covers another. Reads the
/// game only; the dots move with the frame counter.
pub fn draw_talks(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    let l = layout(c, g, cam);
    for (i, pop, level) in &l.speech {
        let whisper = g.hearing.speech.bubbles[*i].whisper;
        fade_paint(c, *level, pop.rect, |c| draw_pop(c, pop, whisper));
    }
    for &(_, r, tx, level) in &l.marks {
        fade_paint(c, level, r, |c| draw_grey(c, r, tx, g.anim));
    }
    for &(who, r) in &l.pending {
        let (x, _) = g.feet(who);
        pending_dots(c, r, x - cam.0, g.anim);
    }
    for &(band, sx, sy, ref text, rect, level) in &l.talks {
        fade_paint(c, level, rect, |c| {
            if band == Band::Far {
                grey_bubble(c, g.screen.world, sx, sy, g.anim);
            } else {
                let pop = Pop { rect, tx: sx.clamp(rect.0 + 8, rect.0 + rect.2 - 9), above: rect.1 + rect.3 <= sy + 1, lines: bubble_lines(text) };
                draw_pop(c, &pop, false);
            }
        });
    }
}

/// A talk bubble placed on the frame: band, tail point, text, box (x, y, w, h) and fade level.
pub(crate) type Placed = (Band, i32, i32, String, (i32, i32, i32, i32), u8);

/// The talk bubbles to draw: band, tail point on the frame, text, box (x, y, w, h) and fade level,
/// the best heard first, each kept inside the world and none covering another or a box in
/// `taken`. A speaker whose feet are outside the world is left out.
fn talk_rects(c: &Canvas, g: &Game, cam: (i32, i32), taken: &[R]) -> Vec<Placed> {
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
        let rect = if band == Band::Far { grey_rect(v, sx, sy) } else { place(c, v, sx, sy, bubble_lines(&text), taken).rect };
        if out.iter().any(|r| overlap(r.4, rect)) || taken.iter().any(|&r| near(r, rect)) {
            continue;
        }
        speakers.push(t.speaker);
        let level = g.talk_fade(t).unwrap_or(4);
        out.push((band, sx, sy, text, rect, level));
    }
    out
}

/// Paints a talk bubble at `level` quarters: whole at 4; below that, its pixels are kept by the
/// ordered dither of `DITHER`, so the bubble thins out and goes. `(x, y, w, h)` is its box.
fn fade_paint(c: &mut Canvas, level: u8, (x, y, w, h): R, paint: impl FnOnce(&mut Canvas)) {
    if level >= 4 {
        paint(c);
        return;
    }
    let (cw, ch) = c.size();
    let mut scratch = platform::Frame::new(cw.max(1) as usize, ch.max(1) as usize);
    paint(&mut Canvas::new(&mut scratch));
    // The box, its tail and a margin for the outline.
    for py in (y - TAIL - 2).max(0)..(y + h + TAIL + 2).min(ch) {
        for px in (x - 2).max(0)..(x + w + 2).min(cw) {
            let p = scratch.pixels[py as usize * scratch.w + px as usize];
            if p != 0 && DITHER[((py & 1) * 2 + (px & 1)) as usize] < level {
                c.pixel(px, py, p);
            }
        }
    }
}

/// True when two rectangles (x, y, w, h) come within a few pixels of one another.
fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 + 6 && b.0 < a.0 + a.2 + 6 && a.1 < b.1 + b.3 + 14 && b.1 < a.1 + a.3 + 14
}

/// The three dots of a reply that is due, in a small bubble over the villager (box `r`, the
/// tail at x `x`): one dot lifts in turn, so that the dots are seen to move.
fn pending_dots(c: &mut Canvas, r: R, x: i32, age: u64) {
    let (bx, by, w, h) = r;
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, pal::PAPER);
    let tx = x.clamp(bx + 6, bx + w - 7);
    for i in 0..4 {
        c.fill(tx - (4 - i), by + h + i, 2 * (4 - i) + 1, 1, pal::INK);
        if 3 - i > 0 {
            c.fill(tx - (3 - i), by + h - 1 + i, 2 * (3 - i) + 1, 1, pal::PAPER);
        }
    }
    let lift = (age / 12 % 3) as i32;
    for k in 0..3 {
        let up = if k == lift { 3 } else { 0 };
        c.fill(bx + 7 + k * 9, by + 9 - up, 4, 4, pal::INK);
    }
}

/// Where the grey bubble over a point stands: (x, y, w, h), kept inside the world `v`.
fn grey_rect(v: pane::Rect, x: i32, y: i32) -> (i32, i32, i32, i32) {
    let (w, h) = (34, 18);
    let bx = (x - w / 2).clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let by = (y - h - 5).clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    (bx, by, w, h)
}

/// A grey bubble with three dots, one of them lifting in turn, over the point (x, y).
fn grey_bubble(c: &mut Canvas, v: pane::Rect, x: i32, y: i32, age: u64) {
    draw_grey(c, grey_rect(v, x, y), x, age);
}

/// The grey bubble in box `r`, its tail at x `x`: dimmed, its dots moving every ten frames.
fn draw_grey(c: &mut Canvas, r: R, x: i32, age: u64) {
    let (bx, by, w, h) = r;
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

    pub(super) fn emission(id: u64, speaker: PersonId, surface: &str, volume: Volume) -> SpeechEmission {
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

    pub(super) fn heard(id: u64, who: PerceivedSpeaker, surface: &str, clarity: u16, tone: Volume) -> HeardSpeech {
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
        // A speaker seen and not known is worded by the stream from what the character has seen of
        // them (`known`), so the line carries the speaker and only the words.
        let d = heard(1, PerceivedSpeaker::Seen("a tall woman".into()), "Mind ...", 20_000, Volume::Call);
        assert_eq!(project(ME, &e, Some(&d), false).line.unwrap(), Said { speaker: Some(A), text: "Mind ...".into() });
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

    #[test]
    fn a_bubble_stays_by_the_length_of_its_line_up_to_a_limit() {
        assert_eq!(stay("Hello."), SHOW);
        assert_eq!(stay(&"a".repeat(40)), SHOW);
        let mid = stay(&"a".repeat(100));
        assert!(mid > SHOW && mid < 3 * SHOW, "{mid}");
        assert!(stay(&"a".repeat(200)) > mid);
        assert_eq!(stay(&"a".repeat(2000)), 3 * SHOW, "the limit");
    }

    #[test]
    fn a_bubble_is_capped_in_height_and_shows_that_it_was_cut() {
        let long = "the grain is late and the cart has not come since the snow began to fall over the valley ".repeat(6);
        let lines = bubble_lines(&long);
        assert_eq!(lines.len(), MAX_LINES);
        assert!(lines.last().unwrap().ends_with(".."), "{lines:?}");
        assert_eq!(bubble_lines("Good day."), ["Good day."]);
    }

    #[test]
    fn a_bubble_keeps_clear_of_the_boxes_given_and_stays_in_the_world() {
        let mut frame = crate::screen::test_frame();
        let c = Canvas::new(&mut frame);
        let v = pane::Rect::new(0, 0, 400, 300);
        let first = place(&c, v, 200, 150, bubble_lines("Good day to you, friend."), &[]);
        let second = place(&c, v, 210, 150, bubble_lines("And to you, a fine morning."), &[first.rect]);
        assert!(!near(first.rect, second.rect), "{:?} {:?}", first.rect, second.rect);
        for r in [first.rect, second.rect] {
            assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= 400 && r.1 + r.3 <= 300, "{r:?}");
        }
        // Near the top edge a bubble goes below its point.
        let top = place(&c, v, 200, 6, bubble_lines("Hello"), &[]);
        assert!(!top.above && top.rect.1 >= 2);
    }

    #[test]
    fn names_are_found_by_capitalised_first_names_and_an_opening_word_needs_a_comma() {
        let g = crate::session(&crate::parse_options(&[]), false);
        let w = g.sim.world();
        let p = PersonId(2);
        let n = w.person(p).name.split(' ').next().unwrap().to_string();
        assert!(names_in(w, 16, &format!("Ask {n} about it.")).contains(&p));
        assert!(names_in(w, 16, &format!("{n}, come in.")).contains(&p));
        assert!(!names_in(w, 16, &format!("{n} is late.")).contains(&p), "an opening word needs a comma");
        assert!(!names_in(w, 16, &format!("ask {} about it.", n.to_lowercase())).contains(&p));
        assert!(names_in(w, 16, "The well is low.").is_empty());
    }
}

#[cfg(test)]
mod claim_tests {
    use know::fx::FrameForms;
    use super::*;
    use crate::journal::Journal;
    use know::fx::Belief;
    use overmind::claim_of;
    use world::{Frame, Params, Pos, Ref, Thing, Verb, When};

    /// The old `loudness` on a frame: the oracle of `reads::loudness`.
    fn loudness(f: &Frame) -> i32 {
        match f.verb {
            Verb::Attack | Verb::Kill | Verb::Flee | Verb::Fright | Verb::Ruin | Verb::Quarrel | Verb::Insult | Verb::Rescue => 1,
            Verb::Feel | Verb::Owe | Verb::Steal | Verb::Lie | Verb::BreakPromise | Verb::Trespass => -1,
            _ => 0,
        }
    }

    pub(super) fn noon(seed: u64) -> Game {
        let mut g = Game::start(&Params { seed, size: 44, people: 16, scenario: world::Scenario::Town }, 32, Journal::on("test"));
        g.sim.advance(6 * 3600);
        g.prejot();
        g
    }

    pub(super) fn pair(g: &Game) -> (PersonId, PersonId) {
        let out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect();
        for &a in &out {
            for &b in &out {
                if a != b && g.tile_of(a).steps_to(g.tile_of(b)) <= 3 {
                    return (a, b);
                }
            }
        }
        panic!("nobody stands near anybody");
    }

    /// Deeds whole and blurred, feelings, a warning and a confidence.
    fn set(a: PersonId, b: PersonId) -> Vec<Frame> {
        let place = kernel::PlaceId(1);
        let mut out = vec![
            world::social::deed(Verb::Kill, a, Ref::Beast(world::beast::BOAR), Thing::None, place, 3),
            world::social::deed(Verb::Attack, b, Ref::Person(a), Thing::None, place, 2),
            world::social::deed(Verb::Give, a, Ref::Person(b), Thing::Item(world::items::Item::Meat as u8), place, 4),
            world::social::deed(Verb::Steal, b, Ref::Person(a), Thing::Item(world::items::Item::Meat as u8), place, 4),
            world::social::asks_feeling(a, b),
            Frame::new(Verb::Feel).agent(Ref::Person(a)).patient(Ref::Person(b)),
            Frame::new(Verb::Lie).agent(Ref::Person(b)).patient(Ref::Person(a)).on(When::Day(1)),
        ];
        let blurred: Vec<Frame> = out.iter().map(|f| Frame { place: world::Where::Unknown, time: When::Unknown, ..*f }).collect();
        out.extend(blurred);
        out
    }

    #[test]
    fn the_words_of_a_telling_are_the_same_over_the_set_and_three_seeds() {
        for seed in 1..=3 {
            let mut g = noon(seed);
            let (a, b) = pair(&g);
            for (i, f) in set(a, b).iter().enumerate() {
                if i % 2 == 0 {
                    let belief = Belief { claim: *f, confidence: Unit::from_percent(70), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
                    g.soc.minds.learn(a, belief);
                }
                for mark in [0, 7, 31] {
                    assert_eq!(g.tell_words_claim(a, b, &claim_of(f), mark), g.tell_words_claim(a, b, &claim_of(f), mark), "seed {seed} {f:?}");
                    assert_eq!(loudness(f), reads::loudness(&claim_of(f)));
                }
            }
        }
    }

    #[test]
    fn of_claim_equals_the_frames_cover_over_a_set_with_blurred_claims() {
        let mut g = noon(1);
        let (a, b) = pair(&g);
        let fs = set(a, b);
        for (i, f) in fs.iter().enumerate().filter(|(i, _)| i % 3 != 2) {
            g.hearing.heard.push(Overheard { claim: claim_of(f), from: (i % 2 == 0).then_some(a), mark: i as u32 });
        }
        let old = |g: &Game, f: &Frame| g.hearing.heard.iter().rev().find(|o| o.claim.view().covers(f)).map(|o| o.from);
        for f in &fs {
            assert_eq!(old(&g, f), g.hearing.of_claim(&claim_of(f)));
        }
        assert!(fs.iter().any(|f| old(&g, f).is_some()) && fs.iter().any(|f| old(&g, f).is_none()));
    }

    impl Game {
        /// `catch_up` as it was on frames: the oracle.
        fn old_catch_up(&mut self, i: usize) {
            let t = &self.hearing.talks[i];
            let band = self.band(t);
            if band <= t.caught {
                return;
            }
            let (speaker, other, claim, mark, event, began) = (t.speaker, t.other, *t.claim.view(), t.mark, t.event, t.began);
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
            self.hearing.heard.push(Overheard { claim: claim_of(&frame), from, mark });
            let how = format!("overheard:{}{}", if band == Band::Near { "near" } else { "middle" }, from.map_or(String::new(), |p| format!(" from:{}", self.journal.name(p))));
            self.jot_learnt(self.player, &frame, &how, &[event]);
        }
    }

    /// After the same scripted talks, heard from every distance, the hearing, its hash, the
    /// mind, the chat's lines and the chronicle are what the frame form made.
    #[test]
    fn catch_up_leaves_what_the_frame_form_left() {
        let mut bands = [0u32; 4];
        for seed in 1..=3 {
            let (mut old, mut new) = (noon(seed), noon(seed));
            let (a, b) = pair(&old);
            let fs = set(a, b);
            let at = old.tile_of(a);
            for (k, f) in fs.iter().enumerate() {
                // Walk the player out from the speaker, one tile at a time, as the player approaches.
                for dx in [14, 9, 6, 3, 1] {
                    for g in [&mut old, &mut new] {
                        let p = Pos::new(at.x + dx, at.y);
                        (g.x, g.y) = (p.x * g.tile + g.tile / 2, p.y * g.tile + g.tile * 3 / 4);
                        if dx == 14 {
                            let (began, mark) = (g.sim.now(), 100 + k as u32);
                            let sentence = g.tell_words_claim(a, b, &claim_of(f), mark);
                            g.hearing.talks.push(Talk { speaker: a, other: b, claim: claim_of(f), sentence, born: 0, until: 1 << 40, began, mark, event: None, caught: Band::Out });
                        }
                    }
                    let i = old.hearing.talks.len() - 1;
                    bands[old.band(&old.hearing.talks[i]) as usize] += 1;
                    old.old_catch_up(i);
                    new.catch_up(i);
                    assert_eq!(old.hearing.talks[i].caught, new.hearing.talks[i].caught);
                }
            }
            let hash = |g: &Game| {
                let mut h = kernel::Hash64::new();
                g.hearing.hash_into(&mut h);
                h.finish()
            };
            assert_eq!(hash(&old), hash(&new), "seed {seed}");
            assert_eq!(old.hearing.heard, new.hearing.heard);
            assert_eq!(old.soc.minds.beliefs(old.player), new.soc.minds.beliefs(new.player));
            assert_eq!(old.lines.today().len(), new.lines.today().len());
            assert_eq!(old.journal.lines_from(0), new.journal.lines_from(0));
            assert!(!old.hearing.heard.is_empty());
        }
        assert!(bands[Band::Near as usize] > 0 && bands[Band::Middle as usize] > 0, "{bands:?}");
    }
}

/// The states of a villager's speech as the player sees it, through a real game at noon on seed 1:
/// out of range (nothing), detected (seen, nothing heard: a dimmed bubble with moving dots), partly
/// heard (the game's blurred words), fully heard (the line) and ended (the bubble fades and goes).
/// The bubble of each state is what `project` makes of what the player perceived.
#[cfg(test)]
mod state_tests {
    use super::speech_tests::{emission, heard};
    use super::claim_tests::{noon, pair};
    use super::*;
    use crate::screen::test_frame;
    use world::Pos;

    const SURFACE_FULL: &str = "We have flour for two coins";
    const SURFACE_BLURRED: &str = "We have ... for two ...";

    /// The game at noon, its screen laid out as a session's, organic speech; `a` is a villager
    /// with no bubble yet.
    fn scene() -> (Game, PersonId) {
        let mut g = noon(1);
        g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
        g.life.set_speech_mode(SpeechMode::Organic);
        g.hearing.speech.show = true;
        let (a, _) = pair(&g);
        g.hearing.speech.bubbles.clear();
        (g, a)
    }

    /// Puts a bubble of `mark` over `who`, for `SHOW` frames from now.
    fn bubble(g: &mut Game, who: PersonId, mark: Mark) {
        let id = SpeechId(1000 + g.hearing.speech.bubbles.len() as u64);
        g.hearing.speech.bubbles.push(SpeechBubble { id, who, mark, whisper: false, until: g.age + SHOW });
    }

    /// The mark the game makes of a line `said` by `who` that the player heard as `words` at
    /// `clarity` (0 is nothing heard), with `who` seen or not.
    fn perceive(g: &Game, who: PersonId, said: &str, words: &str, clarity: u16, seen: bool) -> Option<Mark> {
        let e = emission(1, who, said, Volume::Say);
        let h = (clarity > 0).then(|| heard(1, PerceivedSpeaker::Known(who), words, clarity, Volume::Say));
        project(g.player, &e, h.as_ref(), seen).bubble
    }

    /// Puts the player `dx` and `dy` tiles from `from`.
    fn stand(g: &mut Game, from: PersonId, dx: i32, dy: i32) {
        let at = g.tile_of(from);
        let p = Pos::new(at.x + dx, at.y + dy);
        (g.x, g.y) = (p.x * g.tile + g.tile / 2, p.y * g.tile + g.tile * 3 / 4);
    }

    /// The boxes and text of what is drawn over heads now.
    fn laid_out(g: &Game) -> Layout {
        let mut f = test_frame();
        let c = Canvas::new(&mut f);
        layout(&c, g, g.camera())
    }

    /// The nearest place round `a` where `shown` holds of what is laid out.
    fn spot(g: &mut Game, a: PersonId, shown: impl Fn(&Layout) -> bool) {
        let mut cands: Vec<(i32, i32)> = (-8..=8).flat_map(|dx| (-6..=6).map(move |dy| (dx, dy))).collect();
        cands.sort_by_key(|&(dx, dy)| (dx.abs() + dy.abs(), dx, dy));
        for (dx, dy) in cands {
            stand(g, a, dx, dy);
            if shown(&laid_out(g)) {
                return;
            }
        }
        panic!("no place where it is shown");
    }

    fn picture(g: &Game) -> platform::Frame {
        let mut f = test_frame();
        draw_talks(&mut Canvas::new(&mut f), g, g.camera());
        f
    }

    fn lit(f: &platform::Frame) -> usize {
        f.pixels.iter().filter(|&&p| p != 0).count()
    }

    fn count(f: &platform::Frame, colour: u8) -> usize {
        f.pixels.iter().filter(|&&p| p == colour).count()
    }

    #[test]
    fn out_of_range_draws_nothing() {
        let (mut g, a) = scene();
        bubble(&mut g, a, Mark::Words(SURFACE_FULL.to_string()));
        bubble(&mut g, a, Mark::Talking);
        stand(&mut g, a, 14, 0);
        let l = laid_out(&g);
        assert!(l.speech.is_empty() && l.marks.is_empty() && l.talks.is_empty());
        assert_eq!(lit(&picture(&g)), 0);
        assert_eq!(perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 0, false), None, "unseen and unheard: no mark");
    }

    #[test]
    fn detected_draws_dimmed_dots() {
        let (mut g, a) = scene();
        assert_eq!(perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 0, true), Some(Mark::Talking));
        bubble(&mut g, a, Mark::Talking);
        spot(&mut g, a, |l| !l.marks.is_empty());
        let f = picture(&g);
        assert!(count(&f, pal::SHADE) > 0, "a dimmed bubble");
        assert_eq!(count(&f, pal::PAPER), 3 * 16, "three dots of four by four");
        assert!(laid_out(&g).speech.is_empty(), "no words are shown");
    }

    #[test]
    fn the_dots_move() {
        let (mut g, a) = scene();
        bubble(&mut g, a, Mark::Talking);
        spot(&mut g, a, |l| !l.marks.is_empty());
        let first = picture(&g);
        g.age += 10;
        g.anim += 10;
        let second = picture(&g);
        assert_ne!(first.pixels, second.pixels, "one dot lifts in turn every ten frames");
        assert_eq!(count(&second, pal::PAPER), 3 * 16);
    }

    #[test]
    fn partly_heard_blurs() {
        let (mut g, a) = scene();
        let mark = perceive(&g, a, SURFACE_FULL, SURFACE_BLURRED, 40_000, true).expect("heard in part");
        assert_eq!(mark, Mark::Words(SURFACE_BLURRED.to_string()));
        bubble(&mut g, a, mark);
        spot(&mut g, a, |l| !l.speech.is_empty());
        let l = laid_out(&g);
        let text = l.speech[0].1.lines.join(" ");
        assert_eq!(text, SURFACE_BLURRED, "the words the game blurred, and no others");
        assert!(lit(&picture(&g)) > 0);
    }

    #[test]
    fn fully_heard_shows_the_line() {
        let (mut g, a) = scene();
        let mark = perceive(&g, a, SURFACE_FULL, SURFACE_FULL, 65_535, true).expect("heard whole");
        assert_eq!(mark, Mark::Words(SURFACE_FULL.to_string()));
        bubble(&mut g, a, mark);
        spot(&mut g, a, |l| !l.speech.is_empty());
        assert_eq!(laid_out(&g).speech[0].1.lines.join(" "), SURFACE_FULL);
    }

    #[test]
    fn an_ended_talk_fades() {
        let (mut g, a) = scene();
        bubble(&mut g, a, Mark::Words(SURFACE_FULL.to_string()));
        spot(&mut g, a, |l| !l.speech.is_empty());
        let until = g.hearing.speech.bubbles[0].until;
        // Frames left, from the whole bubble down to none: the lit pixels never grow, and go.
        let mut lit_by_left = Vec::new();
        for left in (0..=FADE + 2).rev() {
            g.age = until - left;
            lit_by_left.push(lit(&picture(&g)));
        }
        assert!(lit_by_left.windows(2).all(|w| w[1] <= w[0]), "{lit_by_left:?}");
        // Index i is `FADE + 2 - i` frames left; a quarter level (8 frames left) shows less than the whole.
        let at = |left: u64| lit_by_left[(FADE + 2 - left) as usize];
        assert!(at(FADE) > at(8) && at(8) > 0, "{lit_by_left:?}");
        assert_eq!(*lit_by_left.last().unwrap(), 0, "gone at its end");
    }
}

/// The talks of townspeople from the town's telling (the hearing path, in old speech mode and
/// the demo): out of range, detected, partly heard, fully heard and ended, through a real game.
#[cfg(test)]
mod talk_state_tests {
    use super::claim_tests::{noon, pair};
    use super::*;
    use crate::screen::test_frame;
    use world::Pos;

    const SENTENCE: &str = "The grain is late and the cart has not come since the snow began to fall.";

    /// A talk from `a` to `b` begun now, to be shown for `SHOW` frames.
    fn talk_of(g: &Game, a: PersonId, b: PersonId, sentence: &str) -> Talk {
        let claim = crate::claims::asks_about(a, b);
        Talk { speaker: a, other: b, claim, sentence: sentence.to_string(), born: g.age, until: g.age + SHOW, began: g.sim.now(), mark: 7, event: None, caught: Band::Out }
    }

    /// The game with only this talk in hearing.
    fn with_talk(seed: u64, sentence: &str) -> (Game, PersonId) {
        let mut g = noon(seed);
        g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
        let (a, b) = pair(&g);
        g.hearing.talks = vec![talk_of(&g, a, b, sentence)];
        (g, a)
    }

    /// Puts the player `dx` and `dy` tiles from `from`.
    fn stand(g: &mut Game, from: PersonId, dx: i32, dy: i32) {
        let at = g.tile_of(from);
        let p = Pos::new(at.x + dx, at.y + dy);
        (g.x, g.y) = (p.x * g.tile + g.tile / 2, p.y * g.tile + g.tile * 3 / 4);
    }

    /// The nearest place round `a` where the talk is drawn in `band`.
    fn spot(g: &mut Game, a: PersonId, band: Band) {
        let mut cands: Vec<(i32, i32)> = (-14..=14).flat_map(|dx| (-8..=8).map(move |dy| (dx, dy))).collect();
        cands.sort_by_key(|&(dx, dy)| (dx.abs() + dy.abs(), dx, dy));
        for (dx, dy) in cands {
            stand(g, a, dx, dy);
            if placed(g).iter().any(|p| p.0 == band) {
                return;
            }
        }
        panic!("no place in {band:?}");
    }

    /// The frame as the bubbles draw it over an empty world.
    fn picture(g: &Game) -> platform::Frame {
        let mut f = test_frame();
        draw_talks(&mut Canvas::new(&mut f), g, g.camera());
        f
    }

    fn lit(f: &platform::Frame) -> usize {
        f.pixels.iter().filter(|&&p| p != 0).count()
    }

    fn count(f: &platform::Frame, colour: u8) -> usize {
        f.pixels.iter().filter(|&&p| p == colour).count()
    }

    /// The talks as placed on the frame now.
    fn placed(g: &Game) -> Vec<Placed> {
        let mut f = test_frame();
        let c = Canvas::new(&mut f);
        layout(&c, g, g.camera()).talks
    }

    #[test]
    fn out_of_range_draws_nothing() {
        let (mut g, a) = with_talk(1, SENTENCE);
        // Fourteen tiles east is past the view's edge: the talk is not seen at all.
        stand(&mut g, a, 14, 0);
        assert!(g.visible_talks().next().is_none());
        assert_eq!(lit(&picture(&g)), 0);
    }

    #[test]
    fn detected_draws_dimmed_dots() {
        let (mut g, a) = with_talk(1, SENTENCE);
        spot(&mut g, a, Band::Far);
        let f = picture(&g);
        assert!(count(&f, pal::SHADE) > 0, "the grey bubble");
        assert_eq!(count(&f, pal::PAPER), 3 * 16, "three dots of four by four");
        assert!(g.shown(&g.hearing.talks[0], Band::Far).is_empty(), "nothing is heard");
    }

    #[test]
    fn the_dots_move() {
        let (mut g, a) = with_talk(1, SENTENCE);
        spot(&mut g, a, Band::Far);
        let first = picture(&g);
        g.age += 10;
        g.anim += 10;
        let second = picture(&g);
        assert_ne!(first.pixels, second.pixels, "one dot lifts in turn every ten frames");
        assert_eq!(count(&second, pal::PAPER), 3 * 16);
    }

    #[test]
    fn partly_heard_blurs() {
        let (mut g, a) = with_talk(1, SENTENCE);
        spot(&mut g, a, Band::Middle);
        let words = g.shown(&g.hearing.talks[0], Band::Middle);
        assert!(words.contains("..."), "{words}");
        assert_ne!(words, SENTENCE);
        let on_frame = placed(&g);
        assert_eq!(on_frame.len(), 1);
        assert_eq!((on_frame[0].0, on_frame[0].3.as_str()), (Band::Middle, words.as_str()));
        assert!(lit(&picture(&g)) > 0);
    }

    #[test]
    fn fully_heard_shows_the_line() {
        let (mut g, a) = with_talk(1, SENTENCE);
        spot(&mut g, a, Band::Near);
        assert_eq!(g.shown(&g.hearing.talks[0], Band::Near), SENTENCE);
        let on_frame = placed(&g);
        assert_eq!((on_frame[0].0, on_frame[0].3.as_str()), (Band::Near, SENTENCE));
    }

    #[test]
    fn an_ended_talk_fades() {
        let (mut g, a) = with_talk(1, SENTENCE);
        spot(&mut g, a, Band::Near);
        let until = g.hearing.talks[0].until;
        // Frames left, from the whole talk down to none: the lit pixels never grow, and go.
        let mut lit_by_left = Vec::new();
        for left in (0..=FADE + 2).rev() {
            g.age = until - left;
            lit_by_left.push(lit(&picture(&g)));
        }
        assert!(lit_by_left.windows(2).all(|w| w[1] <= w[0]), "{lit_by_left:?}");
        // Index i is `FADE + 2 - i` frames left; a quarter level (8 frames left) shows less than the whole.
        let at = |left: u64| lit_by_left[(FADE + 2 - left) as usize];
        assert!(at(FADE) > at(8) && at(8) > 0, "{lit_by_left:?}");
        assert_eq!(*lit_by_left.last().unwrap(), 0, "gone at its end");
        assert_eq!(g.talk_fade(&g.hearing.talks[0]), None);
    }
}
