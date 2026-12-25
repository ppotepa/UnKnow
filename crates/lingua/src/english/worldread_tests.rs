use super::*;
use crate::english::constructions::{nobody, say, Who};
use crate::english::compose::Style;
use crate::english::entry::entries_for;
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Message, Node};

/// Up to `n` entries with a plain noun that the dictionary lacks and the legend does not name, in the order of the graph.
fn strangers(n: usize) -> Vec<(u32, String)> {
    let g = worldgraph::graph();
    let mut out = Vec::new();
    for i in 0..g.nodes.len() {
        let node = i as NodeId;
        if g.names_of("legend", node).next().is_some() {
            continue;
        }
        let Some(l) = g.words.noun(node) else { continue };
        let plain = l.lemma.chars().all(|c| c.is_ascii_lowercase()) && !l.mass && !l.plural_only && !l.local;
        if plain && entries_for(&l.lemma).next().is_none() {
            out.push((g.key_of(node), l.lemma.clone()));
            if out.len() == n {
                break;
            }
        }
    }
    out
}

fn who() -> Who<'static> {
    Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &no_sex, name: &nobody }
}

fn no_sex(_: &Ent) -> Option<bool> {
    None
}

fn see(key: u32) -> Message {
    let g = worldgraph::graph();
    let id = g.node(g.by_key(key).unwrap()).id.clone();
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now | n1 En speaker | n2 En entry:{id}")).unwrap()
}

#[test]
fn the_switch_is_off_by_default_and_per_thread() {
    assert!(!worldgraph_enabled());
    set_worldgraph(true);
    assert!(worldgraph_enabled());
    std::thread::spawn(|| assert!(!worldgraph_enabled())).join().unwrap();
    set_worldgraph(false);
    assert_eq!(read_noun(&["stag".to_string()]), None);
    assert_eq!(phrase("someone who shapes clay"), Phrase::Unknown);
}

#[test]
fn an_entry_is_one_form_in_bytes_text_and_validity() {
    let (key, _) = strangers(1).remove(0);
    let m = see(key);
    assert!(m.validate().is_ok());
    let b = m.to_bytes();
    assert_eq!(b[..2], crate::mcl::VERSION_ENTRY.to_le_bytes());
    assert_eq!(Message::from_bytes(&b).unwrap(), m);
    assert_eq!(Message::parse(&m.spell()).unwrap(), m);
    // refused in versions 2 and 3, which have no such form
    for v in [crate::mcl::VERSION, crate::mcl::VERSION_KIND] {
        let mut old = b.clone();
        old[..2].copy_from_slice(&v.to_le_bytes());
        assert!(Message::from_bytes(&old).is_err());
    }
    // a number the graph does not know, and an entry that has a name in the legend, are not valid
    let mut bad = m.clone();
    bad.nodes[2] = Node::En(Ent::Entry(1));
    assert!(bad.validate().is_err());
    let g = worldgraph::graph();
    let named = g.named("thing", "Loaf").and_then(|n| match n {
        worldgraph::Named::Concept(n) => Some(n),
        _ => None,
    });
    if let Some(n) = named {
        bad.nodes[2] = Node::En(Ent::Entry(g.key_of(n)));
        assert!(bad.validate().is_err());
    }
}

#[test]
fn an_entry_is_said_with_its_word_and_read_back_as_the_same_message() {
    let cx = LanguageContext::everything();
    set_worldgraph(true);
    let (mut said_count, mut read_back) = (0, 0);
    for (key, lemma) in strangers(40) {
        let m = see(key);
        let Ok(said) = say(&m, &who(), Style { contract: true }) else { continue };
        assert!(said.contains(&lemma), "{said}");
        said_count += 1;
        let back = Engine.analyze(&said, &cx).readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| (**m).clone());
        if back.as_ref().is_some_and(|b| b.nodes.iter().any(|n| matches!(n, Node::En(Ent::Entry(k)) if *k == key))) {
            // the tense of a plain statement (" t:now") is said by one side only; the rest is the same message
            assert_eq!(back.unwrap().spell().replace(" t:now", ""), m.spell().replace(" t:now", ""), "{said}");
            read_back += 1;
        }
    }
    set_worldgraph(false);
    assert!(said_count > 0, "no entry of the graph was said");
    assert!(read_back > 0, "no line with an entry of the graph was read back");
}

#[test]
fn a_speaker_without_the_word_says_what_it_is_and_the_draw_is_pure() {
    let g = worldgraph::graph();
    let (key, lemma) = strangers(1).remove(0);
    let n = g.by_key(key).unwrap();
    // the word is the same wherever nobody is set
    assert_eq!(entry_group(key).unwrap().head, NounHead::Noun(g.words.noun(n).unwrap().lemma.as_str()));
    // a seed the entry's draw does not favour: the speaker has no word for it, and always the same one
    let lacking = (0..500u32).map(|seed| Wording { interest: 0, old: false, seed }).find(|w| {
        set_wording(Some(*w));
        !has_word(g, n)
    });
    if let Some(w) = lacking {
        set_wording(Some(w));
        let a = entry_group(key).unwrap();
        assert_eq!(a, entry_group(key).unwrap());
        assert!(matches!(a.head, NounHead::Name(ref s) if !s.is_empty()), "{lemma}");
    }
    set_wording(None);
}

#[test]
fn a_line_left_unread_is_read_by_the_graph_only_with_the_switch_on() {
    let (key, lemma) = strangers(1).remove(0);
    let line = format!("A {lemma}.");
    assert!(whole_line(&line).is_none());
    set_worldgraph(true);
    let (a, asked) = whole_line(&line).expect("the noun of the graph names the line");
    assert!(!asked);
    let m = a.readings[0].utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).unwrap();
    assert!(m.validate().is_ok() && m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Entry(k)) if *k == key)));
    // a question asked back is a tie that the repair asks about
    if let Some((a, true)) = whole_line("someone who shapes") {
        let q = match crate::english::repair(&a, &[]) {
            Some(crate::english::Repair::Ambiguous(q)) => q,
            other => panic!("{other:?}"),
        };
        assert!(q.starts_with("Do you mean "), "{q}");
    }
    set_worldgraph(false);
    assert!(whole_line(&line).is_none());
}

#[test]
fn a_line_of_known_words_is_not_asked_a_guess() {
    set_worldgraph(true);
    // every word known, or a name or "I'm" as written: no question of a guess (decision 307)
    for line in ["I trade in salt.", "I came to find work.", "I plan to stay.", "I came to see the market.", "I come from far away.", "I love this town.", "Mira sent me.", "I'm the one who called.", "I bake bread.", "I catch fish.", "I know how to bake."] {
        assert_eq!(phrase(line), Phrase::Unknown, "{line}");
    }
    // a word the graph does not know is still read: taken or asked, never silent
    let zorbel = phrase("I trade in zorbel.");
    assert!(matches!(zorbel, Phrase::Take(_) | Phrase::Ask(_)), "{zorbel:?}");
    set_worldgraph(false);
}

#[test]
fn a_phrase_is_taken_asked_or_not_understood() {
    set_worldgraph(true);
    assert_eq!(phrase("zzqx vvkk"), Phrase::Unknown);
    assert_eq!(take_question(), None);
    // whatever the graph makes of a description, it is one of the three and the question is English
    match phrase("someone who shapes clay") {
        Phrase::Take(e) => assert!(matches!(e, Ent::Entry(_) | Ent::Desc { .. })),
        Phrase::Ask(q) => assert!(q.starts_with("Do you mean ") && q.ends_with('?'), "{q}"),
        Phrase::Unknown => {}
    }
    set_worldgraph(false);
}

/// The first reading of a line as the spelling of its message, and what the reader left unknown or class-only.
fn reads(line: &str) -> (String, usize, usize) {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    let m = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell()).unwrap_or_else(|| format!("{:?}", a.readings.first().map(|r| r.utt.act)));
    (m, a.unknown.len(), a.class_only.len())
}

#[test]
fn a_word_of_an_entry_is_read_as_the_entry_and_not_by_its_class() {
    set_worldgraph(true);
    // "tanner" stands in the table of words known by class, "god" in no table
    for (line, word, theme) in [
        ("I am a tanner.", "entry:tanner", false),
        ("I am a soldier.", "En D Soldier", false),
        ("What is a hunter?", "En D Hunter", true),
        // the lexicon gives a peddler a concept, which says more than the entry's word
        ("What is a peddler?", "En D Stallkeeper", true),
        ("What is a god?", "entry:god", true),
    ] {
        let (m, unknown, class_only) = reads(line);
        assert!(m.contains(word), "{line}: {m}");
        assert_eq!((unknown, class_only), (0, 0), "{line}");
        // the kind of a question is the theme, what is asked is its quality
        assert_eq!(m.contains(&format!("theme:n1 quality:n2 | n1 En {}", word.trim_start_matches("En "))), theme, "{line}: {m}");
    }
    set_worldgraph(false);
}

#[test]
fn a_sentence_is_not_the_description_of_a_thing() {
    set_worldgraph(true);
    for line in ["I hate you.", "Do you believe in gods?", "Is there anything to eat?", "Have you ever been in love?", "Do you dream?"] {
        assert!(whole_line(line).is_none(), "{line}");
    }
    // a noun group is still the thing it names, and with a question mark it is a question about it
    let (a, _) = whole_line("A helmet.").expect("a noun group");
    assert_eq!(a.readings[0].utt.act, Act::Assert);
    let (a, _) = whole_line("A helmet?").expect("a noun group asked");
    assert_eq!(a.readings[0].utt.act, Act::AskIf);
    set_worldgraph(false);
}

#[test]
fn casual_spellings_read_as_their_words() {
    let cx = LanguageContext::everything();
    let same = |casual: &str, plain: &str| {
        let (a, b) = (Engine.analyze(casual, &cx), Engine.analyze(plain, &cx));
        let key = |a: &Analysis| a.readings.first().map(|r| (r.utt.act, r.utt.content.as_ref().map(|c| (c.pred, c.agent.clone(), c.patient.clone(), c.thing.clone()))));
        assert_eq!(key(&a), key(&b), "{casual}");
        assert!(key(&a).is_some(), "{casual} is not read");
    };
    same("u got bread?", "You got bread?");
    same("gimme bread", "give me bread");
    same("wat is bread", "what is bread");
}

#[test]
fn the_words_players_say_are_words_of_the_lexicon() {
    for w in "business care charge friendly starving favorite favourite color colour mind first repeat meaning love hate die quest mission errand bounty payment robot internet plus harbor fighter mage".split_whitespace() {
        assert!(!crate::english::morph::analyse(w).is_empty() || crate::english::general::after(crate::english::lexicon::lookup(w), w).noun.is_some(), "{w} is in no dictionary");
    }
    // a spelling of an entry of the world's files
    set_worldgraph(true);
    for w in ["traveler", "warrior", "adventurer", "armor", "death"] {
        assert!(entry_noun(w), "{w}");
    }
    set_worldgraph(false);
}

/// The act, event and message of the first reading of a line.
fn shape(line: &str) -> Option<(Act, Option<Concept>, String)> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    let r = a.readings.first()?;
    let m = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell()).unwrap_or_default();
    Some((r.utt.act, r.utt.content.as_ref().map(|c| c.pred), m))
}

#[test]
fn a_function_word_is_never_shadowed_by_a_noun_of_the_world() {
    let g = worldgraph::graph();
    set_worldgraph(true);
    let mut both: Vec<String> = g.words.lexemes.iter().filter(|l| l.pos == Pos::Noun && !l.lemma.contains(' ') && is_function_word(&l.lemma)).map(|l| l.lemma.clone()).collect();
    both.sort();
    both.dedup();
    assert!(both.iter().any(|w| w == "will"), "{both:?}");
    for w in &both {
        assert!(entry_nouns(w).is_empty(), "{w}");
    }
    let mut lines: Vec<String> = vec!["Will you help?".into(), "I will pay.".into()];
    lines.extend(both.iter().filter(|w| *w != "will").take(3).map(|w| format!("I know the {w}.")));
    let with: Vec<_> = lines.iter().map(|l| shape(l).map(|s| (s.0, s.1))).collect();
    set_worldgraph(false);
    for (l, w) in lines.iter().zip(with) {
        assert_eq!(shape(l).map(|s| (s.0, s.1)), w, "{l}");
    }
}

#[test]
fn questions_of_what_is_keep_their_reading() {
    set_worldgraph(true);
    for l in ["What is the price?", "What is a fair price?", "What is your name?", "What is the news?", "What is a good tool for this?"] {
        let Some((_, _, m)) = shape(l) else { continue };
        // the graph of the world turns none of them into a question of a kind: it reads as without it
        set_worldgraph(false);
        let plain = shape(l).map(|s| s.2);
        set_worldgraph(true);
        assert_eq!(Some(&m), plain.as_ref(), "{l}");
    }
    set_worldgraph(false);
}

#[test]
fn a_request_for_an_entry_noun_is_read_as_for_a_known_noun() {
    set_worldgraph(true);
    for (line, known) in [("Give me a helmet.", "Give me an axe."), ("I want a helmet.", "I want an axe."), ("Do you have a helmet?", "Do you have an axe?"), ("I am looking for a peddler.", "I am looking for a baker.")] {
        let (a, b) = (shape(line).unwrap_or_else(|| panic!("{line} is unread")), shape(known).expect("known"));
        assert_eq!((a.0, a.1), (b.0, b.1), "{line}");
    }
    set_worldgraph(false);
}

/// "... at Sarner Goods two days ago.": a phrase with a word of the grammar in it is no name of one thing. The graph is not
/// asked about it, and the day of the line stays a day.
#[test]
fn a_phrase_with_a_word_of_the_grammar_is_not_guessed_as_a_thing() {
    set_worldgraph(true);
    let words = |s: &str| s.split(' ').map(str::to_string).collect::<Vec<_>>();
    for phrase in ["days ago", "two days ago", "Goods two days ago"] {
        assert!(read_noun(&words(phrase)).is_none(), "{phrase}");
    }
    let read = Engine.analyze("A boar attacked Kan Garr at Sarner Goods two days ago.", &LanguageContext::everything());
    let m = crate::english::speech::heard(read.readings.first().expect("the line is read")).0.spell();
    assert!(m.contains("place:") && m.contains("time:") && !m.contains("instrument:"), "{m}");
    set_worldgraph(false);
}
