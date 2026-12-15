//! The token of the record: `Claim::encode` and `decode` are the frame's token
//! (docs/lingua.md 13.2, step 3S2h).
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{replay_record_phase, spell_claim};
use world::{Names, Ref, Role, Verb, When, Where};

struct N;
impl Names for N {
    fn person(&self, p: PersonId) -> String { format!("person{}", p.0) }
    fn place(&self, p: PlaceId) -> String { format!("place{}", p.0) }
    fn kind(&self, k: u8) -> String { format!("kind{k}") }
    fn beast(&self, b: u8) -> String { format!("beast{b}") }
    fn item(&self, i: u8) -> String { format!("item{i}") }
    fn feeling(&self, f: u8) -> String { format!("feeling{f}") }
}

/// A line written by `main` (the pin scenario of the first seed), a decide phase whose
/// operations carry Say, Tell and Remember tokens.
const LINE: &str = "P1|phase=decide|me=0|actor=2|target=0|act=24|tone=3|topic=737465616c286167656e743a50322070617469656e743a5031207468696e673a636f696e733520706c6163653a6174287031292074696d653a643929|warmth=48496|tension=0,0,0|toward=3,-1,-4|met=1|honest=0|levers=9,6|specificity=14|heard_by=0|outcome=1|about=2,3,-1,-4|bears=737465616c286167656e743a50322070617469656e743a5031207468696e673a636f696e733520706c6163653a6174287031292074696d653a643929,49151,1,2,-1,1,820800,0|mood=22937,1966,22282|earshot=|overheard=0|heard=737465616c286167656e743a50322070617469656e743a5031207468696e673a636f696e733520706c6163653a6174287031292074696d653a643929|place=3|today=9|deal=-|stock=0|wants=0|purse=36|rank=0|view=-10|weight=122,81|sheet=1,5,1,8,9,6,2;38,28,59,39,24,37;0,0,0,0,0,0|traits=63569,19005,35389,64880,48496|ops=3,0,2,0,3;4,0,1,8;4,0,0,6;3,0,2,2,-3;6,0,6665656c286167656e743a50302070617469656e743a5032207468696e673a6665656c696e673329;0,5,1,737465616c286167656e743a50322070617469656e743a5031207468696e673a636f696e733520706c6163653a6174287031292074696d653a643929;1,0,2,737465616c286167656e743a50322070617469656e743a5031207468696e673a636f696e733520706c6163653a6174287031292074696d653a643929";

fn p(n: u32) -> PersonId { PersonId(n) }

#[test]
fn a_line_written_by_main_replays_to_its_recorded_operations() {
    let ops = replay_record_phase(LINE).expect("decodes and replays");
    assert!(ops.len() >= 3);
    let (_, _, again) = overmind::decode_record_phase(LINE).unwrap();
    assert_eq!(ops, again);
    // 4L1a: the P1 line (tokens of version 1) is still read; written again it is a P2 line
    // (tokens of version 2), which reads back to the same situation and operations.
    let (s, phase, ops) = overmind::decode_record_phase(LINE).unwrap();
    let text = overmind::record_phase(&s, &N, &ops, phase);
    let again = text.lines().find(|l| l.starts_with("P2|")).expect("a P2 line");
    assert_ne!(again, LINE);
    let (s2, phase2, ops2) = overmind::decode_record_phase(again).unwrap();
    assert_eq!((&s2, phase2, &ops2), (&s, phase, &ops));
    assert_eq!(overmind::replay_record_phase(again), Some(ops));
}

/// The legacy token (version 1) of the attack of person 1 on person 3 at place 4 on day 10.
const GOOD: &str = "61747461636b286167656e743a50312070617469656e743a503320706c6163653a6174287034292074696d653a64313029";

#[test]
fn the_corner_claims_survive_encode_then_decode() {
    let attack = Claim::event(Verb::Attack).agent(Ref::Person(p(1))).patient(Ref::Person(p(3))).at(Where::At(PlaceId(4))).on(When::Day(10));
    let mut text = String::new();
    for c in [attack.asks(Role::Agent), attack.asks(Role::Place), attack.on(When::About(65535)), attack.on(When::About(65536 - 1)), attack.clone()] {
        let back = Claim::decode(&c.encode()).expect("decodes");
        assert_eq!(back, c);
        // Version 2 is the message's text: a claim that is not exact (a question naming the role
        // it asks about) comes back as the message gives it.
        if c.exact() { assert_eq!(back.view(), c.view()); }
        text.push_str(&format!("corner {} {}\n", c.encode(), spell_claim(&c, &N)));
    }
    // The legacy token reads as the same claim.
    assert_eq!(Claim::decode(GOOD).map(|c| c.spell_view()), Some(attack.spell_view()));
    golden::check("overmind-record-corners", &text);
}

#[test]
fn decode_refuses_what_the_frame_decoder_refused() {
    // The legacy token (version 1) and its malformed neighbours.
    let good = GOOD;
    let mut tokens: Vec<String> = vec![String::new(), "-".into(), "zz".into(), "0".into(), "g0".into(), "61".into(), "61747461636b".into(), "ffffffff".into(), good.to_uppercase(), format!("{good}00"), format!("{good} "), format!(" {good}")];
    for cut in [1, 2, 3, 5, 8, 13, 21, 34, 55, 77] {
        tokens.push(good[..cut.min(good.len())].to_string());
        tokens.push(good[..good.len() - cut.min(good.len())].to_string());
    }
    for i in 0..18 {
        let mut b = good.to_string().into_bytes();
        let at = (i * 7) % b.len();
        b[at] = b"xg!-,;()=:"[i % 10];
        tokens.push(String::from_utf8(b).unwrap());
    }
    assert!(tokens.len() >= 50);
    let mut refused = 0;
    let mut text = String::new();
    for t in &tokens {
        let new = Claim::decode(t);
        refused += usize::from(new.is_none());
        text.push_str(&format!("token {t} {}\n", new.map_or_else(|| "-".to_string(), |c| c.spell_view())));
    }
    assert!(refused >= 20, "the set must mostly be malformed");
    golden::check("overmind-record-tokens", &text);
}
