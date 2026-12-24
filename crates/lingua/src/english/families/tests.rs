    use super::*;

    const BASE: &str = "family Exchange buyer:person seller:person goods:goods price:money site:place\n\
        view Buy family Exchange event Buy agent=buyer source=seller theme=goods amount=price place=site\n\
        view Sell family Exchange event Sell agent=seller recipient=buyer theme=goods amount=price place=site\n\
        converse Buy Sell\n";

    fn bad(extra: &str) -> Error {
        Families::parse(&format!("{BASE}{extra}")).expect_err("the text is refused")
    }

    #[test]
    fn immediate_transaction_applies_the_package_conditions_to_each_listed_event() {
        use crate::mcl::{Aspect, Attrs, Modality, NodeId, Tense};
        for name in ["Buy", "Sell", "Give", "Borrow", "Pay"] {
            let event = |attrs, roles| Node::Ev { concept: legend::concept(name).unwrap(), attrs, roles };
            assert!(families().immediate_transaction(&event(Attrs::NONE, vec![])));
            assert!(families().immediate_transaction(&event(Attrs { tense: Some((Tense::Now, Some(0))), ..Attrs::NONE }, vec![])));
            for attrs in [
                Attrs { negative: true, ..Attrs::NONE }, Attrs { aspect: Some(Aspect::Habit), ..Attrs::NONE },
                Attrs { modality: Modality::May, ..Attrs::NONE }, Attrs { tense: Some((Tense::Future, None)), ..Attrs::NONE },
            ] {
                assert!(!families().immediate_transaction(&event(attrs, vec![])));
            }
            for role in [Role::Time, Role::Until] {
                assert!(!families().immediate_transaction(&event(Attrs::NONE, vec![(role, NodeId(1))])));
            }
        }
    }

    #[test]
    fn immediate_transaction_rejects_bad_records_and_takes_its_rules_from_data() {
        use crate::mcl::Attrs;
        const PREFIX: &str = "projection immediate_transaction events ";
        for tail in ["Buy Buy requires polarity=positive", "Buy requires tense=never", "Foo requires tense=present",
            "Bread requires tense=present", "requires tense=present", "Buy requires", "Buy requires tense=present tense=present"] {
            assert!(Families::parse(&format!("{PREFIX}{tail}")).is_err());
        }
        let line = format!("{PREFIX}Give requires tense=present");
        assert!(Families::parse(&format!("{line}\n{line}")).is_err());
        let data = Families::parse(&line).unwrap();
        let neg = |name| Node::Ev { concept: legend::concept(name).unwrap(), attrs: Attrs { negative: true, ..Attrs::NONE }, roles: vec![] };
        assert!(data.immediate_transaction(&neg("Give")));
        assert!(!data.immediate_transaction(&neg("Buy")));
    }

    fn msg(body: &str) -> Message {
        Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap()
    }

    #[test]
    fn the_file_is_read_and_the_base_is_sound() {
        assert!(Families::parse(BASE).is_ok());
        let f = families();
        assert_eq!(f.senses().len(), 36);
        let theft = f.view_of("steal").unwrap();
        assert_eq!(f.view_of_concept(Concept(40)), Some(theft));
        assert_ne!(f.view_of("take"), Some(theft));
        assert!(f.views[theft.0 as usize].converse.is_none());
        assert!(f.senses().windows(2).all(|w| w[0].lemma < w[1].lemma));
        assert!(f.attachments().windows(2).all(|w| (w[0].view, &w[0].prep, w[0].child) < (w[1].view, &w[1].prep, w[1].child)));
    }

    #[test]
    fn error_unknown_concept() {
        let e = bad("view Foo family Exchange event Nonsuch agent=buyer\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownConcept("Nonsuch".into()));
    }

    #[test]
    fn error_unknown_role() {
        let e = bad("view Foo family Exchange event Lend agentt=buyer\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownRole("agentt".into()));
    }

    #[test]
    fn error_role_the_signature_does_not_allow() {
        // Lend is "agent theme recipient": no amount
        let e = bad("view Foo family Exchange event Lend amount=price\n");
        assert_eq!(e.line, 5);
        assert!(matches!(e.reason, Reason::RoleNotAllowed { .. }));
    }

    #[test]
    fn error_unknown_lemma() {
        let e = bad("sense zzyzx view Buy\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownLemma("zzyzx".into()));
    }

    #[test]
    fn error_family_role_without_carrier() {
        let e = Families::parse("\nfamily Exchange buyer:person extra:goods\nview Buy family Exchange event Buy agent=buyer\n")
            .expect_err("refused");
        assert_eq!(e.line, 2);
        assert_eq!(e.reason, Reason::RoleWithoutCarrier("extra".into()));
    }

    #[test]
    fn error_two_roles_for_one_preposition_and_child() {
        let e = bad("attach Buy from person seller\nattach Buy from person buyer\n");
        assert_eq!(e.line, 6);
        assert_eq!(e.reason, Reason::ConflictingAttachment { prep: "from".into(), child: Kind::Person });
    }

    #[test]
    fn error_duplicate_sense() {
        let e = bad("sense buy view Buy\nsense buy view Buy\n");
        assert_eq!(e.line, 6);
        assert!(matches!(e.reason, Reason::Duplicate { what: "sense", .. }));
    }

    #[test]
    fn views_of_lemmas() {
        let f = families();
        let name = |l: &str| f.view_of(l).map(|v| f.view_name(v));
        assert_eq!(name("buy"), Some("Buy"));
        assert_eq!(name("purchase"), Some("Buy"));
        assert_eq!(name("sell"), Some("Sell"));
        assert_eq!(name("give"), Some("Give"));
        assert_eq!(name("lend"), Some("Lend"));
        assert_eq!(name("borrow"), Some("Borrow"));
        assert_eq!(name("pay"), None);
        assert_eq!(f.sense("purchase").unwrap().register, Some(Register::Formal));
        assert_eq!(f.family_name(f.view_of("buy").unwrap()), "Exchange");
        assert_eq!(f.family_name(f.view_of("lend").unwrap()), "Transfer");
    }

    #[test]
    fn attachments_by_preposition_and_child_type() {
        let f = families();
        let buy = f.view_named("Buy").unwrap();
        let sell = f.view_named("Sell").unwrap();
        let role = |v, p, k| {
            let a = f.role_of(v, p, k)?;
            Some((f.role_name(a.role), a.projectable))
        };
        assert_eq!(role(buy, "from", Kind::Person), Some(("seller", true)));
        assert_eq!(role(buy, "for", Kind::Money), Some(("price", true)));
        // the same preposition with another child type is another role
        assert_eq!(role(buy, "for", Kind::Person), Some(("beneficiary", true)));
        assert_eq!(role(buy, "at", Kind::Place), Some(("site", true)));
        assert_eq!(role(buy, "in", Kind::Place), Some(("site", true)));
        assert_eq!(role(buy, "from", Kind::Money), None);
        assert_eq!(role(sell, "to", Kind::Person), Some(("buyer", true)));
        assert_eq!(role(sell, "from", Kind::Person), None);
        let give = f.view_named("Give").unwrap();
        assert_eq!(role(give, "to", Kind::Person), Some(("receiver", true)));
    }

    #[test]
    fn carriers_name_the_side() {
        let f = families();
        let buy = f.view_named("Buy").unwrap();
        let sell = f.view_named("Sell").unwrap();
        let seller = f.role_of(buy, "from", Kind::Person).unwrap().role;
        assert_eq!(f.carrier(buy, seller), Some(Role::Source));
        assert_eq!(f.carrier(sell, seller), Some(Role::Agent));
        assert_eq!(f.converse(buy), Some(sell));
        assert_eq!(f.view_of_concept(f.concept(sell)), Some(sell));
    }

    const BUY: &str = "n0 Ev Buy agent:n1 theme:n2 source:n3 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee";
    const SELL: &str = "n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En addressee | n2 En D Bread x1 | n3 En speaker";

    #[test]
    fn buy_seen_from_sell_and_back() {
        let f = families();
        let buy = msg(BUY);
        let sell = msg(SELL);
        assert_eq!(f.other_view(&buy), Some(sell.clone()));
        assert_eq!(f.other_view(&sell), Some(buy));
        assert_eq!(f.other_view(&f.other_view(&sell).unwrap()), Some(sell));
    }

    #[test]
    fn other_view_keeps_what_every_view_may_say() {
        let f = families();
        let buy = msg("n0 Ev Buy agent:n1 theme:n2 source:n3 amount:n4 place:n5 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee | n4 Nu 2c | n5 En D Inn");
        let sell = f.other_view(&buy).expect("the converse");
        let Node::Ev { concept, roles, .. } = &sell.nodes[0] else { panic!("an event") };
        assert_eq!(legend::name_of(*concept), "Sell");
        let mut have: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
        have.sort();
        let mut want = vec![Role::Agent, Role::Theme, Role::Recipient, Role::Place, Role::Amount];
        want.sort();
        assert_eq!(have, want);
        assert_eq!(f.other_view(&sell), Some(buy));
    }

    #[test]
    fn other_view_gives_none_when_a_side_is_missing() {
        let f = families();
        // a buyer and a good, no seller: the Sell would have no agent
        let buy = msg("n0 Ev Buy agent:n1 theme:n2 t:past a:done | n1 En speaker | n2 En D Bread x1");
        assert_eq!(f.other_view(&buy), None);
        // a seller and a good, no buyer: the Buy would have no agent
        let sell = msg("n0 Ev Sell agent:n1 theme:n2 t:past a:done | n1 En speaker | n2 En D Bread x1");
        assert_eq!(f.other_view(&sell), None);
        // an event that is no view, and a role the other view cannot say
        let walk = msg("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En speaker | n2 En D Inn");
        assert_eq!(f.other_view(&walk), None);
        let give = msg("n0 Ev Give agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee | n4 Nu 2c");
        assert_eq!(f.other_view(&give), None, "Give has no converse");
    }

    #[test]
    fn lend_and_borrow_are_two_views() {
        let f = families();
        let lend = msg("n0 Ev Lend agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee");
        let borrow = msg("n0 Ev Borrow agent:n1 theme:n2 source:n3 t:past a:done | n1 En addressee | n2 En D Bread x1 | n3 En speaker");
        assert_eq!(f.other_view(&lend), Some(borrow.clone()));
        assert_eq!(f.other_view(&borrow), Some(lend));
    }

    /// The verbs of `entry.rs` that have a valency and no concept: each is a word the legend does
    /// not model. A sense of `families.ron` ("purchase" is a sense of Buy) names a view for the word
    /// and gives it no concept in `entry.rs`, so the senses of that file do not change this pin; a
    /// change of the entries or of the valencies does.
    /// Four verbs left the list when they were given a concept: carry and fight (448a151: Bring and Attack), exist and
    /// refuse (a1349ff: Exist and Refuse). Three more left: move and travel are Go, hurry is Run (31241ebb).
    /// Three more: drink, show and walk have a concept of their own.
    /// Four more (2026-12-24): belong and manage have a concept of their own, hope and wish are Want.
    #[test]
    fn verbs_with_a_valency_and_no_concept_are_pinned() {
        use super::super::frames;
        let mut lemmas: Vec<&str> = entry::ENTRIES
            .iter()
            .filter(|e| e.cat == Cat::Verb && e.concept.is_none() && frames::valency(e.lemma).is_some())
            .map(|e| e.lemma)
            .collect();
        lemmas.sort_unstable();
        lemmas.dedup();
        let mut hash: u64 = 0xcbf29ce484222325;
        for l in &lemmas {
            for b in l.bytes().chain(std::iter::once(b'\n')) {
                hash = (hash ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
        assert!(
            lemmas.len() == 125 && hash == 0x6be4d126d762eab2,
            "the verbs with a valency and no concept changed: {} verbs, hash {hash:#x}\n{}",
            lemmas.len(),
            lemmas.join(" ")
        );
    }

    #[test]
    fn a_synonym_in_the_data_alone_is_found() {
        let text = include_str!(concat!(env!("OUT_DIR"), "/en/families.txt"));
        let before = Families::parse(text).unwrap();
        assert_eq!(before.view_of("obtain"), None);
        let after = Families::parse(&format!("{text}\nsense obtain view Buy register formal\n")).unwrap();
        let buy = after.view_named("Buy").unwrap();
        assert_eq!(after.view_of("obtain"), Some(buy));
        assert_eq!(after.view_of("buy"), Some(buy));
        assert_eq!(after.senses().len(), before.senses().len() + 1);
    }

    /// O07.02, in the data alone: "hand" is a verb of the lexicon with the valency of "give" and no sense, so no view.
    /// One line of data gives it the view of "give", and the rows of the binding (derived from its valency and the view)
    /// are rows "give" has too. No Rust names the verb. What is still missing is its concept in `entry.rs` (see the next
    /// test): until then the port cannot read or say it, and O07.02 stays pending.
    #[test]
    fn an_unseen_verb_with_an_existing_pattern_takes_the_rows_of_its_view_from_the_data_alone() {
        use super::binding::{check, Pattern, Slot, Template};
        let text = include_str!(concat!(env!("OUT_DIR"), "/en/families.txt"));
        let before = Families::parse(text).unwrap();
        assert_eq!(before.view_of("hand"), None);
        assert!(before.binding().rows().iter().all(|r| !matches!(r.pattern, Pattern::Valency { lemma: "hand", .. })));
        let after = Families::parse(&format!("{text}\nsense hand view Give\n")).unwrap();
        let give = after.view_named("Give").unwrap();
        assert_eq!(after.view_of("hand"), Some(give));
        let binding = check(&after).unwrap_or_else(|e| panic!("{e}"));
        let shape = |lemma: &str| {
            let mut rows: Vec<_> = binding
                .rows()
                .iter()
                .filter(|r| r.template == Template::Statement && matches!(r.pattern, Pattern::Valency { lemma: l, .. } if l == lemma))
                .map(|r| (r.slot.clone(), r.mcl, r.role))
                .collect();
            rows.sort();
            rows.dedup();
            rows
        };
        let (hand, own) = (shape("hand"), shape("give"));
        assert!(hand.len() >= 4, "{hand:?}");
        assert!(hand.iter().all(|row| own.contains(row)), "{hand:?} against {own:?}");
        let receiver = after.role_of(give, "to", Kind::Person).unwrap().role;
        assert!(hand.contains(&(Slot::Prep("to".to_string()), Some(Role::Recipient), Some(receiver))));
        assert!(hand.contains(&(Slot::SecondObject, Some(Role::Theme), after.carried(give, Role::Theme))));
    }

    #[test]
    fn the_unseen_verb_has_the_concept_of_the_data_row_so_the_port_can_use_it() {
        let hand = entry::entries_for("hand").find(|e| e.cat == Cat::Verb).expect("hand is a verb of the lexicon");
        let give = legend::concept("Give").expect("Give is an event of the legend");
        assert_eq!(hand.concept, Some(give), "languages/en/lexicon/overlay.ron gives hand the event Give (O07.02 closed)");
        assert!(super::super::frames::valency("hand").is_some());
    }
