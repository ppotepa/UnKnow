//! The commands of a session: live lines said and edits of the laboratory, scene lines, undo and reset.

use know::state::Stability;
use kernel::{PersonId, Unit};
use town::admit::{self, Holder};
use town::handle::Stand;
use town::motive;
use town::speech::Volume;
use town::Ctx;
use town::handle::lies_at;
use world::things::{At, Owner};

use super::names::{first_name, person_of, selector};
use super::{folded, rebuild, Entry, Event, Session};
use crate::chatlab::command::{Class, Command};
use crate::dialogs::play;
use crate::spot;

/// The reason of the ledger's entries that `/coins` writes: a laboratory edit, not a reason of the town.
const WHY_LAB: u32 = 0x5055_00F0;

impl Session {
    /// Routes a parsed line by its class: live lines are said and logged, scene lines rebuild the town,
    /// undo and reset rebuild it from the log; the rest is not yet built.
    pub(super) fn command(&mut self, line: &str, cmd: Command, out: &mut Vec<Event>) {
        match cmd.class() {
            Class::Live => {
                let before = out.len();
                self.live(line, &cmd, out);
                if !out[before..].iter().any(|e| matches!(e, Event::Err(_))) {
                    let says = out[before..].iter().filter(|e| matches!(e, Event::Say { .. })).cloned().collect();
                    self.log.push(Entry { line: line.trim().to_string(), cmd, says, evidence: self.evidence.take() });
                }
            }
            Class::Scene => self.scene_line(line, &cmd, out),
            Class::Session => match cmd {
                Command::Undo => self.undo(out),
                Command::Reset => self.reset(out),
                Command::Lang(dir) => self.lang(&dir, out),
                other => self.file_op(&other, out),
            },
            Class::Look => self.look(&cmd, out),
        }
    }

    /// `/lang DIR`: reads every one of `grammar.txt`, `turns.txt`, `turns-meaning.txt`, `questions.txt` and `complex.txt` that
    /// DIR has (a folder written by `lingua en compile --emit DIR`) and makes them the texts this thread reads with from now
    /// on (`lingua::english::pack::load`); one line says how many constructions of each. A folder with none of them, or a
    /// text that does not compile, is an error and changes nothing.
    fn lang(&mut self, dir: &str, out: &mut Vec<Event>) {
        const NAMES: [&str; 5] = ["grammar.txt", "turns.txt", "turns-meaning.txt", "questions.txt", "complex.txt"];
        let mut read: Vec<(&str, String)> = Vec::new();
        for name in NAMES {
            let path = std::path::Path::new(dir).join(name);
            if !path.is_file() {
                continue;
            }
            match std::fs::read_to_string(&path) {
                Ok(src) => read.push((name, src)),
                Err(e) => {
                    out.push(Event::Err(format!("{}: {e}", path.display())));
                    return;
                }
            }
        }
        if read.is_empty() {
            out.push(Event::Err(format!("{dir}: none of {}", NAMES.join(", "))));
            return;
        }
        let texts: Vec<(&str, &str)> = read.iter().map(|(n, t)| (*n, t.as_str())).collect();
        match lingua::english::pack::load(&texts) {
            Ok(counts) => {
                play::note_load();
                let said: Vec<String> = counts.iter().map(|(name, n)| format!("{name} {n}")).collect();
                out.push(Event::Info(format!("loaded: {}", said.join(", "))));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Says one live line; it is not logged here.
    pub(super) fn live(&mut self, line: &str, cmd: &Command, out: &mut Vec<Event>) {
        self.evidence = None;
        match cmd {
            Command::Say(text) => self.say_line(text, self.who, Volume::Say, out),
            Command::Open(text) => self.say_open(text, out),
            Command::Whisper(text) => self.say_line(text, self.who, Volume::Whisper, out),
            Command::To { name, text } => match self.named(name) {
                Some(target) => self.say_line(text, target, Volume::Say, out),
                None => out.push(Event::Err(format!("no one standing by or spoken with is named {name:?}"))),
            },
            Command::Wait(w) => self.wait(*w, out),
            Command::Mood(pairs) => match self.set_mood(pairs) {
                Ok(()) => out.push(Event::Info("mood set".into())),
                Err(e) => out.push(Event::Err(e)),
            },
            Command::Hunger(v) => match self.town.life.living_mut() {
                Some(living) => {
                    living.set_hunger(self.who, *v);
                    out.push(Event::Info("hunger set".into()));
                }
                None => out.push(Event::Err("hunger needs the living world, and the living world is off".into())),
            },
            Command::Coins { amount, name } => self.coins(*amount, name.as_deref(), out),
            Command::Believe { good, amount, name } => self.believe(*good, *amount, name.as_deref(), out),
            Command::Stock { good, amount } => self.stock(*good, *amount, out),
            Command::Offer { item, count, coins } => self.offer(*item, *count, *coins, out),
            Command::Knows { text, from } => self.knows(text, from.as_deref(), out),
            Command::Trouble(what) => self.trouble(what, out),
            Command::Request(what) => self.request(what, out),
            _ => out.push(Event::Err(format!("not a live line: {}", line.trim()))),
        }
    }

    /// `/trouble boar [1-3]` and `/trouble end`.
    fn trouble(&mut self, what: &str, out: &mut Vec<Event>) {
        let mut words = what.split_whitespace();
        if words.next() == Some("end") {
            self.town.sim.end_trouble();
            out.push(Event::Info("trouble: ended".into()));
            return;
        }
        let severity = words.next().and_then(|n| n.parse().ok()).unwrap_or(2);
        let Some(lair) = play::lair_of(self.town.sim.world()) else {
            out.push(Event::Err("this town has no lair and no farm for a boar".into()));
            return;
        };
        self.town.sim.begin_trouble(lair, severity);
        if let Some(t) = self.town.sim.trouble() {
            out.push(Event::Info(format!("trouble boar: on since d{} sev {} lair {},{}", t.since, t.severity, t.lair.x, t.lair.y)));
        }
    }

    /// `/request kill-boar NAME [COINS]`.
    fn request(&mut self, what: &str, out: &mut Vec<Event>) {
        let words: Vec<&str> = what.split_whitespace().collect();
        let name = words.get(1).copied().unwrap_or_default();
        let coins = words.get(2).and_then(|n| n.parse().ok()).unwrap_or(13);
        let Some(who) = self.named(name) else {
            out.push(Event::Err(format!("no one standing by or spoken with is named {name:?}")));
            return;
        };
        let said = first_name(&self.town.sim.world().people[who.index()].name);
        let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
        match self.town.life.raise_boar_request(who, coins, &mut cx) {
            Some(id) => out.push(Event::Info(format!("request {id}: kill boar by {said}, reward {coins} coins"))),
            None => out.push(Event::Err("no trouble: /trouble boar first".into())),
        }
    }

    /// `/offer ITEM COUNT COINS`: the person spoken with wants COUNT of ITEM brought to their workplace for COINS,
    /// as the town's list of work holds a spoken offer (`Opportunities::offer`).
    fn offer(&mut self, item: world::items::Item, count: u16, coins: u32, out: &mut Vec<Event>) {
        let place = self.town.sim.world().people[self.who.index()].work;
        let day = self.town.sim.now().day() as u32;
        let opps = self.town.life.opportunities_mut();
        match opps.offer(self.who, Some(place), item, count, coins, day) {
            Some(id) => {
                // Said to the visitor: the player has heard of it.
                opps.told(id, self.who);
                out.push(Event::Info("offer made".into()));
            }
            None => out.push(Event::Err("that person has an open offer of the good already".into())),
        }
    }

    /// `/knows "TEXT" [from SEL]`: the teller (the visitor when left out) says TEXT to the person spoken with,
    /// who keeps it or refuses it by the ordinary hearing.
    fn knows(&mut self, text: &str, from: Option<&str>, out: &mut Vec<Event>) {
        let teller = match from {
            None => self.visitor,
            Some(word) => {
                let world = self.town.sim.world();
                let found = selector(world, word, self.scene.seed).and_then(|sel| person_of(world, &sel).ok_or_else(|| format!("nobody matches {word:?}")));
                match found {
                    Ok(id) => id,
                    Err(e) => {
                        out.push(Event::Err(e));
                        return;
                    }
                }
            }
        };
        if teller == self.who {
            out.push(Event::Err("the teller is the person spoken with".into()));
            return;
        }
        self.restand();
        let base = play::stand_of(&self.town, self.who, self.visitor);
        let world = self.town.sim.world();
        let mut placed: Vec<Stand> = self.by.iter().map(|(b, d)| spot::beside(world, base, *b, *d)).collect();
        let teller_stand = if teller == self.visitor {
            base
        } else {
            let stand = spot::beside(world, base, teller, -1);
            placed.push(stand);
            stand
        };
        self.town.life.place_residents(placed);
        // The person keeps what a visitor tells them, and what a resident says to anyone else is kept only by
        // overhearing: a resident's line to the person is not kept at all. So a resident tells the visitor with
        // the person beside them, and the person's own hearing decides.
        let to = if teller == self.visitor { self.who } else { self.visitor };
        let (_, kept) = self.say_from(teller, teller_stand, text, Some(to), self.who, Volume::Say, out);
        self.restand();
        out.push(Event::Info(format!("kept: {kept}")));
    }

    /// Sets the tension of the person spoken with: anxiety, irritability or suspicion, in percent.
    fn set_mood(&mut self, pairs: &[(String, u8)]) -> Result<(), String> {
        let mut t = self.town.sim.tension(self.who);
        for (k, v) in pairs {
            let u = Unit::from_percent(*v);
            match k.as_str() {
                "anxiety" => t.anxiety = u,
                "irritability" => t.irritability = u,
                "suspicion" => t.suspicion = u,
                _ => return Err(format!("unknown mood {k:?}; use anxiety, irritability or suspicion")),
            }
        }
        self.town.sim.set_tension(self.who, t);
        Ok(())
    }

    /// The resident a laboratory line names: NAME when one is given (a selector of the town), else the person spoken with.
    fn resident_of(&self, name: Option<&str>) -> Result<PersonId, String> {
        let Some(word) = name else { return Ok(self.who) };
        let world = self.town.sim.world();
        let sel = selector(world, word, self.scene.seed)?;
        person_of(world, &sel).ok_or_else(|| format!("nobody matches {word:?}"))
    }

    /// `/coins N [NAME]`: the purse of the resident becomes N. The ledger takes the difference as a mint or a sink
    /// with the laboratory's reason, so its entries still add up to what its accounts hold. The one purse is the
    /// ledger once the holdings have been taken in (`one_purse`), which is why that settling comes first.
    fn coins(&mut self, amount: u32, name: Option<&str>, out: &mut Vec<Event>) {
        let who = match self.resident_of(name) {
            Ok(id) => id,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        let said = first_name(&self.town.sim.world().people[who.index()].name);
        self.town.life.one_purse(&mut self.town.soc);
        let Some(living) = self.town.life.living_mut() else {
            out.push(Event::Err("coins needs the living world, and the living world is off".into()));
            return;
        };
        let account = town::ledger::Account::Person(who);
        let have = living.ledger.coins(account);
        let done = match amount.cmp(&have) {
            std::cmp::Ordering::Greater => {
                living.ledger.mint(account, amount - have, WHY_LAB);
                Ok(())
            }
            std::cmp::Ordering::Less => living.ledger.sink(account, have - amount, WHY_LAB),
            std::cmp::Ordering::Equal => Ok(()),
        };
        match done {
            Ok(()) => out.push(Event::Info(format!("coins of {said}: {}", living.ledger.coins(account)))),
            Err(e) => out.push(Event::Err(format!("the ledger refused the change: {e:?}"))),
        }
    }

    /// `/believe GOOD N [NAME]`: the resident believes the workplace holds N of GOOD, as it does when it sees the shelf
    /// (`motive::perceive` observes under the same key). Only the belief changes; the true stock is left as it is.
    fn believe(&mut self, good: world::things::Kind, amount: u16, name: Option<&str>, out: &mut Vec<Event>) {
        let who = match self.resident_of(name) {
            Ok(id) => id,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        let world = self.town.sim.world();
        let said = first_name(&world.people[who.index()].name);
        let place = world.people[who.index()].work;
        let key = motive::place_key(good, place);
        let now = self.town.sim.now();
        self.town.soc.minds.observe_state(who, key, i32::from(amount), now, now, Stability::Mutable);
        self.town.soc.minds.resolve_reports(who, key, now);
        let held = self.town.soc.minds.state(who, key, now).and_then(|v| v.value).map_or_else(|| "no number".to_string(), |v| v.to_string());
        out.push(Event::Info(format!("{said} believes the workplace holds {good:?}: {held}")));
    }

    /// `/stock GOOD N`: the true stock of GOOD at the workplace of the resident becomes N. More is an import owned by
    /// the workplace (`Ledger::import` books it); less discards lots there (`Ledger::discard` books the loss). What the
    /// residents believe is not changed: they see the stock when they look.
    fn stock(&mut self, good: world::things::Kind, amount: u16, out: &mut Vec<Event>) {
        let place = self.town.sim.world().people[self.who.index()].work;
        let world = self.town.sim.world();
        let Some(living) = self.town.life.living_mut() else {
            out.push(Event::Err("stock needs the living world, and the living world is off".into()));
            return;
        };
        let want = i32::from(amount);
        let have = admit::world_stock(world, &living.things, good, Holder::Place(place));
        let done = if want > have {
            // Where the place's own things already lie on its floor or ground, else a spot of its plan.
            let here = living.things.ids().into_iter().find_map(|id| {
                let lies = living.things.get(id).is_some_and(|t| t.owner == Owner::Place(place) && matches!(t.at, At::Floor { .. } | At::Tile(_)));
                (lies && lies_at(world, &living.things, id) == Some(place)).then(|| living.things.root(id))
            });
            let Some(at) = here.or_else(|| spot::goods_spot(world, place)) else {
                out.push(Event::Err("the workplace has no spot to put goods on".into()));
                return;
            };
            living.ledger.import(&mut living.things, good, (want - have) as u16, at, Owner::Place(place)).map(|_| ())
        } else {
            let mut left = have - want;
            let mut result = Ok(());
            for id in living.things.ids() {
                if left == 0 {
                    break;
                }
                let Some(t) = living.things.get(id) else { continue };
                if t.kind != good || lies_at(world, &living.things, id) != Some(place) {
                    continue;
                }
                let take = i32::from(t.qty).min(left) as u16;
                if let Err(e) = living.ledger.discard(&mut living.things, id, take) {
                    result = Err(e);
                    break;
                }
                left -= i32::from(take);
            }
            result
        };
        match done {
            Ok(()) => {
                let now = admit::world_stock(world, &living.things, good, Holder::Place(place));
                out.push(Event::Info(format!("stock of {good:?} at the workplace: now {now}")));
            }
            Err(e) => out.push(Event::Err(format!("the ledger refused the change: {e:?}"))),
        }
    }

    /// A scene line: the scene with it folded in, the town rebuilt from it and the log said again. Refused, and
    /// nothing changed, when the new scene cannot be built.
    fn scene_line(&mut self, line: &str, cmd: &Command, out: &mut Vec<Event>) {
        let mut next = self.scene.clone();
        if let Err(e) = next.change(cmd) {
            out.push(Event::Err(e));
            return;
        }
        let mut entries = self.log.clone();
        entries.push(Entry { line: line.trim().to_string(), cmd: cmd.clone(), says: Vec::new(), evidence: None });
        match rebuild(self.base.clone(), next, entries) {
            Ok((fresh, notes, changed, total)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info(format!("rebuilt; {changed} of {total} replies changed")));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Drops the last line of the log and rebuilds without it.
    fn undo(&mut self, out: &mut Vec<Event>) {
        let Some(last) = self.log.last() else {
            out.push(Event::Err("nothing to undo".into()));
            return;
        };
        let line = last.line.clone();
        let entries = self.log[..self.log.len() - 1].to_vec();
        match folded(&self.base, &entries).and_then(|scene| rebuild(self.base.clone(), scene, entries)) {
            Ok((fresh, notes, _, _)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info(format!("undone: {line}")));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Empties the log and builds the session of the scene it was made from.
    fn reset(&mut self, out: &mut Vec<Event>) {
        match rebuild(self.base.clone(), self.base.clone(), Vec::new()) {
            Ok((fresh, notes, _, _)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info("reset".into()));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }
}

#[cfg(test)]
mod wait_tests {
    use super::*;
    use crate::chatlab::session::Scene;
    use kernel::GameTime;

    fn errs(events: &[Event]) -> Vec<&String> {
        events.iter().filter_map(|e| if let Event::Err(t) = e { Some(t) } else { None }).collect()
    }

    #[test]
    fn a_refused_wait_is_an_err_event_and_changes_nothing() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let (now, logged, hash) = (s.now(), s.log.len(), s.town.hash());
        for line in ["/wait 18446744073709551615s", "/wait 18446744073709551615 s"] {
            let events = s.apply(line);
            let e = errs(&events);
            if line.ends_with("5s") {
                assert!(e.len() == 1 && e[0].contains("/wait") && e[0].contains("nothing was waited"), "{events:?}");
            }
            assert_eq!((s.now(), s.log.len(), s.town.hash()), (now, logged, hash), "{line}: clock, log and state as they were");
        }
        // A count that does not fit even as a parsed number of minutes is a usage error, and logs nothing either.
        let events = s.apply("/wait 307445734561825861m");
        assert!(errs(&events)[0].contains("too long"), "{events:?}");
        assert_eq!((s.now(), s.log.len()), (now, logged));
        // The session goes on and replays: a wait that fits is logged, and /undo takes it back.
        let events = s.apply("/wait 5m");
        assert!(errs(&events).is_empty(), "{events:?}");
        assert_eq!((s.now(), s.log.len()), (now + 300, logged + 1));
        s.apply("/undo");
        assert_eq!(s.log.len(), logged);
        })
    }

    /// The scene's time of day on the next day, past one midnight.
    fn next_day_in(scene: Scene) {
        let mut s = Session::new(scene).unwrap();
        let day = GameTime::DAY;
        let expect = (s.now() / day + 1) * day + s.scene.time % day;
        let events = s.apply("/wait next day");
        assert!(errs(&events).is_empty(), "{events:?}");
        assert_eq!(s.now(), expect);
    }

    /// Leaves out the town of the game's full size: `slow::` runs it.
    #[test]
    fn next_day_crosses_midnight_in_a_small_town() {
        crate::kept_tests::on_kept(|| next_day_in(Scene { small: true, ..Scene::default() }));
    }

    mod slow {
        use super::*;

        #[test]
        fn next_day_crosses_midnight_to_the_scene_time_of_day() {
            crate::kept_tests::on_kept(|| next_day_in(Scene::default()));
        }
    }
}
