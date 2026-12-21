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
    /// Replies to the player held back for the dots (`hold.rs`): emission, speaker, frame it shows.
    held: Vec<(SpeechId, PersonId, u64)>,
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
        SpeechView { done: Vec::new(), bubbles: Vec::new(), show: true, to_me: Vec::new(), held: Vec::new() }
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

mod hearing;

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
    /// The villagers a reply is due from, with the box of their dots and the x of its tail (kept
    /// inside the box).
    pending: Vec<(PersonId, R, i32)>,
}

/// A point of the zoomed view (`g.view()`, what the world is drawn into at a zoom above one) on
/// the frame. The bubbles are laid out and drawn on the frame itself, so that their size stays
/// the same at every zoom (`frame` in view.rs draws them after the world is scaled up).
fn on_frame(g: &Game, x: i32, y: i32) -> (i32, i32) {
    let (v, z) = (g.screen.world, g.zoom.max(1));
    (v.x + (x - v.x) * z, v.y + (y - v.y) * z)
}

/// The boxes of the people in view, on the frame, that a bubble is placed beside rather than over:
/// from the top of the head to the feet, a third of a tile either way.
fn people_rects(g: &Game, cam: (i32, i32)) -> Vec<R> {
    let (view, z) = (g.view(), g.zoom.max(1));
    let mut out = Vec::new();
    let mut at = vec![(g.x, g.y)];
    at.extend((0..g.player.0).map(PersonId).filter(|&p| g.with_player(p) && g.in_view(p)).map(|p| g.feet(p)));
    for (x, y) in at {
        let (sx, sy) = (x - cam.0, y - cam.1);
        if !view.contains(sx, sy.min(view.y + view.h - 1)) {
            continue;
        }
        let (fx, fy) = on_frame(g, sx, sy);
        let (hw, hh) = (g.tile / 3 * z, g.tile * 21 / 16 * z);
        out.push((fx - hw, fy - hh, 2 * hw, hh));
    }
    out
}

/// The people whose dots show now: those the last line was for while a reply is due from the
/// town, and those whose reply is held back for the dots (`hold.rs`).
fn dotted(g: &Game) -> Vec<PersonId> {
    let held = g.hearing.speech.holding();
    let due = g.life.chat().reply_pending(g.player) || !g.say.held.is_empty();
    let mut who: Vec<PersonId> = if due { g.say.waiting.clone() } else { Vec::new() };
    who.extend(held.iter().copied());
    who.extend(g.say.held.iter().map(|h| h.0));
    who.sort();
    who.dedup();
    who.retain(|w| held.contains(w) || !g.hearing.speech.bubbles.iter().any(|b| b.who == *w && b.until > g.age));
    who
}

fn layout(c: &Canvas, g: &Game, cam: (i32, i32)) -> Layout {
    let (v, view) = (g.screen.world, g.view());
    let mut out = Layout { speech: Vec::new(), marks: Vec::new(), talks: Vec::new(), pending: Vec::new() };
    // An open window (drawn after the bubbles) is an obstacle like another bubble.
    let mut taken: Vec<R> = covered::open(g).into_iter().collect();
    if g.life.speech_mode() == SpeechMode::Organic {
        // Bubbles keep off the people (not off their own speaker's head: they stand above it).
        let people = people_rects(g, cam);
        for (i, b) in g.hearing.speech.bubbles.iter().enumerate() {
            let Some(level) = fade_of(b.until, g.age) else { continue };
            if !(b.who == g.player || (g.with_player(b.who) && g.in_view(b.who))) {
                continue;
            }
            let (x, y) = if b.who == g.player { (g.x, g.y) } else { g.feet(b.who) };
            let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
            if !view.contains(sx, sy.min(view.y + view.h - 1)) {
                continue;
            }
            let (sx, sy) = on_frame(g, sx, sy);
            match &b.mark {
                Mark::Words(text) => {
                    let avoid: Vec<R> = taken.iter().chain(people.iter()).copied().collect();
                    let pop = place(c, v, sx, sy, bubble_lines(text), &avoid);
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
        for who in dotted(g) {
            if who.index() >= g.sim.bodies().len() || !g.with_player(who) || !g.in_view(who) {
                continue;
            }
            let (x, y) = g.feet(who);
            let (sx, sy) = (x - cam.0, y - cam.1 - g.tile * 23 / 16);
            if !view.contains(sx, sy.min(view.y + view.h - 1)) {
                continue;
            }
            let (sx, sy) = on_frame(g, sx, sy);
            let r = grey_rect(v, sx, sy);
            taken.push(r);
            // The tail points at the head, but never off the box: clamped to it.
            out.pending.push((who, r, sx.clamp(r.0 + 6, r.0 + r.2 - 7)));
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
    // At a zoom above one the world is drawn small and scaled up: the bubbles wait and are drawn
    // after it, on the frame (`defer_bubbles`), so their text keeps its size. Off for now: nothing sets it.
    if g.pointer.combat.defer_bubbles {
        return;
    }
    let l = layout(c, g, cam);
    for (i, pop, level) in &l.speech {
        let whisper = g.hearing.speech.bubbles[*i].whisper;
        fade_paint(c, *level, pop.rect, |c| draw_pop(c, pop, whisper));
    }
    for &(_, r, tx, level) in &l.marks {
        fade_paint(c, level, r, |c| draw_grey(c, r, tx, g.anim));
    }
    for &(_, r, tx) in &l.pending {
        pending_dots(c, r, tx, g.anim);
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

mod covered;
mod hold;
pub(crate) use hold::{hold_for, spaced};
#[cfg(test)]
pub(crate) use hold::HOLD_MAX;
mod paint;
use paint::{talk_rects, fade_paint, pending_dots, grey_rect, grey_bubble, draw_grey};
pub(crate) use paint::Placed;

#[cfg(test)]
mod speech_tests;

#[cfg(test)]
mod zoom_tests;

#[cfg(test)]
mod claim_tests;

/// The states of a villager's speech as the player sees it, through a real game at noon on seed 1:
/// out of range (nothing), detected (seen, nothing heard: a dimmed bubble with moving dots), partly
/// heard (the game's blurred words), fully heard (the line) and ended (the bubble fades and goes).
/// The bubble of each state is what `project` makes of what the player perceived.
#[cfg(test)]
mod state_tests;

/// The talks of townspeople from the town's telling (the hearing path, in old speech mode and
/// the demo): out of range, detected, partly heard, fully heard and ended, through a real game.
#[cfg(test)]
mod talk_state_tests;
