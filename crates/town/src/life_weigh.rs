//! How a person weighs a frame they newly hold and sets the chosen intents going. Split out of `lib.rs` (card A03).

use super::*;
use kernel::{draw, stream};
use world::Stuff;

/// Below this, a frame presses on no drive enough to be weighed at all.
const MIN_PRESS: u8 = 25;
/// The most intents a person keeps in hand at once.
const MOST_PLANS: usize = 4;
/// How long an intent is pursued before it is given up.
const PLAN_DAYS: u64 = 1;
/// Separates the draws of weighing from every other use of the talk stream.
const WEIGH: u64 = 0x5745_4947;

impl Life {
    /// The frames now on the board, for not posting the same twice.
    /// Each open request counts once for every backer, in their name, so a
    /// backer does not back it twice and another who wishes the same does.
    pub(crate) fn on_board(&self, board: &Board) -> Vec<Claim> {
        let wishes = self.requests.iter().filter(|r| r.open()).flat_map(|r| r.backers.iter().map(move |b| claims::wish_of(r, b.0)));
        board.notes.iter().filter_map(|n| n.claim.clone()).chain(self.posted.iter().map(|p| p.claim.clone())).chain(wishes).collect()
    }

    /// The context of a weighing: what `who` can look at now, with nobody spoken to and nothing heard.
    pub(crate) fn weigh_context(&self, who: PersonId, now: GameTime, cx: &Ctx) -> lingua::mcl::Context {
        let stands = self.chat_stands(cx.sim);
        let m = self.chat.motives();
        let asked = m.asks_by(who, now);
        let suspicion = |o: PersonId| m.suspicion(who, o, now);
        context::build(&context::Input { me: who, now, sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: &stands, facing: None, heard: &[], quotes: &[], spoken: m.spoken().all(), asked: &asked, suspicion: &suspicion, silence: 0, cooldown: 0, candidates: &[] })
    }

    /// A person weighs a frame they newly hold: how it bears on each drive,
    /// which intents fit, and which they take up. Each intent is reported,
    /// caused by the event that gave them the frame, and set going.
    /// The claim the weighing, the cause and the record carry is the one weighed.
    pub(crate) fn weigh(&mut self, who: PersonId, c: &Claim, cx: &mut Ctx) {
        let f = c.gist();
        if who.index() >= self.folk {
            return;
        }
        let neuro = (u32::from(cx.sim.world().person(who).temperament.neuroticism.0) * 100 / 65535) as u8;
        let press = weigh::read_worse(weigh::press_claim(who, c, cx.sim, cx.soc), neuro, c);
        if press.iter().copied().max().unwrap_or(0) < MIN_PRESS {
            return;
        }
        // A mind other than the rules reads the picture every decider shares; the rule arm the world itself.
        let snap = self.shared_picture(who).then(|| {
            // Learning something is what a weighing is for: the picture is taken anew from here on.
            self.forget_picture(who);
            self.snap(who, snapshot::Reader::Will, cx)
        });
        if self.affect {
            let feel = match snap {
                Some(s) => s.affect,
                None => cx.soc.affect_of(who, cx.sim.tension(who)),
            };
            if let (Some(m), Some(a)) = (self.minds.as_mut(), feel) {
                m.set_feel(who, minds::feel_features(&a));
            }
        }
        let now = cx.sim.now();
        let posted = self.on_board(cx.board);
        let scene = Scene { sim: cx.sim, soc: cx.soc, office: cx.soc.office().filter(|p| p.index() < self.folk), posted: &posted };
        let options = scene.options_claim(who, c, now.day() as u32);
        let mut weighed = (snap.map_or_else(|| pressure(who, cx.sim, cx.soc), |s| s.pressure), self.vectors[who.index()]);
        if let (Some(n), Some(l)) = (self.needs.as_ref(), self.living.as_ref()) {
            n.press(who, &mut weighed.0, &mut weighed.1, l.hunger(who), l.ledger.coins(ledger::Account::Person(who)));
        }
        let w = Weighing {
            who,
            claim: c.clone(),
            press,
            pressure: weighed.0,
            vector: weigh::nervous(weigh::shaped(weighed.1, &cx.sim.world().person(who).character, c), neuro, c),
            options,
            own: world::About::involves(f, who) || cx.soc.minds.kin_of(who).iter().any(|&k| world::About::involves(f, k)),
            roll: draw(self.seed, stream::TALK, who.0 as u64, WEIGH, now.0 ^ (self.marks.decisions() as u64) << 32),
        };
        let place = self.place_of(who, cx.sim);
        // A net that reads the whole vector is given the context of the decision (packet 5S2).
        let ctx = self.minds.as_ref().is_some_and(|m| m.reads_vector()).then(|| self.weigh_context(who, now, cx));
        let (choices, decision) = match self.minds.as_mut() {
            Some(m) => m.weigh_in(&w, self.will.as_mut(), now.day() as u32, ctx.as_ref()),
            None => (self.will.choose(&w), None),
        };
        if self.record_choices {
            let policy = match &self.minds {
                Some(m) if m.net_decides() => m.version().replace('/', "-"),
                _ => self.will.version().unwrap_or("unversioned").to_string(),
            };
            self.records.push(ChoiceRecord { policy, weighing: w.clone(), choices: choices.clone() }.encode());
        }
        for (n, choice) in choices.into_iter().enumerate() {
            if self.plans[who.index()].iter().any(|p| p.intent == choice.intent) {
                continue;
            }
            let mark = self.note(place, What::Intent { who, intent: choice.intent.clone(), score: choice.score, drive: choice.drive }, [Cause::Source(who, Box::new(c.clone())), Cause::None]);
            self.start(who, choice.intent.clone(), mark, c, cx);
            if let (0, Some(d)) = (n, decision) {
                match choice.intent {
                    Intent::Avoid { .. } => self.credit_now(who, d, now.day() as u32),
                    Intent::Nothing => {}
                    _ => self.tag_decision(who, mark, d),
                }
            }
        }
    }

    /// Sets an intent going: a place is avoided at once; doing nothing is
    /// done; the rest wait in hand to be carried out.
    pub(crate) fn start(&mut self, who: PersonId, intent: Intent, mark: u32, reason: &know::claim::Claim, cx: &mut Ctx) {
        match intent {
            Intent::Nothing => {}
            Intent::Avoid { place, until } => {
                self.stay_away_claim(who, place, until, mark, reason, cx);
            }
            Intent::Offer { to, thing: Stuff::Help | Stuff::Work } if self.plans[who.index()].len() < MOST_PLANS => {
                let until = cx.sim.now().plus(PLAN_DAYS * GameTime::DAY);
                self.plans[who.index()].push(Plan { intent, mark, until, told: Vec::new(), sought: None });
                let d = self.help_draft(who, to, mark, cx.sim.world());
                self.put_up(d, cx);
            }
            _ => {
                let list = &mut self.plans[who.index()];
                if list.len() < MOST_PLANS {
                    let until = cx.sim.now().plus(PLAN_DAYS * GameTime::DAY);
                    list.push(Plan { intent, mark, until, told: Vec::new(), sought: None });
                }
            }
        }
    }
}
