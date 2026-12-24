//! What a line means beyond what it says (docs/lingua.md 20.5a, 20.7, 20.8). A rule of `data/intentions.txt` takes the message
//! of a line the player said and, when the rule's conditions hold, puts the message the speaker meant in its place: a
//! wish for a thing the host sells becomes a request to buy it; a need for a thing the one spoken to owns and does not
//! sell becomes a request to borrow it. The module is named `intention` because `intent.rs` holds the intents of the
//! residents' own wills.
//!
//! The file has one block per rule:
//! ```text
//! intent NAME
//!   from    ACT EVENT role:who ... [can|may|must|should] ...   (any of the modalities named, and a request with none; none named: no modality)
//!   when    sells | lends | !sells | !lends ...                 (optional: each must hold; `!` says it must not)
//!   to      ACT EVENT [role:who ...]                           (roles the line lacks are added)
//!   example LINE
//! ```
//! `who` is `speaker`, `addressee` or `any` (`any` in `from` only), or the name of a concept (`theme:Job`): in `from` the
//! role must be a description of that concept, in `to` it is put there. `sells`: the one spoken to would name a price for
//! the thing; `lends`: the one spoken to owns a thing of that kind. Names are read by `Act::from_name`,
//! `legend::concept` and `Role::from_name`.

use std::sync::OnceLock;

use kernel::PersonId;
use lingua::marks::Register;
use lingua::say::Arg;
use lingua::speech_plan::Reading;
use lingua::mcl::legend;
use lingua::mcl::{Act, Attrs, Concept, Ent, Message, Modality, Node, NodeId, Role};

use crate::reply;
use crate::speech::Ground;

/// Whom a role of a rule must name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Speaker,
    Addressee,
    Any,
    /// A description of this concept ("theme:Job"): in `from` the role must hold it, in `to` it is put there.
    Concept(Concept),
}

/// A condition of a rule's `when`: the thing spoken of is sold by the one spoken to, or owned by them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Sells,
    Lends,
}

/// One rule: what the literal message is (`act`, `event`, `roles`, `modalities`, `when`), and what is meant (`to_act`,
/// `to_event`, `to_roles`). An empty `modalities` means the literal message has no modality.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub name: String,
    pub act: Act,
    pub event: Concept,
    pub roles: Vec<(Role, Who)>,
    pub modalities: Vec<Modality>,
    /// Each condition with whether it must hold (false after `!`).
    pub when: Vec<(Cond, bool)>,
    pub to_act: Act,
    pub to_event: Concept,
    pub to_roles: Vec<(Role, Who)>,
    pub examples: Vec<String>,
}

/// What the world offers the rules: whether the one spoken to sells the thing the line is about, and whether they own
/// a thing of its kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub sells_theme: bool,
    pub lends_theme: bool,
}

/// A rule being read: its header line and the fields seen so far.
struct Partial {
    header: usize,
    name: String,
    from: Option<(Act, Concept, Vec<(Role, Who)>, Vec<Modality>)>,
    when: Vec<(Cond, bool)>,
    to: Option<(Act, Concept, Vec<(Role, Who)>)>,
    examples: Vec<String>,
}

impl Partial {
    fn finish(self) -> Result<Rule, String> {
        let header = self.header;
        let (act, event, roles, modalities) = self.from.ok_or(format!("line {header}: intent {} has no from", self.name))?;
        let (to_act, to_event, to_roles) = self.to.ok_or(format!("line {header}: intent {} has no to", self.name))?;
        Ok(Rule {
            name: self.name,
            act,
            event,
            roles,
            modalities,
            when: self.when,
            to_act,
            to_event,
            to_roles,
            examples: self.examples,
        })
    }
}

fn who(word: &str, n: usize) -> Result<Who, String> {
    match word {
        "speaker" => Ok(Who::Speaker),
        "addressee" => Ok(Who::Addressee),
        "any" => Ok(Who::Any),
        _ => legend::concept(word).map(Who::Concept)
            .ok_or(format!("line {n}: unknown who {word}; use speaker, addressee, any or a concept")),
    }
}

fn act(word: &str, n: usize) -> Result<Act, String> {
    Act::from_name(word).ok_or(format!("line {n}: unknown act {word}"))
}

fn event(word: &str, n: usize) -> Result<Concept, String> {
    legend::concept(word).ok_or(format!("line {n}: unknown event {word}"))
}

/// Reads a rules file (see the module comment). An error names its line.
pub fn parse(src: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    let mut open: Option<Partial> = None;
    for (i, raw) in src.lines().enumerate() {
        let n = i + 1;
        let text = raw.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if let Some(name) = raw.strip_prefix("intent") {
            if let Some(p) = open.take() {
                rules.push(p.finish()?);
            }
            let name = name.trim();
            if name.is_empty() {
                return Err(format!("line {n}: intent has no name"));
            }
            open = Some(Partial { header: n, name: name.to_string(), from: None, when: Vec::new(), to: None, examples: Vec::new() });
            continue;
        }
        if !raw.starts_with(char::is_whitespace) {
            return Err(format!("line {n}: expected intent NAME, found {text}"));
        }
        let p = open.as_mut().ok_or(format!("line {n}: a field before any intent"))?;
        let words: Vec<&str> = text.split_whitespace().collect();
        match words[0] {
            "from" => {
                if words.len() < 3 {
                    return Err(format!("line {n}: from needs ACT EVENT"));
                }
                let mut roles = Vec::new();
                let mut modalities = Vec::new();
                for w in &words[3..] {
                    let modality = match *w {
                        "can" => Some(Modality::Can),
                        "may" => Some(Modality::May),
                        "must" => Some(Modality::Must),
                        "should" => Some(Modality::Should),
                        _ => None,
                    };
                    match modality {
                        Some(m) => {
                            if !modalities.contains(&m) {
                                modalities.push(m);
                            }
                        }
                        None => {
                            let (role, who_word) = w.split_once(':').ok_or(format!("line {n}: expected role:who, found {w}"))?;
                            let role = Role::from_name(role).ok_or(format!("line {n}: unknown role {role}"))?;
                            roles.push((role, who(who_word, n)?));
                        }
                    }
                }
                p.from = Some((act(words[1], n)?, event(words[2], n)?, roles, modalities));
            }
            "when" => {
                if words.len() < 2 {
                    return Err(format!("line {n}: when takes sells or lends"));
                }
                for w in &words[1..] {
                    let (wanted, name) = match w.strip_prefix('!') {
                        Some(rest) => (false, rest),
                        None => (true, *w),
                    };
                    let cond = match name {
                        "sells" => Cond::Sells,
                        "lends" => Cond::Lends,
                        _ => return Err(format!("line {n}: when takes sells or lends, found {w}")),
                    };
                    p.when.push((cond, wanted));
                }
            }
            "to" => {
                if words.len() < 3 {
                    return Err(format!("line {n}: to needs ACT EVENT [role:who ...]"));
                }
                let mut roles = Vec::new();
                for w in &words[3..] {
                    let (role, who_word) = w.split_once(':').ok_or(format!("line {n}: expected role:who, found {w}"))?;
                    let role = Role::from_name(role).ok_or(format!("line {n}: unknown role {role}"))?;
                    let who = who(who_word, n)?;
                    if who == Who::Any {
                        return Err(format!("line {n}: to names speaker or addressee, not any"));
                    }
                    roles.push((role, who));
                }
                p.to = Some((act(words[1], n)?, event(words[2], n)?, roles));
            }
            "example" => {
                let line = text["example".len()..].trim();
                if line.is_empty() {
                    return Err(format!("line {n}: example has no line"));
                }
                p.examples.push(line.to_string());
            }
            other => return Err(format!("line {n}: unknown field {other}")),
        }
    }
    if let Some(p) = open.take() {
        rules.push(p.finish()?);
    }
    Ok(rules)
}

/// The rules of `data/intentions.txt`, read once.
pub fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| parse(include_str!("../data/intentions.txt")).expect("data/intentions.txt reads"))
}

/// The message meant by a message said, by the first rule that holds: its act and event are the message's, the
/// root is not negative and has one of the rule's modalities (none, when the rule names none), each role of the rule
/// is there (and names whom it must), and each condition of `when` has the fact it asks for. The meant message has
/// the rule's act and event, no modality on the root, and the roles the rule names: a role the message has is given
/// the one named; a role it lacks is added. `None` when no rule holds or the result does not validate.
pub fn intended(m: &Message, facts: &Facts) -> Option<(&'static Rule, Message)> {
    // A line the purchase projection already binds ("Do you want to buy something?") is the buy request itself: no rule
    // rewrites it into one a second time.
    if crate::answers::projection::native() && crate::answers::projection::purchase(m, false).is_some() {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    rules().iter().find_map(|r| {
        if r.act != m.act || r.event != *concept || attrs.negative {
            return None;
        }
        let modality_holds = if r.modalities.is_empty() { attrs.modality == Modality::None } else {
            // a request says no more with "can" than without: the word is only a courtesy
            r.modalities.contains(&attrs.modality) || m.act == Act::Request && attrs.modality == Modality::None
        };
        if !modality_holds {
            return None;
        }
        if !r.when.iter().all(|&(cond, wanted)| fact(cond, facts) == wanted) {
            return None;
        }
        for (role, who) in &r.roles {
            let id = roles.iter().find(|(x, _)| x == role)?.1;
            let holds = match who {
                Who::Any => true,
                Who::Speaker => matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Speaker))),
                Who::Addressee => matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Addressee))),
                Who::Concept(c) => matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Desc { concept, .. })) if concept == c),
            };
            if !holds {
                return None;
            }
        }
        let mut nodes = m.nodes.clone();
        let mut out_roles = roles.clone();
        for &(role, who) in &r.to_roles {
            // The parser refuses `any` here, so a rule never names it.
            let ent = match who {
                Who::Speaker => Ent::Speaker,
                Who::Addressee => Ent::Addressee,
                Who::Concept(concept) => Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false },
                Who::Any => return None,
            };
            match out_roles.iter().find(|(x, _)| *x == role) {
                Some(&(_, id)) => nodes[id.0 as usize] = Node::En(ent),
                None => {
                    let id = NodeId(nodes.len() as u8);
                    nodes.push(Node::En(ent));
                    out_roles.push((role, id));
                }
            }
        }
        // The roles stay in the canonical order of `Role::ALL` (the order of the derived `Ord`).
        out_roles.sort_by_key(|(x, _)| *x);
        nodes[0] = Node::Ev { concept: r.to_event, roles: out_roles, attrs: Attrs { modality: Modality::None, ..*attrs } };
        let out = Message { act: r.to_act, nodes, ..m.clone() };
        out.validate().is_ok().then_some((r, out))
    })
}

/// The fact a condition asks about.
fn fact(cond: Cond, facts: &Facts) -> bool {
    match cond {
        Cond::Sells => facts.sells_theme,
        Cond::Lends => facts.lends_theme,
    }
}

/// What a line of the player's meant, for the one who hears it (`me`), as a reading: the message of the reading
/// (`Plans::heard`) rewritten by [`intended`] with the facts of [`sells_theme`] and [`lends_theme`]. `None` when no
/// rule applies.
pub(crate) fn meant(r: &Reading, me: PersonId, asker: PersonId, g: &Ground, tr: &reply::Trade) -> Option<Reading> {
    let tongue = crate::speech::default_tongue();
    // A reason given changes nothing of what is meant: "I need a cup because ..." is meant as "I need a cup.".
    let bare = r.utt.content.as_ref().filter(|c| c.reason.is_some() || c.link.as_deref().is_some_and(|l| l.op == lingua::mcl::Op::Because)).map(|c| {
        let mut own = c.clone();
        own.reason = None;
        own.link = None;
        let mut part = r.clone();
        part.utt.content = Some(own);
        part
    });
    let r = bare.as_ref().unwrap_or(r);
    let (m, _) = tongue.heard(r);
    let facts = Facts { sells_theme: sells_theme(r, me, asker, g, tr), lends_theme: lends_theme(r, me, g) };
    let (_, out) = intended(&m, &facts)?;
    let plan = tongue.plan_of(&out, Register::Plain)?;
    Some(Reading { utt: plan.utt, confidence: r.confidence, certainty: plan.certainty })
}

/// Whether the thing the line is about (as thing or patient) is a kind `me` would name a price for.
fn sells_theme(r: &Reading, me: PersonId, asker: PersonId, g: &Ground, tr: &reply::Trade) -> bool {
    let Some(c) = r.utt.content.as_ref() else { return false };
    [&c.thing, &c.patient].into_iter().any(|a| match a {
        Arg::Thing { concept, .. } => {
            reply::kind_for(*concept, me, g, true).is_some_and(|k| reply::would_sell(k, me, asker, g, tr))
        }
        _ => false,
    })
}

/// Whether the thing the line is about (as thing or patient) is a kind `me` owns some of.
fn lends_theme(r: &Reading, me: PersonId, g: &Ground) -> bool {
    let Some(c) = r.utt.content.as_ref() else { return false };
    [&c.thing, &c.patient].into_iter().any(|a| match a {
        Arg::Thing { concept, .. } => reply::kind_of(*concept).is_some_and(|k| !reply::own_things(g, me, k).is_empty()),
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::speech_plan::LanguageContext;
    use crate::test_tongue::tongue;

    fn read(line: &str) -> Reading {
        tongue().analyze(line, &LanguageContext::everything()).readings.into_iter().next().expect("a reading")
    }

    /// The facts a rule's `when` asks for: each condition set as it is wanted, the others false.
    fn facts_for(rule: &Rule) -> Facts {
        let mut f = Facts::default();
        for &(cond, wanted) in &rule.when {
            match cond {
                Cond::Sells => f.sells_theme = wanted,
                Cond::Lends => f.lends_theme = wanted,
            }
        }
        f
    }

    #[test]
    fn the_rules_file_parses() {
        let all = parse(include_str!("../data/intentions.txt")).expect("the file reads");
        // "Do you have any jobs?" is read as "Is there work?" by the reader itself (lingua `jobs-here`): no rule here.
        assert_eq!(all.len(), 6);
        assert_eq!(rules(), all.as_slice());
        assert!(rules().iter().all(|r| r.name != "have-to-buy"), "the answer to \"Do you have bread?\" is made in reply.rs");
        let want = rules().iter().find(|r| r.name == "want-to-buy").expect("want-to-buy");
        assert_eq!(want.act, Act::Assert);
        assert_eq!(want.to_act, Act::Request);
        assert_eq!(want.when, vec![(Cond::Sells, true)]);
        assert!(want.to_roles.is_empty());
        assert_eq!(want.examples.len(), 2);
        let sell = rules().iter().find(|r| r.name == "sell-to-buy").expect("sell-to-buy");
        assert_eq!(sell.to_roles, vec![(Role::Agent, Who::Speaker)]);
        let borrow = rules().iter().find(|r| r.name == "have-to-borrow").expect("have-to-borrow");
        assert_eq!(borrow.when, vec![(Cond::Lends, true), (Cond::Sells, false)]);
        assert_eq!(borrow.modalities, vec![Modality::Can, Modality::May]);
        assert_eq!(borrow.to_roles, vec![(Role::Source, Who::Addressee)]);
    }

    #[test]
    fn a_bad_line_is_an_error_with_its_number() {
        let e = parse("intent x\n  from Nope Want agent:speaker\n  to Request Buy\n").unwrap_err();
        assert!(e.contains("line 2") && e.contains("Nope"), "{e}");
        let e = parse("intent x\n  from Assert Want agent:nobody\n  to Request Buy\n").unwrap_err();
        assert!(e.contains("line 2") && e.contains("nobody"), "{e}");
        let e = parse("intent x\n  from Assert Want\n").unwrap_err();
        assert!(e.contains("no to"), "{e}");
        let e = parse("intent x\n  from Assert Want agent:speaker\n  to Request Buy agent:any\n").unwrap_err();
        assert!(e.contains("line 3") && e.contains("not any"), "{e}");
    }

    #[test]
    fn a_bad_when_word_is_an_error_with_its_number() {
        let e = parse("intent x\n  from Assert Want agent:speaker\n  when sells maybe\n  to Request Buy\n").unwrap_err();
        assert!(e.contains("line 3") && e.contains("when takes sells or lends") && e.contains("maybe"), "{e}");
        let e = parse("intent x\n  from Assert Want agent:speaker\n  when !\n  to Request Buy\n").unwrap_err();
        assert!(e.contains("line 3"), "{e}");
    }

    #[test]
    fn every_example_is_read_to_its_rule() {
        for rule in rules() {
            for line in &rule.examples {
                let m = tongue().heard(&read(line)).0;
                let (got, out) = intended(&m, &facts_for(rule)).unwrap_or_else(|| panic!("{line}: no rule"));
                assert_eq!(got.name, rule.name, "{line}");
                assert_eq!(out.act, rule.to_act, "{line}");
                assert!(
                    matches!(&out.nodes[0], Node::Ev { concept, .. } if *concept == rule.to_event),
                    "{line}: the event is {:?}",
                    out.nodes[0]
                );
                assert!(out.validate().is_ok(), "{line}");
            }
        }
    }

    #[test]
    fn a_rule_that_needs_a_seller_waits_for_one() {
        // A rule that asks for one who does not sell (`!sells`) is not of these.
        for rule in rules().iter().filter(|r| r.when.contains(&(Cond::Sells, true))) {
            for line in &rule.examples {
                let m = tongue().heard(&read(line)).0;
                assert!(intended(&m, &Facts { sells_theme: false, ..Facts::default() }).is_none(), "{line}");
            }
        }
    }

    #[test]
    fn a_rule_with_two_conditions_needs_both() {
        let m = tongue().heard(&read("Can I have your hammer until tomorrow?")).0;
        let only_lends = Facts { lends_theme: true, sells_theme: false };
        let (r, _) = intended(&m, &only_lends).expect("a rule");
        assert_eq!(r.name, "have-to-borrow");
        assert!(intended(&m, &Facts { lends_theme: true, sells_theme: true }).is_none(), "a thing sold is not borrowed");
        assert!(intended(&m, &Facts { lends_theme: false, sells_theme: false }).is_none(), "a thing not owned is not borrowed");
    }

    #[test]
    fn a_rule_takes_any_of_its_modalities() {
        for line in ["Can I have your hammer?", "May I have your hammer?"] {
            let m = tongue().heard(&read(line)).0;
            let (r, _) = intended(&m, &Facts { lends_theme: true, sells_theme: false }).unwrap_or_else(|| panic!("{line}: no rule"));
            assert_eq!(r.name, "have-to-borrow", "{line}");
        }
    }

    #[test]
    fn a_role_the_line_lacks_is_added() {
        let m = tongue().heard(&read("I need a hammer for a day.")).0;
        let (r, out) = intended(&m, &Facts { lends_theme: true, sells_theme: false }).expect("a rule");
        assert_eq!(r.name, "need-to-borrow");
        let Node::Ev { roles, .. } = &out.nodes[0] else { panic!("the root is an event: {:?}", out.nodes[0]) };
        let (_, id) = roles.iter().find(|(x, _)| *x == Role::Source).expect("a source role");
        assert!(matches!(out.nodes[id.0 as usize], Node::En(Ent::Addressee)), "{:?}", out.nodes);
        assert!(out.validate().is_ok());
    }

    #[test]
    fn a_negative_line_is_not_rewritten() {
        let m = tongue().heard(&read("I don't want bread.")).0;
        assert!(intended(&m, &Facts { sells_theme: true, ..Facts::default() }).is_none());
    }
}

#[cfg(test)]
mod purchase_tests {
    use super::*;

    #[test]
    fn a_line_bound_as_a_purchase_inquiry_is_not_rewritten_again() {
        let m = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing").unwrap();
        let facts = Facts { sells_theme: true, lends_theme: true };
        crate::answers::projection::set_native(true);
        let rewritten = intended(&m, &facts);
        crate::answers::projection::set_native(false);
        assert!(rewritten.is_none());
    }
}
