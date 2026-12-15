//! What the town makes of a happening of the simulation: the day's log for
//! the board, news passed on when two people talk, and a beast's attack, seen
//! by the one attacked and whoever is near.

use kernel::{draw, stream, EventId, PersonId};
use know::claim::Claim;
use know::Onlooker;
use overmind::Op;
use sim::{Happening, Sim, Timed};
use world::{Attribute, Deed, Frame, Pos, Ref, Verb, When, Where};

use crate::board::nearest_place;
use crate::claims::attack_claim;
use crate::report::{Cause, What};
use crate::{Ctx, Life, Step};

/// How far, in steps, people see an attack.
const SEEN_FROM: u32 = 8;

/// The frame of a beast's attack on a person at a tile on a day: near the
/// place whose door is nearest the tile.
pub fn attack_frame(sim: &Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Frame {
    let place = nearest_place(sim.world(), at, None);
    Frame::new(Verb::Attack).agent(Ref::Beast(beast)).patient(Ref::Person(who)).at(Where::Near(place)).on(When::Day(day))
}

impl Life {
    /// What the town makes of one happening the simulation drained; `event`
    /// is the happening's own event in the chronicle, when one is kept.
    pub fn happening(&mut self, t: &Timed, event: Option<EventId>, cx: &mut Ctx) -> Step {
        self.one_purse(cx.soc);
        let step = self.happening_inner(t, event, cx);
        self.one_purse(cx.soc);
        step
    }

    fn happening_inner(&mut self, t: &Timed, event: Option<EventId>, cx: &mut Ctx) -> Step {
        self.note_day(cx.sim, t.what);
        let mut speaker = None;
        // In organic speech the legacy talk is silent and passes nothing on.
        let talk = !self.organic_speech();
        if let Happening::Talk { a, b, heated: true } = t.what {
            self.feel_quarrel(a, b, cx);
        }
        if let (Happening::Talk { a, b, heated }, true) = (t.what, talk) {
            self.culture_talk(a, b, heated, cx.sim.now().day() as u32);
        }
        let told = match t.what {
            Happening::Talk { a, b, heated: false } if talk => {
                let ab = self.tellable(a, b, cx);
                let ba = self.tellable(b, a, cx);
                let choice = match (ab, ba) {
                    (Some(f), None) => Some((a, b, f)),
                    (None, Some(f)) => Some((b, a, f)),
                    (Some(af), Some(bf)) => {
                        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                        let pick_lo = draw(self.seed, stream::TALK, lo.0 as u64, hi.0 as u64, t.at.0 ^ 0x0053_5045_414b_4552) & 1 == 0;
                        if pick_lo == (a == lo) { Some((a, b, af)) } else { Some((b, a, bf)) }
                    }
                    (None, None) => None,
                };
                if choice.is_none() {
                    let cause = Cause::event(event);
                    if !self.recall(a, b, cause.clone(), cx) {
                        self.recall(b, a, cause, cx);
                    }
                }
                choice.map(|(from, to, frame)| {
                    speaker = Some(from);
                    if self.begin_public_telling(from, to, &frame, Cause::event(event), cx) {
                        frame
                    } else {
                        self.tell(from, to, &frame, Cause::event(event), cx).1
                    }
                })
            }
            Happening::Attacked { who, beast, at, hurt } => {
                self.attacked(who, beast, at, hurt, event, cx);
                None
            }
            _ => None,
        };
        self.review(cx);
        Step { reports: self.take(), told, speaker }
    }

    /// A beast went for a person. They hold it as done to them, with its
    /// place; whoever is outdoors near enough sees it, all of it or less from
    /// the edge of sight. A hurt is taken off their health. Each who newly
    /// holds the frame weighs it.
    fn attacked(&mut self, who: PersonId, beast: u8, at: Pos, hurt: u8, event: Option<EventId>, cx: &mut Ctx) {
        let now = cx.sim.now();
        let claim = attack_claim(cx.sim, beast, who, at, now.day() as u32);
        let deed = Deed { frame: *claim.view(), at };
        let onlookers = self.onlookers(who, at, cx);
        let dark = !(6..21).contains(&now.hour());
        let w = cx.soc.minds.witness_held(&deed, &onlookers, dark, self.seed, now);
        let cause = Cause::event(event);
        let place = self.place_of(who, cx.sim);
        self.note(place, What::Learnt { who, claim: claim.clone(), whole: None, how: "attacked".into() }, [cause.clone(), Cause::None]);
        if hurt > 0 {
            let before = cx.soc.health[who.index()];
            let after = before.saturating_sub(hurt);
            cx.soc.health[who.index()] = after;
            self.note(place, What::Op { op: Op::Wound { who, by: hurt }, before: before as i32, after: after as i32 }, [cause.clone(), Cause::None]);
        }
        for (k, &p) in w.seen.iter().enumerate() {
            let new = w.newly.contains(&p);
            let at = self.place_of(p, cx.sim);
            self.note(at, What::Seen { who: p, took: Claim::from_frame(&w.took[k]), new }, [cause.clone(), Cause::None]);
        }
        self.weigh(who, &claim, cx);
        for (k, p) in w.seen.iter().enumerate() {
            if w.newly.contains(p) {
                let seen = Claim::from_frame(&w.took[k]);
                let took = cx.soc.minds.held(*p, &seen).map_or(seen, |b| b.claim.clone());
                self.weigh(*p, &took, cx);
            }
        }
    }

    /// The townsfolk outdoors and awake within sight of a tile, other than the one attacked.
    fn onlookers(&self, victim: PersonId, at: Pos, cx: &Ctx) -> Vec<Onlooker> {
        let sim = &*cx.sim;
        (0..self.folk as u32)
            .map(PersonId)
            .filter(|&p| p != victim && sim.bodies()[p.index()].inside.is_none() && !crate::asleep(sim, p))
            .filter_map(|p| {
                let b = sim.bodies()[p.index()];
                let steps = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)).steps_to(at);
                let senses = cx.soc.people[p.index()].sheet.attribute(Attribute::Senses);
                (steps <= SEEN_FROM).then_some(Onlooker { who: p, steps, senses, busy: b.moving })
            })
            .collect()
    }
}

