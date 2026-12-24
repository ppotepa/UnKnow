use know::fx::GistForms;
use super::*;
use crate::fixtures::{flour, FARMER, KEEPER};
use world::social::{deed, feels};
use kernel::GameTime;
use sim::Happening;
use know::fx::Belief;
use world::{Feeling, Gist};

fn note(claim: Option<Claim>) -> Note {
    Note { id: 1, section: Section::News, source: Source::Warning(1), claim, text: String::new(), read: false, author: None, backers: Vec::new(), reward: 0, day: 1 }
}

#[test]
fn the_claims_of_a_note_and_a_posted_warning_are_the_claims_of_their_frames() {
    let f = incident(incident::BOAR, PlaceId(3), 2);
    let c = Claim::from_gist(&f);
    assert_eq!(note(Some(c.clone())).claim.map(|c| *c.gist()), Some(f));
    assert!(note(None).claim.is_none());
    let p = Posted { claim: c, author: PersonId(1), until: 5, mark: 1 };
    assert_eq!(*p.claim.gist(), f);
}

#[test]
fn holders_count_the_others_who_hold_a_claim() {
    let mut t = flour(false);
    let now = t.sim.now();
    let seen = |claim: Gist| Belief { claim, confidence: Unit::ONE, evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
    let kill = deed("Kill", PersonId(2), Who::Beast(world::beast::BOAR), Stuff::None, PlaceId(1), 1);
    let frames = [kill, incident(incident::BOAR, PlaceId(1), 1), feels(KEEPER, Feeling::Contempt, FARMER)];
    for (i, f) in frames.iter().enumerate() {
        t.soc.minds.learn(KEEPER, seen(*f));
        if i > 0 {
            t.soc.minds.learn(FARMER, seen(*f));
        }
    }
    assert!(frames.iter().any(|f| holders_claim(&t.soc, &Claim::from_gist(f)) > 0));
}

/// A board of twelve news entries, posted on days 1 to 12, with the sources
/// of different categories among them.
fn board_of_twelve() -> Board {
    let sources = [
        Source::Town(Notice::Quiet { day: 1 }),
        Source::Warning(1),
        Source::Request(2),
        Source::Hands(PlaceId(1), PersonId(2)),
        Source::Help(PersonId(3), 3),
        Source::Sells(PlaceId(4)),
        Source::Lacks(PlaceId(5), Item::ALL[0]),
        Source::Town(Notice::Price { item: "bread", place: PlaceId(6), before: 3, now: 4 }),
        Source::Town(Notice::Hours { place: PlaceId(7), open: 8, close: 18 }),
        Source::Town(Notice::Stores { days: 4 }),
        Source::Town(Notice::Folk { count: 40 }),
        Source::Town(Notice::Trouble { place: PlaceId(8), since: 10 }),
    ];
    let notes = sources
        .into_iter()
        .enumerate()
        .map(|(i, source)| Note { id: i as u32 + 1, section: Section::News, source, claim: None, text: format!("entry {}", i + 1), read: false, author: None, backers: Vec::new(), reward: 0, day: i as u32 + 1 })
        .collect();
    Board { at: Pos::new(0, 0), size: DEFAULT_SIZE, notes, day: 12, next: 13 }
}

#[test]
fn a_board_of_twelve() {
    let board = board_of_twelve();
    let listed = board.listing(Section::News, 12, None);
    assert_eq!(listed.len(), 12, "twelve posted, twelve listed");
    let categories: Vec<&str> = listed.iter().map(|l| l.category).collect();
    assert_eq!(categories, ["News", "Warning", "Request", "Work", "Offer", "Sale", "Wanted", "Price", "Hours", "News", "News", "Warning"]);
    let days: Vec<u32> = listed.iter().map(|l| l.day).collect();
    assert_eq!(days, (1..=12).collect::<Vec<u32>>());
    assert_eq!(listed[0].date(), "day 1");
    assert_eq!(listed[11].date(), "day 12");
    // Posted on the last day and the one before: new with no reading on record.
    let new: Vec<bool> = listed.iter().map(|l| l.new).collect();
    assert_eq!(new, [false, false, false, false, false, false, false, false, false, false, true, true]);
}

#[test]
fn the_first_six_are_todays() {
    let six = Board { size: 6, ..board_of_twelve() };
    let twelve = board_of_twelve();
    let first = twelve.listing(Section::News, 12, None);
    let short = six.listing(Section::News, 12, None);
    assert_eq!(short.len(), 6, "a board of size six lists six");
    assert_eq!(short, first[..6].to_vec());
    assert_eq!(short.iter().map(|l| l.id).collect::<Vec<u32>>(), [1, 2, 3, 4, 5, 6]);
    assert_eq!(twelve.shown(Section::News), (0..12).collect::<Vec<usize>>());
}

#[test]
fn new_is_since_the_last_reading() {
    let note = |day: u32| Note { day, ..board_of_twelve().notes[0].clone() };
    // Read on day 10: what was posted on day 11 or later is new, what was posted by day 10 is not.
    assert!(note(11).is_new(12, Some(10)));
    assert!(note(12).is_new(12, Some(10)));
    assert!(!note(10).is_new(12, Some(10)));
    assert!(!note(9).is_new(12, Some(10)));
    let board = board_of_twelve();
    let listed = board.listing(Section::News, 12, Some(10));
    let new: Vec<u32> = listed.iter().filter(|l| l.new).map(|l| l.day).collect();
    assert_eq!(new, [11, 12]);
}

#[test]
fn an_old_notice_is_not_new() {
    let old = Note { day: 3, ..board_of_twelve().notes[0].clone() };
    assert!(!old.is_new(12, None), "posted nine days ago, no reading on record");
    assert!(!old.is_new(12, Some(5)), "posted before the last reading");
    assert!(old.is_new(12, Some(2)), "posted after an earlier reading");
}

#[test]
fn a_quarrel_is_not_put_on_the_board_by_itself() {
    let mut t = flour(false);
    t.life.note_day(&t.sim, Happening::Talk { a: KEEPER, b: FARMER, heated: true });
    t.sim.advance(GameTime::DAY as u32);
    t.life.days.roll(t.sim.now().day());
    let notices = t.life.notices(&t.sim, &t.soc, &t.board);
    assert!(notices.iter().all(|(_, c)| c.as_ref().is_none_or(|c| !c.is_feeling())), "{notices:?}");
    assert!(notices.iter().any(|(n, _)| matches!(n, Notice::Quiet { .. })));
}

#[test]
fn a_theft_somebody_posts_is_on_the_board() {
    let mut t = flour(false);
    let theft = Claim::from_gist(&deed("Steal", FARMER, Who::Person(KEEPER), Stuff::None, PlaceId(1), 1));
    let mut cx = Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board };
    t.life.post(KEEPER, &theft, 7, &mut cx);
    assert!(cx.board.notes.iter().any(|n| n.claim.as_ref() == Some(&theft)));
}
