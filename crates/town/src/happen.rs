//! What the town makes of a happening of the simulation: the day's log for
//! the board, news passed on when two people talk, and a beast's attack, seen
//! by the one attacked and whoever is near.

use kernel::{draw, stream, EventId, PersonId};
use know::Onlooker;
use overmind::Op;
use sim::{Happening, Timed};
use world::{Attribute, Deed, Pos};

use crate::claims::attack_claim;
use crate::report::{Cause, What};
use crate::{Ctx, Life, Step};

/// How far, in steps, people see an attack.
const SEEN_FROM: u32 = 8;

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
        if let Happening::Talk { a, b, heated: false } = t.what {
            self.feel_talk(a, b, cx);
            self.good_turn(a, b, cx);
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
            Happening::Incident { kind, at } => {
                self.befall(kind, at, event, cx);
                None
            }
            Happening::Attacked { who, beast, at, hurt } => {
                self.attacked(who, beast, at, hurt, event, cx);
                None
            }
            Happening::Arrived { who, place } if self.organic().memory => {
                if let Some(person) = cx.sim.world().people.get(who.index()) {
                    let profile = crate::memory::Profile::of(person);
                    self.chat.memory_mut().note_arrival(who, place, t.at, &profile);
                }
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
        let mut deed = Deed::new(claim.message().clone(), at);
        deed.event = event;
        let onlookers = self.onlookers(who, at, cx);
        let dark = !(6..21).contains(&now.hour());
        let w = cx.soc.minds.witness_held(&deed, &onlookers, dark, self.seed, now);
        self.chat.remember_witnesses(&deed, &w, now, cx.sim.world());
        let cause = Cause::event(event);
        let place = self.place_of(who, cx.sim);
        self.note(place, What::Learnt { who, claim: claim.clone(), whole: None, how: "attacked".into() }, [cause.clone(), Cause::None]);
        if hurt > 0 {
            let before = cx.soc.health[who.index()];
            cx.soc.hurt(who, hurt, now, self.seed);
            let after = cx.soc.health[who.index()];
            self.note(place, What::Op { op: Op::Wound { who, by: hurt }, before: before as i32, after: after as i32 }, [cause.clone(), Cause::None]);
        }
        for (k, &p) in w.seen.iter().enumerate() {
            let new = w.newly.contains(&p);
            let at = self.place_of(p, cx.sim);
            self.note(at, What::Seen { who: p, took: w.took[k].clone(), new }, [cause.clone(), Cause::None]);
        }
        self.weigh(who, &claim, cx);
        for (k, p) in w.seen.iter().enumerate() {
            if w.newly.contains(p) {
                let seen = w.took[k].clone();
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
            .filter(|&p| p != victim && sim.bodies()[p.index()].inside().is_none() && !crate::asleep(sim, p))
            .filter_map(|p| {
                let b = sim.bodies()[p.index()];
                let steps = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)).steps_to(at);
                let senses = cx.soc.people[p.index()].sheet.attribute(Attribute::Senses);
                (steps <= SEEN_FROM).then_some(Onlooker { who: p, steps, senses, busy: b.moving })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{features::Organic, fixtures, memory::Ev};
    use kernel::GameTime;
    use lingua::mcl::{Ent, Node, NodeId, Role};

    #[test]
    fn arrival_memory_uses_the_occurrence_instead_of_the_drain_time_or_journal() {
        let fixtures::Flour { mut life, mut sim, mut soc, mut board, at, .. } = fixtures::flour(false);
        let who = PersonId(0);
        let arrival = Timed { at: GameTime(6 * 60 + 17), what: Happening::Arrived { who, place: at.inn } };
        assert!(sim.now() > arrival.at);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };

        life.happening(&arrival, None, &mut cx);
        assert!(life.chat().memory().of(who).is_empty());

        life.set_organic(Organic { memory: true, ..Organic::default() });
        life.happening(&arrival, None, &mut cx);
        let first = life.chat().memory().of(who)[0].clone();
        life.happening(&arrival, Some(EventId(123)), &mut cx);
        assert_eq!(life.chat().memory().of(who), vec![&first]);
        assert_eq!((first.day, first.first, first.last, first.n, first.ev), (0, 6, 6, 1, Ev::Did));
        assert!(matches!(&first.msg.nodes[0], Node::Ev { concept, roles, .. }
            if lingua::mcl::legend::name_of(*concept) == "Arrive" && roles.contains(&(Role::Goal, NodeId(2)))));
        assert_eq!(first.msg.nodes[2], Node::En(Ent::Place(at.inn.0)));

        let another = Timed { at: arrival.at.plus(1), what: arrival.what };
        life.happening(&another, None, &mut cx);
        let records = life.chat().memory().of(who);
        assert_eq!(records.len(), 2);
        assert_ne!(records[0].fp, records[1].fp);
        assert!(life.chat().memory().of(PersonId(1)).is_empty());
    }
}

