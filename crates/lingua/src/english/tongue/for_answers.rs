//! `English` as `Answering`: each method delegates to the function its doc names.

use crate::english::lead;
use crate::mcl::Concept;
use crate::response::Recall;
use crate::stock::Stock;
use crate::speech_plan::{Analysis, LanguageContext, Realization, SpeechPlan};
use crate::voice::Variation;

impl crate::bridge::Answering for crate::english::port::English<'_> {
    fn day_account(&self, yesterday: bool) -> Analysis {
        crate::english::moves::day_account(yesterday)
    }
    fn realize_phrased(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation, phrase: u32) -> Realization {
        crate::english::Engine.realize_phrased(p, cx, v, phrase)
    }
    fn when_said(&self, now_day: u32, now_minute: u16, day: u32, minute: u16, clarity: u8) -> &'static str {
        lead::when_said(now_day, now_minute, day, minute, clarity)
    }
    fn recalled(&self, how: Recall, when: &str, detail: Option<&str>) -> String { lead::recalled(how, when, detail) }
    fn recalled_when(&self, how: Recall, when: &str) -> String { lead::recalled_when(how, when) }
    fn recalled_where(&self, how: Recall, place: &str, when: &str) -> String { lead::recalled_where(how, place, when) }
    fn recalled_who(&self, how: Recall, names: &[String], when: &str) -> String { lead::recalled_who(how, names, when) }
    fn confirmed(&self, how: Recall) -> &'static str { lead::confirmed(how) }
    fn often_said(&self, yes_no: bool, days_seen: u32, days_span: u32) -> String { lead::often_said(yes_no, days_seen, days_span) }
    fn no_event(&self, event: &str, by_me: bool, indefinite: bool) -> String { lead::no_event(event, by_me, indefinite) }
    fn line(&self, s: &Stock) -> String { s.fill(template(s)) }
    fn fixed(&self, s: &Stock) -> &'static str { template(s) }
    fn item_name(&self, c: Concept) -> Option<&'static str> {
        let name = crate::mcl::legend::name_of(c);
        ITEM_NAMES.iter().find(|(concept, _)| *concept == name).map(|(_, phrase)| *phrase)
    }
}

/// The template of the variant; a variant the table lacks is a build error of the package, so it is always found.
fn template(s: &Stock) -> &'static str {
    let name = s.variant();
    UI_LINES.iter().find(|(variant, _, _)| *variant == name).map_or("", |(_, _, template)| *template)
}

// The templates of the game's own lines and its item phrases, from languages/en/formulas/ui.ron.
include!(concat!(env!("OUT_DIR"), "/ui_lines.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::Answering;
    use crate::english::port::English;

    /// One value of every variant with fixed slots, and the string the old code of the town produced for it.
    fn samples() -> Vec<(Stock<'static>, &'static str)> {
        vec![
            (Stock::OfferWanted { items: "2 knives", coins: "5 coins" }, "Wanted: 2 knives. 5 coins for the bringing."),
            (Stock::CoinOne, "1 coin"),
            (Stock::Coins { n: 7 }, "7 coins"),
            (Stock::RefuseOwn, "That is yours to do already."),
            (Stock::RefuseYouTook, "You have taken this up already."),
            (Stock::RefuseTaken, "Someone has taken this up already."),
            (Stock::RefuseGone, "Nobody asks for this any more."),
            (Stock::RefuseLate, "It is too late for that."),
            (Stock::MoodAttending, "They are listening."),
            (Stock::MoodRestless, "They glance away."),
            (Stock::MoodLeaving, "They turn to go."),
            (Stock::ShutTurningAway, "They are turning away."),
            (Stock::ShutWillNotDeal, "They will not deal with you."),
            (Stock::DeedBring, "Bring food to the stores"),
            (Stock::DeedMake, "Make goods for trade"),
            (Stock::DeedRepair, "Mend what is broken"),
            (Stock::DeedFind, "Find who is missed"),
            (Stock::DeedGuard, "Keep watch over the town"),
            (Stock::TaskText { deed: "Mend what is broken", deadline: 9, budget: 30 }, "Mend what is broken (by day 9, 30 coins)"),
        ]
    }

    #[test]
    fn every_variant_renders_as_the_old_town_line() {
        let english = English::without_settings();
        let samples = samples();
        assert_eq!(samples.len(), Stock::VARIANTS.len());
        for ((stock, want), name) in samples.iter().zip(Stock::VARIANTS) {
            assert_eq!(stock.variant(), name);
            assert_eq!(english.line(stock), *want, "{name}");
            if stock.slots().is_empty() {
                assert_eq!(english.fixed(stock), *want, "{name}");
            }
        }
    }

    #[test]
    fn the_table_has_each_variant_once_with_its_slots() {
        for ((stock, _), name) in samples().iter().zip(Stock::VARIANTS) {
            let rows: Vec<_> = UI_LINES.iter().filter(|(variant, _, _)| *variant == name).collect();
            assert_eq!(rows.len(), 1, "{name}");
            let slots: Vec<&str> = stock.slots().iter().map(|(slot, _)| *slot).collect();
            assert_eq!(rows[0].1, slots.as_slice(), "{name}");
        }
        assert_eq!(UI_LINES.len(), Stock::VARIANTS.len());
    }
}
