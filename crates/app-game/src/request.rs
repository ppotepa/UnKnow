//! Requests as the player meets them: taken up in a talk with their author
//! or a backer, on terms the other side weighs; shown in the book; settled
//! when the one agreed with comes to know the thing was done.

use crate::converse::{Item, Pick, Stage};
use crate::game::Game;
use crate::reads;
use kernel::rng::stream;
use kernel::{draw, PersonId};
use talk::{Act, Tone};
use town::{Answer, Cause, Ctx, Request};
use world::Attribute;

impl Game {
    /// The open requests the person answers for (as author or backer) that the
    /// player knows of, from the board or from talk, and has made no terms on.
    pub fn requests_here(&self, who: PersonId) -> Vec<u32> {
        let today = self.sim.now().day() as u32;
        let mine = self.soc.minds.all_held(self.player);
        self.life
            .requests()
            .iter()
            .filter(|r| r.open() && r.backs(who) && !r.beast_gone(&self.sim))
            .filter(|r| {
                mine.iter().any(|b| reads::same_wish(&b.claim, &r.want))
            })
            .filter(|r| r.may_offer(self.player, today) || r.terms_of(self.player).is_some_and(|t| t.answer == Answer::Counter))
            .map(|r| r.id)
            .collect()
    }

    /// The rows the talk's first menu adds: one for each request the person answers for.
    pub(crate) fn request_rows(&self, who: PersonId) -> Vec<Item> {
        let today = self.sim.now().day() as u32;
        let names = self.mind_names();
        self.requests_here(who)
            .into_iter()
            .filter_map(|id| self.life.request(id))
            .map(|r| Item { label: format!("Take up: {}", names.label_claim(&r.want, today)), pick: Pick::Request(r.id) })
            .collect()
    }

    /// The rows of the terms: accept a counter, or offer to do it for the
    /// posted reward or for more.
    pub(crate) fn terms_rows(&self) -> Vec<Item> {
        let Some(r) = self.conv.as_ref().and_then(|c| c.request).and_then(|id| self.life.request(id)) else { return Vec::new() };
        if let Some(t) = r.terms_of(self.player).filter(|t| t.answer == Answer::Counter) {
            return vec![Item { label: format!("Accept {} coins", t.reward), pick: Pick::Accept }, Item { label: "Leave it".to_string(), pick: Pick::Nothing }];
        }
        let n = r.reward();
        vec![
            Item { label: format!("Do it for {n} coins"), pick: Pick::TakeUp(n) },
            Item { label: format!("Ask for {} coins", n + (n / 4).max(2)), pick: Pick::TakeUp(n + (n / 4).max(2)) },
            Item { label: format!("Ask for {} coins", n + (n / 2).max(4)), pick: Pick::TakeUp(n + (n / 2).max(4)) },
        ]
    }

    /// A row of the request rows chosen: open the terms, offer them, or accept a counter.
    pub(crate) fn choose_request(&mut self, pick: Pick) {
        let Some(c) = self.conv.as_mut() else { return };
        match pick {
            Pick::Request(id) => {
                c.request = Some(id);
                c.stage = Stage::Terms;
            }
            Pick::TakeUp(ask) => {
                let (who, id) = (c.who, c.request.unwrap_or(0));
                self.offer_terms(who, id, ask);
            }
            Pick::Accept => {
                let (who, id) = (c.who, c.request.unwrap_or(0));
                self.accept_terms(who, id);
            }
            _ => {}
        }
    }

    /// The player offers to do a request for `ask` coins; the person answers.
    fn offer_terms(&mut self, who: PersonId, id: u32, ask: u16) {
        let cause = Cause::event(self.journal.cause());
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let (answer, reward) = self.life.take_up(self.player, who, id, ask, cause, &mut cx);
        let reports = self.life.take();
        self.write_town(&reports);
        let job = self.life.request(id).map_or("job".to_string(), job_name);
        let said = self.terms_words(self.player, Act::Offer, &job, Some(ask as u32));
        let line = match answer {
            Answer::Agree => self.terms_words(who, Act::Accept, &job, Some(reward as u32)),
            Answer::Counter => self.terms_words(who, Act::Promise, &job, Some(reward as u32)),
            _ => self.terms_words(who, Act::Refuse, &job, None),
        };
        self.after_terms(said, line, answer == Answer::Counter);
    }

    /// The player accepts the sum the person countered with.
    fn accept_terms(&mut self, who: PersonId, id: u32) {
        let cause = Cause::event(self.journal.cause());
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.accept(self.player, id, cause, &mut cx);
        let reports = self.life.take();
        self.write_town(&reports);
        let r = self.life.request(id);
        let job = r.map_or("job".to_string(), job_name);
        let reward = r.and_then(|r| r.terms_of(self.player)).map(|t| t.reward as u32);
        let said = self.terms_words(self.player, Act::Accept, &job, reward);
        let line = self.terms_words(who, Act::Promise, &job, reward);
        self.after_terms(said, line, false);
    }

    /// The lines of both sides shown, and the talk back at its first menu or
    /// at the counter to accept.
    fn after_terms(&mut self, said: String, line: String, counter: bool) {
        if let Some(c) = self.conv.as_mut() {
            c.said = format!("You: {said}");
            c.line = line;
            c.cursor = 0;
            c.stage = if counter { Stage::Terms } else { Stage::Group };
        }
    }

    /// One line about the terms through the phrase rules for trade: the job
    /// as the thing, the reward as its price.
    fn terms_words(&self, speaker: PersonId, act: Act, job: &str, coins: Option<u32>) -> String {
        let thing = phrase::Thing { name: job, count: 1, price: coins };
        let sheet = self.soc.people[speaker.index()].sheet;
        let tension = if speaker == self.player { self.player_tension } else { self.sim.tension(speaker) };
        let who = phrase::Speaker { id: speaker, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, speaker.0 as u64, act as u64, self.sim.now().0 ^ 0x5245_5155);
        phrase::say_trade(act, Tone::Plain, &thing, &who, seed)
    }

    /// The town settles requests now: someone may have come to know one was done.
    pub(crate) fn town_settle(&mut self) {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.settle(&mut cx);
        self.write_town(&reports);
        self.sync_beasts();
    }

    /// A beast killed by a townsperson is dead in the wild too.
    pub(crate) fn sync_beasts(&mut self) {
        if self.sim.trouble().is_some() {
            return;
        }
        for b in self.beasts.iter_mut().filter(|b| b.alive && b.beast == overmind::Beast::Boar) {
            b.alive = false;
            self.ended.get_or_insert(self.sim.now().day() as u32);
        }
    }

    /// The book's requests: those the player made terms on, with whom and on
    /// what terms and how they stand, then wishes read or heard and not taken up.
    pub fn request_lines(&self) -> Vec<Vec<(String, bool)>> {
        let names = self.mind_names();
        let today = self.sim.now().day() as u32;
        let mut out = Vec::new();
        let mine: Vec<&Request> = self.life.requests().iter().filter(|r| r.terms_of(self.player).is_some()).collect();
        for r in mine.iter().rev() {
            let Some(t) = r.terms_of(self.player) else { continue };
            let with = names.seen(t.with);
            let wish = capital(&phrase::plain(&r.want, today, &names));
            let day = crate::side::status::day_number(self, u64::from(t.day));
            let terms = match t.answer {
                Answer::Agree => format!("You agreed with {with} on day {day}: {} coins when it is done and known.", t.reward),
                Answer::Counter => format!("{with} offered {} coins on day {day}; you have not answered.", t.reward),
                Answer::Decline => format!("{with} would not have you do it (day {day})."),
                Answer::Paid => format!("Done. You were paid {} coins, as agreed with {with}.", t.reward),
                Answer::Lied => format!("You were paid on your word, and {with}'s side found it was not so."),
                Answer::Void => format!("Agreed with {with} for {} coins, but someone else did it first.", t.reward),
            };
            out.push(vec![(wish, true), (terms, false)]);
        }
        out.extend(self.task_lines());
        for b in self.soc.minds.held_of(self.player).iter().filter(|b| reads::wants(&b.claim)) {
            if mine.iter().any(|r| reads::same_wish(&r.want, &b.claim)) {
                continue;
            }
            let posted = self.life.requests().iter().find(|r| r.open() && reads::same_wish(&r.want, &b.claim));
            let more = match posted {
                Some(r) => format!("Reward: {} coins. Ask {} to take it up.", r.reward(), names.seen(r.author)),
                None => self.learnt_line(b),
            };
            out.push(vec![(capital(&phrase::plain(&b.claim, today, &names)), true), (more, false)]);
        }
        out
    }
}

/// The job a request asks for, as a thing of trade talk: "boar hunt".
fn job_name(r: &Request) -> String {
    match reads::hunted(&r.want) {
        Some(b) => format!("{} hunt", world::beast::word(b)),
        None => "job".to_string(),
    }
}

/// A sentence with its first letter capital.
fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}
