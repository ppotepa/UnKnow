//! The words of the player's book: seven sections (Things, Self, Requests, Journal,
//! People, Gear, Map), shown as the docked tabs of the side (`side/book.rs`). It says what the
//! player knows and holds, never the true state of the world.

use town::item_words::ItemWords;
use crate::game::Game;
use crate::reads;
use know::Held;
use present::palette as pal;
use present::ui;
use kernel::Unit;
use world::items::Item;
use world::{Evidence, Skill};

/// The names of the sections, in order.
pub const SECTIONS: [&str; 7] = ["Things", "Self", "Requests", "Journal", "People", "Gear", "Map"];

/// One row of the gear page: an item the player carries, or a worn slot (`item` None,
/// `name` empty, `text` says what fills the slot).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gear {
    pub item: Option<Item>,
    pub name: String,
    pub text: String,
}

/// Which section of the book is open.
#[derive(Clone, Copy, Default, Debug)]
pub struct Book {
    pub section: usize,
}

/// One entry of a list: its lines, each with its colour.
pub struct Entry {
    pub lines: Vec<(String, u8)>,
}

/// How sure a belief is, in words.
fn sure(b: &Held) -> &'static str {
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
    pub fn learnt_line(&self, b: &Held) -> String {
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
            (Evidence::Opinion, Some(t), Some(v)) => format!("{} thinks so, as {} told you", who(v), who(t)),
            (Evidence::Opinion, Some(t), None) => format!("Only an opinion, told by {}", who(t)),
            (Evidence::Opinion, None, _) => "Only an opinion".to_string(),
        };
        let how = match self.hearing.of_claim(&b.claim) {
            Some(Some(p)) => format!("Overheard from {}", who(p)),
            Some(None) => "Overheard".to_string(),
            None => how,
        };
        let worn = if b.worn > 0 { "; worn with time" } else { "" };
        format!("{how}, day {}; {}{worn}", crate::side::status::day_number(self, b.acquired.day()), sure(b))
    }

    /// What the player holds as beliefs, newest first.
    fn beliefs_newest(&self) -> Vec<Held> {
        let mut list = self.soc.minds.all_held(self.player);
        list.sort_by(|a, b| (b.acquired, &b.claim).cmp(&(a.acquired, &a.claim)));
        list
    }

    /// One entry for a belief: its sentence, then where it came from.
    fn belief_entry(&self, b: &Held, width: i32) -> Entry {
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
        for line in self.diary.iter().rev() {
            entries.push(Entry { lines: ui::wrap(line, width).into_iter().map(|l| (l, pal::INK)).collect() });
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
            how.push(format!("You met them on day {}.", crate::side::status::day_number(self, u64::from(face.day))));
            if let Some(f) = a.name.filter(|_| a.linked) {
                how.push(format!("The name: {}.", f.how.words(&who_of)));
            }
            lines.extend(ui::wrap(&how.join(" "), width).into_iter().map(|l| (l, pal::SHADE)));
            lines.extend(ui::wrap(&self.regard_words(who), width).into_iter().map(|l| (l, pal::SHADE)));
            let about: Vec<&Held> = held.iter().filter(|b| {
                (a.linked || a.name.is_none() && b.evidence >= Evidence::Witnessed) && reads::persons_of(&b.claim).contains(&who)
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

    /// What the player knows of how they stand with a person: only what was seen and
    /// heard. Whether they have spoken, how many times today, and the last thing the
    /// person said. Never the person's own liking or trust.
    pub(crate) fn regard_words(&self, who: kernel::PersonId) -> String {
        use crate::lines::{Source, Thread};
        let said = self.lines.in_thread(Thread::Person(who)).filter(|l| l.source == Source::Said).count();
        let spoke = said > 0 || self.soc.minds.relation(who, self.player).familiarity != 0;
        let mut out = match (spoke, said) {
            (false, _) => return "You have not spoken with them.".to_string(),
            (true, 0) => "You have spoken with them.".to_string(),
            (true, 1) => "You have spoken with them once today.".to_string(),
            (true, n) => format!("You have spoken with them {n} times today."),
        };
        let last = self.lines.in_thread(Thread::Person(who)).filter(|l| l.source == Source::Heard && l.speaker == Some(who)).last();
        if let Some(l) = last {
            let text: String = l.text.chars().take(60).collect();
            let cut = if l.text.chars().count() > 60 { ".." } else { "" };
            out.push_str(&format!(" They said: \"{text}{cut}\""));
        }
        out
    }

    /// The player's own state in plain words.
    pub fn self_lines(&self) -> Vec<String> {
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
        // Each line begins with its own heading, a word the player knows: condition (the body),
        // trade (the purse), feeling (the nerves and the temper), relations (trust in others),
        // reputation (how high the town holds them) and position (who speaks for the town).
        let esteem = match self.soc.standing_of(self.player) {
            60.. => "the town thinks well of you",
            30..=59 => "some in town think well of you",
            _ => "few in town think well of you",
        };
        let post = match self.soc.office() {
            Some(p) if p == self.player => "you speak and write for the town".to_string(),
            Some(p) => format!("the {} speaks for the town", self.sim.world().person(p).trade),
            None => "no one speaks for the town".to_string(),
        };
        let hunger = self.life.living().map_or(0, |l| l.hunger(self.player));
        let needs = town::visitor_levels(
            self.sim.now().hour(),
            hunger,
            u32::from(t.anxiety.0) * 100 / 65535,
            self.soc.health[self.player.index()],
            town::friends(self.player, &self.soc).len() as u32,
            self.soc.standing_of(self.player),
            self.soc.minds.held_of(self.player).len() as u32,
            self.life.coins(&self.soc, self.player),
        );
        let mut out = vec![
            format!("Condition: you are {health}.{}", self.soc.wounds[self.player.index()].worst().map(wound_line).unwrap_or_default()),
            format!("Trade: you carry {} coins.", self.life.coins(&self.soc, self.player)),
            format!("Needs: {}.", town::needs_line(needs)),
            format!("Feeling: your nerves are {} and your temper {}.", level(t.anxiety, "calm", "uneasy", "frayed"), level(t.irritability, "even", "short", "hot")),
            format!("Relations: you feel {} of others.", level(t.suspicion, "trusting", "wary", "suspicious")),
            format!("Reputation: {esteem}."),
            format!("Position: {post}."),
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
            out.push(format!("Skill: your {name} is {word}."));
        }
        out
    }

    /// The gear page: the two worn slots first, then every item carried, with its count, its
    /// category, what it is for, and whether it is in hand or worn now. Items are in the order
    /// of `inventory`, so a row after the slots is that item's index plus two.
    pub fn gear_rows(&self) -> Vec<Gear> {
        let held = self.soc.goods[self.player.index()];
        let mut rows = vec![
            Gear { item: None, name: String::new(), text: format!("In hand: {}.", held.wielded.map_or("nothing", Item::name)) },
            Gear { item: None, name: String::new(), text: format!("Worn on the body: {}.", held.worn.map_or("nothing", Item::name)) },
        ];
        for (item, n) in self.inventory() {
            let state = if held.wielded == Some(item) {
                " In hand now."
            } else if held.worn == Some(item) {
                " Worn now."
            } else {
                ""
            };
            let text = format!("{}: {}.{state}", capital(item.category()), item.use_word());
            rows.push(Gear { item: Some(item), name: item.count_words(n), text });
        }
        rows
    }

    /// Opens a section of the book.
    pub fn open_section(&mut self, section: usize) {
        self.book = Book { section: section.min(SECTIONS.len() - 1) };
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use world::items::Holdings;
    use world::Params;

    /// Every kind has a name, a category and a use, each in plain English words.
    #[test]
    fn every_kind_has_a_name_a_category_and_a_use() {
        const CATEGORIES: [&str; 5] = ["weapon", "armour", "potion", "food", "goods"];
        for item in Item::ALL {
            assert!(!item.name().is_empty() && item.name().chars().all(|c| c.is_ascii_lowercase() || c == ' '), "{item:?}");
            assert!(CATEGORIES.contains(&item.category()), "{item:?}: {}", item.category());
            assert!(!item.use_word().is_empty() && item.use_word().chars().all(|c| c.is_ascii_lowercase() || c == ' '), "{item:?}");
        }
    }

    /// With nothing carried the page has its two worn slots and nothing else.
    #[test]
    fn the_slots_say_what_fills_them() {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        let me = g.player.index();
        g.soc.goods[me] = Holdings::default();
        let rows = g.gear_rows();
        assert_eq!(rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["In hand: nothing.", "Worn on the body: nothing."]);
        assert!(rows.iter().all(|r| r.item.is_none() && r.name.is_empty()));
        g.soc.goods[me].add(Item::Coat, 1);
        g.soc.goods[me].worn = Some(Item::Coat);
        let rows = g.gear_rows();
        assert_eq!(rows[1].text, "Worn on the body: padded coat.");
        assert_eq!(rows[2], Gear { item: Some(Item::Coat), name: "a padded coat".into(), text: "Armour: wear on the body. Worn now.".into() });
    }

    /// The beliefs sort as the frames did (13.5, loss 5): newest first by `(acquired, claim)`,
    /// the claims in the view's order.
    #[test]
    fn beliefs_sort_as_the_frames_did() {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        let (me, now) = (g.player, g.sim.now());
        for i in 0..12u32 {
            let claim = world::Gist::new("Flee").agent(world::Who::Person(kernel::PersonId(i % 5 + 1))).on(world::Moment::Day(i % 4));
            let acquired = kernel::GameTime(now.0 + (i % 3) as u64);
            g.soc.minds.learn(me, know::fx::Belief { claim, confidence: Unit::from_percent(80), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired, worn: 0 });
        }
        let mut old = g.soc.minds.beliefs(me).to_vec();
        old.sort_by_key(|b| std::cmp::Reverse((b.acquired, b.claim)));
        let want: Vec<world::Gist> = old.iter().map(|b| b.claim).collect();
        let got: Vec<world::Gist> = g.beliefs_newest().iter().map(|h| *h.claim.gist()).collect();
        assert_eq!(got, want);
        assert!(want.len() > 1);
    }
}

/// The worst open wound in words: how deep, what, where and how far it has healed.
fn wound_line(w: &overmind::wounds::Wound) -> String {
    use overmind::wounds::{Kind, Part, Stage};
    let depth = ["light", "light", "bad", "deep"][usize::from(w.depth.min(3))];
    let kind = match w.kind {
        Kind::Bruise => "bruise",
        Kind::Cut => "cut",
        Kind::Gore => "tusk wound",
    };
    let side = if w.right { "right" } else { "left" };
    let place = match w.part {
        Part::Head => "your brow".to_string(),
        Part::Face => format!("your {side} cheek"),
        Part::Arm => format!("your {side} arm"),
        Part::Body => format!("your {side} side"),
        Part::Leg => format!("your {side} leg"),
    };
    let state = match w.stage() {
        Stage::Fresh => "is fresh",
        Stage::Dressed => "is dressed",
        Stage::Scab => "is closing",
        Stage::Fading => "is almost healed",
    };
    format!(" A {depth} {kind} on {place} {state}.")
}

#[cfg(test)]
mod wound_line_tests {
    use super::*;

    #[test]
    fn the_condition_names_the_worst_wound_and_only_while_it_is_open() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let me = g.player;
        assert_eq!(g.self_lines()[0], "Condition: you are well.");
        g.soc.hurt(me, 25, g.sim.now(), 1);
        let line = g.self_lines()[0].clone();
        assert!(line.contains(" A deep tusk wound on your ") && line.ends_with(" is fresh."), "{line}");
        g.soc.wounds[me.index()].dress();
        assert!(g.self_lines()[0].ends_with(" is dressed."));
        for _ in 0..24 * 20 {
            g.soc.hour_of_healing(me, overmind::wounds::Care::default());
        }
        assert_eq!(g.self_lines()[0], "Condition: you are well.");
    }
}
