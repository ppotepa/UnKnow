//! The player's book, on Tab: five sections switched by Left and Right or by
//! clicking their tabs. Things, Self, Requests, Journal, People. It shows
//! what the player knows and holds, never the true state of the world.

use crate::game::Game;
use crate::known::persons_of;
use platform::{Key, SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use kernel::Unit;
use world::{Belief, Evidence, Skill};

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;

/// The names of the sections, in order.
pub const SECTIONS: [&str; 5] = ["Things", "Self", "Requests", "Journal", "People"];

/// Which section of the book is open, and how far a list has scrolled.
#[derive(Clone, Copy, Default, Debug)]
pub struct Book {
    pub section: usize,
    /// Entries scrolled past, in the lists of requests, journal and people.
    pub scroll: usize,
}

/// A rectangle on the screen: x, y, width, height.
pub type Rect = (i32, i32, i32, i32);

/// The rectangles of the five tabs.
pub fn tabs() -> [Rect; 5] {
    let mut x = 20;
    let mut out = [(0, 0, 0, 0); 5];
    for (i, name) in SECTIONS.iter().enumerate() {
        let w = name.len() as i32 * 8 + 16;
        out[i] = (x, 14, w, 20);
        x += w + 4;
    }
    out
}

/// The tab under a point, if any.
pub fn tab_at(x: i32, y: i32) -> Option<usize> {
    tabs().iter().position(|&(tx, ty, w, h)| x >= tx && x < tx + w && y >= ty && y < ty + h)
}

/// One entry of a list: its lines, each with its colour.
pub struct Entry {
    pub lines: Vec<(String, u8)>,
}

impl Entry {
    fn height(&self) -> i32 {
        self.lines.len() as i32 * 12 + 8
    }
}

/// How sure a belief is, in words.
fn sure(b: &Belief) -> &'static str {
    match b.confidence.0 as u32 * 100 / 65535 {
        85.. => "sure",
        65..=84 => "fairly sure",
        40..=64 => "unsure",
        _ => "doubtful",
    }
}

/// A sentence with its first letter capital.
fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}

impl Game {
    /// How and when the player came by a belief, and how sure they are, in a line.
    pub fn learnt_line(&self, b: &Belief) -> String {
        let names = self.mind_names();
        let who = |p| names.seen(p);
        let how = match (b.evidence, b.teller, b.via) {
            (Evidence::Witnessed, ..) => "You saw it".to_string(),
            (Evidence::Own, ..) => "It touched you".to_string(),
            (Evidence::Told, None, _) => "Read on the board".to_string(),
            (Evidence::Hearsay, None, _) => "Heard in passing".to_string(),
            (Evidence::Told, Some(t), _) => format!("Told by {}", who(t)),
            (Evidence::Hearsay, Some(t), Some(v)) => format!("Told by {}, who had it from {}", who(t), who(v)),
            (Evidence::Hearsay, Some(t), None) => format!("Told by {}, who had it second hand", who(t)),
        };
        let how = match self.hearing.of(&b.claim) {
            Some(Some(p)) => format!("Overheard from {}", who(p)),
            Some(None) => "Overheard".to_string(),
            None => how,
        };
        let worn = if b.worn > 0 { "; worn with time" } else { "" };
        format!("{how}, day {}; {}{worn}", b.acquired.day() + 1, sure(b))
    }

    /// What the player holds as beliefs, newest first.
    fn beliefs_newest(&self) -> Vec<Belief> {
        let mut list = self.soc.minds.beliefs(self.player).to_vec();
        list.sort_by_key(|b| std::cmp::Reverse((b.acquired, b.claim)));
        list
    }

    /// One entry for a belief: its sentence, then where it came from.
    fn belief_entry(&self, b: &Belief, width: i32) -> Entry {
        let today = self.sim.now().day() as u32;
        let ink = if b.worn > 0 { pal::SHADE } else { pal::INK };
        let sentence = capital(&phrase::plain(&b.claim, today, &self.mind_names()));
        let mut lines: Vec<(String, u8)> = ui::wrap(&sentence, width).into_iter().map(|l| (l, ink)).collect();
        lines.extend(ui::wrap(&self.learnt_line(b), width).into_iter().map(|l| (l, pal::SHADE)));
        Entry { lines }
    }

    /// The journal: each belief with its source, newest first.
    pub fn journal_entries(&self, width: i32) -> Vec<Entry> {
        let mut entries = Vec::new();
        if let Some(w) = &self.winter {
            let terms = if let Some(host) = w.beds.route().and_then(|r| w.beds.host(r)) {
                let what = if w.beds.pledged() { "Bring a loaf to the square before the bell." } else { "Your place is secure." };
                format!("{} offered a winter place. {what}", self.winter_name(host))
            } else { "No winter place yet. File at the square.".into() };
            let text = format!("Winter register. Dinner at 20:00 on day {}. {terms}", w.clock.span.days());
            entries.push(Entry { lines: ui::wrap(&text, width).into_iter().map(|l| (l, pal::INK)).collect() });
        }
        if let Some(tale) = self.life.tales.heard(self.player) {
            let text = format!("A story I heard. {}", tale.words(self.sim.world()));
            entries.push(Entry { lines: ui::wrap(&text, width).into_iter().map(|l| (l, pal::INK)).collect() });
        }
        entries.extend(self.beliefs_newest().iter().map(|b| self.belief_entry(b, width)));
        entries
    }

    /// The requests: those taken up, with whom, on what terms and how they
    /// stand, then wishes read or told and not taken up.
    pub fn request_entries(&self, width: i32) -> Vec<Entry> {
        let wrap = |(text, head): (String, bool)| ui::wrap(&text, width).into_iter().map(move |l| (l, if head { pal::INK } else { pal::SHADE }));
        self.request_lines().into_iter().map(|e| Entry { lines: e.into_iter().flat_map(wrap).collect() }).collect()
    }

    /// Everyone the player knows something of, and what is known of each.
    pub fn people_entries(&self, width: i32) -> Vec<Entry> {
        let world = self.sim.world();
        let names = self.mind_names();
        let today = self.sim.now().day() as u32;
        let held = self.beliefs_newest();
        let who_of = |p| names.seen(p);
        let mut out = Vec::new();
        for (who, a) in self.known.listed() {
            let person = world.person(who);
            if !a.linked {
                if let Some(f) = a.name {
                    let mut lines = vec![(person.name.clone(), pal::INK)];
                    let source = format!("You know the name only: {}.", f.how.words(&who_of));
                    lines.extend(ui::wrap(&source, width).into_iter().map(|l| (l, pal::SHADE)));
                    out.push(Entry { lines });
                }
            }
            let Some(face) = a.face else { continue };
            let mut lines = vec![(capital(&self.known.title(world, who)), pal::INK)];
            let mut how = Vec::new();
            how.push(format!("You met them on day {}.", face.day + 1));
            if let Some(f) = a.name.filter(|_| a.linked) {
                how.push(format!("The name: {}.", f.how.words(&who_of)));
            }
            lines.extend(ui::wrap(&how.join(" "), width).into_iter().map(|l| (l, pal::SHADE)));
            lines.extend(ui::wrap(&self.regard_words(who), width).into_iter().map(|l| (l, pal::SHADE)));
            let about: Vec<&Belief> = held.iter().filter(|b| {
                (a.linked || a.name.is_none() && b.evidence >= Evidence::Witnessed) && persons_of(&b.claim).contains(&who)
            }).collect();
            for b in about.iter().take(2) {
                let text = format!("You know: {}", phrase::plain(&b.claim, today, &names));
                lines.extend(ui::wrap(&text, width).into_iter().map(|l| (l, pal::INK)));
            }
            if about.len() > 2 {
                lines.push((format!("... and {} more in your journal.", about.len() - 2), pal::SHADE));
            }
            out.push(Entry { lines });
        }
        out
    }

    /// How a person seems to regard the player, in words, from what the
    /// player has seen of them: nothing until they have spoken together.
    fn regard_words(&self, who: kernel::PersonId) -> String {
        let r = self.soc.minds.relation(who, self.player);
        if r.familiarity == 0 {
            return "They have not spoken with you.".to_string();
        }
        let liking = match r.liking {
            25.. => "seem to like you",
            ..=-25 => "seem to dislike you",
            _ => "seem undecided about you",
        };
        let trust = match r.trust {
            25.. => ", and to trust you",
            ..=-25 => ", and to distrust you",
            _ => "",
        };
        format!("They {liking}{trust}.")
    }

    /// The player's own state in plain words.
    pub fn self_lines(&self) -> Vec<String> {
        let held = self.soc.goods[self.player.index()];
        let health = match self.soc.health[self.player.index()] {
            80.. => "well",
            50..=79 => "a little bruised",
            25..=49 => "hurt",
            _ => "badly hurt",
        };
        let t = self.player_tension;
        let level = |u: Unit, low: &'static str, mid: &'static str, high: &'static str| match u.0 as u32 * 100 / 65535 {
            ..=24 => low,
            25..=49 => mid,
            _ => high,
        };
        let mut out = vec![
            format!("You are {health}."),
            format!("You carry {} coins.", held.coins),
            format!("Your nerves are {}.", level(t.anxiety, "calm", "uneasy", "frayed")),
            format!("Your temper is {}.", level(t.irritability, "even", "short", "hot")),
            format!("You feel {} of others.", level(t.suspicion, "trusting", "wary", "suspicious")),
        ];
        let sheet = self.soc.people[self.player.index()].sheet;
        let names = ["reading", "speaking", "charm", "guile", "grit", "lore"];
        for (s, name) in Skill::ALL.iter().zip(names) {
            let word = match sheet.skill(*s) {
                ..=24 => "poor",
                25..=39 => "fair",
                40..=54 => "good",
                _ => "keen",
            };
            out.push(format!("Your {name} is {word}."));
        }
        out
    }

    /// A key while the book is open.
    pub fn book_key(&mut self, key: Key) {
        match key {
            Key::Left => self.open_section((self.book.section + SECTIONS.len() - 1) % SECTIONS.len()),
            Key::Right => self.open_section((self.book.section + 1) % SECTIONS.len()),
            Key::Cancel | Key::Menu => self.inv = None,
            Key::Up | Key::Down if self.book.section != 0 => self.scroll_book(if key == Key::Up { -1 } else { 1 }),
            _ if self.book.section == 0 => self.inventory_key(key),
            _ => {}
        }
    }

    /// Opens a section of the book from its start.
    pub fn open_section(&mut self, section: usize) {
        self.book = Book { section: section.min(SECTIONS.len() - 1), scroll: 0 };
    }

    /// Scrolls the open list by entries, kept in range.
    pub fn scroll_book(&mut self, by: i32) {
        let n = match self.book.section {
            2 => self.request_entries(W - 64).len(),
            3 => self.journal_entries(W - 64).len(),
            4 => self.people_entries(W - 64).len(),
            _ => 0,
        };
        let top = self.book.scroll as i32 + by;
        self.book.scroll = top.clamp(0, n.saturating_sub(1) as i32) as usize;
    }
}

/// The tab bar over the page.
fn tab_bar(c: &mut Canvas, open: usize) {
    for (i, (x, y, w, h)) in tabs().into_iter().enumerate() {
        let on = i == open;
        c.fill(x, y, w, h, pal::INK);
        c.fill(x + 1, y + 1, w - 2, h - 2, if on { pal::ACCENT } else { pal::PAPER });
        c.text(x + 8, y + 6, SECTIONS[i], if on { pal::PAPER } else { pal::INK }, 1);
    }
}

/// A scrolling list of entries from the scroll position down, with a count at the foot.
fn list(c: &mut Canvas, entries: &[Entry], scroll: usize, empty: &str) {
    if entries.is_empty() {
        c.text(28, 56, empty, pal::INK, 1);
        return;
    }
    let (top, bottom) = (46, H - 42);
    let mut y = top;
    for e in entries.iter().skip(scroll) {
        if y + e.height() > bottom {
            break;
        }
        for (k, (line, ink)) in e.lines.iter().enumerate() {
            c.text(28, y + k as i32 * 12, line, *ink, 1);
        }
        y += e.height();
        c.fill(28, y - 5, W - 64, 1, pal::SHADE);
    }
    let more = format!("{}/{}", scroll.min(entries.len().saturating_sub(1)) + 1, entries.len());
    c.text(W - 24 - c.text_width(&more, 1), H - 30, &more, pal::SHADE, 1);
}

/// The self page: the player's figure beside their state in words.
fn self_page(c: &mut Canvas, g: &Game) {
    ui::panel(c, 24, 48, 136, 176);
    c.fill(27, 51, 130, 170, pal::GRASS);
    let expression = g.player_tension.expression();
    let figure = crate::view::figure(g.look, sim::Facing::Down, crate::view::face(expression), 0);
    present::sprite::person(c, 92, 214, 7, &figure);
    for (i, line) in g.self_lines().iter().enumerate() {
        c.text(184, 56 + i as i32 * 18, line, pal::INK, 1);
    }
}

/// The whole book on the screen.
pub fn book(c: &mut Canvas, g: &Game) {
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);
    tab_bar(c, g.book.section);
    let width = W - 64;
    match g.book.section {
        0 => crate::things::inventory(c, g),
        1 => self_page(c, g),
        2 => list(c, &g.request_entries(width), g.book.scroll, "Nobody has asked you for anything."),
        3 => list(c, &g.journal_entries(width), g.book.scroll, "You have heard and seen nothing worth noting yet."),
        _ => list(c, &g.people_entries(width), g.book.scroll, "You know nobody yet."),
    }
    let foot = if g.book.section == 0 { "Left/Right section   Up/Down choose   Z use   Tab or X close" } else { "Left/Right section   Up/Down scroll   Tab or X close" };
    c.text(24, H - 24, foot, pal::SHADE, 1);
}
