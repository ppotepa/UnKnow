//! Forms about what was said or told before: acquaintance, held claims, notices, the day's account, stories, repeats. Split out of `interpret_one` by whole match arms (card D08); the arms keep their order.

use super::*;

impl OneTurn<'_> {
    pub(super) fn history_form(&self, form: Form, analysis: Analysis, source: &mut Source) -> (Analysis, Dialogue) {
        let OneTurn { chat, current, preceding, story, listener, u, g, now, .. } = *self;
        let tale = story.filter(|s| s.alive(now)).and_then(|s| s.tale)
            .filter(|cursor| cursor.shared(listener, u.speaker));
        if let Some(cursor) = tale {
            let another = matches!(form, Form::Story(dialogue::Story::Another));
            let more = matches!(form, Form::Continue | Form::Story(dialogue::Story::Next))
                && !matches!(preceding, Anchor::News | Anchor::Offering);
            if another || more {
                *source = Source::PrecedingTopic;
                return (analysis, Dialogue::Legend { cursor, another });
            }
        }
        // A legend has no day-account memory fingerprints.
        let story = story.filter(|s| s.tale.is_none());
        let recall = |a: &Analysis| self.recall(a);
        match form {
            Form::Acquaintance { name, when } => {
                let dated = when != lingua::marks::Time::Earlier;
                let question = self.chat.tongue().move_acquaintance(name, when);
                let action = if dated && (!chat.organic.memory || !recall(&question)) {
                    Dialogue::UnresolvedRecall
                } else { Dialogue::Ordinary };
                (question, action)
            }
            // Such a question means nothing without a thing the listener has just told.
            Form::Held(question) if story.is_some_and(|s| s.nearest(now))
                || current.and_then(|c| c.claim.as_ref()).is_some_and(|c| c.shared(listener, u.speaker) && c.proposition.is_some())
                || current.is_some_and(|c| c.last_ground.is_some())
                || chat.last_claim(listener, u.speaker).is_some() => {
                use dialogue::Held;
                let known = match &question {
                    Held::HowKnow => Some(Known::HowKnow),
                    Held::True => Some(Known::True),
                    Held::WhoSays => Some(Known::WhoSays),
                    Held::WhoElse => Some(Known::WhoElse),
                    Held::Saw => Some(Known::Saw),
                    Held::Heard => Some(Known::Heard),
                    Held::SameSay { name } => crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(name)
                        .filter(|&p| p != listener).map(Known::SameSay),
                };
                (self.chat.tongue().move_held(&question), known.map_or(Dialogue::Ordinary, |k| Dialogue::Family(Family::Known(k))))
            }
            Form::Held(_) => {
                *source = Source::Direct;
                (analysis, Dialogue::Ordinary)
            }
            Form::ReportAnswer => (self.chat.tongue().move_previous_words(), Dialogue::Ordinary),
            Form::Repeat => (self.chat.tongue().move_repeat(), Dialogue::Ordinary),
            Form::Notice(topic) => (self.chat.tongue().move_notice(topic), Dialogue::Notice(topic)),
            Form::DayAccount { yesterday } => (self.chat.tongue().move_day_account(yesterday), Dialogue::Ordinary),
            Form::Continue | Form::Story(dialogue::Story::Next) if preceding == Anchor::News => (self.chat.tongue().move_notice(Notice::More), Dialogue::Notice(Notice::More)),
            // The goods were listed whole: asked to go on, the resident says there is nothing more.
            Form::Continue | Form::Story(dialogue::Story::Next) if preceding == Anchor::Offering =>
                (self.chat.tongue().move_notice(Notice::More), Dialogue::Whole),
            Form::Continue | Form::Story(dialogue::Story::Next) if story.is_some_and(|s| s.alive(now)) => {
                *source = Source::PrecedingTopic;
                let dialogue = if story.is_some_and(|s| s.topic.is_some()) { Dialogue::ToldMore } else { Dialogue::DayMore(story.map_or(0, |s| s.day)) };
                (self.chat.tongue().move_notice(Notice::More), dialogue)
            }
            Form::Story(question @ (dialogue::Story::First | dialogue::Story::Last)) if story.is_some_and(|s| s.alive(now)) =>
                (self.chat.tongue().move_story(question), Dialogue::Story(question)),
            Form::Story(dialogue::Story::Again) if story.is_some_and(|s| s.alive(now)) => {
                *source = Source::PrecedingTopic;
                (self.chat.tongue().move_story(dialogue::Story::Again), Dialogue::DayAccount(story.map(|s| s.day)))
            }
            Form::Story(dialogue::Story::Stop) if tale.is_some() || story.is_some_and(|s| s.alive(now)) =>
                (self.chat.tongue().move_story(dialogue::Story::Stop), Dialogue::Story(dialogue::Story::Stop)),
            // A reference to a story can use only a part this visitor heard.
            Form::Story(dialogue::Story::About(thing)) => {
                let topic = crate::memory::Topic::Thing(lingua::mcl::legend::name_of(thing.mcl()));
                let found = story.filter(|s| s.alive(now)).map_or_else(Vec::new, |s| chat.memory.of(listener).into_iter()
                    .filter(|m| s.told.contains(&m.fp) && crate::memory::topic_of(&m.msg) == Some(topic))
                    .map(|m| m.fp).take(2).collect());
                match found.as_slice() {
                    [fp] => (self.chat.tongue().move_story(dialogue::Story::About(thing)), Dialogue::StoryOf(*fp)),
                    [] => {
                        *source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                    _ => (lingua::voice::fragment(), Dialogue::Unclear),
                }
            }
            Form::Story(question) if story.is_some_and(|s| s.nearest(now)) => (self.chat.tongue().move_story(question), Dialogue::Story(question)),
            // With no story these are questions like any other.
            Form::Continue | Form::Story(_) => {
                *source = Source::Direct;
                (analysis, Dialogue::Ordinary)
            }
            _ => unreachable!("routed to its own family of forms"),
        }
    }
}
