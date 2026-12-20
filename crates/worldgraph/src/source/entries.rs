//! What each entry says and the frames it follows: the features, numbers and links of a concept against the schema, the
//! roles of its frame, and the contracts of the frames themselves.

use super::*;

impl Source {
    /// What each entry says.
    pub(super) fn check_entries(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let number_names: Vec<&str> = self.numbers.iter().map(|n| n.name.as_str()).collect();
        let dim_names: Vec<&str> = self.dims.iter().map(|d| d.name.as_str()).collect();
        let rel_names: Vec<&str> = self.relations.iter().map(|r| r.name.as_str()).collect();
        let frame_names: Vec<&str> = self.frames.iter().map(|f| f.name.as_str()).collect();
        let mut short: BTreeMap<&str, &str> = BTreeMap::new();
        for n in names {
            short.entry(n.rsplit('.').next().unwrap_or(n)).or_insert(n);
        }
        let given = self.given();
        for c in &self.concepts {
            for (i, (key, _, at)) in c.has.iter().enumerate() {
                if c.has[..i].iter().any(|h| &h.0 == key) {
                    errs.push(self.problem(*at, format!("`{key}` is written twice for `{}`", c.id)));
                }
                let (name, value) = key.split_once(':').map(|(a, b)| (a, Some(b))).unwrap_or((key, None));
                // a value that names a concept is a link, and is written as one
                if let Some(v) = value.and_then(|v| self.named(&index, &short, v)) {
                    let fits = |r: &&Relation| r.dim == name && r.from.iter().any(|k| self.under(&index, &c.id, k)) && r.to.iter().any(|k| self.under(&index, v, k));
                    if let Some(r) = self.relations.iter().find(fits) {
                        errs.push(self.problem(*at, format!("`{v}` is a concept; write `{key}` as the link `{}: {v}`", r.name)));
                        continue;
                    }
                }
                if let Some(b) = self.bands.iter().find(|b| b.dim == name) {
                    errs.push(self.problem(*at, format!("`{name}` is read from a number; write `{}: ...`", b.number)));
                    continue;
                }
                let Some(d) = self.dim(name) else {
                    if let Some(r) = self.relations.iter().find(|r| r.dim == name) {
                        errs.push(self.problem(*at, format!("`{name}` joins two concepts; write it as the link `{}: ...`", r.name)));
                        continue;
                    }
                    errs.push(self.problem(*at, unknown_or("dimension", name, &dim_names, "world/schema.txt lists them")));
                    continue;
                };
                match (d.kind, value) {
                    (DimKind::Flag, Some(_)) => errs.push(self.problem(*at, format!("`{name}` is a mark and takes no value"))),
                    (DimKind::Flag, None) => {}
                    (_, None) => errs.push(self.problem(*at, format!("`{name}` wants a value: `{name}:...`"))),
                    (DimKind::Feature, Some(v)) => {
                        if v.is_empty() {
                            errs.push(self.problem(*at, format!("`{name}:` has no value")));
                        }
                    }
                    (_, Some(v)) => {
                        if !d.values.iter().any(|x| x == v) {
                            errs.push(self.problem(*at, format!("`{v}` is not a value of `{name}`; they are: {}", d.values.join(", "))));
                        }
                    }
                }
            }
            for (name, n, at) in &c.numbers {
                match self.numbers.iter().find(|d| &d.name == name) {
                    None if self.relation(name).is_some() || LINES.contains(&name.as_str()) => errs.push(self.problem(*at, format!("`{name}:` takes no number"))),
                    None => errs.push(self.problem(*at, unknown_or("number", name, &number_names, "world/schema.txt lists them"))),
                    Some(d) => {
                        if d.yesno && *n > 1 {
                            errs.push(self.problem(*at, format!("`{name}:` is yes or no")));
                        }
                        if !d.of.iter().any(|k| self.under(&index, &c.id, k)) {
                            errs.push(self.problem(*at, format!("`{name}` is for: {}; `{}` is none of them", d.of.join(", "), c.id)));
                        }
                    }
                }
            }
            for (i, l) in c.links.iter().enumerate() {
                if number_names.contains(&l.rel.as_str()) {
                    errs.push(self.problem(l.at, format!("`{}:` takes one whole number, or yes or no", l.rel)));
                    continue;
                }
                if c.links[..i].iter().any(|o| o.rel == l.rel && o.to == l.to) {
                    errs.push(self.problem(l.at, format!("`{}: {}` is written twice for `{}`", l.rel, l.to, c.id)));
                }
                if let Some(g) = given.iter().find(|g| g.who == c.id && g.rel == l.rel && g.to == l.to) {
                    errs.push(self.problem(l.at, format!("`{}: {}` is already said by the activity `{}`, where `{}` has a role; take it out here", l.rel, l.to, g.act, c.id)));
                }
                let Some(r) = self.relations.iter().find(|r| r.name == l.rel) else {
                    let mut all = rel_names.clone();
                    all.extend(LINES);
                    errs.push(self.problem(l.at, unknown_or("line or relation", &l.rel, &all, "world/schema.txt lists the relations")));
                    continue;
                };
                if !index.contains_key(l.to.as_str()) {
                    errs.push(self.problem(l.at, unknown("concept", &l.to, &names)));
                    continue;
                }
                if !r.from.iter().any(|k| self.under(&index, &c.id, k)) {
                    errs.push(self.problem(l.at, format!("`{}` starts from: {}; `{}` is none of them", l.rel, r.from.join(", "), c.id)));
                }
                if !r.to.iter().any(|k| self.under(&index, &l.to, k)) {
                    errs.push(self.problem(l.at, format!("`{}` points to: {}; `{}` is none of them", l.rel, r.to.join(", "), l.to)));
                }
            }
            if let Some((f, at)) = &c.frame {
                if !self.under(&index, &c.id, "activity") {
                    errs.push(self.problem(*at, format!("`{}` is not an activity, so it follows no frame", c.id)));
                }
                match self.frame(f) {
                    None => errs.push(self.problem(*at, unknown("frame", f, &frame_names))),
                    Some(fr) => {
                        let roles: Vec<&str> = fr.roles.iter().map(|r| r.name.as_str()).collect();
                        for (role, filler, at) in &c.roles {
                            if !roles.contains(&role.as_str()) {
                                errs.push(self.problem(*at, format!("the frame `{f}` has no role `{role}`; its roles are: {}", roles.join(", "))));
                            }
                            if !index.contains_key(filler.as_str()) {
                                errs.push(self.problem(*at, unknown("concept", filler, &names)));
                            } else if let Some(r) = fr.roles.iter().find(|r| &r.name == role) {
                                if !r.ty.iter().any(|t| self.under(&index, filler, t)) {
                                    errs.push(self.problem(*at, format!("the frame `{f}` wants for `{role}`: {}; `{filler}` is none of them", r.ty.join(", "))));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The frames: their roles, their contracts, and the groups of activities that follow them.
    pub(super) fn check_frames(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let frame_names: Vec<&str> = self.frames.iter().map(|f| f.name.as_str()).collect();
        for (i, f) in self.frames.iter().enumerate() {
            if self.frames[..i].iter().any(|o| o.name == f.name) {
                errs.push(self.problem(f.at, format!("the frame `{}` is written twice", f.name)));
            }
            let mut check_role = |role: usize, domain: &str, at: At| {
                let r = &f.roles[role];
                if !r.ty.iter().all(|ty| domain.split('|').any(|kind| self.under(&index, ty, kind))) {
                    errs.push(self.problem(at, format!("frame `{}`: role `{}` must accept only descendants of `{domain}`", f.name, r.name)));
                }
            };
            for (_, role, at) in &f.contract.views { check_role(*role, "being", *at); }
            for (c, &at) in f.contract.requires.iter().zip(&f.condition_lines) {
                match *c {
                    Condition::Owns { actor, object } => { check_role(actor, "being", at); check_role(object, "object", at); }
                    Condition::Consents { actor } => check_role(actor, "being", at),
                    Condition::State { role, test } => {
                        use Prerequisite::*;
                        check_role(role, match test {
                            Broken | Unguarded => "object",
                            InSeason => "crop",
                            Accessible => "place",
                            Alive | Unwounded | SickOrWounded | Dead => "being",
                            Single => "person",
                        }, at);
                    }
                }
            }
            for (effect, &at) in f.contract.effects.iter().zip(&f.effect_lines) {
                match effect {
                    Outcome::Transfer(t) => {
                        check_role(t.from, "being", at);
                        check_role(t.to, "being", at);
                        check_role(t.object, "object", at);
                    }
                    Outcome::Relation { subject, object, relation } | Outcome::Clears { subject, object, relation } => {
                        use RoleRelation::*;
                        let (left, right) = match relation {
                            At => ("being|object", "place"),
                            MarriedTo => ("person", "person"),
                            WoundedEither => ("being", "being"),
                            Knows | MayBelieve => ("being", "idea|event"),
                            Owes => ("being", "being|activity|object"),
                        };
                        check_role(*subject, left, at);
                        check_role(*object, right, at);
                    }
                    Outcome::State { role, change } => {
                        use Change::*;
                        check_role(*role, match change {
                            Created => "object|place",
                            Consumed | Repaired | Gathered | MeatAndTrophy => "object",
                            Built | Safe | GraveDug | WelcomesGuests => "place",
                            GrownOrGathered => "crop",
                            Caught => "fish|fish_food",
                            Cut => "wood",
                            Mined => "material",
                            Readable => "writing",
                            FedAndKept | Dead | Healthy | Calm | Sated | Rested | Suspected
                            | Happy | RemembersWrong | Grateful => "being",
                        }, at);
                    }
                }
            }
            for (i, effect) in f.contract.effects.iter().enumerate() {
                let Outcome::Transfer(t) = effect else { continue };
                if f.contract.effects[..i].iter().any(|e| matches!(e, Outcome::Transfer(other) if other.object == t.object)) {
                    errs.push(self.problem(f.effect_lines[i], format!("frame {} transfers the same object role twice", f.name)));
                }
            }
            for (activity, _, at) in &f.contract.views {
                if !self.under(&index, activity, "activity") {
                    errs.push(self.problem(*at, format!("frame `{}`: view `{activity}` must name an activity", f.name)));
                }
            }
            for r in &f.roles {
                for ty in r.ty.iter().filter(|t| !index.contains_key(t.as_str())) {
                    errs.push(self.problem(f.at, format!("in the frame `{}`, the role `{}`: {}", f.name, r.name, unknown("concept", ty, &names))));
                }
            }
        }
        for (group, frame, at) in &self.groups {
            if !index.contains_key(group.as_str()) {
                errs.push(self.problem(*at, unknown("concept", group, &names)));
            }
            if self.frame(frame).is_none() {
                errs.push(self.problem(*at, unknown("frame", frame, &frame_names)));
            }
        }
    }
}
