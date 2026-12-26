//! The slash commands of the free line: `/w NAME text` whispers to a named person near,
//! `/c text` calls, `/s text` says, `/to NAME text` says to a named addressee. A name with
//! spaces is put in quotes. A line that does not start with `/` is a plain say.
//!
//! `/trade`, `/give THING` and `/listen` say nothing: they do with the addressee of the line what
//! their offer list holds (`deed`).
//!
//! A person can be addressed only by what the player could call them: the name once it is
//! tied to the face, else what can be seen of them ("cook", "grey-haired").

use crate::game::{Game, Offer};
use kernel::PersonId;
use town::speech::Volume;

/// How far, in tiles, a line is said: the one rule of reach of the chat. Outdoors a person
/// farther than this does not hear a say, the head of the box does not count them, the focus
/// card does not show them and a name typed does not find them. Indoors the whole room is in
/// reach, as in the town's own speech (`town::speech::hearing`).
pub(crate) const REACH_TILES: i32 = 6;

/// Whether `p` stands within the reach of a line said by the player.
pub(crate) fn in_reach(g: &Game, p: PersonId) -> bool {
    p != g.player && g.with_player(p) && (g.indoors() || g.tile_of(p).steps_to(g.player_tile()) as i32 <= REACH_TILES)
}

/// How many people stand in reach.
pub(crate) fn in_reach_count(g: &Game) -> usize {
    (0..g.player.0).map(PersonId).filter(|&p| in_reach(g, p)).count()
}

/// Who a line is for: the one a command names (`/w`, `/to`), the one a plain line names at its
/// start or end ("Mara, do you have flour?"), else `open_to`, the person the box was opened on.
/// An empty line is for `open_to`; a command that names no one or one who is not in reach is for
/// no one.
pub(crate) fn addressee(g: &Game, raw: &str, open_to: Option<PersonId>) -> Option<PersonId> {
    if raw.trim().is_empty() || deed(raw).is_some() {
        return open_to.filter(|&p| in_reach(g, p));
    }
    let parsed = parse(raw).ok()?;
    match &parsed.to {
        Some(name) => resolve(g, name),
        None if parsed.plain => vocative(g, &parsed.text).or(open_to.filter(|&p| in_reach(g, p))),
        None => None,
    }
}

/// A parsed line of the free line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Parsed {
    pub volume: Volume,
    /// The addressee as the player wrote it, if any.
    pub to: Option<String>,
    pub text: String,
    /// No command: an ordinary say (a call while Shift is held).
    pub plain: bool,
}

/// Why a line sends nothing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Bad {
    /// `/x` is not a command.
    Unknown(String),
    /// The command has no words, or no addressee to go with them.
    Empty,
}

/// A command of the line that says nothing and does something with its addressee.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Deed {
    Do(Offer),
    /// `/give` without a thing that can be given.
    GiveWhat,
}

/// The deed a line commands, if it is one of those commands.
pub(crate) fn deed(line: &str) -> Option<Deed> {
    let mut words = line.trim().strip_prefix('/')?.split_whitespace().map(str::to_lowercase);
    Some(Deed::Do(match words.next()?.as_str() {
        "trade" => Offer::Trade,
        "listen" => Offer::Listen,
        "give" => match words.next().as_deref() {
            Some("bread") => Offer::GiveBread,
            Some("hide") => Offer::GiveHide,
            Some("wood") => Offer::GiveWood,
            Some("herbs") => Offer::GiveHerbs,
            Some("meat") => Offer::Give,
            _ => return Some(Deed::GiveWhat),
        },
        _ => return None,
    }))
}

/// The name, bare or in quotes, at the start of `s`, and what follows it.
fn name_of(s: &str) -> (String, &str) {
    if let Some(q) = s.strip_prefix('"') {
        return match q.split_once('"') {
            Some((name, rest)) => (name.trim().to_string(), rest.trim()),
            None => (q.trim().to_string(), ""),
        };
    }
    match s.split_once(char::is_whitespace) {
        Some((name, rest)) => (name.to_string(), rest.trim()),
        None => (s.to_string(), ""),
    }
}

pub(crate) fn parse(line: &str) -> Result<Parsed, Bad> {
    let line = line.trim();
    let Some(cmd) = line.strip_prefix('/') else {
        return Ok(Parsed { volume: Volume::Say, to: None, text: line.to_string(), plain: true });
    };
    let (word, rest) = match cmd.split_once(char::is_whitespace) {
        Some((w, r)) => (w, r.trim()),
        None => (cmd, ""),
    };
    let (volume, addressed) = match word.to_lowercase().as_str() {
        "s" => (Volume::Say, false),
        "c" => (Volume::Call, false),
        "w" => (Volume::Whisper, true),
        "to" => (Volume::Say, true),
        _ => return Err(Bad::Unknown(format!("/{word}"))),
    };
    let (to, text) = if addressed {
        let (name, text) = name_of(rest);
        if name.is_empty() {
            return Err(Bad::Empty);
        }
        (Some(name), text)
    } else {
        (None, rest)
    };
    if text.is_empty() {
        return Err(Bad::Empty);
    }
    Ok(Parsed { volume, to, text: text.to_string(), plain: false })
}

/// Words of a description that say nothing about who ("man in an orange coat").
const FILLER: [&str; 8] = ["a", "an", "the", "in", "of", "with", "that", "there"];

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// Every query word starts some word of `of`.
fn covers(of: &[String], query: &[String]) -> bool {
    !query.is_empty() && query.iter().all(|q| of.iter().any(|w| w.starts_with(q.as_str())))
}

/// The one person near the player who answers to `query`: by the name the player knows,
/// else by what can be seen of them. `None` when nobody does or more than one does.
pub(crate) fn resolve(g: &Game, query: &str) -> Option<PersonId> {
    let q: Vec<String> = words(query).into_iter().filter(|w| !FILLER.contains(&w.as_str())).collect();
    if q.is_empty() {
        return None;
    }
    let world = g.sim.world();
    let near: Vec<PersonId> = (0..g.player.0)
        .map(PersonId)
        .filter(|&p| in_reach(g, p))
        .collect();
    let named: Vec<PersonId> = near.iter().copied().filter(|&p| g.known.named(p) && covers(&words(&world.person(p).name), &q)).collect();
    if !named.is_empty() {
        return (named.len() == 1).then(|| named[0]);
    }
    let seen: Vec<PersonId> = near.iter().copied().filter(|&p| !g.known.recognised(p) && covers(&words(&g.known.describe(world, p)), &q)).collect();
    (seen.len() == 1).then(|| seen[0])
}

/// The person near the player a line is spoken to, by what it says at its start or end: a name
/// the player knows ("Maren, do you have flour?") or a description of someone in reach ("Hey,
/// baker!", "Excuse me, man in orange"). `None` when no such address names exactly one person.
pub(crate) fn vocative(g: &Game, text: &str) -> Option<PersonId> {
    town::speech::vocatives(text).iter().find_map(|v| resolve(g, &v.phrase))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(volume: Volume, to: Option<&str>, text: &str, plain: bool) -> Result<Parsed, Bad> {
        Ok(Parsed { volume, to: to.map(str::to_string), text: text.to_string(), plain })
    }

    #[test]
    fn the_table_of_lines_parses_as_written() {
        let cases = [
            ("hello there", p(Volume::Say, None, "hello there", true)),
            ("/s hello", p(Volume::Say, None, "hello", false)),
            ("/c Help!", p(Volume::Call, None, "Help!", false)),
            ("/C Help!", p(Volume::Call, None, "Help!", false)),
            ("/w Bedre psst, come here", p(Volume::Whisper, Some("Bedre"), "psst, come here", false)),
            ("/w \"Bedre Harlley\" hi", p(Volume::Whisper, Some("Bedre Harlley"), "hi", false)),
            ("/to cook a loaf, please", p(Volume::Say, Some("cook"), "a loaf, please", false)),
            ("/to \"grey-haired smith\"   hello", p(Volume::Say, Some("grey-haired smith"), "hello", false)),
            ("/x hi", Err(Bad::Unknown("/x".into()))),
            ("/", Err(Bad::Unknown("/".into()))),
            ("/s", Err(Bad::Empty)),
            ("/c    ", Err(Bad::Empty)),
            ("/w", Err(Bad::Empty)),
            ("/w Bedre", Err(Bad::Empty)),
            ("/w \"Bedre Harlley\"", Err(Bad::Empty)),
            ("/to \"\" hi", Err(Bad::Empty)),
        ];
        for (line, want) in cases {
            assert_eq!(parse(line), want, "{line}");
        }
    }

    use crate::known::How;
    use crate::lines::{Source, Thread};
    use crate::{feed, session, Options};
    use town::speech::Reach;
    use platform::Key;

    fn options() -> Options {
        Options {
            seed: 1, scale: 2,  frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 120, mute: true, dev: false,
            keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None,
            group_conversations: false, scenario: None, no_trial: false, living: Some(true), road: false,
        }
    }

    /// A game with the player outdoors one tile from a townsperson who is outdoors too, and
    /// the name of that person known. Also a bystander farther away, if there is one.
    fn beside_someone() -> (Game, PersonId, Option<PersonId>) {
        let mut g = session(&options(), false);
        g.hints_on = false;
        let out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.sim.bodies()[p.index()].inside().is_none()).collect();
        assert!(out.len() >= 2, "nobody is outdoors");
        let mut pick = None;
        'find: for &a in &out {
            let at = g.tile_of(a);
            for &b in &out {
                let d = g.tile_of(b);
                let far = (d.x - at.x - 1).abs().max((d.y - at.y).abs());
                if b != a && (2..=6).contains(&far) {
                    pick = Some((a, Some(b)));
                    break 'find;
                }
            }
        }
        let (a, b) = pick.unwrap_or((out[0], None));
        let at = g.tile_of(a);
        g.stand_on(world::Pos::new(at.x + 1, at.y));
        g.known.introduce(a, How::Greeted, 0);
        (g, a, b)
    }

    #[test]
    fn a_whisper_reaches_only_the_addressee_beside_the_player() {
        let (mut g, a, b) = beside_someone();
        let name = g.sim.world().person(a).name.clone();
        let d = g.send(&format!("/w \"{name}\" psst")).expect("the whisper went");
        let by = |p: PersonId| d.iter().find(|d| d.listener == p).map(|d| d.reach);
        assert!(by(a).is_some_and(|r| r != Reach::OutOfRange), "{:?}", by(a));
        for x in d.iter().filter(|x| x.listener != a) {
            assert_eq!(x.reach, Reach::OutOfRange, "{x:?}");
        }
        if let Some(b) = b {
            assert_eq!(by(b), Some(Reach::OutOfRange));
        }
        // Organic speech shows the own line as the projection of its emission, with the words as sent.
        g.project_speech();
        let last: Vec<String> = g.lines.in_thread(Thread::Here).filter(|l| l.source == Source::Said).map(|l| l.text.clone()).collect();
        // The line is marked in the stream as a whisper, to the one it was whispered to.
        assert_eq!(last, [format!("whisper to {}: psst", g.known.short_label(g.sim.world(), a))]);
    }

    #[test]
    fn a_to_line_makes_the_named_listener_the_one_who_answers() {
        let (mut g, a, _) = beside_someone();
        g.life.set_speech_mode(town::organic::SpeechMode::Old);
        let first = g.sim.world().person(a).name.split(' ').next().unwrap().to_string();
        let d = g.send(&format!("/to {first} Good day to you.")).expect("the line went");
        for x in &d {
            if x.listener != a {
                assert_ne!(x.reach, Reach::Responding, "{x:?}");
            }
        }
        assert!(d.iter().any(|x| x.listener == a && matches!(x.reach, Reach::Attentive | Reach::Responding | Reach::Understood | Reach::Heard)));
        let said: Vec<String> = g.lines.in_thread(Thread::Here).filter(|l| l.source == Source::Said).map(|l| l.text.clone()).collect();
        assert_eq!(said, [format!("say to {first}: Good day to you.")]);
    }

    #[test]
    fn an_unknown_name_or_command_sends_nothing_and_keeps_the_line() {
        let (mut g, a, _) = beside_someone();
        let before = g.lines.in_thread(Thread::Here).count();
        assert!(g.send("/w Zzyzx psst").is_none());
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("Nobody near answers to that."));
        assert!(g.send("/x hi").is_none());
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("Unknown command /x. Use /w, /c, /s, /to, /trade, /give or /listen."));
        assert!(g.send("/s").is_none());
        // A name the player does not know is not used; the first name of a stranger does not match.
        let (mut h, _, _) = beside_someone();
        h.known = crate::known::Known::default();
        let first = h.sim.world().person(a).name.split(' ').next().unwrap().to_string();
        assert!(h.send(&format!("/w {first} psst")).is_none());
        // The toasts are the only lines the thread gained.
        assert!(g.lines.in_thread(Thread::Here).all(|l| l.source != Source::Said));
        assert!(g.lines.in_thread(Thread::Here).count() >= before);
        // The line stays typed when it cannot go.
        feed(&mut g, "T|type:/w Zzyzx psst|Z");
        assert_eq!(g.say.editor.text(), "/w Zzyzx psst");
    }

    #[test]
    fn a_learnt_name_matches_whole_first_and_last_and_a_refusal_is_no_chat_line() {
        let (mut g, a, _) = beside_someone();
        g.known = crate::known::Known::default();
        g.known.hear_name(a, How::Overheard, 0);
        let name = g.sim.world().person(a).name.clone();
        let parts: Vec<&str> = name.split(' ').collect();
        for q in [name.clone(), name.to_uppercase(), parts[0].to_string(), parts[parts.len() - 1].to_lowercase()] {
            assert_eq!(resolve(&g, &q), Some(a), "{q}");
        }
        let before = g.lines.in_thread(Thread::Here).count();
        assert!(g.send("/w Zzyzx psst").is_none());
        assert_eq!(g.lines.in_thread(Thread::Here).count(), before, "a refusal is only a toast");
        assert!(g.toast.is_some());
    }

    /// How many lines the player has sent into the town.
    fn said_by_player(g: &Game) -> usize {
        g.life.chat().emissions().iter().filter(|e| e.speaker == g.player).count()
    }

    fn organic_beside() -> (Game, PersonId) {
        let (mut g, a, _) = beside_someone();
        g.life.set_speech_mode(town::organic::SpeechMode::Organic);
        (g, a)
    }

    #[test]
    fn organic_talk_opens_the_box_addressed_and_enter_sends_one_line() {
        let (mut g, a) = organic_beside();
        let before = format!("{:?}", g.soc.people);
        let sent_before = said_by_player(&g);
        g.begin_talk(a);
        // Opening a talk sends the greeting; what is typed after it is one line more.
        let greeted = said_by_player(&g);
        assert_eq!(greeted, sent_before + 1, "the talk opens with one greeting");
        assert!(g.conv.is_none(), "no topic composer");
        assert!(g.say.line && g.say.to == Some(a) && g.typing());
        g.pasted("Good day to you.");
        g.key(Key::Confirm, true);
        // face to face the line opens again for the same person (epic #199)
        assert!(g.say.line && g.say.to == Some(a) && g.say.editor.text().is_empty());
        let sent: Vec<_> = g.life.chat().emissions().iter().filter(|e| e.speaker == g.player).collect();
        assert_eq!(sent.len(), greeted + 1, "the line typed is one line sent");
        assert_eq!(sent.last().map(|e| e.target), Some(town::organic::SpeechTarget::Person(a)));
        assert!(g.conv.is_none());
        assert_eq!(before, format!("{:?}", g.soc.people), "no exchange text or fact transfer");
    }

    #[test]
    fn organic_talk_escape_sends_nothing() {
        let (mut g, a) = organic_beside();
        g.begin_talk(a);
        let greeted = said_by_player(&g);
        g.pasted("never said");
        g.key(Key::Cancel, true);
        assert!(!g.say.line && g.say.to.is_none() && g.say.editor.text().is_empty());
        assert_eq!(said_by_player(&g), greeted, "nothing was sent after the greeting");
    }

    #[test]
    fn old_talk_still_opens_the_composer() {
        let (mut g, a, _) = beside_someone();
        g.life.set_speech_mode(town::organic::SpeechMode::Old);
        g.begin_talk(a);
        assert!(g.conv.is_some() && !g.say.line && g.say.to.is_none());
    }
}
