//! Reading the files of the world: the lines of each kind of file become the parts of a [`Source`], with the
//! mistakes of the lines themselves (a line that cannot be read) reported at their file and line.

use super::*;

impl Source {
    /// Reads the files and checks them. `packs` keeps only the named packs; `None` keeps all.
    pub fn read(files: &[(&str, &str)], packs: Option<&[&str]>) -> Result<Source, Vec<Problem>> {
        Source::read_with(files, packs, crate::rules_of_forms())
    }

    /// Reads the files and checks them, with the rules of forms for the checks that spell a word's forms.
    pub fn read_with(files: &[(&str, &str)], packs: Option<&[&str]>, morph: Option<crate::forms::Morph>) -> Result<Source, Vec<Problem>> {
        let (mut s, mut errs) = Source::parse(files, packs);
        s.morph = morph;
        s.check(&mut errs);
        if errs.is_empty() {
            Ok(s)
        } else {
            Err(errs)
        }
    }

    /// Reads the files without the checks that compare them with each other. The game starts from
    /// here: the build script has checked the same files.
    /// A path is relative to `world/`, with forward slashes; files of no known kind are skipped.
    pub fn parse(files: &[(&str, &str)], packs: Option<&[&str]>) -> (Source, Vec<Problem>) {
        let mut s = Source::default();
        let mut errs: Vec<Problem> = vec![];
        let mut list: Vec<(&str, &str)> = files
            .iter()
            .copied()
            .filter(|(p, _)| match kind(p) {
                Some((_, pack, _)) => pack.is_empty() || packs.map(|w| w.contains(&pack)).unwrap_or(true),
                None => false,
            })
            .collect();
        list.sort_by(|a, b| order(a.0, b.0));
        for (path, text) in list {
            let (k, pack, lang) = kind(path).expect("kept above");
            let file = s.files.len() as u16;
            s.files.push(path.to_string());
            match k {
                Kind::Schema => s.schema(file, text, &mut errs),
                Kind::Concepts => s.entries(file, pack, text, &mut errs),
                Kind::Frames => s.frames_of(file, text, &mut errs),
                Kind::Words => s.words_of(file, lang, text, &mut errs),
                Kind::Meanings => { let l = s.told_of(file, lang, text, "a meaning is written `drought = a long time with no rain`", &mut errs); s.meanings.extend(l); }
                Kind::Hints => { let l = s.told_of(file, lang, text, "hints are written `drought = crops wither thirsty`", &mut errs); s.hints.extend(l); }
                Kind::Game => s.game_of(file, text, &mut errs),
            }
        }
        (s, errs)
    }

    pub(super) fn problem(&self, at: At, text: String) -> Problem {
        Problem { file: self.files.get(at.file as usize).cloned().unwrap_or_default(), line: at.line, text }
    }

    fn schema(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            match word {
                "scale" | "choice" => {
                    let Some((name, vals)) = rest.split_once(':') else {
                        errs.push(self.problem(at, format!("`{word}` wants a name, a colon and its values: `{word} size: small big`")));
                        continue;
                    };
                    let values: Vec<String> = vals.split_whitespace().map(String::from).collect();
                    if values.len() < 2 {
                        errs.push(self.problem(at, format!("`{}` needs at least two values", name.trim())));
                    }
                    let kind = if word == "scale" { DimKind::Scale } else { DimKind::Choice };
                    self.dims.push(Dim { name: name.trim().to_string(), kind, values, at });
                }
                "feature" | "flag" => {
                    let kind = if word == "feature" { DimKind::Feature } else { DimKind::Flag };
                    for name in rest.split_whitespace() {
                        self.dims.push(Dim { name: name.to_string(), kind, values: vec![], at });
                    }
                }
                "relation" | "mutual" => {
                    let (sig, dim) = rest.split_once(" as ").map(|(a, b)| (a, Some(b.trim()))).unwrap_or((rest, None));
                    let parts = sig.split_once(':').and_then(|(name, sig)| sig.split_once("->").map(|(a, b)| (name.trim(), a, b)));
                    let Some((name, a, b)) = parts else {
                        errs.push(self.problem(at, "a relation is written `relation lives_in: creature person -> place`".into()));
                        continue;
                    };
                    let list = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
                    self.relations.push(Relation { name: name.to_string(), from: list(a), to: list(b), dim: dim.unwrap_or(name).to_string(), mutual: word == "mutual", at });
                }
                "doer" => self.doer.extend(rest.split_whitespace().map(String::from)),
                "gives" => match rest.split_whitespace().collect::<Vec<_>>().as_slice() {
                    [who, rel, what, w, tail @ ..] if w.parse::<u8>().is_ok_and(|w| w <= 100) => {
                        let when = match tail {
                            [] => None,
                            ["when", "activity", "is", activity, "and", "subject", "is", subject] => Some((activity.to_string(), subject.to_string())),
                            _ => {
                                errs.push(self.problem(at, "expected `when activity is KIND and subject is KIND`".into()));
                                continue;
                            }
                        };
                        self.gives.push(Gives { who: who.to_string(), rel: rel.to_string(), what: what.to_string(), weight: w.parse().expect("read above"), when, at });
                    }
                    _ => errs.push(self.problem(at, "expected `gives SUBJECT RELATION OBJECT WEIGHT` with an optional kind condition".into())),
                },
                "number" | "yesno" => {
                    let Some((names, of)) = rest.split_once(':') else {
                        errs.push(self.problem(at, format!("`{word}` wants names, a colon and the kinds that may have them: `{word} coins: object`")));
                        continue;
                    };
                    let of: Vec<String> = of.split_whitespace().map(String::from).collect();
                    for name in names.split_whitespace() {
                        self.numbers.push(Number { name: name.to_string(), yesno: word == "yesno", of: of.clone(), at });
                    }
                }
                "band" => match band(rest, at) {
                    Some(b) => self.bands.push(b),
                    None => errs.push(self.problem(at, "what is said of a number is written `band value from coins: cheap 0-1 30, dear 30-99 70, precious 100- 90`".into())),
                },
                "list" => self.lists.extend(rest.split_whitespace().map(String::from)),
                _ => errs.push(self.problem(at, format!("`{word}` is not one of: scale, choice, feature, flag, relation, mutual, doer, gives, number, yesno, band, list"))),
            }
        }
    }

    fn entries(&mut self, file: u16, pack: &str, text: &str, errs: &mut Vec<Problem>) {
        let mut open = false;
        // the indentation of an open `frame:` line; deeper lines are its roles
        let mut frame_at: Option<usize> = None;
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim_end();
            let body = line.trim_start();
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            let indent = line.len() - body.len();
            if indent == 0 {
                frame_at = None;
                open = id_ok(body);
                if !open {
                    errs.push(self.problem(at, format!("`{body}` is not a name: small letters, digits and `_`, with at most one dot")));
                    continue;
                }
                self.concepts.push(Concept {
                    id: body.to_string(),
                    pack: pack.to_string(),
                    parent: None,
                    reality: None,
                    was: vec![],
                    has: vec![],
                    links: vec![],
                    numbers: vec![],
                    frame: None,
                    roles: vec![],
                    at,
                });
                continue;
            }
            if !open {
                if self.concepts.is_empty() {
                    errs.push(self.problem(at, "an indented line before any entry; an entry starts with its name at the left edge".into()));
                }
                continue;
            }
            let Some((key, value)) = body.split_once(':') else {
                errs.push(self.problem(at, format!("`{body}` has no colon; a line is written `key: value`")));
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if frame_at.is_some_and(|f| indent > f) {
                let c = self.concepts.last_mut().expect("an entry is open");
                let wrong = if value.is_empty() || value.contains(' ') || value.contains(',') {
                    Some(format!("the role `{key}` takes one concept"))
                } else if c.roles.iter().any(|r| r.0 == key) {
                    Some(format!("the role `{key}` is filled twice"))
                } else {
                    c.roles.push((key.to_string(), value.to_string(), at));
                    None
                };
                if let Some(text) = wrong {
                    errs.push(self.problem(at, text));
                }
                continue;
            }
            frame_at = None;
            if value.is_empty() {
                errs.push(self.problem(at, format!("`{key}:` says nothing")));
                continue;
            }
            let mut bad: Vec<String> = vec![];
            let c = self.concepts.last_mut().expect("an entry is open");
            match key {
                "is" => {
                    if c.parent.is_some() {
                        bad.push(format!("`{}` has two `is:` lines; a concept belongs to one kind", c.id));
                    } else {
                        c.parent = Some((value.to_string(), at));
                    }
                }
                "reality" => c.reality = Some((value.to_string(), at)),
                "was" => {
                    for name in value.split(',').map(str::trim) {
                        if id_ok(name) {
                            c.was.push((name.to_string(), at));
                        } else {
                            bad.push(format!("`{name}` is not a name a concept could have had"));
                        }
                    }
                }
                "frame" => {
                    if c.frame.is_some() {
                        bad.push(format!("`{}` names two frames", c.id));
                    } else {
                        c.frame = Some((value.to_string(), at));
                        frame_at = Some(indent);
                    }
                }
                _ if amount(value).is_some() => {
                    if c.numbers.iter().any(|x| x.0 == key) {
                        bad.push(format!("`{key}:` is written twice for `{}`", c.id));
                    }
                    c.numbers.push((key.to_string(), amount(value).unwrap_or(0), at));
                }
                _ => {
                    for part in value.split(',') {
                        let p: Vec<&str> = part.split_whitespace().collect();
                        let weight = match p.as_slice() {
                            [_] => Some(100),
                            [_, w] => w.parse::<u8>().ok().filter(|w| *w <= 100),
                            _ => None,
                        };
                        match weight {
                            None if p.is_empty() => bad.push(format!("an empty item in `{key}:`; is there a comma too many?")),
                            None => bad.push(format!("`{}` is not a name with a weight of 0 to 100", part.trim())),
                            Some(w) if key == "has" => c.has.push((p[0].to_string(), w, at)),
                            Some(w) => c.links.push(Link { rel: key.to_string(), to: p[0].to_string(), weight: w, at }),
                        }
                    }
                }
            }
            for text in bad {
                errs.push(self.problem(at, text));
            }
        }
    }

    fn frames_of(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        let mut open = false;
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            match word {
                "frame_group" => {
                    let p: Vec<&str> = rest.split_whitespace().collect();
                    match p.as_slice() {
                        [group, frame] => self.groups.push((group.to_string(), frame.to_string(), at)),
                        _ => errs.push(self.problem(at, "a group's frame is written `frame_group craft_act make`".into())),
                    }
                }
                "frame" => {
                    let parts = rest.split_once(' ').and_then(|(name, verbs)| verbs.split_once(" | ").map(|(v, p)| (name, v, p)));
                    open = parts.is_some();
                    match parts {
                        Some((name, verb, past)) => self.frames.push(Frame {
                            name: name.to_string(),
                            verb: verb.trim().to_string(),
                            past: past.trim().to_string(),
                            roles: vec![],
                            contract: Contract::default(),
                            condition_lines: vec![],
                            effect_lines: vec![],
                            at,
                        }),
                        None => errs.push(self.problem(at, "a frame is written `frame make make | made`: its name, its verb, the verb's past".into())),
                    }
                }
                "role" | "view" | "requires" | "predicts" if !open => {
                    if self.frames.is_empty() {
                        errs.push(self.problem(at, format!("`{word}` before any frame")));
                    }
                }
                "role" => {
                    let p: Vec<&str> = rest.split_whitespace().collect();
                    if p.len() < 2 || p.len() > 3 {
                        errs.push(self.problem(at, "a role is written `role agent person does:bakes|makes:*`: its name, a kind, and what a candidate must have".into()));
                        continue;
                    }
                    let need = p.get(2).map(|s| s.split('|').map(String::from).collect()).unwrap_or_default();
                    self.frames.last_mut().expect("a frame is open").roles.push(Role { name: p[0].to_string(), ty: p[1].split('|').map(String::from).collect(), need });
                }
                "view" | "requires" | "predicts" => {
                    let frame = self.frames.last_mut().expect("a frame is open");
                    let words: Vec<_> = rest.split_whitespace().collect();
                    let role = |name: &str| frame.roles.iter().position(|r| r.name == name);
                    let accepted = match (word, words.as_slice()) {
                        ("view", [activity, actor]) => role(actor).filter(|_| !frame.contract.views.iter().any(|(a, _, _)| a == activity))
                            .map(|r| frame.contract.views.push((activity.to_string(), r, at))),
                        ("requires", ["owns", actor, object]) => role(actor).zip(role(object))
                            .filter(|(a, b)| a != b).map(|(actor, object)| frame.contract.requires.push(Condition::Owns { actor, object })),
                        ("requires", ["consents", actor]) => role(actor).map(|actor| frame.contract.requires.push(Condition::Consents { actor })),
                        ("predicts", ["transfer", object, from, to]) => role(object).zip(role(from)).zip(role(to))
                            .filter(|((o, f), t)| o != f && o != t && f != t)
                            .map(|((object, from), to)| frame.contract.effects.push(Outcome::Transfer(Transfer { object, from, to }))),
                        ("requires", [name, target]) => Prerequisite::parse(name).zip(role(target))
                            .map(|(test, role)| frame.contract.requires.push(Condition::State { role, test })),
                        ("predicts", [name, target]) => Change::parse(name).zip(role(target))
                            .map(|(change, role)| frame.contract.effects.push(Outcome::State { role, change })),
                        ("predicts", ["clears", name, a, b]) => RoleRelation::parse(name).zip(role(a)).zip(role(b))
                            .filter(|((_, a), b)| a != b)
                            .map(|((relation, subject), object)| frame.contract.effects.push(Outcome::Clears { subject, object, relation })),
                        ("predicts", [name, a, b]) => RoleRelation::parse(name).zip(role(a)).zip(role(b))
                            .filter(|((_, a), b)| a != b)
                            .map(|((relation, subject), object)| frame.contract.effects.push(Outcome::Relation { subject, object, relation })),
                        _ => None,
                    };
                    if accepted.is_some() && word == "requires" { frame.condition_lines.push(at); }
                    if accepted.is_some() && word == "predicts" { frame.effect_lines.push(at); }
                    if accepted.is_none() {
                        errs.push(self.problem(at, format!("invalid frame rule `{word} {rest}`; use a registered predicate with previously declared roles and unique activity views")));
                    }
                }
                _ => errs.push(self.problem(at, format!("`{word}` is not one of: frame, role, view, requires, predicts, frame_group"))),
            }
        }
    }

    fn words_of(&mut self, file: u16, lang: &str, text: &str, errs: &mut Vec<Problem>) {
        const SHAPE: &str = "a word is written `n wolf (wolves) = wolf`: part of speech, the word, its other forms, marks in [ ], `=`, the concept";
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((left, concept)) = line.rsplit_once('=') else {
                errs.push(self.problem(at, SHAPE.into()));
                continue;
            };
            let (pos, rest) = left.trim().split_once(' ').unwrap_or((left.trim(), ""));
            self.spoiled.push((lang.to_string(), concept.trim().to_string()));
            let Some(pos) = Pos::parse(pos) else {
                errs.push(self.problem(at, format!("`{pos}` is not a part of speech; use n, v, adj, adv or phr")));
                continue;
            };
            let mut rest = rest.trim();
            let mut marks: Vec<String> = vec![];
            let mut forms: Vec<String> = vec![];
            let mut ok = true;
            if let Some(i) = rest.find('[') {
                match rest[i..].strip_suffix(']') {
                    Some(inner) => marks = inner[1..].split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect(),
                    None => ok = false,
                }
                rest = rest[..i].trim();
            }
            if let Some(i) = rest.find('(') {
                match rest[i..].strip_suffix(')') {
                    Some(inner) => forms = inner[1..].split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect(),
                    None => ok = false,
                }
                rest = rest[..i].trim();
            }
            let lemma_ok = !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-' || c == '\'');
            if !ok || !lemma_ok || concept.trim().is_empty() {
                errs.push(self.problem(at, SHAPE.into()));
                continue;
            }
            self.spoiled.pop();
            self.words.push(Word { lang: lang.to_string(), pos, lemma: rest.to_string(), forms, marks, concept: concept.trim().to_string(), at });
        }
    }

    /// The lines `concept = text` of a file of meanings or of hints.
    fn told_of(&self, file: u16, lang: &str, text: &str, how: &str, errs: &mut Vec<Problem>) -> Vec<Meaning> {
        let mut told = vec![];
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once('=').map(|(a, b)| (a.trim(), b.trim())) {
                Some((c, t)) if !c.is_empty() && !t.is_empty() => {
                    told.push(Meaning { lang: lang.to_string(), concept: c.to_string(), text: t.to_string(), at });
                }
                _ => errs.push(self.problem(at, how.into())),
            }
        }
        told
    }

    fn game_of(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (list, rest) = line.split_once(' ').unwrap_or((line, ""));
            if list == "in_code" {
                let mut w = rest.split_whitespace();
                let list = w.next().unwrap_or_default().to_string();
                self.game.extend(w.map(|name| GameName { list: list.clone(), name: name.to_string(), target: None, at }));
                continue;
            }
            match rest.split_once('=').map(|(a, b)| (a.trim(), b.trim())) {
                Some((name, to)) if !name.is_empty() && !to.is_empty() && !name.contains(' ') && !to.contains(' ') => {
                    self.game.push(GameName { list: list.to_string(), name: name.to_string(), target: Some(to.to_string()), at });
                }
                _ => errs.push(self.problem(at, "a name of the game is written `item Knife = knife`, `legend Big = size:big` or `in_code legend Be Have`".into())),
            }
        }
    }
}

/// The number a line gives: whole digits, or yes and no.
fn amount(s: &str) -> Option<u32> {
    match s {
        "yes" => Some(1),
        "no" => Some(0),
        _ if s.bytes().all(|b| b.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    }
}

/// `value from coins: cheap 0-1 30, dear 30-99 70, precious 100- 90`
fn band(text: &str, at: At) -> Option<Band> {
    let (head, steps) = text.split_once(':')?;
    let (dim, number) = head.split_once(" from ")?;
    let step = |s: &str| {
        let p: Vec<&str> = s.split_whitespace().collect();
        let [value, range, weight] = p.as_slice() else { return None };
        let (from, to) = range.split_once('-')?;
        Some(Step {
            value: value.to_string(),
            from: from.parse().ok()?,
            to: if to.is_empty() { u32::MAX } else { to.parse().ok()? },
            weight: weight.parse().ok().filter(|w| *w <= 100)?,
        })
    };
    let steps: Option<Vec<Step>> = steps.split(',').map(step).collect();
    Some(Band { dim: dim.trim().to_string(), number: number.trim().to_string(), steps: steps?, at })
}

fn id_ok(s: &str) -> bool {
    !s.is_empty()
        && s.matches('.').count() <= 1
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
}
