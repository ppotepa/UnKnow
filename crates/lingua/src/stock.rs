//! The lines the game writes itself (notices, offers, waiting lines), one variant each, with their slots as plain
//! data. A language gives each variant its wording (`bridge::Answering::line`); the engine never builds the words.

/// One line the game writes itself. The variant names and the slot names are those of `languages/<code>/formulas/ui.ron`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stock<'a> {
    /// The notice of an offer made aloud: the goods wanted and the reward, each already worded.
    OfferWanted { items: &'a str, coins: &'a str },
    CoinOne,
    Coins { n: u32 },
    RefuseOwn,
    RefuseYouTook,
    RefuseTaken,
    RefuseGone,
    RefuseLate,
    MoodAttending,
    MoodRestless,
    MoodLeaving,
    ShutTurningAway,
    ShutWillNotDeal,
    DeedBring,
    DeedMake,
    DeedRepair,
    DeedFind,
    DeedGuard,
    /// A task of the leader on the board: the deed already worded, its last day and its budget in coins.
    TaskText { deed: &'a str, deadline: u32, budget: u32 },
}

impl Stock<'_> {
    /// Every variant name, in the order of the enum.
    pub const VARIANTS: [&'static str; 19] = [
        "OfferWanted", "CoinOne", "Coins", "RefuseOwn", "RefuseYouTook", "RefuseTaken", "RefuseGone", "RefuseLate",
        "MoodAttending", "MoodRestless", "MoodLeaving", "ShutTurningAway", "ShutWillNotDeal", "DeedBring", "DeedMake",
        "DeedRepair", "DeedFind", "DeedGuard", "TaskText",
    ];

    /// The name of the variant, as `ui.ron` gives it.
    pub fn variant(&self) -> &'static str {
        let at = match self {
            Stock::OfferWanted { .. } => 0,
            Stock::CoinOne => 1,
            Stock::Coins { .. } => 2,
            Stock::RefuseOwn => 3,
            Stock::RefuseYouTook => 4,
            Stock::RefuseTaken => 5,
            Stock::RefuseGone => 6,
            Stock::RefuseLate => 7,
            Stock::MoodAttending => 8,
            Stock::MoodRestless => 9,
            Stock::MoodLeaving => 10,
            Stock::ShutTurningAway => 11,
            Stock::ShutWillNotDeal => 12,
            Stock::DeedBring => 13,
            Stock::DeedMake => 14,
            Stock::DeedRepair => 15,
            Stock::DeedFind => 16,
            Stock::DeedGuard => 17,
            Stock::TaskText { .. } => 18,
        };
        Self::VARIANTS[at]
    }

    /// The slots of the variant with their values, in the order `ui.ron` lists them.
    pub fn slots(&self) -> Vec<(&'static str, String)> {
        match *self {
            Stock::OfferWanted { items, coins } => vec![("items", items.to_string()), ("coins", coins.to_string())],
            Stock::Coins { n } => vec![("n", n.to_string())],
            Stock::TaskText { deed, deadline, budget } => {
                vec![("deed", deed.to_string()), ("deadline", deadline.to_string()), ("budget", budget.to_string())]
            }
            _ => Vec::new(),
        }
    }

    /// A template with each `{slot}` replaced by the value of the slot of this line.
    pub fn fill(&self, template: &str) -> String {
        let slots = self.slots();
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let Some(close) = after.find('}') else { break };
            if let Some((_, value)) = slots.iter().find(|(name, _)| *name == &after[..close]) {
                out.push_str(value);
            }
            rest = &after[close + 1..];
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_takes_its_slots_by_name() {
        let line = Stock::TaskText { deed: "Mend", deadline: 4, budget: 12 };
        assert_eq!(line.variant(), "TaskText");
        assert_eq!(line.fill("{deed} (by day {deadline}, {budget} coins)"), "Mend (by day 4, 12 coins)");
        assert_eq!(Stock::RefuseLate.fill("late."), "late.");
    }
}
