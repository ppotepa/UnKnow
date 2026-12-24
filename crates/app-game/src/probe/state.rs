//! What the game shows, as text: the rows of `state`, `look`, `inventory`, `research` and `speech`,
//! and the baseline a command is reported against.

use super::mouse::{hover_line, menu_lines, pointer_line, trade_lines};
use super::protocol::{facing, Row};
use crate::bubbles::{self, Mark};
use crate::focus::Holder;
use crate::game::Game;
use crate::lines::{Line, Source};
use crate::side::{chat, focus as card, say, status};
use kernel::{GameTime, PersonId};
use town::handle;
use town::item_words::{ItemWords, ThingWords};
use town::organic::{PerceivedAddress, PerceivedSpeaker, SpeechMode, SpeechTarget};
use world::built::UNIT;
use world::things::At;

/// The most chat lines `state` lists.
const STATE_LINES: usize = 12;

fn clock(second: u32) -> String {
    format!("{:02}:{:02}", second / 3600, second % 3600 / 60)
}

/// The name of the place the player is in: their room's, else the town's.
pub(super) fn here_name(g: &Game) -> String {
    let world = g.sim.world();
    g.room_place().map_or_else(|| world.name.clone(), |p| world.place(p).name.clone())
}

fn person_row(g: &Game, who: PersonId) -> String {
    let world = g.sim.world();
    let body = &g.sim.bodies()[who.index()];
    let at = g.tile_of(who);
    let row = Row::new("person").kv("id", who.0);
    let row = if g.known.recognised(who) { row.kv("name", &world.person(who).name) } else { row.kv("desc", g.known.describe(world, who)) };
    row.kv("x", at.x)
        .kv("y", at.y)
        .kv("level", body.floor.level())
        .kv("dist", at.steps_to(g.player_tile()))
        .kv("activity", format!("{:?}", body.activity).to_lowercase())
        .kv("action", crate::figures::action_of(g, who, body.moving).name())
        .kv("expression", format!("{:?}", g.sim.tension(who).expression()).to_lowercase())
        .done()
}

/// One `person` line for each person the player can see, then one `thing` line for each
/// thing in sight (with the living world on).
pub(crate) fn look(g: &Game) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..g.player.0 {
        let who = PersonId(i);
        if g.with_player(who) {
            out.push(person_row(g, who));
        }
    }
    // The beasts of the wild near enough to see, with what each does.
    if !g.indoors() {
        for (i, b) in g.beasts.iter().enumerate() {
            let pose = crate::beasts::pose_of(g, i);
            let dist = b.at.steps_to(g.player_tile());
            if (b.alive || pose == crate::beasts::BeastPose::Dead) && dist <= 12 {
                out.push(Row::new("beast").kv("id", i).kv("kind", if b.beast == overmind::Beast::Boar { "boar" } else { "squirrel" }).kv("x", b.at.x).kv("y", b.at.y).kv("dist", dist).kv("action", pose.name()).done());
            }
        }
    }
    let Some(living) = g.life.living() else { return out };
    let things = &living.things;
    let stand = g.stand();
    for (id, _) in handle::visible(g.sim.world(), things, &stand, &[]) {
        let Some(t) = things.get(id) else { continue };
        let at = match things.root(id) {
            At::Tile(p) => p,
            At::Floor { x, y, .. } => world::Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT)),
            At::Held(w) if w == g.player => g.player_tile(),
            At::Held(w) if w.index() < g.sim.bodies().len() => g.tile_of(w),
            _ => continue,
        };
        let mut row = Row::new("thing").kv("id", id.0).kv("kind", t.kind.name()).kv("qty", t.qty).kv("x", at.x).kv("y", at.y);
        // Inside a building x and y are the tile of the map under the thing; `at` is its place in units.
        if let At::Floor { place, level, x, y } = things.root(id) {
            row = row.kv("room", &g.sim.world().place(place).name).kv("level", level).kv("at", format!("{x},{y}"));
        }
        match t.at {
            At::On(s) => row = row.kv("on", s.0),
            At::In(s) => row = row.kv("in", s.0),
            At::Held(w) => row = row.kv("held", w.0),
            _ => {}
        }
        out.push(row.done());
    }
    out
}

fn chat_row(minute: u16, who: &str, text: &str, src: &str) -> String {
    Row::new("line").kv("t", clock(u32::from(minute) * 60)).kv("who", who).kv("text", text).kv("src", src).done()
}

/// A line of the record, as `line` text, with the words as they were said.
pub(super) fn record_row(g: &Game, l: &Line) -> String {
    let who = l.speaker.map_or_else(String::new, |p| chat::speaker(g, p));
    let src = match l.source {
        Source::Heard => "heard",
        Source::Said => "said",
        Source::Read => "read",
        Source::Saw => "saw",
        Source::TooFar => "toofar",
        Source::Hint => "hint",
    };
    let text = if l.source == Source::TooFar { "(too far to hear)" } else { l.text.as_str() };
    Row::new("line").kv("t", clock(l.second)).kv("who", who).kv("text", text).kv("src", src).done()
}

/// The organic records the player perceived, oldest first, each as a `speech` line. Own lines
/// are the words as sent; another's are the words as heard, from whom the player took them and
/// to whom. Never the original words, never a person's internal id: the research view has those.
fn perceived_speech(g: &Game) -> Vec<String> {
    let player = g.player;
    let chat = g.life.chat();
    let mut out = Vec::new();
    for em in chat.emissions() {
        let heard = if em.speaker == player { None } else { chat.heard_log().iter().rev().find(|h| h.speech == em.id && h.listener == player) };
        // The projection decides what the player perceived: nothing, when they heard none of it.
        if bubbles::project(player, em, heard, false).line.is_none() {
            continue;
        }
        let (from, text, to) = match heard {
            Some(h) => (perceived_speaker(g, &h.perceived_speaker), h.perceived_surface.clone(), perceived_address(&h.perceived_address)),
            None => (chat::speaker(g, player), em.surface.clone(), sent_to(em.target)),
        };
        out.push(
            Row::new("speech")
                .kv("id", em.id.0)
                .kv("at", clock((em.at.0 % GameTime::DAY) as u32))
                .kv("from", from)
                .kv("to", to)
                .kv("volume", format!("{:?}", em.volume).to_lowercase())
                .kv("text", text)
                .done(),
        );
    }
    out
}

/// Who the player took the speaker of a heard line to be: a known name, a description, or no one seen.
fn perceived_speaker(g: &Game, who: &PerceivedSpeaker) -> String {
    match who {
        PerceivedSpeaker::Known(p) => chat::speaker(g, *p),
        PerceivedSpeaker::Seen(description) => description.clone(),
        PerceivedSpeaker::Unseen => "someone unseen".to_string(),
    }
}

/// Whom the player took a heard line to be for.
fn perceived_address(a: &PerceivedAddress) -> &'static str {
    match a {
        PerceivedAddress::ToMe => "me",
        PerceivedAddress::ToOther(_) => "other",
        PerceivedAddress::Open => "open",
        PerceivedAddress::Unknown => "unknown",
    }
}

/// Whom the player's own line was for, as sent. A line said to oneself has no listener to name.
fn sent_to(t: SpeechTarget) -> &'static str {
    match t {
        SpeechTarget::Person(_) => "other",
        SpeechTarget::Open | SpeechTarget::Group(_) => "open",
        SpeechTarget::SelfTalk => "unknown",
    }
}

/// One `bubble` line for each bubble standing over a head: the perceived speaker, and the kind.
fn bubble_rows(g: &Game) -> Vec<String> {
    g.hearing
        .speech
        .bubbles
        .iter()
        .map(|b| {
            let kind = match (&b.mark, b.whisper) {
                (_, true) => "whisper",
                (Mark::Words(_), false) => "text",
                (Mark::Talking, false) => "marker",
            };
            Row::new("bubble").kv("id", b.id.0).kv("over", chat::speaker(g, b.who)).kv("kind", kind).done()
        })
        .collect()
}

/// The research view of organic speech: every record with its speaker, target and place, and
/// every delivery to a listener, clarity included. Only with `--research`.
fn research_rows(g: &Game) -> Vec<String> {
    let chat = g.life.chat();
    let mut out = Vec::new();
    for em in chat.emissions() {
        let mut row = Row::new("emit")
            .kv("id", em.id.0)
            .kv("speaker", em.speaker.0)
            .kv("target", format!("{:?}", em.target))
            .kv("place", format!("{},{}", em.place.tile.x, em.place.tile.y));
        if let Some(room) = em.place.room {
            row = row.kv("room", format!("{room:?}"));
        }
        out.push(row.kv("text", &em.surface).done());
    }
    for h in chat.heard_log() {
        out.push(Row::new("delivery").kv("id", h.speech.0).kv("listener", h.listener.0).kv("clarity", h.clarity.0).done());
    }
    out
}

/// The organic lines of `state`: the last few records the player perceived, the bubbles standing,
/// and, with `--research`, every record. Nothing at all in the old mode.
fn speech_view(g: &Game) -> Vec<String> {
    if g.life.speech_mode() != SpeechMode::Organic {
        return Vec::new();
    }
    let perceived = perceived_speech(g);
    let mut out = perceived[perceived.len().saturating_sub(STATE_LINES)..].to_vec();
    out.extend(bubble_rows(g));
    if g.research.is_some() {
        out.extend(research_rows(g));
    }
    out
}

/// The last `n` player-view `speech` lines, oldest first. `err` in the old mode.
pub(super) fn speech_reply(g: &Game, n: u32) -> Result<Vec<String>, String> {
    if g.life.speech_mode() != SpeechMode::Organic {
        return Err("speech is off; start with --speech organic".to_string());
    }
    let lines = perceived_speech(g);
    Ok(lines[lines.len().saturating_sub(n as usize)..].to_vec())
}

/// The card of what is in the ring, as one line.
fn card_row(g: &Game) -> String {
    let c = card::model(g);
    let offers: Vec<String> = c.offers.iter().map(|(k, w)| format!("{k} {w}")).collect();
    Row::new("card").kv("title", &c.title).kv("offers", offers.join("|")).kv("text", c.lines.join(" | ")).done()
}

/// The player's money, from `Life::coins`: the ledger's account when the living world is on (one
/// purse, packet 3S10), else the holdings. `purse` below is the same number read from the ledger.
fn coins_of(g: &Game) -> u32 {
    g.life.coins(&g.soc, g.player)
}

/// What the player carries: the old holdings, the town's things in hand, and the money.
pub(crate) fn inventory(g: &Game) -> Vec<String> {
    let me = g.player.index();
    let mut out = Vec::new();
    for (item, n) in g.soc.goods[me].items() {
        out.push(Row::new("item").kv("kind", item.name()).kv("qty", n).done());
    }
    if let Some(l) = g.life.living() {
        for id in l.things.held_by(g.player) {
            if let Some(t) = l.things.get(id) {
                out.push(Row::new("held").kv("id", id.0).kv("kind", t.kind.name()).kv("qty", t.qty).kv("owner", format!("{:?}", t.owner)).done());
            }
        }
    }
    let mut purse = Row::new("coins").kv("coins", coins_of(g));
    if let Some(l) = g.life.living() {
        purse = purse.kv("purse", l.ledger.coins(town::ledger::Account::Person(g.player)));
    }
    out.push(purse.done());
    out
}

/// Where the player is in the solid world and through which camera they are seen: the building, the level, the room by
/// its use and its number on the level (none in a doorway), the camera by its number of how many the level has and the
/// number of its room. Out of doors the camera follows the player.
fn where_row(g: &Game) -> String {
    let row = Row::new("where");
    let Some(level) = g.building().and_then(|b| b.level(g.floor.level())) else {
        return row.kv("building", "none").kv("camera", "follows").done();
    };
    let named = |r: usize| format!("{}:{r}", format!("{:?}", level.rooms[r].purpose).to_lowercase());
    let row = row.kv("building", here_name(g)).kv("level", level.nr).kv("room", level.room_at(g.x, g.y).map_or("doorway".to_string(), named));
    match crate::view::camera(g) {
        Some(l) => row.kv("camera", format!("{}/{}", l.nr + 1, l.of)).kv("camera_room", l.room),
        None => row.kv("camera", "none"),
    }
    .done()
}

pub(crate) fn state(g: &Game) -> Vec<String> {
    let now = g.sim.now();
    let mut out = vec![Row::new("time").kv("day", status::day_number(g, now.day())).kv("clock", clock((now.0 % GameTime::DAY) as u32)).kv("frame", g.age).done()];
    let at = g.player_tile();
    let me = g.player.index();
    let mut row = Row::new("player")
        .kv("x", at.x)
        .kv("y", at.y)
        .kv("place", here_name(g))
        .kv("inside", u8::from(g.indoors()))
        .kv("level", g.floor.level())
        .kv("at", format!("{},{}", g.x, g.y))
        .kv("facing", facing(g.facing).word())
        .kv("action", crate::figures::action_of(g, g.player, g.walked > 0).name())
        .kv("carrying", if crate::figures::carrying_of(g, g.player) { "yes" } else { "no" })
        .kv("health", status::health_word(g.soc.health[me].min(100)))
        .kv("coins", coins_of(g));
    // With the living world on, what the town's ledger holds for the player (trade in the chat moves these).
    if let Some(l) = g.life.living() {
        row = row.kv("purse", l.ledger.coins(town::ledger::Account::Person(g.player)));
    }
    out.push(row.done());
    let part = match g.focus.holder() {
        Holder::World | Holder::Window => "world",
        Holder::Book => "book",
        Holder::Chat => "chat",
        Holder::Composer if say::typing(g) => "line",
        Holder::Composer => "chat",
    };
    out.push(Row::new("focus").kv("part", part).done());
    out.push(where_row(g));
    out.push(hover_line(g));
    out.push(pointer_line(g));
    out.extend(menu_lines(g));
    out.extend(crate::objects::probe_lines(g));
    out.extend(crate::board_screen::probe_lines(g));
    out.extend(g.task_probe());
    out.extend(trade_lines(g));
    if let Some(l) = g.life.living() {
        out.push(Row::new("terrain").kv("rev", l.terrain.rev()).done());
        for p in g.life.projects().list() {
            out.push(
                Row::new("project")
                    .kv("id", p.id.0)
                    .kv("kind", format!("{:?}", p.kind).split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_lowercase())
                    .kv("state", format!("{:?}", p.state))
                    .kv("tiles", format!("{}/{}", p.done, p.plan.len()))
                    .kv("day", p.since_day)
                    .done(),
            );
        }
    }
    out.extend(look(g));
    let c = chat::model(g);
    let lines = &c.opened().lines;
    for l in &lines[lines.len().saturating_sub(STATE_LINES)..] {
        out.push(chat_row(l.minute, &l.speaker, &l.text, &format!("{:?}", l.source).to_lowercase()));
    }
    out.extend(speech_view(g));
    if let Some((text, _)) = &g.toast {
        out.push(Row::new("toast").kv("text", text).done());
    }
    out.push(card_row(g));
    out.push(Row::new("audible").kv("music", if g.audible.music { "on" } else { "off" }).kv("effects", if g.audible.effects { "on" } else { "off" }).kv("volume", g.audible.volume).done());
    if g.say.on {
        let text = g.say.editor.text();
        let cursor = text[..g.say.editor.cursor().min(text.len())].chars().count();
        out.push(Row::new("input").kv("text", text).kv("cursor", cursor).done());
        for (i, h) in g.say.hints.iter().enumerate() {
            out.push(Row::new("hint").kv("n", i + 1).kv("text", h).kv("chosen", u8::from(g.say.hint == Some(i))).done());
        }
    }
    out
}

/// What a command left behind, to be reported: lines that came in, the toast and the card.
pub(super) struct Baseline {
    lines: usize,
    toast: Option<(String, u64)>,
}

pub(super) fn baseline(g: &Game) -> Baseline {
    Baseline { lines: g.lines.today().len(), toast: g.toast.clone() }
}

pub(super) fn report(g: &Game, b: &Baseline) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((text, _)) = g.toast.as_ref().filter(|t| b.toast.as_ref() != Some(t)) {
        out.push(Row::new("toast").kv("text", text).done());
    }
    let today = g.lines.today();
    for l in &today[b.lines.min(today.len())..] {
        out.push(record_row(g, l));
    }
    if g.offer.is_some() || g.conv.is_some() {
        out.push(card_row(g));
    }
    out
}

/// The research model of a person, as lines.
pub(super) fn research(g: &Game, id: u32) -> Result<Vec<String>, String> {
    use crate::side::research as r;
    if g.research.is_none() {
        return Err("research is off; start with --research".to_string());
    }
    if id as usize >= g.sim.bodies().len() {
        return Err(format!("no person {id}"));
    }
    let who = PersonId(id);
    let mut out = vec![Row::new("research").kv("id", id).kv("name", r::name_of(g, who)).done()];
    if let Some(a) = r::affect_view(g, who) {
        out.push(Row::new("affect").kv("expression", &a.expression).done());
        for b in &a.axes {
            out.push(Row::new("axis").kv("label", &b.label).kv("value", b.value).done());
        }
        for (n, p) in &a.channels {
            out.push(Row::new("channel").kv("name", n).kv("percent", p).done());
        }
    }
    if let Some(m) = r::mind_view(g, who) {
        out.push(Row::new("mind").kv("version", &m.version).kv("decision", &m.decision).kv("pending", m.pending).kv("updates", m.updates).kv("credited", m.credited).done());
        for b in &m.modules {
            out.push(Row::new("module").kv("label", &b.label).kv("value", b.value).done());
        }
        for (u, c) in &m.units {
            out.push(Row::new("unit").kv("name", u).kv("value", c).done());
        }
    }
    let (ledger, projects) = r::town_view(g);
    if let Some(l) = ledger {
        out.push(Row::new("ledger").kv("text", l).done());
    }
    for p in projects {
        out.push(Row::new("project").kv("text", p).done());
    }
    Ok(out)
}
