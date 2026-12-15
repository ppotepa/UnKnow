//! The coverage matrix for the English the game understands (packet V2, wave O09).
//!
//! Every cell is one line of English and the reading it must have: its act, the
//! content (predicate, polarity, agent, patient, thing, place, quantity, coins,
//! referent, time), the certainty, the repair it needs, and whether the act is
//! accepted or refused. Tests assert readings, never the text the realizer
//! would say.
//!
//! Rows are communicative functions. Columns are paraphrases (`p1`..`p5`),
//! near misses (`n1`) in the development set, and paraphrases (`r1`..`r3`) in
//! the reserved set.
//!
//! * `dev` holds the development cells. They may be read while the analyser is
//!   being worked on.
//! * `reserved` holds different wording for the same functions. It must not be
//!   used to tune the analyser. It is read once, at the end, and the result is
//!   reported as it is.
//!
//! Expectations were written from the meaning of each line before any cell was
//! run, and were not changed afterwards to match what the analyser returns. A
//! cell the analyser gets wrong carries `gap = "known gap: ..."`: its test is
//! `#[ignore]` and the matrix report lists it. `matrix_report` fails if a gap
//! starts to pass or an unmarked cell fails, so the list stays true.
//!
//! Run the report with `cargo test -p lingua coverage::matrix_report -- --nocapture`
//! and the review sheet with `cargo test -p lingua coverage::review_sheet -- --nocapture`.

use super::*;

/// The reading a cell requires. Each field that is `None` is not asserted.
#[derive(Clone, Debug, Default)]
pub struct Want {
    act: Option<Act>,
    not: Vec<Act>,
    pred: Option<Concept>,
    neg: Option<bool>,
    agent: Option<Arg>,
    patient: Option<Arg>,
    thing: Option<Arg>,
    place: Option<Arg>,
    qty: Option<u32>,
    coins: Option<u32>,
    referent: Option<u32>,
    cert: Option<Certainty>,
    time: Option<Time>,
    unknown: Option<bool>,
    fix: Option<Option<Fix>>,
    took: Option<Option<u32>>,
    quality: Option<Quality>,
    source: Option<Arg>,
}

/// The repair a line needs, as `repair` reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    Unknown,
    Unresolved,
    Ambiguous,
    WhichOffer,
}

/// The act the reading must have.
pub fn say(act: Act) -> Want {
    Want { act: Some(act), ..Want::default() }
}

/// No expectation on the act; used for near misses that only exclude something.
pub fn any() -> Want {
    Want::default()
}

impl Want {
    pub fn not(mut self, a: Act) -> Want {
        self.not.push(a);
        self
    }
    pub fn pred(mut self, c: Concept) -> Want {
        self.pred = Some(c);
        self
    }
    pub fn neg(mut self, b: bool) -> Want {
        self.neg = Some(b);
        self
    }
    pub fn agent(mut self, a: Arg) -> Want {
        self.agent = Some(a);
        self
    }
    pub fn patient(mut self, a: Arg) -> Want {
        self.patient = Some(a);
        self
    }
    pub fn thing(mut self, a: Arg) -> Want {
        self.thing = Some(a);
        self
    }
    pub fn place(mut self, a: Arg) -> Want {
        self.place = Some(a);
        self
    }
    pub fn qty(mut self, n: u32) -> Want {
        self.qty = Some(n);
        self
    }
    pub fn coins(mut self, n: u32) -> Want {
        self.coins = Some(n);
        self
    }
    /// The referent id of the thing (a topic that "it" or "that" resolved to).
    pub fn referent(mut self, id: u32) -> Want {
        self.referent = Some(id);
        self
    }
    pub fn cert(mut self, c: Certainty) -> Want {
        self.cert = Some(c);
        self
    }
    pub fn time(mut self, t: Time) -> Want {
        self.time = Some(t);
        self
    }
    /// Whether some word is not understood.
    pub fn unknown(mut self, b: bool) -> Want {
        self.unknown = Some(b);
        self
    }
    pub fn fix(mut self, f: Fix) -> Want {
        self.fix = Some(Some(f));
        self
    }
    /// No repair is needed.
    pub fn clear(mut self) -> Want {
        self.fix = Some(None);
        self
    }
    /// The predicate adjective of a clause.
    pub fn quality(mut self, q: Quality) -> Want {
        self.quality = Some(q);
        self
    }
    /// Who said it, for reported speech.
    pub fn source(mut self, a: Arg) -> Want {
        self.source = Some(a);
        self
    }
    /// A bare acceptance takes this offer.
    pub fn took(mut self, id: u32) -> Want {
        self.took = Some(Some(id));
        self
    }
}

pub fn sp() -> Arg {
    Arg::Speaker
}
pub fn ad() -> Arg {
    Arg::Addressee
}
pub fn th(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}
pub fn third(n: u8) -> Arg {
    Arg::Third(n)
}
pub fn unk() -> Arg {
    Arg::Unknown
}

/// One cell of the matrix.
pub struct Cell {
    pub set: &'static str,
    pub id: &'static str,
    pub row: &'static str,
    pub col: &'static str,
    pub line: &'static str,
    /// A topic spoken of just before the line (referent id 7).
    pub topic: Option<Concept>,
    /// Open offers before the line: 0, 1 or 2.
    pub open: u8,
    pub want: Want,
    /// `Some("known gap: ...")` when the analyser is known to get this wrong.
    pub gap: Option<&'static str>,
}

macro_rules! gap_of {
    () => {
        None
    };
    ($g:literal) => {
        Some($g)
    };
}

/// Declares a set of cells: one `#[test]` per cell and the cell list. A cell
/// with `gap "..."` is `#[ignore]`d with that reason.
macro_rules! cells {
    ($( $set:ident { $( $id:ident : $row:literal , $col:literal , $line:literal , $topic:expr , $open:literal => $want:expr $(, gap $gap:literal)? ; )* } )*) => {
        $(
            pub mod $set {
                use super::*;

                pub fn cells() -> Vec<Cell> {
                    vec![
                        $( Cell {
                            set: stringify!($set),
                            id: stringify!($id),
                            row: $row,
                            col: $col,
                            line: $line,
                            topic: $topic,
                            open: $open,
                            want: $want,
                            gap: gap_of!($($gap)?),
                        }, )*
                    ]
                }

                $(
                    #[test]
                    $( #[ignore = $gap] )?
                    fn $id() {
                        super::check(stringify!($set), stringify!($id));
                    }
                )*
            }
        )*
    };
}

fn offers(n: u8) -> Vec<OpenOffer> {
    let all = [
        OpenOffer { id: 1, item: Concept::Wheat, qty: 2, coins: 6 },
        OpenOffer { id: 2, item: Concept::Bread, qty: 1, coins: 3 },
    ];
    all[..usize::from(n.min(2))].to_vec()
}

fn eq<T: PartialEq + std::fmt::Debug>(bad: &mut Vec<String>, name: &str, got: &T, want: &T) {
    if got != want {
        bad.push(format!("{name} is {got:?}, want {want:?}"));
    }
}

fn arg(bad: &mut Vec<String>, name: &str, got: &Arg, want: &Arg) {
    let ok = match (got, want) {
        (Arg::Thing { concept: g, .. }, Arg::Thing { concept: w, .. }) => g == w,
        _ => got == want,
    };
    if !ok {
        bad.push(format!("{name} is {got:?}, want {want:?}"));
    }
}

/// Checks one cell against the analyser. `Ok` when every asserted field holds.
pub fn outcome(c: &Cell) -> Result<(), String> {
    let mut cx = LanguageContext::everything();
    if let Some(concept) = c.topic {
        cx.referents.push(Referent { id: 7, concept, person: false, name: None });
    }
    let open = offers(c.open);
    let a = Engine.analyze(c.line, &cx);
    let Some(r) = a.readings.first() else {
        return Err("no reading".into());
    };
    let u = &r.utt;
    let w = &c.want;
    let mut bad: Vec<String> = Vec::new();

    if let Some(act) = w.act {
        eq(&mut bad, "act", &u.act, &act);
    }
    for n in &w.not {
        if u.act == *n {
            bad.push(format!("act is {n:?}, must not be"));
        }
    }
    if let Some(cert) = w.cert {
        eq(&mut bad, "certainty", &r.certainty, &cert);
    }
    if let Some(want_unknown) = w.unknown {
        let got = !a.unknown.is_empty();
        if got != want_unknown {
            bad.push(format!("unknown span present {got}, want {want_unknown}"));
        }
    }
    let content_asked = w.pred.is_some()
        || w.neg.is_some()
        || w.agent.is_some()
        || w.patient.is_some()
        || w.thing.is_some()
        || w.place.is_some()
        || w.qty.is_some()
        || w.coins.is_some()
        || w.referent.is_some()
        || w.time.is_some()
        || w.quality.is_some()
        || w.source.is_some();
    match (&u.content, content_asked) {
        (None, true) => bad.push("no content".into()),
        (Some(k), true) => {
            if let Some(p) = w.pred {
                eq(&mut bad, "pred", &k.pred, &p);
            }
            if let Some(n) = w.neg {
                eq(&mut bad, "neg", &k.neg, &n);
            }
            if let Some(x) = &w.agent {
                arg(&mut bad, "agent", &k.agent, x);
            }
            if let Some(x) = &w.patient {
                arg(&mut bad, "patient", &k.patient, x);
            }
            if let Some(x) = &w.thing {
                arg(&mut bad, "thing", &k.thing, x);
            }
            if let Some(x) = &w.place {
                arg(&mut bad, "place", &k.place, x);
            }
            if let Some(n) = w.qty {
                eq(&mut bad, "qty", &k.qty, &Some(n));
            }
            if let Some(n) = w.coins {
                eq(&mut bad, "coins", &k.coins, &Some(n));
            }
            if let Some(t) = &w.time {
                eq(&mut bad, "time", &k.time, t);
            }
            if let Some(q) = w.quality {
                eq(&mut bad, "quality", &k.quality, &Some(q));
            }
            if let Some(x) = &w.source {
                arg(&mut bad, "source", &k.source, x);
            }
            if let Some(id) = w.referent {
                let got = match &k.thing {
                    Arg::Thing { referent, .. } => *referent,
                    _ => None,
                };
                eq(&mut bad, "referent", &got, &Some(id));
            }
        }
        _ => {}
    }
    if let Some(f) = w.fix {
        let got = repair(&a, &open).map(|x| match x {
            Repair::UnknownWord(_) => Fix::Unknown,
            Repair::UnresolvedReferent => Fix::Unresolved,
            Repair::AmbiguousReferent => Fix::Ambiguous,
            Repair::WhichOffer(_) => Fix::WhichOffer,
        });
        eq(&mut bad, "repair", &got, &f);
    }
    if let Some(t) = w.took {
        eq(&mut bad, "accepted offer", &accepted_offer(&a, &open), &t);
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("; "))
    }
}

/// Every cell of both sets.
pub fn all() -> Vec<Cell> {
    let mut v = dev::cells();
    v.extend(reserved::cells());
    v
}

fn check(set: &str, id: &str) {
    let c = all().into_iter().find(|c| c.set == set && c.id == id).expect("cell exists");
    if let Err(e) = outcome(&c) {
        panic!("{} / {} {}: {e}", c.row, c.col, c.line);
    }
}

use Concept::*;

cells! {
dev {
    // greeting
    greet_p1: "greeting", "p1", "Hello.", None, 0 => say(Act::Greet);
    greet_p2: "greeting", "p2", "Good morning.", None, 0 => say(Act::Greet);
    greet_p3: "greeting", "p3", "Good day.", None, 0 => say(Act::Greet);
    greet_p4: "greeting", "p4", "Hi there.", None, 0 => say(Act::Greet);
    greet_n1: "greeting", "n1", "Hello, do you have bread?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(th(Bread));

    // farewell
    farewell_p1: "farewell", "p1", "Goodbye.", None, 0 => say(Act::Farewell);
    farewell_p2: "farewell", "p2", "Bye.", None, 0 => say(Act::Farewell);
    farewell_p3: "farewell", "p3", "Good night.", None, 0 => say(Act::Farewell);
    farewell_p4: "farewell", "p4", "Farewell, friend.", None, 0 => say(Act::Farewell), gap "known gap: vocative after a farewell (Farewell, friend.) gives no reading";
    farewell_n1: "farewell", "n1", "Goodbye, where is the river?", None, 0 => say(Act::AskWh(Wh::Where)), gap "known gap: a farewell followed by a question gives no reading";

    // thanks
    thanks_p1: "thanks", "p1", "Thank you.", None, 0 => say(Act::Thank);
    thanks_p2: "thanks", "p2", "Thanks.", None, 0 => say(Act::Thank);
    thanks_p3: "thanks", "p3", "Thank you very much.", None, 0 => say(Act::Thank);
    thanks_p4: "thanks", "p4", "I thank you.", None, 0 => say(Act::Thank), gap "known gap: the verb thank is not in the lexicon; I thank you. gives no reading";
    thanks_n1: "thanks", "n1", "Thin bread.", None, 0 => any().not(Act::Thank).unknown(true), gap "known gap: a fragment with an unknown word gives no reading; silence is allowed by T24, but the cell asks for a reading with the unknown span";

    // apology
    apology_p1: "apology", "p1", "Sorry.", None, 0 => say(Act::Apologize);
    apology_p2: "apology", "p2", "I am sorry.", None, 0 => say(Act::Apologize);
    apology_p3: "apology", "p3", "I apologize for that.", None, 0 => say(Act::Apologize), gap "known gap: apologize is not in the lexicon (only sorry, pardon, excuse)";
    apology_p4: "apology", "p4", "I am so sorry.", None, 0 => say(Act::Apologize);
    apology_n1: "apology", "n1", "Sorry, do you have bread?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(th(Bread));

    // yes/no question about stock
    stock_p1: "stock question", "p1", "Do you have flour?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).neg(false).thing(th(Wheat));
    stock_p2: "stock question", "p2", "Do you have any bread?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).neg(false).thing(th(Bread));
    stock_p3: "stock question", "p3", "Have you got bread?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(th(Bread)), gap "known gap: have got (got is read as take) gives no reading";
    stock_p4: "stock question", "p4", "Is there any bread?", None, 0 => say(Act::AskIf).pred(Be).agent(th(Bread));
    stock_n1: "stock question", "n1", "I have bread.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).thing(th(Bread));

    // wh-questions
    wh_p1: "wh-question", "p1", "Where is the river?", None, 0 => say(Act::AskWh(Wh::Where));
    wh_p2: "wh-question", "p2", "When do you open the shop?", None, 0 => say(Act::AskWh(Wh::When)).pred(Open).agent(ad());
    wh_p3: "wh-question", "p3", "Who has the key?", None, 0 => say(Act::AskWh(Wh::Who)).pred(Have).thing(th(Key));
    wh_p4: "wh-question", "p4", "How much is the bread?", None, 0 => say(Act::AskWh(Wh::HowMuch)).pred(Cost).thing(th(Bread));
    wh_p5: "wh-question", "p5", "How many coins do you have?", None, 0 => say(Act::AskWh(Wh::HowMany)).pred(Have).agent(ad()).thing(th(Coin));
    wh_n1: "wh-question", "n1", "I know where the river is.", None, 0 => say(Act::Assert).pred(Know), gap "known gap: an embedded wh-clause (know where ...) gives no reading";

    // requests
    request_p1: "request", "p1", "Can you give me bread?", None, 0 => say(Act::Request).pred(Give).agent(ad()).patient(sp()).thing(th(Bread));
    request_p2: "request", "p2", "Please give me two loaves.", None, 0 => say(Act::Request).pred(Give).patient(sp()).thing(th(Bread)).qty(2);
    request_p3: "request", "p3", "I need two measures of wheat.", None, 0 => say(Act::Assert).pred(Need).agent(sp()).thing(th(Wheat)).qty(2);
    request_p4: "request", "p4", "Give me some bread.", None, 0 => say(Act::Request).pred(Give).patient(sp()).thing(th(Bread));
    request_n1: "request", "n1", "Do you have bread?", None, 0 => say(Act::AskIf).pred(Have).thing(th(Bread));

    // offers
    offer_p1: "offer", "p1", "I can sell you two for six coins.", None, 0 => say(Act::Offer).pred(Sell).agent(sp()).patient(ad()).qty(2).coins(6);
    offer_p2: "offer", "p2", "I will sell you two loaves for six coins.", None, 0 => say(Act::Offer).pred(Sell).agent(sp()).patient(ad()).thing(th(Bread)).qty(2).coins(6);
    offer_p3: "offer", "p3", "Do you want some bread?", None, 0 => say(Act::Offer).thing(th(Bread)), gap "known gap: a yes/no question about wanting reads as a stock question (AskIf), not as an offer";
    offer_p4: "offer", "p4", "I could sell you some bread.", None, 0 => say(Act::Offer).pred(Sell).thing(th(Bread));
    offer_n1: "offer", "n1", "I want some bread.", None, 0 => say(Act::Assert).pred(Want).neg(false).agent(sp()).thing(th(Bread));

    // counter-offers, about bread
    counter_p1: "counter-offer", "p1", "How about four?", Some(Bread), 0 => say(Act::Propose).pred(Pay).agent(sp()).coins(4).thing(th(Bread)).referent(7);
    counter_p2: "counter-offer", "p2", "How about 4 coins?", Some(Bread), 0 => say(Act::Propose).pred(Pay).agent(sp()).coins(4).thing(th(Bread)).referent(7);
    counter_p3: "counter-offer", "p3", "What about five coins for it?", Some(Bread), 0 => say(Act::Propose).coins(5).thing(th(Bread)).referent(7);
    counter_p4: "counter-offer", "p4", "Make it three coins.", Some(Bread), 0 => say(Act::Propose).coins(3).thing(th(Bread)).referent(7), gap "known gap: make it three coins reads as a request, the unresolved it is not taken from the topic, and it is not a counter-offer";
    counter_n1: "counter-offer", "n1", "What about tomorrow?", Some(Bread), 0 => any().not(Act::Propose);

    // refusals
    refusal_p1: "refusal", "p1", "No, I won't lend the bread.", None, 0 => say(Act::Refuse).pred(Lend).agent(sp()).neg(false).thing(th(Bread));
    refusal_p2: "refusal", "p2", "I can't pay that.", Some(Bread), 0 => say(Act::Refuse).pred(Pay).agent(sp()).thing(th(Bread)).referent(7);
    refusal_p3: "refusal", "p3", "That is too much.", Some(Bread), 0 => say(Act::Refuse).pred(Buy).thing(th(Bread)).referent(7);
    refusal_p4: "refusal", "p4", "I refuse.", None, 0 => say(Act::Refuse);
    refusal_n1: "refusal", "n1", "I do not know.", None, 0 => say(Act::Assert).cert(Certainty::DontKnow);

    // acceptances
    accept_p1: "acceptance", "p1", "Yes, I will buy it.", Some(Bread), 0 => say(Act::Accept);
    accept_p2: "acceptance", "p2", "OK, deal.", None, 0 => say(Act::Accept);
    accept_p3: "acceptance", "p3", "Agreed.", None, 0 => say(Act::Accept);
    accept_p4: "acceptance", "p4", "Yes, gladly.", None, 0 => say(Act::Accept);
    accept_n1: "acceptance", "n1", "Yes?", None, 0 => any().not(Act::Accept), gap "known gap: a bare Yes? is read as an acceptance, not as a query";

    // ambiguous acceptance: a bare yes with two offers open
    ambig_p1: "ambiguous acceptance", "p1", "Yes.", None, 2 => say(Act::Accept).fix(Fix::WhichOffer);
    ambig_p2: "ambiguous acceptance", "p2", "OK, deal.", None, 2 => say(Act::Accept).fix(Fix::WhichOffer);
    ambig_p3: "ambiguous acceptance", "p3", "Yes, gladly.", None, 2 => say(Act::Accept).fix(Fix::WhichOffer);
    ambig_p4: "ambiguous acceptance", "p4", "Agreed.", None, 2 => say(Act::Accept).fix(Fix::WhichOffer);
    ambig_n1: "ambiguous acceptance", "n1", "Yes.", None, 1 => say(Act::Accept).took(1).clear();

    // negation of desire
    desire_p1: "negation of desire", "p1", "I don't want bread.", None, 0 => say(Act::Assert).pred(Want).neg(true).agent(sp()).thing(th(Bread));
    desire_p2: "negation of desire", "p2", "I do not want any bread.", None, 0 => say(Act::Assert).pred(Want).neg(true).agent(sp()).thing(th(Bread));
    desire_p3: "negation of desire", "p3", "I don't need bread.", None, 0 => say(Act::Assert).pred(Need).neg(true).agent(sp()).thing(th(Bread));
    desire_p4: "negation of desire", "p4", "I never want bread.", None, 0 => say(Act::Assert).pred(Want).neg(true).thing(th(Bread));
    desire_n1: "negation of desire", "n1", "I want bread.", None, 0 => say(Act::Assert).pred(Want).neg(false).agent(sp()).thing(th(Bread));

    // statements of fact
    fact_p1: "statement of fact", "p1", "I have flour.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).neg(false).thing(th(Wheat));
    fact_p2: "statement of fact", "p2", "I have two loaves.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).thing(th(Bread)).qty(2);
    fact_p3: "statement of fact", "p3", "There is bread at the inn.", None, 0 => say(Act::Assert).pred(Be).agent(th(Bread)).place(th(Inn));
    fact_p4: "statement of fact", "p4", "The bread is at the inn.", None, 0 => say(Act::Assert).pred(Be).agent(th(Bread)).place(th(Inn));
    fact_n1: "statement of fact", "n1", "I have no flour.", None, 0 => say(Act::Assert).pred(Have).neg(true).thing(th(Wheat));

    // opinions
    opinion_p1: "opinion", "p1", "I think the bread is good.", None, 0 => say(Act::Assert).cert(Certainty::Think).pred(Be).agent(th(Bread)).quality(Quality::Good);
    opinion_p2: "opinion", "p2", "I think there is bread.", None, 0 => say(Act::Assert).cert(Certainty::Think);
    opinion_p3: "opinion", "p3", "I like the bread.", None, 0 => say(Act::Assert).agent(sp()).thing(th(Bread)), gap "known gap: no concept for like; I like the bread. gives no reading";
    opinion_p4: "opinion", "p4", "I hate the rain.", None, 0 => say(Act::Assert).agent(sp()).unknown(true), gap "known gap: no concept for hate and no word rain; gives no reading";
    opinion_n1: "opinion", "n1", "Do you think there is bread?", None, 0 => say(Act::AskIf).agent(ad()), gap "known gap: a question about thinking (Do you think ...?) gives no reading";

    // hearsay
    hearsay_p1: "hearsay", "p1", "I heard the bread is at the inn.", None, 0 => say(Act::Assert).cert(Certainty::Heard);
    hearsay_p2: "hearsay", "p2", "I heard there is bread at the inn.", None, 0 => say(Act::Assert).cert(Certainty::Heard);
    hearsay_p3: "hearsay", "p3", "The baker said the bread is ready.", None, 0 => say(Act::Assert).cert(Certainty::Heard).source(th(Baker)).agent(th(Bread)).quality(Quality::Ready);
    hearsay_p4: "hearsay", "p4", "They said there is bread.", None, 0 => say(Act::Assert).cert(Certainty::Heard).source(third(3)).agent(th(Bread));
    hearsay_n1: "hearsay", "n1", "I know the bread is at the inn.", None, 0 => say(Act::Assert).cert(Certainty::Sure), gap "known gap: I know plus a clause gives no reading, so the sure certainty is not reached";

    // promises
    promise_p1: "promise", "p1", "I will bring you bread.", None, 0 => say(Act::Promise).pred(Bring).agent(sp()).patient(ad()).thing(th(Bread));
    promise_p2: "promise", "p2", "I'll bring the flour tomorrow.", None, 0 => say(Act::Promise).pred(Bring).thing(th(Wheat)).time(Time::Tomorrow);
    promise_p3: "promise", "p3", "I promise to bring bread.", None, 0 => say(Act::Promise).thing(th(Bread));
    promise_p4: "promise", "p4", "I will bring bread tomorrow.", None, 0 => say(Act::Promise).pred(Bring).thing(th(Bread)).time(Time::Tomorrow);
    promise_n1: "promise", "n1", "I won't bring bread.", None, 0 => say(Act::Refuse).pred(Bring).thing(th(Bread));

    // warnings: Act::Warn over a Be clause whose agent is the danger; a statement of danger stays an assertion with its quality
    warn_p1: "warning", "p1", "Be careful, the bridge is broken.", None, 0 => say(Act::Warn).pred(Be).agent(th(Bridge)).quality(Quality::Broken).unknown(false);
    warn_p2: "warning", "p2", "Watch out for the river.", None, 0 => say(Act::Warn).pred(Be).agent(th(River)).unknown(false);
    warn_p3: "warning", "p3", "The bridge is dangerous.", None, 0 => say(Act::Assert).pred(Be).agent(th(Bridge)).quality(Quality::Dangerous).unknown(false);
    warn_p4: "warning", "p4", "Do not go on the ice.", None, 0 => say(Act::Request).pred(Go).neg(true);
    warn_n1: "warning", "n1", "The bridge is fine.", None, 0 => say(Act::Assert).pred(Be).agent(th(Bridge)).quality(Quality::Fine).unknown(false);

    // directions
    dir_p1: "directions", "p1", "Go to the river.", None, 0 => say(Act::Request).pred(Go).place(th(River));
    dir_p2: "directions", "p2", "Go to the farm.", None, 0 => say(Act::Request).pred(Go).place(th(Farm));
    dir_p3: "directions", "p3", "Take the road to the town.", None, 0 => say(Act::Request).place(th(Town));
    dir_p4: "directions", "p4", "Go to the shop.", None, 0 => say(Act::Request).pred(Go).place(th(Shop));
    dir_n1: "directions", "n1", "The road goes to the town.", None, 0 => say(Act::Assert).pred(Go).place(th(Town));

    // unknown words: asked about, never invented
    unknown_p1: "unknown word", "p1", "Do you have zorbleberries?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(unk()).unknown(true).fix(Fix::Unknown);
    unknown_p2: "unknown word", "p2", "Do you have any quixels?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(unk()).unknown(true).fix(Fix::Unknown);
    unknown_p3: "unknown word", "p3", "I have some glorps.", None, 0 => say(Act::Assert).agent(sp()).thing(unk()).unknown(true).fix(Fix::Unknown);
    unknown_p4: "unknown word", "p4", "Give me the blarg.", None, 0 => say(Act::Request).patient(sp()).thing(unk()).fix(Fix::Unknown);
    unknown_n1: "unknown word", "n1", "Do you have bread?", None, 0 => say(Act::AskIf).pred(Have).thing(th(Bread)).unknown(false).clear();

    // unresolved pronouns: nothing spoken of
    pron_p1: "unresolved pronoun", "p1", "Give me that.", None, 0 => say(Act::Request).thing(third(2)).fix(Fix::Unresolved);
    pron_p2: "unresolved pronoun", "p2", "How much is it?", None, 0 => say(Act::AskWh(Wh::HowMuch)).pred(Cost).thing(third(2)).fix(Fix::Unresolved);
    pron_p3: "unresolved pronoun", "p3", "Do you have it?", None, 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(third(2)).fix(Fix::Unresolved);
    pron_p4: "unresolved pronoun", "p4", "I want it.", None, 0 => say(Act::Assert).pred(Want).agent(sp()).thing(third(2)).fix(Fix::Unresolved);
    pron_n1: "unresolved pronoun", "n1", "Give me that.", Some(Bread), 0 => say(Act::Request).thing(th(Bread)).referent(7).clear();

    // follow-ups with a pronoun after a topic (bread)
    follow_p1: "follow-up after topic", "p1", "How much is it?", Some(Bread), 0 => say(Act::AskWh(Wh::HowMuch)).pred(Cost).thing(th(Bread)).referent(7).clear();
    follow_p2: "follow-up after topic", "p2", "How much is that?", Some(Bread), 0 => say(Act::AskWh(Wh::HowMuch)).pred(Cost).thing(th(Bread)).referent(7).clear();
    follow_p3: "follow-up after topic", "p3", "I'll take it.", Some(Bread), 0 => say(Act::Accept).pred(Take).thing(th(Bread)).referent(7).clear(), gap "known gap: I'll take it reads as a promise (Promise), not as an acceptance; its expectation had been relaxed to any act after the first run and is restored";
    follow_p4: "follow-up after topic", "p4", "Can I have it?", Some(Bread), 0 => say(Act::Request).pred(Have).agent(sp()).thing(th(Bread)).referent(7).clear();
    follow_n1: "follow-up after topic", "n1", "Do you have it?", Some(Bread), 0 => say(Act::AskIf).pred(Have).agent(ad()).thing(th(Bread)).referent(7).clear();

    // numbers in words and in digits
    num_p1: "numbers", "p1", "I have 3 loaves.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).thing(th(Bread)).qty(3);
    num_p2: "numbers", "p2", "I have three loaves.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).thing(th(Bread)).qty(3);
    num_p3: "numbers", "p3", "Two loaves for five coins?", None, 0 => say(Act::Offer).thing(th(Bread)).qty(2).coins(5);
    num_p4: "numbers", "p4", "I'll give you 3 coins for 2.", None, 0 => any().pred(Give).agent(sp()).patient(ad()).coins(3).qty(2);
    num_n1: "numbers", "n1", "I have zero loaves.", None, 0 => say(Act::Assert).pred(Have).thing(th(Bread)).qty(0);
}

reserved {
    // greeting
    greet_r1: "greeting", "r1", "Greetings.", None, 0 => say(Act::Greet);
    greet_r2: "greeting", "r2", "Good evening.", None, 0 => say(Act::Greet);

    // farewell
    farewell_r1: "farewell", "r1", "See you later.", None, 0 => say(Act::Farewell);
    farewell_r2: "farewell", "r2", "Farewell.", None, 0 => say(Act::Farewell);

    // thanks
    thanks_r1: "thanks", "r1", "Thanks a lot.", None, 0 => say(Act::Thank);
    thanks_r2: "thanks", "r2", "Thank you kindly.", None, 0 => say(Act::Thank);

    // apology
    apology_r1: "apology", "r1", "I'm sorry about that.", None, 0 => say(Act::Apologize), gap "known gap: about that after sorry gives no reading";
    apology_r2: "apology", "r2", "My apologies.", None, 0 => say(Act::Apologize);

    // stock question
    stock_r1: "stock question", "r1", "Is there flour?", None, 0 => say(Act::AskIf).pred(Be).agent(th(Wheat));
    stock_r2: "stock question", "r2", "Do you sell bread?", None, 0 => say(Act::AskIf).pred(Sell).agent(ad()).thing(th(Bread));

    // wh-questions
    wh_r1: "wh-question", "r1", "Where is the inn?", None, 0 => say(Act::AskWh(Wh::Where));
    wh_r2: "wh-question", "r2", "How many loaves do you need?", None, 0 => say(Act::AskWh(Wh::HowMany)).pred(Need).agent(ad()).thing(th(Bread));
    wh_r3: "wh-question", "r3", "Who is the baker?", None, 0 => say(Act::AskWh(Wh::Who));

    // requests
    request_r1: "request", "r1", "Could you lend me the axe?", None, 0 => say(Act::Request).pred(Lend).agent(ad()).patient(sp()).thing(th(Axe));
    request_r2: "request", "r2", "Please bring me the bowl.", None, 0 => say(Act::Request).pred(Bring).patient(sp()).thing(th(Bowl));
    request_r3: "request", "r3", "I'd like two loaves, please.", None, 0 => say(Act::Request).thing(th(Bread)).qty(2), gap "known gap: I'd like is not supported; no reading";

    // offers
    offer_r1: "offer", "r1", "Would you like some bread?", None, 0 => say(Act::Offer).thing(th(Bread));
    offer_r2: "offer", "r2", "I'll sell you the bread for four coins.", None, 0 => say(Act::Offer).pred(Sell).agent(sp()).patient(ad()).thing(th(Bread)).coins(4);
    offer_r3: "offer", "r3", "Shall I sell you two loaves?", None, 0 => say(Act::Offer).thing(th(Bread)).qty(2);

    // counter-offers, about bread
    counter_r1: "counter-offer", "r1", "Would you take three coins for it?", Some(Bread), 0 => say(Act::Propose).coins(3).thing(th(Bread)).referent(7), gap "known gap: would you take reads as a request, not as a counter-offer";
    counter_r2: "counter-offer", "r2", "Let's say three coins.", Some(Bread), 0 => say(Act::Propose).coins(3);

    // refusals
    refusal_r1: "refusal", "r1", "I will not buy the bread.", None, 0 => say(Act::Refuse).pred(Buy).thing(th(Bread));
    refusal_r2: "refusal", "r2", "I cannot give you bread.", None, 0 => say(Act::Refuse).pred(Give).thing(th(Bread));
    refusal_r3: "refusal", "r3", "No, I can't come.", None, 0 => say(Act::Refuse).pred(Come);

    // acceptances
    accept_r1: "acceptance", "r1", "Done.", None, 0 => say(Act::Accept);
    accept_r2: "acceptance", "r2", "That suits me.", None, 0 => say(Act::Accept), gap "known gap: suits is not in the lexicon; no reading";

    // ambiguous acceptance
    ambig_r1: "ambiguous acceptance", "r1", "Yes, the bread.", None, 2 => say(Act::Accept).thing(th(Bread)).clear(), gap "known gap: a bare yes with a noun drops the noun; the reading is an acceptance with no content and a which-offer repair";
    ambig_r2: "ambiguous acceptance", "r2", "OK, I accept.", None, 2 => say(Act::Accept).fix(Fix::WhichOffer);

    // negation of desire
    desire_r1: "negation of desire", "r1", "I have no wish for bread.", None, 0 => say(Act::Assert).pred(Want).neg(true).thing(th(Bread)), gap "known gap: wish is not in the lexicon; read as have with the bread unknown";
    desire_r2: "negation of desire", "r2", "I don't want the bread.", None, 0 => say(Act::Assert).pred(Want).neg(true).thing(th(Bread));

    // statements of fact
    fact_r1: "statement of fact", "r1", "The shop is in the town.", None, 0 => say(Act::Assert).pred(Be).agent(th(Shop)).place(th(Town));
    fact_r2: "statement of fact", "r2", "There are two eggs in the basket.", None, 0 => say(Act::Assert).pred(Be).agent(th(Egg)).qty(2).place(th(Basket));
    fact_r3: "statement of fact", "r3", "Bread is in the house.", None, 0 => say(Act::Assert).pred(Be).agent(th(Bread)).place(th(Home));

    // opinions
    opinion_r1: "opinion", "r1", "I believe the inn is good.", None, 0 => say(Act::Assert).cert(Certainty::Think);
    opinion_r2: "opinion", "r2", "In my opinion, bread is best.", None, 0 => say(Act::Assert).cert(Certainty::Think), gap "known gap: opinion is not in the lexicon; no reading";
    opinion_r3: "opinion", "r3", "I dislike the wind.", None, 0 => say(Act::Assert).agent(sp()).unknown(true), gap "known gap: dislike and wind are not in the lexicon; no reading";

    // hearsay
    hearsay_r1: "hearsay", "r1", "Someone told me the mill has flour.", None, 0 => say(Act::Assert).cert(Certainty::Heard);
    hearsay_r2: "hearsay", "r2", "The trader said he has no wheat.", None, 0 => say(Act::Assert).cert(Certainty::Heard), gap "known gap: reported speech with said gives no reading";

    // promises
    promise_r1: "promise", "r1", "I'm going to bring bread.", None, 0 => say(Act::Promise).pred(Bring).thing(th(Bread)), gap "known gap: going to reads as an assertion with time Later, not as a promise";
    promise_r2: "promise", "r2", "I will bring the bread tomorrow.", None, 0 => say(Act::Promise).pred(Bring).thing(th(Bread)).time(Time::Tomorrow);
    promise_r3: "promise", "r3", "Tomorrow I will bring you the flour.", None, 0 => say(Act::Promise).pred(Bring).thing(th(Wheat)).time(Time::Tomorrow);

    // warnings
    warn_r1: "warning", "r1", "Look out, the road is wet.", None, 0 => say(Act::Assert).thing(th(Road)).unknown(true).not(Act::Request), gap "known gap: look out, wet and road-warning words are not in the lexicon; no reading";
    warn_r2: "warning", "r2", "Careful with the fire.", None, 0 => say(Act::Assert).thing(th(Fire)).unknown(true), gap "known gap: careful is not in the lexicon; no reading";

    // directions
    dir_r1: "directions", "r1", "Head for the forest.", None, 0 => say(Act::Request).place(th(Forest)), gap "known gap: head is not in the lexicon; no reading";
    dir_r2: "directions", "r2", "Go into the room.", None, 0 => say(Act::Request).pred(Go).place(th(Room));

    // unknown words
    unknown_r1: "unknown word", "r1", "Could you sell me a frobnit?", None, 0 => say(Act::Request).thing(unk()).fix(Fix::Unknown);
    unknown_r2: "unknown word", "r2", "Is there any grunnel left?", None, 0 => say(Act::AskIf).agent(unk()).fix(Fix::Unknown);

    // unresolved pronouns
    pron_r1: "unresolved pronoun", "r1", "Is that for sale?", None, 0 => say(Act::AskIf).thing(third(2)).fix(Fix::Unresolved), gap "known gap: sale is unknown and takes the subject slot, so that is not left unresolved";
    pron_r2: "unresolved pronoun", "r2", "Take it.", None, 0 => say(Act::Request).pred(Take).thing(third(2)).fix(Fix::Unresolved);

    // follow-ups after a topic
    follow_r1: "follow-up after topic", "r1", "And how much would it cost?", Some(Bread), 0 => say(Act::AskWh(Wh::HowMuch)).pred(Cost).thing(th(Bread)).referent(7).clear(), gap "known gap: would plus cost gives no reading";
    follow_r2: "follow-up after topic", "r2", "Is it ready?", Some(Bread), 0 => say(Act::AskIf).pred(Be).thing(th(Bread)).referent(7).clear(), gap "known gap: predicate adjective ready gives no reading";

    // numbers
    num_r1: "numbers", "r1", "I have twenty-five coins.", None, 0 => say(Act::Assert).pred(Have).agent(sp()).coins(25);
    num_r2: "numbers", "r2", "Give me 12 loaves.", None, 0 => say(Act::Request).pred(Give).patient(sp()).thing(th(Bread)).qty(12);
    num_r3: "numbers", "r3", "There are 4 eggs.", None, 0 => say(Act::Assert).pred(Be).agent(th(Egg)).qty(4);
}
}

/// The matrix: every cell with its status. A gap must fail and an unmarked cell
/// must pass; the test fails otherwise, so the gap list cannot go stale.
#[test]
fn matrix_report() {
    let mut problems = Vec::new();
    let mut tally: std::collections::BTreeMap<(&str, &str), usize> = std::collections::BTreeMap::new();
    for c in all() {
        let res = outcome(&c);
        let status = match (&res, c.gap) {
            (Ok(()), None) => "pass",
            (Err(_), Some(_)) => "gap",
            (Ok(()), Some(_)) => "PASSES-BUT-MARKED-GAP",
            (Err(_), None) => "FAIL",
        };
        let detail = match &res {
            Ok(()) => String::new(),
            Err(e) => e.clone(),
        };
        println!("MATRIX|{}|{}|{}|{}|{}|{}", c.set, c.row, c.col, status, c.line, detail);
        *tally.entry((c.set, status)).or_default() += 1;
        if status == "FAIL" || status == "PASSES-BUT-MARKED-GAP" {
            problems.push(format!("{}/{} {}: {}", c.set, c.id, status, c.line));
        }
    }
    for ((set, status), n) in &tally {
        println!("TALLY|{set}|{status}|{n}");
    }
    assert!(problems.is_empty(), "matrix out of step with its gap markers:\n{}", problems.join("\n"));
}

/// The review sheet: 50 sentences the realizer says, across registers. The
/// text is printed for a human to grade 1 to 5 for naturalness; nothing here
/// asserts the wording.
#[test]
fn review_sheet() {
    let plans: Vec<(&str, SpeechPlan)> = {
        let p = |act: Act, c: Option<Content>, reg: Register| SpeechPlan {
            utt: Utterance { act, content: c, cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        };
        let k = |pred: Concept| Content::new(pred);
        let mut ask = k(Have);
        ask.agent = Arg::Addressee;
        ask.thing = th(Wheat);
        let mut how = k(Cost);
        how.thing = th(Bread);
        let mut req = k(Give);
        req.agent = Arg::Addressee;
        req.patient = Arg::Speaker;
        req.thing = th(Bread);
        let mut offer = k(Sell);
        offer.agent = Arg::Speaker;
        offer.patient = Arg::Addressee;
        offer.qty = Some(2);
        offer.coins = Some(6);
        offer.thing = th(Bread);
        let mut counter = k(Pay);
        counter.agent = Arg::Speaker;
        counter.coins = Some(4);
        counter.thing = th(Bread);
        let mut refuse = k(Lend);
        refuse.agent = Arg::Speaker;
        refuse.thing = th(Bread);
        let mut no_wheat = k(Have);
        no_wheat.agent = Arg::Speaker;
        no_wheat.thing = th(Wheat);
        no_wheat.neg = true;
        let mut promise = k(Bring);
        promise.agent = Arg::Speaker;
        promise.patient = Arg::Addressee;
        promise.thing = th(Bread);
        let base = vec![
            ("greeting", p(Act::Greet, None, Register::Plain)),
            ("farewell", p(Act::Farewell, None, Register::Plain)),
            ("thanks", p(Act::Thank, None, Register::Plain)),
            ("stock question", p(Act::AskIf, Some(ask), Register::Plain)),
            ("how much", p(Act::AskWh(Wh::HowMuch), Some(how), Register::Plain)),
            ("request", p(Act::Request, Some(req), Register::Plain)),
            ("offer", p(Act::Offer, Some(offer), Register::Plain)),
            ("counter-offer", p(Act::Propose, Some(counter), Register::Plain)),
            ("refusal", p(Act::Refuse, Some(refuse), Register::Plain)),
            ("acceptance", p(Act::Accept, None, Register::Plain)),
            ("statement, negated", p(Act::Assert, Some(no_wheat), Register::Plain)),
            ("promise", p(Act::Promise, Some(promise), Register::Plain)),
        ];
        let mut out = Vec::new();
        for (label, plan) in &base {
            for reg in [Register::Plain, Register::Warm, Register::Curt, Register::Polite] {
                let mut q = plan.clone();
                q.register = reg;
                out.push((*label, q));
            }
        }
        out
    };
    // 12 plans in 4 registers, then two greetings and farewells at a time of day.
    let plain = LanguageContext::everything();
    let mut morning = LanguageContext::everything();
    morning.daypart = Some(Daypart::Morning);
    let mut night = LanguageContext::everything();
    night.daypart = Some(Daypart::Night);
    let mut sheet: Vec<(&str, SpeechPlan, &LanguageContext, &str)> = Vec::new();
    for (label, plan) in &plans {
        sheet.push((label, plan.clone(), &plain, "no time of day"));
    }
    let greet = SpeechPlan {
        utt: Utterance { act: Act::Greet, content: None, cue: None },
        certainty: Certainty::Sure,
        register: Register::Warm,
        emoji: false,
    };
    let bye = SpeechPlan { utt: Utterance { act: Act::Farewell, ..greet.utt.clone() }, ..greet.clone() };
    sheet.push(("greeting", greet.clone(), &morning, "morning"));
    sheet.push(("farewell", bye.clone(), &night, "night"));
    assert_eq!(sheet.len(), 50);
    for (i, (label, plan, cx, when)) in sheet.iter().enumerate() {
        let r = Engine.realize(plan, cx);
        println!("SHEET|{:02}|{}|{:?}|{}|{}|lost {:?}", i + 1, label, plan.register, when, r.text, r.lost);
    }
}
