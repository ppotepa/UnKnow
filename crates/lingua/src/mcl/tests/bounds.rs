//! Bounds and damage (R5 B02B, row O01.10): the sizes at and beside the limits, every kind of invalid message, and
//! every way to damage the bytes. Each must end as a typed failure, never as a message that was repaired on the way
//! and never as a change to what was kept before. The wire format is only read here, never changed: the bytes of a
//! small message are written out by hand below.

use super::witness_b::all_witnesses;
use super::*;

/// The nodes of a valid message of exactly `total` nodes (22 to 38): a root And over four Ands over sixteen Sleeps. The
/// sleepers share one speaker, and as many as needed are given an unknown of their own, one node more each.
fn grown(total: usize) -> String {
    assert!((22..=38).contains(&total));
    let own = total - 22;
    let mut parts = vec!["n0 Op And n1 n2 n3 n4".to_string()];
    for j in 0..4 {
        parts.push(format!("n{} Op And n{} n{} n{} n{}", 1 + j, 5 + 4 * j, 6 + 4 * j, 7 + 4 * j, 8 + 4 * j));
    }
    for i in 0..16 {
        let entity = if i < own { 22 + i } else { 21 };
        parts.push(format!("n{} Ev Sleep agent:n{entity}", 5 + i));
    }
    parts.push("n21 En speaker".to_string());
    for i in 0..own {
        parts.push(format!("n{} En unknown", 22 + i));
    }
    parts.join(" | ")
}

/// A chain of `depth` nodes: `depth - 2` Nots, a Sleep and its speaker.
fn chain(depth: usize) -> String {
    let nots = depth - 2;
    let mut parts: Vec<String> = (0..nots).map(|i| format!("n{i} Op Not n{}", i + 1)).collect();
    parts.push(format!("n{nots} Ev Sleep agent:n{}", nots + 1));
    parts.push(format!("n{} En speaker", nots + 1));
    parts.join(" | ")
}

/// A message that carries the names (comma between) and uses the first of them.
fn named(names: &str) -> String {
    format!("{} | names {names}", msg("n0 Ev Sleep agent:n1 | n1 En name:0"))
}

fn raw(m: &Message) -> Vec<u8> {
    crate::mcl::bytes::to_bytes(m)
}

/// Both forms of a valid message agree: the spelling parses back to it, the bytes read back to it and are the bytes
/// of it again.
fn round_trips(label: &str, m: &Message) {
    m.validate().unwrap_or_else(|e| panic!("{label}: {e:?}"));
    let text = m.spell();
    let parsed = Message::parse(&text).unwrap_or_else(|e| panic!("{label}: {e:?}: {text}"));
    assert_eq!(parsed.spell(), text, "{label}");
    assert_eq!(parsed.canonical().nodes, m.canonical().nodes, "{label}");
    let bytes = m.to_bytes();
    let back = Message::from_bytes(&bytes).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    assert_eq!(back.canonical().nodes, m.canonical().nodes, "{label}");
    assert_eq!((back.act, back.certainty, &back.source, &back.speaker, &back.addressee, &back.names),
        (m.act, m.certainty, &m.source, &m.speaker, &m.addressee, &m.names), "{label}");
    assert_eq!(back.to_bytes(), bytes, "{label}");
}

#[test]
fn thirty_one_and_thirty_two_nodes_are_valid_and_thirty_three_is_refused_in_every_form() {
    assert_eq!(MAX_NODES, 32);
    let mut kept = 0;
    for total in [31usize, 32, 33, 38] {
        let text = msg(&grown(total));
        // reading the text does not judge the size; the message that was read is exactly as big as written
        let m = Message::parse(&text).unwrap_or_else(|e| panic!("{total}: {e:?}"));
        assert_eq!(m.nodes.len(), total);
        if total <= MAX_NODES {
            round_trips(&format!("{total} nodes"), &m);
            kept += 1;
        } else {
            assert_eq!(m.validate(), Err(Invalid::TooMany), "{total}");
            // the canonical form does not repair it by dropping nodes, and the bytes of it are refused whole
            assert_eq!(m.canonical().nodes, m.nodes, "{total}");
            assert_eq!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(Invalid::TooMany)), "{total}");
            assert_eq!(Message::from_bytes(&raw(&m)), Err(Error::Invalid(Invalid::TooMany)), "{total}");
        }
    }
    assert_eq!(kept, 2, "both sides of the limit were tried");
}

#[test]
fn depth_five_and_six_are_valid_and_depth_seven_is_refused_in_every_form() {
    assert_eq!(MAX_DEPTH, 6);
    let mut kept = 0;
    for depth in [5usize, 6, 7, 9] {
        let m = Message::parse(&msg(&chain(depth))).unwrap_or_else(|e| panic!("{depth}: {e:?}"));
        assert_eq!(m.nodes.len(), depth);
        if depth <= MAX_DEPTH {
            round_trips(&format!("depth {depth}"), &m);
            kept += 1;
        } else {
            assert_eq!(m.validate(), Err(Invalid::TooDeep), "{depth}");
            assert_eq!(m.canonical().nodes, m.nodes, "{depth}: not renumbered or cut");
            assert_eq!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(Invalid::TooDeep)), "{depth}");
        }
    }
    assert_eq!(kept, 2);
}

#[test]
fn three_and_four_names_are_valid_and_five_are_refused_in_every_form() {
    assert_eq!(MAX_NAMES, 4);
    const NAMES: [&str; 5] = ["Ilka", "Tom", "Mara", "Gerd", "Anna"];
    for count in 1..=5 {
        let m = Message::parse(&named(&NAMES[..count].join(","))).unwrap_or_else(|e| panic!("{count}: {e:?}"));
        assert_eq!(m.names.len(), count);
        if count <= MAX_NAMES {
            round_trips(&format!("{count} names"), &m);
            let kept: Vec<String> = NAMES[..count].iter().map(|s| s.to_string()).collect();
            assert_eq!(Message::from_bytes(&m.to_bytes()).map(|b| b.names), Ok(kept));
        } else {
            assert_eq!(m.validate(), Err(Invalid::BadName));
            assert_eq!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(Invalid::BadName)));
            assert_eq!(Message::from_bytes(&raw(&m)), Err(Error::Invalid(Invalid::BadName)));
        }
    }
    // the length of one name is bounded the same way: 32 bytes and three words are the most
    let longest = format!("A{}", "a".repeat(31));
    let too_long = format!("A{}", "a".repeat(32));
    for (names, ok) in [(longest.as_str(), true), (too_long.as_str(), false), ("A B C", true), ("A B C D", false), ("Ilka  Tom", false), ("ilka", false)] {
        let m = Message::parse(&named(names)).unwrap_or_else(|e| panic!("{names}: {e:?}"));
        assert_eq!(m.validate().is_ok(), ok, "{names:?}");
        assert_eq!(Message::from_bytes(&m.to_bytes()).is_ok(), ok, "{names:?}");
        if !ok {
            assert_eq!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(Invalid::BadName)), "{names:?}");
        }
    }
}

#[test]
fn every_kind_of_invalid_message_is_refused_alike_by_validate_and_by_its_bytes() {
    let n = NodeId;
    let cases: Vec<(&str, String, Invalid)> = vec![
        ("a reference to no node", msg("n0 Ev Sleep agent:n5"), Invalid::Missing(n(5))),
        ("a holder that is no node", msg("n0 Ev Sleep agent:n1 | n1 En D Bread of:n9"), Invalid::Missing(n(9))),
        ("a node that is its own argument", msg("n0 Op Not n0"), Invalid::Cycle(n(0))),
        ("a cycle of three", msg("n0 Op Not n1 | n1 Op Not n2 | n2 Op Not n0"), Invalid::Cycle(n(0))),
        ("a node nothing reaches", msg("n0 Ev Sleep agent:n1 | n1 En speaker | n2 En unknown"), Invalid::Unreached(n(2))),
        ("one role twice", msg("n0 Ev Sleep agent:n1 agent:n1 | n1 En speaker"), Invalid::RoleNotAllowed(n(0), Role::Agent)),
        ("a role the event does not take", msg("n0 Ev Sleep agent:n1 theme:n1 | n1 En speaker"), Invalid::RoleNotAllowed(n(0), Role::Theme)),
        (
            "a holder that is an event",
            msg("n0 Op Says n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Sleep agent:n3 | n3 En speaker"),
            Invalid::HolderNotEntity(n(1)),
        ),
        ("a description held by a number", msg("n0 Ev Sleep agent:n1 | n1 En D Bread of:n2 | n2 Nu 3"), Invalid::HolderNotEntity(n(1))),
        ("an entry of the world graph that is not there", msg("n0 Ev Sleep agent:n1 | n1 En entry:#4000000000"), Invalid::DescClass(n(1))),
        ("a name the message does not carry", msg("n0 Ev Sleep agent:n1 | n1 En name:0"), Invalid::NameMissing(0)),
    ];
    for (label, text, want) in &cases {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert_eq!(m.validate(), Err(want.clone()), "{label}");
        // the bytes as they stand, and the bytes of the canonical form, are refused with the same reason
        assert_eq!(Message::from_bytes(&raw(&m)), Err(Error::Invalid(want.clone())), "{label}");
        if !matches!(want, Invalid::Unreached(_)) {
            assert!(matches!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(_))), "{label}");
        }
    }

    // what the text cannot say: a number outside the legend, and a world id the legend cannot judge
    let base = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker")).unwrap();
    let desc = |concept| Ent::Desc { concept, count: None, qualities: vec![], of: None, given: false };
    for (label, ent, want) in [
        ("a kind that is no concept", Ent::Kind(Concept(60000)), Some(Invalid::DescClass(n(1)))),
        ("a description of no concept", desc(Concept(60000)), Some(Invalid::DescClass(n(1)))),
        ("a person beyond any town", Ent::Person(u32::MAX), None),
        ("a place beyond any town", Ent::Place(u32::MAX), None),
        ("a record beyond any context", Ent::Record(255), None),
    ] {
        let mut m = base.clone();
        m.nodes[1] = Node::En(ent);
        match want {
            Some(want) => {
                assert_eq!(m.validate(), Err(want.clone()), "{label}");
                assert_eq!(Message::from_bytes(&raw(&m)), Err(Error::Invalid(want.clone())), "{label}");
                assert_eq!(Message::from_bytes(&m.to_bytes()), Err(Error::Invalid(want)), "{label}");
            }
            // a world id belongs to the world: the notation keeps it whole and judges nothing of it
            None => round_trips(label, &m),
        }
    }
    // a concept that is not in the legend is refused where the text is read
    assert!(matches!(Message::parse(&msg("n0 Ev Flurp agent:n1 | n1 En speaker")), Err(Error::UnknownConcept(c)) if c == "Flurp"));
}

#[test]
fn the_canonical_form_drops_what_nothing_reaches_and_the_bytes_reader_does_not_accept_it() {
    // `canonical` is a normaliser and the editing of a message relies on it to drop what it replaced (edit.rs, the ladder);
    // `validate` is the judge. The bytes reader calls it before anything else; the text reader does not, so a caller that
    // takes a message from text it did not write has to call `validate` itself.
    let m = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker | n2 En unknown")).unwrap();
    assert_eq!(m.validate(), Err(Invalid::Unreached(NodeId(2))));
    assert_eq!(m.canonical().nodes.len(), 2);
    assert_eq!(m.spell(), msg("n0 Ev Sleep agent:n1 | n1 En speaker"), "the spelling is the canonical one");
    assert_eq!(Message::from_bytes(&raw(&m)), Err(Error::Invalid(Invalid::Unreached(NodeId(2)))));
    let pruned = Message::from_bytes(&m.to_bytes()).expect("the canonical bytes are those of a valid message");
    assert_eq!(pruned.nodes.len(), 2);
}

/// Every valid message the tests know: the witnesses and the worked examples of the notation.
fn valid_forms() -> Vec<(String, Message)> {
    let mut all: Vec<(String, Message)> = all_witnesses().into_iter().map(|(name, m)| (name.to_string(), m)).collect();
    for (i, text) in example_messages().into_iter().enumerate() {
        all.push((format!("example {i}"), Message::parse(text).unwrap_or_else(|e| panic!("{e:?}: {text}"))));
    }
    all
}

/// What a reader of untrusted bytes keeps: only a message that decoded whole and valid.
#[derive(Default)]
struct Admitted(Vec<Message>);

impl Admitted {
    fn admit(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let m = Message::from_bytes(bytes)?;
        self.0.push(m);
        Ok(())
    }
}

#[test]
fn every_valid_witness_round_trips_and_every_damaged_form_of_it_is_refused_with_nothing_kept() {
    let all = valid_forms();
    assert!(all.len() > 100, "{}", all.len());
    let mut store = Admitted::default();
    for (label, m) in &all {
        round_trips(label, m);
        let bytes = m.to_bytes();
        let before = store.0.len();
        store.admit(&bytes).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert_eq!(store.0.len(), before + 1);
        let kept: Vec<u64> = store.0.iter().map(Message::fingerprint).collect();

        // cut anywhere: the bytes end too soon, whatever the cut
        for len in 0..bytes.len() {
            assert_eq!(store.admit(&bytes[..len]), Err(Error::Bytes("the bytes end too soon")), "{label} cut at {len}");
        }
        // anything after the end is refused as trailing bytes, one byte or many
        for extra in [&[0u8][..], &[7][..], &[0, 0, 0, 0, 0][..]] {
            let longer = [bytes.as_slice(), extra].concat();
            assert_eq!(store.admit(&longer), Err(Error::Bytes("trailing bytes")), "{label} + {extra:?}");
        }
        // a version nobody reads
        for version in [0u16, 1, 5, 6, 255, 256, 0x0300, 0xffff] {
            let mut other = bytes.clone();
            other[..2].copy_from_slice(&version.to_le_bytes());
            assert_eq!(store.admit(&other), Err(Error::Bytes("another version")), "{label} version {version}");
        }
        // an act, a certainty and a source that do not exist
        for (at, value) in [(2usize, 37u8), (3, 5), (4, 7)] {
            let mut other = bytes.clone();
            other[at] = value;
            assert!(matches!(store.admit(&other), Err(Error::Bytes(_))), "{label} byte {at} = {value}");
        }
        // none of the failures kept anything
        assert_eq!(store.0.iter().map(Message::fingerprint).collect::<Vec<_>>(), kept, "{label}: nothing partial is kept");
    }
    assert_eq!(store.0.len(), all.len());
}

#[test]
fn the_bytes_of_a_small_message_are_the_bytes_written_here() {
    // Assert, Sure, source None, speaker and addressee, two nodes: a Sleep by the speaker, one day back, complete,
    // negative, held as may; and the speaker.
    let m = Message::parse(&msg("n0 Ev Sleep agent:n1 t:past@-1 a:done neg m:may | n1 En speaker")).unwrap();
    let sleep = legend::concept("Sleep").expect("Sleep is in the legend").0;
    assert!(sleep < 128, "one byte of the shortest form");
    let want: Vec<u8> = vec![
        2, 0, // version 2, little-endian
        10, 0, 5, // Assert, Sure, source None
        4, 5, // speaker, addressee
        2, // two nodes
        0, sleep as u8, 1, 0, 1, // an event, its concept, one role, agent, node 1
        4, 1, 3, 1, 1, // past with a day, the day -1 as a zigzag, complete, negative, may
        2, 4, // an entity: the speaker
        0, // no names
    ];
    assert_eq!(m.to_bytes(), want);
    assert_eq!(Message::from_bytes(&want).map(|b| b.canonical().nodes), Ok(m.canonical().nodes));

    // the numbers of the roles on the wire are the order of the enum, the last three appended
    assert!(Role::ALL.iter().enumerate().all(|(i, r)| *r as usize == i));
    assert_eq!((Role::Topic as u8, Role::Until as u8, Role::Beneficiary as u8, Role::Side as u8), (13, 14, 15, 16));

    // the codes of the operators: the first sixteen, AsksFor after them by role, the later seven from 32
    let ops = [
        ("Not", "n0 Op Not n1 | n1 Ev Sleep agent:n2 | n2 En speaker", 0u8),
        ("Before", "n0 Op Before n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Labour agent:n3 | n3 En speaker", 8),
        ("Says", "n0 Op Says n1 n2 | n1 En speaker | n2 Ev Sleep agent:n1", 11),
        ("AsksFor.place", "n0 Op AsksFor.place n1 n2 | n1 En speaker | n2 Ev Sleep agent:n1", 22),
        ("AsksFor.side", "n0 Op AsksFor.side n1 n2 | n1 En speaker | n2 Ev Sleep agent:n1", 39),
        ("Rel", "n0 Op Rel n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Labour agent:n3 | n3 En speaker", 32),
        ("Wishes", "n0 Op Wishes n1 n2 | n1 En speaker | n2 Ev Sleep agent:n1", 37),
        ("Causes", "n0 Op Causes n1 n2 | n1 En speaker | n2 Ev Sleep agent:n1", 38),
    ];
    for (name, nodes, code) in ops {
        let m = Message::parse(&msg(nodes)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        round_trips(name, &m);
        let b = m.to_bytes();
        assert_eq!((b[8], b[9]), (1, code), "{name}: an operator node and its code");
    }
}

#[test]
fn the_version_follows_the_forms_a_message_holds_and_an_older_reader_refuses_the_newer_forms() {
    let plain = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker")).unwrap();
    let kind = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En K Bread")).unwrap();
    let canon = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En C 5")).unwrap();
    let legend_tale = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:Legend | n0 Ev Sleep agent:n1 | n1 En speaker").unwrap();
    // an entry of the graph that is not there: written as version 4 and refused as what it is
    let mut entry = plain.clone();
    entry.nodes[1] = Node::En(Ent::Entry(4_000_000_000));
    assert_eq!(plain.to_bytes()[..2], VERSION.to_le_bytes());
    for (label, m) in [("a kind", &kind), ("a canon entry", &canon), ("the legend source", &legend_tale)] {
        round_trips(label, m);
        assert_eq!(m.to_bytes()[..2], VERSION_KIND.to_le_bytes(), "{label}");
    }
    assert_eq!(entry.to_bytes()[..2], VERSION_ENTRY.to_le_bytes());
    assert_eq!(Message::from_bytes(&entry.to_bytes()), Err(Error::Invalid(Invalid::DescClass(NodeId(1)))));

    let as_version = |bytes: &[u8], v: u16| {
        let mut b = bytes.to_vec();
        b[..2].copy_from_slice(&v.to_le_bytes());
        b
    };
    // the forms of version 3 under version 2, and those of version 4 under version 3 or 2
    assert_eq!(Message::from_bytes(&as_version(&kind.to_bytes(), VERSION)), Err(Error::Bytes("a form of a later version")));
    assert_eq!(Message::from_bytes(&as_version(&canon.to_bytes(), VERSION)), Err(Error::Bytes("a form of a later version")));
    assert_eq!(Message::from_bytes(&as_version(&legend_tale.to_bytes(), VERSION)), Err(Error::Bytes("a source tag")));
    for v in [VERSION, VERSION_KIND] {
        assert_eq!(Message::from_bytes(&as_version(&entry.to_bytes(), v)), Err(Error::Bytes("a form of a later version")));
    }
    // a newer label on a message that holds only older forms is still read: all three versions are read
    for v in [VERSION, VERSION_KIND, VERSION_ENTRY] {
        let back = Message::from_bytes(&as_version(&plain.to_bytes(), v)).unwrap_or_else(|e| panic!("{v}: {e:?}"));
        assert_eq!(back.canonical().nodes, plain.canonical().nodes);
    }
}
