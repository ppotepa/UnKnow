//! The remaining forms, each read alone: details, courtesies, kin, family questions, personal questions and the like. Split out of `interpret_one` by whole match arms (card D08); the arms keep their order.

use super::*;

impl OneTurn<'_> {
    pub(super) fn further_form(&self, form: Form, analysis: Analysis, reading: &mut Reading) -> (Analysis, Dialogue) {
        let OneTurn { preceding, listener, g, cx, exchange, .. } = *self;
        let attention = |a: &Analysis| self.attention(a);
        let bind = |a: &Analysis| self.anchored(a);
        match form {
            Form::Detail(d) => (self.chat.tongue().move_detail(d), Dialogue::Ordinary),
            Form::Alias(alias) => {
                reading.completed = Some(alias.surface().into());
                (self.chat.tongue().move_alias(alias), Dialogue::Ordinary)
            }
            Form::Courtesy(act) => (self.chat.tongue().move_courtesy(act), Dialogue::Ordinary),
            Form::Meal(place) => (self.chat.tongue().move_meal(place), Dialogue::Ordinary),
            Form::SleepTonight => (self.chat.tongue().move_sleep_tonight(), Dialogue::Ordinary),
            // Somebody the listener has not met is answered as "Do you know ...?" is.
            Form::Closeness { name } => {
                let met = crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(&name).filter(|&p| p != listener);
                (self.chat.tongue().move_closeness(name), met.map_or(Dialogue::Ordinary, |p| Dialogue::Family(Family::Close(p))))
            }
            Form::Waiting { name: None } => (self.chat.tongue().move_waiting(None), Dialogue::Family(Family::Waiting(None))),
            Form::Waiting { name: Some(name) } => {
                let met = crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(&name).filter(|&p| p != listener);
                (self.chat.tongue().move_waiting(Some(name)), met.map_or(Dialogue::Ordinary, |p| Dialogue::Family(Family::Waiting(Some(p)))))
            }
            Form::Withdraw => (self.chat.tongue().move_withdrawal(), Dialogue::Withdraw),
            Form::DisputeMatter { event, listener: own, name } => {
                let met = name.as_deref().map(|n| crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(n));
                let dialogue = match met {
                    Some(None) => Dialogue::Ordinary,
                    Some(whom) => Dialogue::Family(Family::Matter { event, whom }),
                    None => Dialogue::Family(Family::Matter { event, whom: own.then_some(listener) }),
                };
                (self.chat.tongue().move_dispute(event, own, name), dialogue)
            }
            Form::WhyLeft => (self.chat.tongue().move_why_left(), Dialogue::Family(Family::WhyLeft)),
            Form::Way { mine, goods, possible: _ } => (self.chat.tongue().move_way(mine, goods), Dialogue::Family(Family::Way { mine, goods })),
            Form::Wares => (self.chat.tongue().move_wares(), Dialogue::Ordinary),
            Form::Knowledge(item) => (self.chat.tongue().move_knowledge(item), Dialogue::Ordinary),
            Form::Condition { query, today } => (self.chat.tongue().move_condition(query, today), Dialogue::Condition(query)),
            Form::Daypart(part) => (self.chat.tongue().move_daypart(part), Dialogue::Ordinary),
            Form::Origin => (self.chat.tongue().move_origin(), Dialogue::Ordinary),
            Form::TradeRole(trade) => match super::carried::again(self.current.and_then(|c| c.asked.as_ref()), trade, &analysis) {
                Some(whole) => (whole, Dialogue::Ordinary),
                None => (self.chat.tongue().move_who_has_trade(trade), Dialogue::Ordinary),
            },
            Form::Kin(Kin::Residence) if matches!(bind(&analysis), Anchor::AbsentKin(_)) => {
                let Anchor::AbsentKin(subject) = preceding else { unreachable!() };
                (lingua::voice::fragment(), Dialogue::AbsentKin(subject))
            }
            Form::Kin(q) => {
                let subject = match q {
                    Kin::Partner | Kin::Spouse => Some(Concept::Spouse),
                    Kin::Children => Some(Concept::Child),
                    Kin::FamilyNear | Kin::Housemates => Some(Concept::Family),
                    Kin::Residence => match bind(&analysis) {
                        Anchor::Family(subject) => Some(subject),
                        _ => None,
                    },
                };
                match subject {
                    Some(group) => (self.chat.tongue().move_kin(q, group), Dialogue::Kin(q, group)),
                    None => (lingua::voice::fragment(), Dialogue::WhichPeople),
                }
            }
            Form::Personal(topic) => {
                let item = if topic == Personal::Purpose && attention(&analysis) >= TRACK_REFERENCE {
                    exchange.subject()
                } else { None };
                let candidate = if topic == Personal::Purpose && item.is_some() { analysis } else { self.chat.tongue().move_personal(topic) };
                (candidate, Dialogue::Personal(topic, item))
            }
            Form::LocalSeller { ware, completion } => {
                let seller = self.chat.tongue().move_local_seller(&ware, &completion, cx);
                reading.completed = Some(completion);
                (seller, Dialogue::Ordinary)
            }
            // The candidate is the question for what happened to the good (`outcome.rs`); the family answer is what is said.
            Form::TaskOutcome { good } => (super::outcome::task_outcome(good), Dialogue::Family(Family::TaskOutcome(good))),
            Form::Trade { barter } => (self.chat.tongue().move_invitation(), Dialogue::Invite { barter }),
            _ => unreachable!("routed to its own family of forms"),
        }
    }
}
