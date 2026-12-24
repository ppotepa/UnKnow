//! The file of a styling: read from and written as the mock-up's page saves it (the part `styling` of that file), and
//! what is wrong with one, in plain words.
use super::table::{key, Knob, DRAWINGS};
use super::{FrameShape, PalettePlace, PaletteScope, Renderer, Rendering, Set, Styling, ViewKind};
use crate::json::{number, Val};
use crate::looks::Look;
use crate::palette::{PaletteChoice, PaletteUse};
use crate::style::{Drawing, Edges, Style};

/// A style as the mock-up's `styleFor` gives it: a map of all keys, in its order.
pub fn style_val(style: &Style) -> Val {
    let mut v = style.write();
    v.set("draw", style.draw.name());
    v
}
/// A style from a map of the mock-up's keys; what the map does not say stays plain.
pub fn style_from(v: &Val) -> Style {
    let mut style = Style::read(v);
    style.draw = Drawing::named(v.s("draw")).unwrap_or(style.draw);
    style
}

fn field<'a>(v: &'a Val, name: &str) -> Option<&'a Val> {
    v.entries().iter().find(|(k, _)| k == name).map(|(_, v)| v)
}
/// A value as JavaScript compares it with a number: nothing at all is no number, `null` is 0.
fn amount(v: Option<&Val>) -> f64 {
    match v {
        Some(Val::Num(n)) => *n,
        Some(Val::Null) => 0.0,
        Some(Val::Bool(b)) => f64::from(u8::from(*b)),
        Some(Val::Str(s)) if s.trim().is_empty() => 0.0,
        Some(Val::Str(s)) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
fn within(v: Option<&Val>, least: f64, most: f64) -> bool {
    (least..=most).contains(&amount(v))
}
/// A value as JavaScript puts it into a text.
fn said(v: Option<&Val>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(Val::Str(s)) => s.clone(),
        Some(Val::List(l)) => l.iter().map(|v| if v.is_null() { String::new() } else { said(Some(v)) }).collect::<Vec<_>>().join(","),
        Some(Val::Map(_)) => "[object Object]".to_string(),
        Some(Val::Num(n)) => number(*n),
        Some(v) => v.write(),
    }
}
/// What a key of a renderer's `own` is set to, or the end of the sentence that says why not.
fn read_set(name: &str, v: &Val) -> Result<Set, String> {
    if let Some(n) = Knob::named(name) {
        return if within(Some(v), n.least, n.most) { Ok(Set::Number(amount(Some(v)))) } else { Err(format!("must be between {} and {}", number(n.least), number(n.most))) };
    }
    let word = v.text().unwrap_or("");
    let choice = match name {
        "draw" => DRAWINGS.iter().find(|(d, _)| d.name() == word).map(|(d, _)| Set::Draw(*d)),
        "edges" => Edges::named(word).map(Set::Edges),
        _ => None,
    };
    choice.ok_or_else(|| "is not known or has a wrong value".to_string())
}
fn is_colour(v: &Val) -> bool {
    v.text().and_then(|t| t.strip_prefix('#')).is_some_and(|t| t.len() == 6 && t.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn read_renderer(id: Renderer, v: &Val) -> Result<Rendering, String> {
    let name = id.name();
    let profile = field(v, "profile");
    let look = profile.and_then(Val::text).and_then(Look::named).ok_or_else(|| format!("{name} has an unknown profile \"{}\"", said(profile)))?;
    let from = match field(v, "from") {
        None | Some(Val::Null) => None,
        other => Some(other.and_then(Val::text).and_then(Renderer::named).ok_or_else(|| format!("{name} follows an unknown renderer \"{}\"", said(other)))?),
    };
    if !within(field(v, "much"), 0.0, 1.5) {
        return Err(format!("{name}.much must be between 0 and 1.5"));
    }
    let mut own = Vec::new();
    for (k, x) in v.at("own").entries() {
        let set = read_set(k, x).map_err(|e| format!("{name}.own.{k} {e}"))?;
        own.extend(key(k).map(|k| (k, set)));
    }
    Ok(Rendering { from, profile: look, much: amount(field(v, "much")), own })
}

fn read_palette(name: &str, v: &Val) -> Result<(PalettePlace, PaletteChoice), String> {
    let place = PalettePlace::named(name).ok_or_else(|| format!("there is no palette place \"{name}\""))?;
    let word = field(v, "use");
    let from = word.and_then(Val::text).and_then(PaletteUse::named).ok_or_else(|| format!("palette {name} uses an unknown name \"{}\"", said(word)))?;
    if !within(field(v, "count"), 2.0, 256.0) {
        return Err(format!("palette {name}: count must be between 2 and 256"));
    }
    if !within(field(v, "mixing"), 0.0, 1.0) {
        return Err(format!("palette {name}: mixing must be between 0 and 1"));
    }
    let (own, listed) = (v.at("own").list(), matches!(v.at("own"), Val::List(_)));
    if !listed || own.len() > 256 || !own.iter().all(is_colour) || from == PaletteUse::Own && own.len() < 2 {
        return Err(format!("palette {name}: own must be a list of 2 to 256 colours like \"#a05030\""));
    }
    let own = own.iter().filter_map(Val::text).map(str::to_string).collect();
    Ok((place, PaletteChoice { from, count: amount(field(v, "count")), mixing: amount(field(v, "mixing")), own }))
}

impl Styling {
    /// Reads a styling; an error is the first thing that is wrong, in the mock-up's words (`wrongStyling`).
    pub fn read(v: &Val) -> Result<Styling, String> {
        if !matches!(v, Val::Map(_) | Val::List(_)) {
            return Err("styling must be an object".to_string());
        }
        let all = v.at("renderers");
        let mut renderers = Vec::new();
        for id in Renderer::ALL {
            let r = field(all, id.name()).filter(|r| r.truthy()).ok_or_else(|| format!("styling.renderers needs \"{}\"", id.name()))?;
            renderers.push(read_renderer(id, r)?);
        }
        if let Some((name, _)) = all.entries().iter().find(|(k, _)| Renderer::named(k).is_none()) {
            return Err(format!("there is no renderer \"{name}\""));
        }
        let mut stand_out = [0.0; 2];
        for (view, much) in ViewKind::ALL.into_iter().zip(&mut stand_out) {
            let v = field(v.at("standOut"), view.name());
            if !within(v, 0.0, 1.0) {
                return Err(format!("styling.standOut.{} must be between 0 and 1", view.name()));
            }
            *much = amount(v);
        }
        let palette = v.at("palette");
        let scope = PaletteScope::ALL.into_iter().find(|s| palette.is("scope", s.name())).ok_or("styling.palette.scope is not known")?;
        let palettes = palette.at("of").entries().iter().map(|(k, p)| read_palette(k, p)).collect::<Result<_, _>>()?;
        let frame = [FrameShape::Whole, FrameShape::FourToThree].into_iter().find(|f| v.is("frame", f.name())).ok_or("styling.frame must be \"whole\" or \"4:3\"")?;
        let renderers = <[Rendering; 4]>::try_from(renderers).map_err(|_| "styling.renderers needs four")?;
        Ok(Styling { renderers, stand_out, scope, palettes, frame })
    }

    /// The styling as the mock-up's page saves it.
    pub fn write(&self) -> Val {
        let mut renderers = Val::map();
        for id in Renderer::ALL {
            let r = self.of(id);
            let mut own = Val::map();
            for (k, x) in &r.own {
                match x {
                    Set::Number(n) => own.set(k, *n),
                    Set::Draw(d) => own.set(k, d.name()),
                    Set::Edges(e) => own.set(k, e.name()),
                };
            }
            let mut one = Val::map();
            one.set("from", r.from.map_or(Val::Null, |f| f.name().into())).set("profile", r.profile.key).set("much", r.much).set("own", own);
            renderers.set(id.name(), one);
        }
        let mut stand_out = Val::map();
        for view in ViewKind::ALL {
            stand_out.set(view.name(), self.stand_out(view));
        }
        let mut of = Val::map();
        for (place, choice) in &self.palettes {
            of.set(place.name(), palette_val(choice));
        }
        let mut palette = Val::map();
        palette.set("scope", self.scope.name()).set("of", of);
        let mut out = Val::map();
        out.set("renderers", renderers).set("standOut", stand_out).set("palette", palette).set("frame", self.frame.name());
        out
    }
}

/// A palette's setting as the style file keeps it.
pub fn palette_val(choice: &PaletteChoice) -> Val {
    let mut v = Val::map();
    v.set("use", choice.from.name()).set("count", choice.count).set("mixing", choice.mixing).set("own", choice.own.clone());
    v
}

/// The first thing that is wrong with a styling as plain data, in plain words, or `None` (`wrongStyling`).
pub fn wrong_styling(v: &Val) -> Option<String> {
    Styling::read(v).err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::looks::start;

    /// What the mock-up's page saves after some use, as it writes it (`written`, with the scene left out).
    const SAVED: &str = r##"{
 "styling": {
  "renderers": {
   "above.still": {"from": null, "profile": "painting", "much": 1.25, "own": {"vignette": 0.35, "draw": "fine", "lines": 480}},
   "above.live": {"from": "above.still", "profile": "pixels", "much": 1, "own": {"edges": "outer", "outerDark": 0.92}},
   "room.still": {"from": null, "profile": "old", "much": 0.05, "own": {}},
   "room.live": {"from": "room.still", "profile": "pixels", "much": 1, "own": {"lines": 240}}
  },
  "standOut": {"above": 0.2, "room": 0.55},
  "palette": {
   "scope": "renderer",
   "of": {
    "all": {"use": "scene", "count": 256, "mixing": 0.5, "own": []},
    "room": {"use": "town32", "count": 64, "mixing": 0, "own": []},
    "above.live": {"use": "own", "count": 12, "mixing": 0.15, "own": ["#A05030", "#102030", "#f0e0d0"]}
   }
  },
  "frame": "4:3"
 }
}"##;

    #[test]
    fn the_file_of_the_page_reads_and_writes_back_the_same() {
        let file = Val::parse(SAVED).unwrap();
        let styling = Styling::read(file.at("styling")).unwrap();
        assert_eq!(styling.write().write(), file.at("styling").write());
        assert_eq!(Styling::read(&styling.write()).unwrap(), styling);
        assert_eq!(super::super::style_for(&styling, Renderer::AboveLive).draw, Drawing::Fine);
        assert_eq!(Styling::read(&start().write()).unwrap(), start());
    }

    #[test]
    fn a_wrong_file_says_what_is_wrong() {
        let mut v = start().write();
        assert_eq!(wrong_styling(&v), None);
        v.set("frame", "round");
        assert_eq!(wrong_styling(&v).unwrap(), "styling.frame must be \"whole\" or \"4:3\"");
        assert_eq!(wrong_styling(&Val::Null).unwrap(), "styling must be an object");
        assert_eq!(wrong_styling(&Val::map()).unwrap(), "styling.renderers needs \"above.still\"");
    }

    #[test]
    fn a_style_keeps_its_way_of_drawing() {
        let style = Style { draw: Drawing::Fine, bloom: 0.5, ..Style::plain() };
        assert_eq!(style_from(&style_val(&style)), style);
    }

    #[test]
    fn the_table_names_every_number_once_and_in_order() {
        let keys: Vec<&str> = super::super::NUMBERS.iter().map(|n| n.key).collect();
        assert_eq!(keys, Style::KEYS);
        assert!(super::super::NUMBERS.iter().all(|n| Style::plain().get(n.key) == Some(n.plain) && super::super::GROUPS.contains(&n.group)));
    }
}
