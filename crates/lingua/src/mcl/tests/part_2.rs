fn exercise(m: &Message) {
    let _ = m.validate();
    let c = m.canonical();
    let _ = c.spell();
    let _ = m.spell();
    let _ = m.fingerprint();
    let _ = m == &c;
}

#[test]
fn parse_and_from_bytes_are_total() {
    const PIECES: [&str; 40] = [
        "mcl1 ", "Assert ", "AskWh ", "sp:speaker ", "ad:addressee ", "c:Sure ", "s:None", "s:Told(P4)", " | ",
        "n0 ", "n1 ", "n2 ", "n31 ", "n999 ", "Ev ", "Op ", "En ", "Nu ", "Nx ", "Go ", "Sleep ", "agent:n1 ",
        "theme:n2 ", "t:past@-1 ", "a:ong ", "neg ", "m:can ", "D ", "Bread ", "x3 ", "q:Good ", "of:n1 ",
        "given", "If.open ", "AsksFor.place ", "names Ilka,Tom", "3c", "6+5", "é日\u{1F600}", "#",
    ];
    let examples = example_messages();
    let mut r = Rnd(0x70, 0);
    let mut parsed = 0;
    for i in 0..10_000u32 {
        let text: String = match i % 3 {
            0 => (0..r.n(30)).map(|_| PIECES[r.n(PIECES.len() as u32) as usize]).collect(),
            1 => {
                // An example with a few characters replaced, dropped or inserted.
                let mut s: Vec<char> = examples[r.n(examples.len() as u32) as usize].chars().collect();
                for _ in 0..1 + r.n(4) {
                    let at = r.n(s.len() as u32 + 1) as usize;
                    match r.n(3) {
                        0 if at < s.len() => s[at] = char::from_u32(32 + r.n(200)).unwrap_or('x'),
                        1 if at < s.len() => {
                            s.remove(at);
                        }
                        _ => s.insert(at, char::from_u32(32 + r.n(200)).unwrap_or('y')),
                    }
                }
                s.into_iter().collect()
            }
            _ => {
                // An example cut short at any character.
                let e = examples[r.n(examples.len() as u32) as usize];
                let cuts: Vec<usize> = e.char_indices().map(|(i, _)| i).collect();
                e[..cuts[r.n(cuts.len() as u32) as usize]].to_string()
            }
        };
        if let Ok(m) = Message::parse(&text) {
            parsed += 1;
            exercise(&m);
        }
    }
    assert!(parsed > 100, "parsed {parsed}");

    let mut valid_bytes: Vec<Vec<u8>> = example_messages().iter().map(|t| Message::parse(t).unwrap().to_bytes()).collect();
    valid_bytes.extend((0..100).map(|i| generated(i).0.to_bytes()));
    let mut ok = 0;
    for i in 0..10_000u32 {
        let b: Vec<u8> = match i % 3 {
            0 => {
                let mut v = vec![1, 0];
                v.extend((0..r.n(60)).map(|_| r.n(256) as u8));
                v
            }
            1 => {
                let v = &valid_bytes[r.n(valid_bytes.len() as u32) as usize];
                v[..r.n(v.len() as u32 + 1) as usize].to_vec()
            }
            _ => {
                let mut v = valid_bytes[r.n(valid_bytes.len() as u32) as usize].clone();
                for _ in 0..1 + r.n(3) {
                    let at = r.n(v.len() as u32) as usize;
                    v[at] = r.n(256) as u8;
                }
                v
            }
        };
        if let Ok(m) = Message::from_bytes(&b) {
            ok += 1;
            assert!(m.validate().is_ok());
            exercise(&m);
        }
    }
    assert!(ok > 100, "decoded {ok}");
    // Every truncation of every valid byte string is refused.
    for v in &valid_bytes {
        for len in 0..v.len() {
            assert!(Message::from_bytes(&v[..len]).is_err());
        }
        let mut longer = v.clone();
        longer.push(0);
        assert_eq!(Message::from_bytes(&longer), Err(Error::Bytes("trailing bytes")));
    }
}

#[test]
fn version_is_checked() {
    let m = Message::parse(example_messages()[0]).unwrap();
    let b = m.to_bytes();
    assert_eq!(Message::from_bytes(&b).unwrap(), m);
    for v in [0u16, 1, 5, 256, 0xffff] {
        let mut other = b.clone();
        other[..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(Message::from_bytes(&other), Err(Error::Bytes("another version")), "{v}");
    }
    assert_eq!(Message::from_bytes(&[]), Err(Error::Bytes("the bytes end too soon")));
    assert_eq!(Message::from_bytes(&[1]), Err(Error::Bytes("the bytes end too soon")));
}

#[test]
fn tired_composes_and_reads_back() {
    // Tired is the quality of a state ("I'm tired"), in the legend since version 2.
    use crate::english::adapt::reading_to_mcl;
    use crate::english::compose::Style;
    use crate::english::constructions::{say, Who};
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    assert_eq!(legend::concept("Tired"), Some(Concept(251)));
    let tired = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired").unwrap();
    let sex = |_: &Ent| -> Option<bool> { None };
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &crate::english::constructions::nobody };
    assert_eq!(say(&tired, &who, Style { contract: true }), Ok("I'm tired.".to_string()));
    let analysis = Engine.analyze("I'm tired.", &LanguageContext::everything());
    let back = analysis.readings.first().map(|r| reading_to_mcl(r).0).expect("I'm tired. has a reading");
    assert!(back.spell().ends_with("quality:n2 | n1 En speaker | n2 En D Tired"), "{}", back.spell());
}

#[test]
fn appended_participant_roles_keep_wire_and_text_identity() {
    for (event, role, other) in [("Buy", "beneficiary", "theme"), ("Fight", "side", "patient")] {
        let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {event} agent:n1 {other}:n2 {role}:n3 | n1 En speaker | n2 En unknown | n3 En addressee");
        let m = Message::parse(&line).unwrap();
        m.validate().unwrap();
        assert_eq!(Message::from_bytes(&m.to_bytes()).unwrap(), m);
        assert!(m.spell().contains(&format!("{role}:n3")));
    }
}
