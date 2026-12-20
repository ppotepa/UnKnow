//! The methods of the qualities, the content, the context and the analysis.

use super::*;

impl Quality {
    /// The qualities added with legend version 2, in the order of the legend.
    pub const MORE: [Quality; 61] = [
        Quality::Hot,
        Quality::Cold,
        Quality::Warm,
        Quality::Cool,
        Quality::Shut,
        Quality::Full,
        Quality::Empty,
        Quality::Ill,
        Quality::Tired,
        Quality::Wet,
        Quality::Dry,
        Quality::Old,
        Quality::New,
        Quality::Young,
        Quality::Big,
        Quality::Small,
        Quality::Heavy,
        Quality::Light,
        Quality::Sharp,
        Quality::Blunt,
        Quality::Clean,
        Quality::Dirty,
        Quality::Fresh,
        Quality::Stale,
        Quality::Quiet,
        Quality::Loud,
        Quality::Busy,
        Quality::Free,
        Quality::Kind,
        Quality::Cruel,
        Quality::Honest,
        Quality::Angry,
        Quality::Sad,
        Quality::Happy,
        Quality::Afraid,
        Quality::Safe,
        Quality::Poor,
        Quality::Rich,
        Quality::Late,
        Quality::Early,
        Quality::Far,
        Quality::Near,
        Quality::Hungry,
        Quality::Long,
        Quality::Best,
        Quality::Better,
        Quality::Interesting,
        Quality::Hard,
        Quality::High,
        Quality::Red,
        Quality::Cautious,
        Quality::Grateful,
        Quality::Surprised,
        Quality::Rude,
        Quality::Lost,
        Quality::Hurt,
        Quality::Cloudy,
        Quality::Foggy,
        Quality::Rainy,
        Quality::Snowy,
        Quality::Nearest,
    ];

    /// The row of the legend, for the qualities that have one: "right" and "sure" are not
    /// qualities of a thing in the legend, and "well" is "good" said of a person.
    pub const fn mcl(self) -> Option<crate::mcl::Concept> {
        use crate::mcl::Concept as M;
        Some(match self {
            Quality::Good | Quality::Well => M(216),
            Quality::Fine => M(217),
            Quality::Bad => M(218),
            Quality::Ready => M(219),
            Quality::Dangerous => M(220),
            Quality::Broken => M(221),
            Quality::Right | Quality::Sure => return None,
            Quality::Hot => M(243),
            Quality::Cold => M(244),
            Quality::Warm => M(245),
            Quality::Cool => M(246),
            Quality::Shut => M(247),
            Quality::Full => M(248),
            Quality::Empty => M(249),
            Quality::Ill => M(250),
            Quality::Tired => M(251),
            Quality::Wet => M(252),
            Quality::Dry => M(253),
            Quality::Old => M(254),
            Quality::New => M(255),
            Quality::Young => M(256),
            Quality::Big => M(257),
            Quality::Small => M(258),
            Quality::Heavy => M(259),
            Quality::Light => M(260),
            Quality::Sharp => M(261),
            Quality::Blunt => M(262),
            Quality::Clean => M(263),
            Quality::Dirty => M(264),
            Quality::Fresh => M(265),
            Quality::Stale => M(266),
            Quality::Quiet => M(267),
            Quality::Loud => M(268),
            Quality::Busy => M(269),
            Quality::Free => M(270),
            Quality::Kind => M(271),
            Quality::Cruel => M(272),
            Quality::Honest => M(273),
            Quality::Angry => M(274),
            Quality::Sad => M(275),
            Quality::Happy => M(276),
            Quality::Afraid => M(277),
            Quality::Safe => M(278),
            Quality::Poor => M(279),
            Quality::Rich => M(280),
            Quality::Late => M(281),
            Quality::Early => M(282),
            Quality::Far => M(224),
            Quality::Near => M(225),
            Quality::Hungry => M(290),
            Quality::Long => M(298),
            Quality::Best => M(299),
            Quality::Better => M(300),
            Quality::Interesting => M(301),
            Quality::Hard => M(302),
            Quality::High => M(303),
            Quality::Red => M(304),
            Quality::Cautious => M(305),
            Quality::Grateful => M(306),
            Quality::Surprised => M(307),
            Quality::Rude => M(308),
            Quality::Lost => M(309),
            Quality::Hurt => M(310),
            Quality::Cloudy => M(322),
            Quality::Foggy => M(323),
            Quality::Rainy => M(324),
            Quality::Snowy => M(325),
            Quality::Nearest => M(326),
        })
    }

    /// The quality of a legend row, if the reader has a word for it.
    pub fn from_mcl(c: crate::mcl::Concept) -> Option<Quality> {
        const CORE: [Quality; 6] =
            [Quality::Good, Quality::Fine, Quality::Bad, Quality::Ready, Quality::Dangerous, Quality::Broken];
        CORE.iter().chain(Quality::MORE.iter()).copied().find(|q| q.mcl() == Some(c))
    }
}

impl Content {
    /// A clause of this concept with nothing else said.
    pub fn new(pred: Concept) -> Content {
        Content {
            brief_age: false,
            open_participant: false,
            participants: Vec::new(),
            pred,
            agent: Arg::None,
            patient: Arg::None,
            thing: Arg::None,
            owner: Arg::None,
            place: Arg::None,
            time: Time::None,
            qty: None,
            coins: None,
            neg: false,
            reason: None,
            quality: None,
            source: Arg::None,
            link: None,
            ongoing: false,
            inner_agent: Arg::None,
            frame: None,
        }
    }
}

impl LanguageContext {
    /// The base reader's vocabulary, including the three distinct commodity names.
    /// Additional topics and verbs belong to the extended reader.
    pub fn everything() -> LanguageContext {
        let all = Concept::ALL.into_iter().chain([Concept::Grain, Concept::Flour]).collect::<Vec<_>>();
        LanguageContext {
            knows: all.clone(),
            says: all,
            referents: Vec::new(),
            last: None,
            mentions: Vec::new(),
            speaker_name: None,
            addressee_name: None,
            daypart: None,
            here: None,
            learned: Vec::new(),
            coined: Vec::new(),
        }
    }
}

impl Analysis {
    pub fn from_reading(reading: Reading) -> Self {
        Self {
            readings: vec![reading.clone()],
            unknown: Vec::new(),
            class_only: Vec::new(),
            missing: Vec::new(),
            unsupported: None,
            ambiguous_ref: false,
            sentences: vec![reading],
            alternatives: Vec::new(),
            seq: Default::default(),
            marks: Vec::new(),
        }
    }
}
