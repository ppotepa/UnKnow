//! Card B02D: what the town does with each kind of answer the language adapter can give to one line
//! ("Do you have bread?"), how often it asks, and what a failed wording can never do. The adapter here (`Probe`) is a
//! test-only double: it counts its reads, gives a fixture graph, a gap, a cut-short search, a pass or a conflicting
//! pair, and words nothing by itself. It has no second lexicon: the fixture meaning is what English read.

use super::*;
use lingua::bridge::Tongue;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::speech_plan::{LanguageContext, SpeechPlan};
use crate::test_tongue::tongue;
use lingua::voice::Variation;
use lingua::mcl::{Context, Manner, Message, Role};
use lingua::plan::{
    Attachment, Candidate, Clarification, ClarificationStyle, ClarificationWords, Gap, LanguagePort, Link, ListenerReading, ListenerView,
    Readings, Standing, TurnPart, TurnReadings, Wording,
};
use crate::test_tongue::Count;
use std::sync::{Arc, Mutex};

use crate::speech::quote_of;
use crate::speech::wording as wordings;

const LINE: &str = "Do you have bread?";
const LIKE_BREAD: &str =
    "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En addressee | n2 En D Bread";

/// What the adapter answers to every line it is asked to read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Answer {
    /// English itself, through the same adapter the town uses.
    Normal,
    /// One turn: the meaning English read for the line, given by an adapter that knows no English.
    Fixture,
    /// An explicit gap, no turn.
    Gap,
    /// A search cut short, no turn.
    Truncated,
    /// Nothing at all: the line is not covered.
    Pass,
    /// Two readings of the same weight that disagree.
    Conflict,
    /// A gap, with an English analysis of the line attached to it (outside `ALL`: see the test that uses it).
    AttachedRefusal,
}

const ALL: [Answer; 6] = [Answer::Normal, Answer::Fixture, Answer::Gap, Answer::Truncated, Answer::Pass, Answer::Conflict];

/// One primary read, as the adapter saw it and what it gave back.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
    listener: Option<String>,
    knows: usize,
    says: usize,
    standing: Standing,
    turns: usize,
    gaps: usize,
    truncated: bool,
}

/// Primary reads (`read_for_listener`) are counted apart from every other way the town may ask (`read`, `read_direct`,
/// `read_turn`): those are fallbacks.
#[derive(Default)]
struct Tally {
    primary: Count,
    fallback: Count,
    reads: Mutex<Vec<Seen>>,
}

struct Probe {
    answer: Answer,
    inner: Box<dyn Tongue>,
    meaning: Message,
    tally: Arc<Tally>,
}

impl Probe {
    fn new(answer: Answer) -> (Probe, Arc<Tally>) {
        let inner = lingua::tongues::english_owned();
        let meaning = inner.read_direct(LINE, &Context::default()).candidates.first().expect("English reads the line").meaning.clone();
        let tally = Arc::new(Tally::default());
        (Probe { answer, inner, meaning, tally: tally.clone() }, tally)
    }

    fn candidate(text: &str, meaning: Message) -> Candidate {
        Candidate { source: 0..text.len(), meaning, confidence: 90 }
    }

    /// The readings of a line for every answer but `Normal`.
    fn readings(&self, text: &str) -> Readings {
        match self.answer {
            Answer::Normal | Answer::Pass | Answer::Truncated => Readings::default(),
            Answer::Gap | Answer::AttachedRefusal => Readings { candidates: Vec::new(), gaps: vec![Gap::Unsupported(0..text.len())] },
            Answer::Fixture => Readings { candidates: vec![Self::candidate(text, self.meaning.clone())], gaps: Vec::new() },
            Answer::Conflict => Readings {
                candidates: vec![
                    Self::candidate(text, self.meaning.clone()),
                    Self::candidate(text, Message::parse(LIKE_BREAD).unwrap()),
                ],
                gaps: Vec::new(),
            },
        }
    }

    fn turns(&self, text: &str) -> TurnReadings {
        match self.answer {
            Answer::Truncated => TurnReadings { truncated: true, ..TurnReadings::default() },
            _ => TurnReadings::of(self.readings(text)),
        }
    }

    fn fell_back(&self) {
        self.tally.fallback.set(self.tally.fallback.get() + 1);
    }
}

impl LanguagePort for Probe {
    fn read(&self, text: &str, context: &Context) -> Readings {
        self.fell_back();
        if self.answer == Answer::Normal { self.inner.read(text, context) } else { self.readings(text) }
    }

    fn read_direct(&self, text: &str, context: &Context) -> Readings {
        self.fell_back();
        if self.answer == Answer::Normal { self.inner.read_direct(text, context) } else { self.readings(text) }
    }

    fn read_turn(&self, text: &str, context: &Context) -> TurnReadings {
        self.fell_back();
        if self.answer == Answer::Normal { self.inner.read_turn(text, context) } else { self.turns(text) }
    }

    fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading {
        self.tally.primary.set(self.tally.primary.get() + 1);
        let read = if self.answer == Answer::Normal {
            self.inner.read_for_listener(text, context, listener)
        } else {
            let attached = if self.answer == Answer::AttachedRefusal {
                Attachment::of(tongue().analyze(text, &LanguageContext::everything()))
            } else {
                Attachment::default()
            };
            ListenerReading { turns: self.turns(text), attached, ..ListenerReading::default() }
        };
        self.tally.reads.lock().unwrap().push(Seen {
            listener: listener.addressee_name.map(str::to_owned),
            knows: listener.knows.len(),
            says: listener.says.len(),
            standing: read.standing(),
            turns: read.turns.turns.len(),
            gaps: read.turns.gaps.len(),
            truncated: read.turns.truncated,
        });
        read
    }

    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.inner.word(message, context, manner)
    }

    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.inner.word_in_turn(message, context, manner)
    }

    fn word_turn(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Wording>> {
        self.inner.word_turn(parts, context, manner)
    }

    fn led(&self, text: &str, link: Link, names: &[String]) -> String {
        self.inner.led(text, link, names)
    }

    fn clarify(&self, line: &str, request: Clarification<'_>, style: ClarificationStyle) -> Option<ClarificationWords> {
        self.inner.clarify(line, request, style)
    }

    fn unmodelled_goods(&self, line: &str, request: Clarification<'_>) -> bool {
        self.inner.unmodelled_goods(line, request)
    }
}

/// What one live line of the host's counter came to.
struct Live {
    seen: Vec<Seen>,
    primary: usize,
    fallback: usize,
    /// Reads the lab recorded for the line: one for each listener that took it up.
    traced: usize,
    host_name: String,
    host_knows: usize,
    /// How many readings English kept for the host.
    host_readings: usize,
    kept_a_claim: bool,
    spoken: Vec<(Act, String)>,
    /// Deeds done, and what the asker and the host hold before and after the line.
    deeds: usize,
    held: ((u32, [u64; 3]), (u32, [u64; 3])),
}

/// Bread and money, which no line of this card may move: every loaf in the town, and the coins of the asker, the
/// host and the inn.
pub(super) fn holdings(f: &mut Fix) -> (u32, [u64; 3]) {
    use crate::ledger::Account;
    let (visitor, host, inn) = (f.visitor, f.host, f.inn);
    let l = f.things();
    let loaves = l.things.ids().into_iter().filter_map(|i| l.things.get(i)).filter(|t| t.kind == Kind::Loaf).map(|t| u32::from(t.qty)).sum();
    let coins = |account| l.ledger.coins(account) as u64;
    (loaves, [coins(Account::Person(visitor)), coins(Account::Person(host)), coins(Account::Place(inn))])
}

/// "Do you have bread?" said to the host, with the given adapter (`None`: the one a new chat has).
fn live(answer: Option<Answer>) -> Live {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let tally = answer.map(|answer| {
        let (probe, tally) = Probe::new(answer);
        f.life.chat.language = crate::test_tongue::over(probe);
        tally
    });
    let before = holdings(&mut f);
    let to = Some(f.host);
    f.say(LINE, Volume::Say, to);
    let (primary, fallback, seen) = tally.map_or((0, 0, Vec::new()), |t| (t.primary.get(), t.fallback.get(), t.reads.lock().unwrap().clone()));
    let reads = f.life.take_lab();
    let host = reads.iter().find(|r| r.listener == f.host).expect("the host read the line");
    let host_readings = host.analysis.readings.len();
    let spoken: Vec<(Act, String)> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(f.visitor))
        .map(|s| (s.plan.utt.act, s.utter.text)).collect();
    let kept_a_claim = matches!(f.life.chat().kept_of(f.host), Some(Kept::Stored(_)));
    let deeds = f.life.take_deed_trace().len();
    let after = holdings(&mut f);
    let host_name = f.sim.world().people[f.host.index()].name.clone();
    let host_knows = f.life.chat.vocab.get(&f.host.0).expect("the host has a vocabulary").knows.len();
    Live { seen, primary, fallback, traced: reads.len(), host_name, host_knows, host_readings, kept_a_claim, spoken, deeds, held: (before, after) }
}

fn host_read(run: &Live) -> &Seen {
    run.seen.iter().find(|s| s.listener.as_deref() == Some(run.host_name.as_str())).expect("the adapter read the line for the host")
}

/// The adapter is asked once for each listener that took the line up, whichever answer it gives, and the view it is
/// given is that listener's own: the vocabulary the town holds for them, and their name.
#[test]
fn the_adapter_is_asked_once_for_each_perceived_delivery_whatever_it_answers() {
    for answer in ALL {
        let run = live(Some(answer));
        assert!(run.traced >= 1, "{answer:?}: someone took the line up");
        assert_eq!(run.primary, run.traced, "{answer:?}: one primary read for each trace");
        assert_eq!(run.seen.len(), run.primary, "{answer:?}");
        let host = host_read(&run);
        assert!(host.knows > 0, "{answer:?}: the host knows words");
        assert_eq!(host.knows, run.host_knows, "{answer:?}: the view carries the host's own vocabulary");
        assert!(host.says > 0 && host.says <= host.knows, "{answer:?}: what the host says is within what it knows");
        // The ways of asking that are not the primary read are counted on their own.
        println!("{answer:?}: {} primary, {} fallback", run.primary, run.fallback);
    }
}

/// An adapter's answer keeps its standing in the town: a gap or a cut-short search is a refusal and no English reader
/// revives it; a pass lets English read the line; a fixture or a conflicting pair is a graph that was read.
#[test]
fn each_answer_keeps_its_standing_and_a_refusal_leaves_no_english_reading() {
    for (answer, standing) in [
        (Answer::Fixture, Standing::Read),
        (Answer::Conflict, Standing::Read),
        (Answer::Gap, Standing::Refused),
        (Answer::Truncated, Standing::Refused),
        (Answer::Pass, Standing::PassedOn),
    ] {
        let run = live(Some(answer));
        let host = host_read(&run);
        assert_eq!(host.standing, standing, "{answer:?}");
        match standing {
            Standing::Refused => {
                assert_eq!(run.host_readings, 0, "{answer:?}: no English reading behind a refusal");
                assert!(!run.kept_a_claim, "{answer:?}: a refused line seeds no claim");
                assert!(host.turns == 0 && (host.gaps > 0 || host.truncated), "{answer:?}");
            }
            Standing::PassedOn => assert!(run.host_readings > 0, "{answer:?}: English reads what the adapter passes on"),
            Standing::Read => assert!(host.turns > 0, "{answer:?}"),
        }
    }
    let normal = live(Some(Answer::Normal));
    assert_eq!(host_read(&normal).standing, Standing::Read);
    assert!(normal.host_readings > 0);
}

/// A refusal is the adapter's own answer: an English analysis it keeps beside the gap authorizes no action and seeds
/// nothing the listener knows. What may stay of it is what is unclear about the line, for the question that asks.
/// (Needs the readers in `interpret/select.rs` and `interpret/one.rs` to take the refusal from the graph and not from an
/// empty analysis, since `compat::analysis_for` now leaves the hints of an attached analysis.)
#[test]
fn an_analysis_attached_to_a_refusal_authorizes_nothing_and_seeds_nothing() {
    let run = live(Some(Answer::AttachedRefusal));
    assert_eq!(host_read(&run).standing, Standing::Refused);
    assert_eq!(run.host_readings, 0, "no English reading behind a refusal, attached or not");
    assert!(!run.kept_a_claim);
    assert_eq!(run.deeds, 0);
    assert_eq!(run.held.0, run.held.1);
}

/// Whatever the adapter answers, the line moves no bread, no money and does no deed.
#[test]
fn no_answer_to_a_question_moves_bread_or_money_or_does_a_deed() {
    for answer in ALL {
        let run = live(Some(answer));
        assert_eq!(run.deeds, 0, "{answer:?}: no deed");
        assert_eq!(run.held.0, run.held.1, "{answer:?}: bread and coins stay where they were");
        assert!(run.held.0 .0 > 0, "{answer:?}: there is bread in the town to lose");
    }
}

/// The adapter that wraps English and is told the view gives what the chat's own adapter gives: the same reply and
/// the same English reading for the host, with one primary read.
#[test]
fn the_view_handed_to_a_wrapped_english_adapter_changes_nothing_for_the_host() {
    let plain = live(None);
    let wrapped = live(Some(Answer::Normal));
    assert!(!plain.spoken.is_empty(), "the host answers");
    assert_eq!(wrapped.spoken, plain.spoken);
    assert_eq!(wrapped.host_readings, plain.host_readings);
    assert_eq!(wrapped.deeds, plain.deeds);
    assert_eq!(wrapped.held, plain.held);
    assert_eq!(wrapped.primary, wrapped.traced);
}

/// The same fixture meaning read straight from the port and read for a live delivery stands the same: the town adds
/// nothing to the graph, hints or standing the adapter gives.
#[test]
fn a_fixture_read_through_the_port_and_through_a_live_delivery_stands_the_same() {
    let everything = tongue().listener_facts(&LanguageContext::everything());
    for answer in [Answer::Fixture, Answer::Conflict, Answer::Gap, Answer::Truncated, Answer::Pass] {
        let (probe, tally) = Probe::new(answer);
        let direct = probe.read_for_listener(LINE, &Context::default(), &everything.view());
        assert_eq!(tally.primary.get(), 1);
        let run = live(Some(answer));
        let host = host_read(&run);
        assert_eq!(
            (host.standing, host.turns, host.gaps, host.truncated),
            (direct.standing(), direct.turns.turns.len(), direct.turns.gaps.len(), direct.turns.truncated),
            "{answer:?}"
        );
    }
}

/// One line said to two listeners in turn, with the first, the second or neither unable to understand "bread": what
/// each answered (the act and the predicate of its plan), keyed by listener (0 and 1), however the lines were ordered.
fn two_listeners(without_bread: Option<usize>, order: [usize; 2]) -> [(Act, Option<Concept>); 2] {
    let mut f = Fix::new();
    f.sim.advance(2 * 3600);
    let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
        .map(PersonId)
        .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
        .collect();
    let name = |f: &Fix, who: PersonId| f.sim.world().people[who.index()].name.clone();
    let first = awake[0];
    let second = *awake.iter().find(|&&p| name(&f, p) != name(&f, first)).expect("two listeners with different names");
    let who = [first, second];
    let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
        .map(|i| Stand::outdoors(PersonId(i), Pos::new(80 + i as i32 * 20, 80)))
        .collect();
    stands[first.index()] = Stand::outdoors(first, Pos::new(11, 10));
    stands[second.index()] = Stand::outdoors(second, Pos::new(12, 10));
    let me = Stand::outdoors(f.visitor, Pos::new(10, 10));
    stands.push(me);
    let all: Vec<Concept> = Concept::ALL.to_vec();
    let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Bread).collect();
    assert_eq!(without.len() + 1, all.len(), "bread is one of the words");
    let (probe, tally) = Probe::new(Answer::Normal);
    let mut chat = Chat::with_language(crate::test_tongue::over(probe));
    for (i, &w) in who.iter().enumerate() {
        let words = if without_bread == Some(i) { &without } else { &all };
        chat.set_vocab(w, words, words);
    }
    let mut got = [(Act::Clarify, None), (Act::Clarify, None)];
    for &i in &order {
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
        let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: LINE.into(), volume: Volume::Say, to: Some(who[i]) };
        let before = tally.primary.get();
        let d = chat.say(u, f.sim.now(), &g);
        let perceived = d.iter().filter(|d| !matches!(d.reach, Reach::OutOfRange | Reach::Ignored)).count();
        assert!(perceived >= 1, "someone heard the line");
        assert_eq!(tally.primary.get() - before, perceived, "one primary read for each perceived delivery");
        assert_eq!(d.iter().find(|d| d.listener == who[i]).unwrap().reach, Reach::Responding);
        let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), requests: &[], stands: stands.clone(), minds: None };
        let out = chat.tick(f.sim.now().plus(30), &mut gm);
        let reply = out.into_iter().find(|(s, _)| s.utter.to == Some(f.visitor)).expect("a reply").0;
        got[i] = (reply.plan.utt.act, reply.plan.utt.content.as_ref().map(|c| c.pred));
    }
    // Each read was for one listener and carried that listener's vocabulary alone.
    let reads = tally.reads.lock().unwrap();
    assert!(reads.len() >= 2);
    for read in reads.iter() {
        let i = who.iter().position(|&w| Some(name(&f, w)) == read.listener).expect("the read names one of the two");
        let expected = if without_bread == Some(i) { without.len() } else { all.len() };
        assert_eq!(read.knows, expected, "listener {i}: the view holds that listener's vocabulary");
    }
    assert!(reads.iter().any(|r| r.listener == Some(name(&f, first))), "the first listener was read for");
    got
}

/// Taking one word from one listener changes what that listener understands and nobody else's reading, and the order
/// the two are spoken to in changes nothing.
#[test]
fn one_listeners_missing_word_changes_only_their_own_reading_in_either_order() {
    let base = two_listeners(None, [0, 1]);
    assert_ne!(base[1].0, Act::Clarify, "with every word the second listener answers the question");
    assert_ne!(base[0].0, Act::Clarify, "with every word the first listener answers the question");
    for limited in [0usize, 1] {
        let other = 1 - limited;
        let forward = two_listeners(Some(limited), [0, 1]);
        assert_eq!(forward[limited].0, Act::Clarify, "listener {limited} lacks the word and asks what was meant");
        assert_eq!(forward[other], base[other], "listener {other} reads as it did");
        assert_eq!(two_listeners(Some(limited), [1, 0]), forward, "the order of the lines changes no reading");
    }
    assert_eq!(two_listeners(None, [1, 0]), base);
}

/// A reply the adapter could not word whole (a role lost, or nothing at all) is not what is said: the text comes from
/// the plan, and a quote that was never spoken is never marked delivered.
mod wording_fails {
    use super::*;

    const LOST: &str = "WORDING-WITH-A-ROLE-LOST";

    /// An adapter that words with a role lost, or not at all, and counts how often it was asked.
    #[derive(Clone)]
    struct Failing {
        lossy: bool,
        asked: Arc<Count>,
    }

    impl LanguagePort for Failing {
        fn read(&self, _: &str, _: &Context) -> Readings {
            Readings::default()
        }

        fn word(&self, _: &Message, _: &Context, _: Manner) -> Option<Wording> {
            self.asked.set(self.asked.get() + 1);
            self.lossy.then(|| Wording { text: LOST.into(), lost: vec![Role::Theme] })
        }
    }

    fn quote_plan() -> SpeechPlan {
        lingua::say::Say::new(Act::Assert, Concept::Cost).thing(lingua::say::Np::It(Concept::Bread, 7)).coins(2).plan()
    }

    fn realised(adapter: &Failing, plan: &SpeechPlan, words: Option<(&str, bool)>) -> wordings::Wording {
        let meaning = crate::test_tongue::tongue().said(plan).0;
        let part = wordings::Part {
            id: 0, plan, words, can_quote: true,
            native: Some((&meaning, lingua::voice::WHOLE)), link: Link::First,
        };
        let cx = LanguageContext::everything();
        let tongue = crate::test_tongue::over(adapter.clone());
        wordings::realise([part], &*tongue, &*tongue, &cx, Variation::default(), (PersonId(1), PersonId(2)), None)
    }

    #[test]
    fn a_lossy_or_missing_wording_is_not_spoken_and_the_plan_words_the_quote() {
        let plan = quote_plan();
        let expected = quote_of(&plan, PersonId(1), PersonId(2)).expect("the plan quotes a price");
        let said = tongue().realize_varied(&plan, &LanguageContext::everything(), Variation::default());
        assert!(said.lost.is_empty() && !said.text.trim().is_empty(), "the plan can be worded whole: {}", said.text);
        for lossy in [true, false] {
            let adapter = Failing { lossy, asked: Arc::new(Count::default()) };
            let reply = realised(&adapter, &plan, None);
            assert!(adapter.asked.get() >= 1, "lossy {lossy}: the adapter was asked first");
            assert!(!reply.text.contains(LOST), "lossy {lossy}: a wording with a role lost is never spoken: {}", reply.text);
            assert_eq!(reply.text, said.text, "lossy {lossy}: what is spoken is what the plan says");
            let [part] = reply.parts.as_slice() else { panic!("lossy {lossy}: one part") };
            assert!(part.complete);
            assert_eq!(part.price, Some(expected), "lossy {lossy}: the quote was said, so it stands");
        }
    }

    #[test]
    fn a_blank_wording_delivers_no_quote() {
        let plan = quote_plan();
        let adapter = Failing { lossy: false, asked: Arc::new(Count::default()) };
        for words in [(" ", true), ("", true), ("\t", false)] {
            let reply = realised(&adapter, &plan, Some(words));
            assert!(reply.text.is_empty(), "{words:?}: nothing was spoken");
            assert!(reply.parts.is_empty(), "{words:?}: no part is delivered, so no price with it");
        }
    }

    #[test]
    fn words_given_whole_by_the_producer_open_no_quote_and_a_part_not_whole_opens_none_either() {
        let plan = quote_plan();
        let adapter = Failing { lossy: false, asked: Arc::new(Count::default()) };
        for words in [("It costs 2 coins.", true), ("Two coins.", false)] {
            let reply = realised(&adapter, &plan, Some(words));
            let [part] = reply.parts.as_slice() else { panic!("{words:?}: one part") };
            assert_eq!(part.price, None, "{words:?}: given words never open a quote of their own");
            assert_eq!(part.complete, words.1);
        }
    }
}
